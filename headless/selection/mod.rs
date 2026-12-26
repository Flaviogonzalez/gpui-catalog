// Copied from gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) and trimmed.
#![allow(clippy::all)]

//! Selection state shared by lists, tables and trees: the selected items, the
//! anchor a range starts from, and the lead that keyboard focus sits on.

mod range_set;

use std::{cell::Cell, mem, ops::Range};

use gpui::{Context, EventEmitter, SharedString};
use rustc_hash::FxHashSet;

use range_set::RangeSet;

type KeyHashSet = FxHashSet<SelectionKey>;

/// A stable identity of a selectable item, independent of its current row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectionKey(KeyRepr);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum KeyRepr {
    Index(usize),
    Id(u64),
    Name(SharedString),
}

impl From<usize> for SelectionKey {
    fn from(index: usize) -> Self {
        Self(KeyRepr::Index(index))
    }
}

impl From<u64> for SelectionKey {
    fn from(id: u64) -> Self {
        Self(KeyRepr::Id(id))
    }
}

impl From<SharedString> for SelectionKey {
    fn from(name: SharedString) -> Self {
        Self(KeyRepr::Name(name))
    }
}

impl From<&'static str> for SelectionKey {
    fn from(name: &'static str) -> Self {
        Self(KeyRepr::Name(SharedString::new_static(name)))
    }
}

/// Emits [`SelectionChange`] for one list, table or tree state.
///
/// Get it from the state's `selection_events()` and subscribe to it.
#[derive(Debug)]
pub struct SelectionEvents {
    _private: (),
}

impl SelectionEvents {
    #[doc(hidden)]
    pub fn new() -> Self {
        Self { _private: () }
    }

    #[doc(hidden)]
    pub fn emit_change(&mut self, cx: &mut Context<Self>) {
        cx.emit(SelectionChange { _private: () });
    }
}

impl EventEmitter<SelectionChange> for SelectionEvents {}

/// The multiple selection of a list, table or tree changed.
///
/// Read the new selection from the state in the subscription callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionChange {
    _private: (),
}

/// The rows a [`SelectionModel`] selects from, in display order.
#[doc(hidden)]
pub trait SelectionSource {
    fn row_count(&self) -> usize;

    /// Must be O(1) and allocation free. Only called on a keyed model.
    fn row_key(&self, row: usize) -> Option<SelectionKey>;
}

/// Selection behavior shared by `Tree`, `Table` and `List`.
///
/// Every mutating method returns whether the selection, anchor or lead
/// changed, so callers emit no event and skip `notify` otherwise.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct SelectionModel {
    keyed: bool,
    storage: Storage,
    anchor: Option<Endpoint>,
    lead: Option<Endpoint>,
    /// Set when the data changed and `Endpoint::row` may be out of date.
    rows_stale: bool,
    total: usize,
}

#[derive(Clone, Debug)]
struct Endpoint {
    key: SelectionKey,
    row: usize,
}

#[derive(Clone, Debug)]
enum Storage {
    /// The selection is the lead, or nothing.
    Single {
        selected: bool,
    },
    Indexes(IndexSelection),
    Keys(KeySelection),
}

impl Default for Storage {
    fn default() -> Self {
        Self::Single { selected: false }
    }
}

/// Selection = `base` ∪ `range`. The Shift range is kept apart so moving the
/// lead touches only the rows between the old and new lead.
#[derive(Clone, Debug, Default)]
struct IndexSelection {
    base: RowSet,
    range: Option<Range<usize>>,
    /// Rows of `range` also in `base`.
    overlap: usize,
}

#[derive(Clone, Debug)]
struct KeySelection {
    base: KeySet,
    range: Option<KeyRange>,
    /// How many keys listed in `base` belong to current rows. The others
    /// belong to items filtered out or removed, and stay so those items keep
    /// their state when they come back. `None` after the rows changed, until
    /// the next read counts them.
    present: Cell<Option<usize>>,
}

impl Default for KeySelection {
    fn default() -> Self {
        Self {
            base: KeySet::default(),
            range: None,
            present: Cell::new(Some(0)),
        }
    }
}

#[derive(Clone, Debug)]
struct KeyRange {
    rows: Range<usize>,
    /// Lists the rows outside `rows` instead only while `base.all`: committed
    /// into a partial base, it would select rows added later.
    keys: KeySet,
    /// Rows of `rows` also in the base.
    overlap: usize,
}

/// Rows, or with `all` every row except those listed.
#[derive(Clone, Debug, Default)]
struct RowSet {
    all: bool,
    rows: RangeSet,
}

/// Keys, or with `all` every key except those listed.
#[derive(Clone, Debug, Default)]
struct KeySet {
    all: bool,
    keys: KeyHashSet,
}

impl RowSet {
    fn contains(&self, row: usize) -> bool {
        self.rows.contains(row) != self.all
    }

    fn len(&self, total: usize) -> usize {
        if self.all {
            total.saturating_sub(self.rows.len())
        } else {
            self.rows.len()
        }
    }

    fn count_in(&self, range: Range<usize>) -> usize {
        let listed = self.rows.count_in(range.clone());
        if self.all {
            range.len() - listed
        } else {
            listed
        }
    }

    fn insert(&mut self, range: Range<usize>) {
        if self.all {
            self.rows.remove(range);
        } else {
            self.rows.insert(range);
        }
    }

    fn remove(&mut self, range: Range<usize>) {
        if self.all {
            self.rows.insert(range);
        } else {
            self.rows.remove(range);
        }
    }

    /// Whether nothing is selected now or would be once rows are added.
    fn is_cleared(&self) -> bool {
        !self.all && self.rows.is_empty()
    }

    fn clear(&mut self) {
        self.all = false;
        self.rows.clear();
    }

    fn fill(&mut self) {
        self.all = true;
        self.rows.clear();
    }
}

impl KeySet {
    fn contains(&self, key: &SelectionKey) -> bool {
        self.keys.contains(key) != self.all
    }

    fn insert(&mut self, key: SelectionKey) -> bool {
        if self.all {
            self.keys.remove(&key)
        } else {
            self.keys.insert(key)
        }
    }

    fn remove(&mut self, key: SelectionKey) -> bool {
        if self.all {
            self.keys.insert(key)
        } else {
            self.keys.remove(&key)
        }
    }

    fn is_cleared(&self) -> bool {
        !self.all && self.keys.is_empty()
    }

    fn clear(&mut self) {
        self.all = false;
        self.keys.clear();
    }

    fn fill(&mut self) {
        self.all = true;
        self.keys.clear();
    }

    fn union(&mut self, other: KeySet) {
        match (self.all, other.all) {
            (false, false) => self.keys.extend(other.keys),
            (true, false) => {
                for key in &other.keys {
                    self.keys.remove(key);
                }
            }
            (false, true) => {
                let mut excluded = other.keys;
                excluded.retain(|key| !self.keys.contains(key));
                self.keys = excluded;
                self.all = true;
            }
            (true, true) => {
                if self.keys.len() <= other.keys.len() {
                    self.keys.retain(|key| other.keys.contains(key));
                } else {
                    let mut excluded = other.keys;
                    excluded.retain(|key| self.keys.contains(key));
                    self.keys = excluded;
                }
            }
        }
    }
}

impl SelectionModel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Allows more than one selected item.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.set_multiple(multiple);
        self
    }

    /// Identifies items by [`SelectionSource::row_key`] instead of their row.
    pub fn keyed(mut self, keyed: bool) -> Self {
        let multiple = self.is_multiple();
        self.keyed = keyed;
        self.storage = Storage::default();
        self.set_multiple(multiple);
        self
    }

    pub fn is_multiple(&self) -> bool {
        !matches!(self.storage, Storage::Single { .. })
    }

    pub fn is_keyed(&self) -> bool {
        self.keyed
    }

    /// The number of selected rows, always `selected_rows(source).len()`.
    /// O(1), except the first count after [`Self::invalidate_rows`] on a
    /// keyed selection, which reads every key once.
    pub fn selected_count(&self, source: &impl SelectionSource) -> usize {
        if let Storage::Single { selected: true } = self.storage
            && self.rows_stale
        {
            return usize::from(!self.selected_rows(source).is_empty());
        }
        self.count_present(source);
        self.count()
    }

    pub fn is_empty(&self, source: &impl SelectionSource) -> bool {
        self.selected_count(source) == 0
    }

    pub fn anchor(&self) -> Option<&SelectionKey> {
        self.anchor.as_ref().map(|endpoint| &endpoint.key)
    }

    pub fn lead(&self) -> Option<&SelectionKey> {
        self.lead.as_ref().map(|endpoint| &endpoint.key)
    }

    pub fn anchor_row(&mut self, source: &impl SelectionSource) -> Option<usize> {
        self.resolve_rows(source);
        self.anchor.as_ref().map(|endpoint| endpoint.row)
    }

    pub fn lead_row(&mut self, source: &impl SelectionSource) -> Option<usize> {
        self.resolve_rows(source);
        self.lead.as_ref().map(|endpoint| endpoint.row)
    }

    pub fn contains(&self, key: &SelectionKey) -> bool {
        match &self.storage {
            Storage::Single { selected } => *selected && self.lead() == Some(key),
            Storage::Indexes(selection) => match key.0 {
                KeyRepr::Index(row) => row < self.total && selection.contains(row),
                _ => false,
            },
            Storage::Keys(selection) => selection.contains(key),
        }
    }

    /// The per-row check used while painting. `key` is only called on a
    /// keyed multiple selection, or a single one whose rows are stale. A
    /// keyed selection decides by key, so it stays right when rows move
    /// before [`Self::invalidate_rows`].
    pub fn is_row_selected(&self, row: usize, key: impl FnOnce() -> Option<SelectionKey>) -> bool {
        if self.is_multiple() && row >= self.total {
            return false;
        }
        match &self.storage {
            Storage::Single { selected: false } => false,
            Storage::Single { selected: true } => {
                let Some(lead) = &self.lead else {
                    return false;
                };
                if self.rows_stale {
                    key().is_some_and(|key| key == lead.key)
                } else {
                    lead.row == row
                }
            }
            Storage::Indexes(selection) => selection.contains(row),
            Storage::Keys(selection) => {
                selection.contains(&key().unwrap_or(SelectionKey::from(row)))
            }
        }
    }

    /// The selected rows in display order: O(selected) without keys, one pass
    /// over the rows with them or after selecting all.
    pub fn selected_rows(&self, source: &impl SelectionSource) -> Vec<usize> {
        let total = source.row_count();
        match &self.storage {
            Storage::Single { selected: false } => Vec::new(),
            Storage::Single { selected: true } => {
                if !self.rows_stale {
                    return self.lead.iter().map(|lead| lead.row).collect();
                }
                (0..total)
                    .find(|&row| self.contains(&self.key_of(row, source)))
                    .into_iter()
                    .collect()
            }
            Storage::Indexes(selection) if selection.base.all => {
                (0..total).filter(|&row| selection.contains(row)).collect()
            }
            Storage::Indexes(selection) => {
                let mut rows = selection.base.rows.clone();
                if let Some(range) = &selection.range {
                    rows.insert(range.clone());
                }
                rows.ranges().iter().cloned().flatten().collect()
            }
            Storage::Keys(_) => (0..total)
                .filter(|&row| self.is_row_selected(row, || Some(self.key_of(row, source))))
                .collect(),
        }
    }

    /// Plain click or arrow key: selects only `row`, which becomes anchor and
    /// lead.
    pub fn select_only(&mut self, row: usize, source: &impl SelectionSource) -> bool {
        self.total = source.row_count();
        let key = self.key_of(row, source);
        let unchanged = self.selected_count(source) == 1
            && self.is_row_selected(row, || Some(key.clone()))
            && self.anchor() == Some(&key)
            && self.lead() == Some(&key);
        match &mut self.storage {
            Storage::Single { selected } => *selected = true,
            Storage::Indexes(selection) => {
                selection.base.clear();
                selection.range = Some(row..row + 1);
                selection.overlap = 0;
            }
            Storage::Keys(selection) => {
                selection.clear_base();
                let mut keys = selection
                    .range
                    .take()
                    .map(|range| range.keys)
                    .unwrap_or_default();
                keys.clear();
                keys.insert(key.clone());
                selection.range = Some(KeyRange {
                    rows: row..row + 1,
                    keys,
                    overlap: 0,
                });
            }
        }
        self.set_endpoints(row, key);
        !unchanged
    }

    /// Secondary-click: flips `row`, which becomes anchor and lead.
    pub fn toggle(&mut self, row: usize, source: &impl SelectionSource) -> bool {
        if !self.is_multiple() {
            return self.select_only(row, source);
        }
        self.total = source.row_count();
        self.commit_range();
        let key = self.key_of(row, source);
        match &mut self.storage {
            Storage::Single { .. } => unreachable!(),
            Storage::Indexes(selection) => {
                if selection.base.contains(row) {
                    selection.base.remove(row..row + 1);
                } else {
                    selection.base.insert(row..row + 1);
                }
            }
            Storage::Keys(selection) => {
                let selected = !selection.base.contains(&key);
                selection.set_selected(key.clone(), selected);
            }
        }
        self.set_endpoints(row, key);
        true
    }

    /// Shift-click or Shift+arrow: selects anchor..=`row`, replacing the rest
    /// of the selection or, with `additive` (secondary+Shift), adding to it.
    /// `row` becomes the lead; the anchor stays.
    ///
    /// Moving the lead d rows costs O(log r) without keys and O(d) key reads
    /// with them, O(min(d, n − d)) after selecting all unless an exclusion is
    /// filtered out; one Shift+arrow step reads one key. The first call after
    /// [`Self::invalidate_rows`] on a keyed selection also reads every key
    /// once.
    pub fn extend_to(&mut self, row: usize, additive: bool, source: &impl SelectionSource) -> bool {
        if !self.is_multiple() {
            return self.select_only(row, source);
        }
        self.total = source.row_count();
        let mut changed = self.resolve_rows(source);
        self.count_present(source);
        let key = self.key_of(row, source);
        let anchor_row = match &self.anchor {
            Some(anchor) => anchor.row,
            None => {
                self.anchor = Some(Endpoint {
                    key: key.clone(),
                    row,
                });
                changed = true;
                row
            }
        };
        let rows = anchor_row.min(row)..anchor_row.max(row) + 1;
        let total = self.total;
        changed |= match &mut self.storage {
            Storage::Single { .. } => unreachable!(),
            Storage::Indexes(selection) => selection.extend(anchor_row, rows, additive, total),
            Storage::Keys(selection) => {
                selection.extend(anchor_row, rows, additive, total, |row| {
                    source.row_key(row).unwrap_or(SelectionKey::from(row))
                })
            }
        };
        if self.lead() != Some(&key) {
            changed = true;
        }
        self.lead = Some(Endpoint { key, row });
        changed
    }

    /// Secondary+A, in O(1) but for the count after a data change, see
    /// [`Self::selected_count`]. Rows added later are selected too, until a
    /// click, a replacing Shift range or `clear` replaces the selection.
    /// Returns whether a row was not selected before.
    pub fn select_all(&mut self, source: &impl SelectionSource) -> bool {
        self.total = source.row_count();
        // Counts cover only current rows, so this ignores keys of rows
        // filtered out or removed, whether they were selected or not.
        let unchanged = self.selected_count(source) == self.total;
        match &mut self.storage {
            Storage::Single { .. } => return false,
            Storage::Indexes(selection) => {
                selection.base.fill();
                selection.range = None;
                selection.overlap = 0;
            }
            Storage::Keys(selection) => {
                selection.base.fill();
                selection.present.set(Some(0));
                selection.range = None;
            }
        }
        !unchanged
    }

    /// Empties the selection; the anchor and lead stay for the next Shift.
    pub fn clear(&mut self, source: &impl SelectionSource) -> bool {
        let unchanged = self.is_empty(source);
        match &mut self.storage {
            Storage::Single { selected } => *selected = false,
            Storage::Indexes(selection) => {
                selection.base.clear();
                selection.range = None;
                selection.overlap = 0;
            }
            Storage::Keys(selection) => {
                selection.clear_base();
                selection.range = None;
            }
        }
        !unchanged
    }

    /// Empties the selection and forgets the anchor and lead, for when rows
    /// no longer point at the items they did.
    pub fn reset(&mut self, source: &impl SelectionSource) -> bool {
        let changed = self.clear(source) || self.anchor.is_some() || self.lead.is_some();
        self.anchor = None;
        self.lead = None;
        self.rows_stale = false;
        changed
    }

    /// Replaces the selection; the first row becomes the anchor and the last
    /// the lead. A single selection keeps the last row.
    pub fn select_rows(
        &mut self,
        rows: impl IntoIterator<Item = usize>,
        source: &impl SelectionSource,
    ) -> bool {
        self.total = source.row_count();
        let total = self.total;
        let rows = rows.into_iter().filter(|&row| row < total);
        if !self.is_multiple() {
            return match rows.last() {
                Some(row) => self.select_only(row, source),
                None => self.clear(source),
            };
        }
        let mut first = None;
        let mut last = None;
        let mut unchanged = true;
        let mut storage = match &self.storage {
            Storage::Indexes(_) => Storage::Indexes(IndexSelection::default()),
            _ => Storage::Keys(KeySelection::default()),
        };
        for row in rows {
            let key = self.key_of(row, source);
            unchanged &= self.is_row_selected(row, || Some(key.clone()));
            match &mut storage {
                Storage::Indexes(selection) => selection.base.insert(row..row + 1),
                Storage::Keys(selection) => selection.set_selected(key.clone(), true),
                Storage::Single { .. } => unreachable!(),
            }
            first.get_or_insert((row, key.clone()));
            last = Some((row, key));
        }
        let before = self.selected_count(source);
        self.storage = storage;
        unchanged &= before == self.count();
        if let (Some((anchor_row, anchor_key)), Some((lead_row, lead_key))) = (first, last) {
            unchanged &= self.anchor() == Some(&anchor_key) && self.lead() == Some(&lead_key);
            self.anchor = Some(Endpoint {
                key: anchor_key,
                row: anchor_row,
            });
            self.lead = Some(Endpoint {
                key: lead_key,
                row: lead_row,
            });
            self.rows_stale = false;
        }
        !unchanged
    }

    /// Switches between one and many selected items. Leaving multiple keeps
    /// the lead when it was selected.
    pub fn set_multiple(&mut self, multiple: bool) -> bool {
        if multiple == self.is_multiple() {
            return false;
        }
        let before = self.count();
        let lead_selected = self
            .lead
            .as_ref()
            .is_some_and(|lead| self.contains(&lead.key));
        self.storage = if !multiple {
            Storage::Single {
                selected: lead_selected,
            }
        } else if self.keyed {
            let mut selection = KeySelection::default();
            if let Some(lead) = self.lead.as_ref().filter(|_| lead_selected) {
                selection.set_selected(lead.key.clone(), true);
                if self.rows_stale {
                    // The lead may be gone; the next read counts it.
                    selection.present.set(None);
                }
            }
            Storage::Keys(selection)
        } else {
            let mut selection = IndexSelection::default();
            if let Some(lead) = self.lead.as_ref().filter(|_| lead_selected) {
                selection.base.insert(lead.row..lead.row + 1);
            }
            Storage::Indexes(selection)
        };
        before != self.count()
    }

    /// Switches between identifying items by row and by key, converting the
    /// selection: O(stored rows) into keys, one pass over the rows out of
    /// them.
    pub fn set_keyed(&mut self, keyed: bool, source: &impl SelectionSource) -> bool {
        if keyed == self.keyed {
            return false;
        }
        self.total = source.row_count();
        let mut changed = self.resolve_rows(source);
        self.count_present(source);
        self.commit_range();
        let before = self.count();
        let total = self.total;
        let key = |row| source.row_key(row).unwrap_or(SelectionKey::from(row));
        self.storage = match mem::take(&mut self.storage) {
            Storage::Single { selected } => Storage::Single { selected },
            Storage::Indexes(selection) => {
                let mut base = KeySet {
                    all: selection.base.all,
                    keys: KeyHashSet::default(),
                };
                for range in selection.base.rows.ranges() {
                    base.keys.extend(range.clone().map(key));
                }
                Storage::Keys(KeySelection {
                    present: Cell::new(Some(base.keys.len())),
                    base,
                    range: None,
                })
            }
            Storage::Keys(selection) => {
                let mut base = RowSet {
                    all: selection.base.all,
                    rows: RangeSet::default(),
                };
                for row in 0..total {
                    if selection.base.keys.contains(&key(row)) {
                        base.rows.insert(row..row + 1);
                    }
                }
                Storage::Indexes(IndexSelection {
                    base,
                    range: None,
                    overlap: 0,
                })
            }
        };
        self.keyed = keyed;
        for endpoint in [&mut self.anchor, &mut self.lead].into_iter().flatten() {
            endpoint.key = if keyed {
                key(endpoint.row)
            } else {
                SelectionKey::from(endpoint.row)
            };
        }
        changed |= before != self.count();
        changed
    }

    /// Call after the rows were sorted, filtered, added or removed. Without
    /// keys the selection stays at its rows and is cut to `row_count`; with
    /// keys it follows its items, and their rows are found on the next
    /// [`Self::resolve_rows`]. Keys of items no longer among the rows stay,
    /// so those items are selected again when they come back.
    ///
    /// With keys, returns whether anything is selected, as the selected rows
    /// may have moved; without, whether the selection, anchor or lead
    /// changed.
    pub fn invalidate_rows(&mut self, row_count: usize) -> bool {
        self.commit_range();
        if self.keyed {
            self.total = row_count;
            self.rows_stale = self.anchor.is_some() || self.lead.is_some();
            return match &self.storage {
                Storage::Single { selected } => *selected,
                Storage::Indexes(_) => unreachable!(),
                Storage::Keys(selection) => {
                    let has_keys = !selection.base.keys.is_empty();
                    // Counted again on the next read.
                    selection.present.set((!has_keys).then_some(0));
                    has_keys || selection.base.all
                }
            };
        }
        let before = (self.count(), self.anchor.is_some(), self.lead.is_some());
        self.total = row_count;
        self.anchor = self.anchor.take().filter(|anchor| anchor.row < row_count);
        self.lead = self.lead.take().filter(|lead| lead.row < row_count);
        match &mut self.storage {
            Storage::Single { selected } => *selected &= self.lead.is_some(),
            Storage::Indexes(selection) => {
                selection.base.rows.truncate(row_count);
            }
            Storage::Keys(_) => {}
        }
        before != (self.count(), self.anchor.is_some(), self.lead.is_some())
    }

    /// Finds the rows of the anchor and lead after
    /// [`Self::invalidate_rows`], in one pass that stops once both are
    /// found. Returns whether either item was gone.
    pub fn resolve_rows(&mut self, source: &impl SelectionSource) -> bool {
        if !self.rows_stale {
            return false;
        }
        self.rows_stale = false;
        let mut anchor = self.anchor.take();
        let mut lead = self.lead.take();
        let mut anchor_found = anchor.is_none();
        let mut lead_found = lead.is_none();
        for row in 0..source.row_count() {
            if anchor_found && lead_found {
                break;
            }
            let key = self.key_of(row, source);
            if let Some(anchor) = anchor
                .as_mut()
                .filter(|anchor| !anchor_found && anchor.key == key)
            {
                anchor.row = row;
                anchor_found = true;
            }
            if let Some(lead) = lead.as_mut().filter(|lead| !lead_found && lead.key == key) {
                lead.row = row;
                lead_found = true;
            }
        }
        let changed = !anchor_found || !lead_found;
        self.anchor = anchor.filter(|_| anchor_found);
        self.lead = lead.filter(|_| lead_found);
        if let Storage::Single { selected } = &mut self.storage {
            *selected &= self.lead.is_some();
        }
        changed
    }

    /// The selected count, once the keys of a keyed selection were counted.
    fn count(&self) -> usize {
        match &self.storage {
            Storage::Single { selected } => usize::from(*selected),
            Storage::Indexes(selection) => selection.count(self.total),
            Storage::Keys(selection) => selection.count(self.total),
        }
    }

    /// Counts the stored keys that belong to current rows, once after the
    /// rows changed: one pass over the rows.
    fn count_present(&self, source: &impl SelectionSource) {
        let Storage::Keys(selection) = &self.storage else {
            return;
        };
        if selection.present.get().is_some() {
            return;
        }
        let keys = &selection.base.keys;
        let present = (0..self.total.min(source.row_count()))
            .filter(|&row| keys.contains(&self.key_of(row, source)))
            .count();
        selection.present.set(Some(present));
    }

    fn key_of(&self, row: usize, source: &impl SelectionSource) -> SelectionKey {
        if self.keyed {
            source.row_key(row).unwrap_or(SelectionKey::from(row))
        } else {
            SelectionKey::from(row)
        }
    }

    fn set_endpoints(&mut self, row: usize, key: SelectionKey) {
        self.anchor = Some(Endpoint {
            key: key.clone(),
            row,
        });
        self.lead = Some(Endpoint { key, row });
        self.rows_stale = false;
    }

    /// Folds the active Shift range into the base selection.
    fn commit_range(&mut self) {
        match &mut self.storage {
            Storage::Single { .. } => {}
            Storage::Indexes(selection) => {
                if let Some(range) = selection.range.take() {
                    selection.base.insert(range);
                    selection.overlap = 0;
                }
            }
            Storage::Keys(selection) => {
                if let Some(range) = selection.range.take() {
                    let count = selection.count_with(Some(&range), self.total);
                    selection.base.union(range.keys);
                    // The range holds only current rows, so the count is the
                    // same and tells how many listed keys are current.
                    if selection.present.get().is_some() {
                        let present = if selection.base.all {
                            self.total.saturating_sub(count)
                        } else {
                            count
                        };
                        selection.present.set(Some(present));
                    }
                }
            }
        }
    }
}

/// Whether the selection is the same before and after moving a Shift range
/// from `old` to `new`, given how many rows of each lie outside the base.
/// Both ranges hold the anchor, so one contains the other or they share only
/// the anchor row.
fn same_range_selection(
    old: &Range<usize>,
    old_outside: usize,
    new: &Range<usize>,
    new_outside: usize,
    anchor_outside: impl FnOnce() -> bool,
) -> bool {
    if old_outside != new_outside {
        return false;
    }
    if old.is_empty() || contains_range(old, new) || contains_range(new, old) {
        return true;
    }
    new_outside == usize::from(anchor_outside())
}

fn contains_range(outer: &Range<usize>, inner: &Range<usize>) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

impl IndexSelection {
    fn count(&self, total: usize) -> usize {
        self.base.len(total) + self.range.as_ref().map_or(0, |range| range.len()) - self.overlap
    }

    fn contains(&self, row: usize) -> bool {
        self.range
            .as_ref()
            .is_some_and(|range| range.contains(&row))
            || self.base.contains(row)
    }

    fn extend(
        &mut self,
        anchor_row: usize,
        rows: Range<usize>,
        additive: bool,
        total: usize,
    ) -> bool {
        let old = self.range.take().unwrap_or(anchor_row..anchor_row);
        if !additive && !self.base.is_cleared() {
            let overlap = self.base.count_in(rows.clone());
            let unchanged = self.count_with(&old, total) == rows.len()
                && overlap == self.base.len(total)
                && contains_range(&rows, &old);
            self.base.clear();
            self.overlap = 0;
            self.range = Some(rows);
            return !unchanged;
        }
        let old_outside = old.len() - self.overlap;
        for piece in difference(&rows, &old) {
            self.overlap += self.base.count_in(piece);
        }
        for piece in difference(&old, &rows) {
            self.overlap -= self.base.count_in(piece);
        }
        let new_outside = rows.len() - self.overlap;
        let unchanged = same_range_selection(&old, old_outside, &rows, new_outside, || {
            !self.base.contains(anchor_row)
        });
        self.range = Some(rows);
        !unchanged
    }

    fn count_with(&self, old: &Range<usize>, total: usize) -> usize {
        self.base.len(total) + old.len() - self.overlap
    }
}

impl KeySelection {
    fn count(&self, total: usize) -> usize {
        self.count_with(self.range.as_ref(), total)
    }

    fn count_with(&self, range: Option<&KeyRange>, total: usize) -> usize {
        self.base_len(total) + range.map_or(0, KeyRange::outside)
    }

    /// The current rows in the base.
    fn base_len(&self, total: usize) -> usize {
        let present = self.present();
        if self.base.all {
            total.saturating_sub(present)
        } else {
            present
        }
    }

    fn present(&self) -> usize {
        self.present.get().unwrap_or_else(|| {
            debug_assert!(false, "keys read before they were counted");
            self.base.keys.len()
        })
    }

    /// Whether every listed key belongs to a current row, so a set listing
    /// the rows outside a range stands for exactly the rows inside it.
    fn lists_only_current_keys(&self) -> bool {
        self.present.get() == Some(self.base.keys.len())
    }

    fn clear_base(&mut self) {
        self.base.clear();
        self.present.set(Some(0));
    }

    /// Selects or deselects the key of a current row in the base.
    fn set_selected(&mut self, key: SelectionKey, selected: bool) {
        let listed = self.base.keys.len();
        if selected {
            self.base.insert(key);
        } else {
            self.base.remove(key);
        }
        if let Some(present) = self.present.get() {
            let present = match self.base.keys.len().cmp(&listed) {
                std::cmp::Ordering::Greater => present + 1,
                std::cmp::Ordering::Less => present.saturating_sub(1),
                std::cmp::Ordering::Equal => present,
            };
            self.present.set(Some(present));
        }
    }

    fn contains(&self, key: &SelectionKey) -> bool {
        self.range
            .as_ref()
            .is_some_and(|range| range.keys.contains(key))
            || self.base.contains(key)
    }

    fn extend(
        &mut self,
        anchor_row: usize,
        rows: Range<usize>,
        additive: bool,
        total: usize,
        key: impl Fn(usize) -> SelectionKey,
    ) -> bool {
        let old = self.range.take();
        let old_rows = old
            .as_ref()
            .map_or(anchor_row..anchor_row, |range| range.rows.clone());
        let old_outside = old.as_ref().map_or(0, KeyRange::outside);
        let base_len = self.base_len(total);

        if !additive && !self.base.is_cleared() {
            let count = base_len + old_outside;
            let range = KeyRange::build(
                rows,
                old.map(|range| range.keys),
                &self.base,
                None,
                total,
                &key,
            );
            let unchanged = count == range.rows.len()
                && range.overlap == base_len
                && contains_range(&range.rows, &old_rows);
            self.clear_base();
            self.range = Some(KeyRange {
                overlap: 0,
                ..range
            });
            return !unchanged;
        }

        // Listing the rows outside the range would also take in the keys of
        // items filtered out or removed, so it needs a base without them.
        let complement = (self.base.all && self.lists_only_current_keys()).then_some(base_len);
        let delta: usize = difference(&rows, &old_rows)
            .chain(difference(&old_rows, &rows))
            .map(|piece| piece.len())
            .sum();
        let span = rows.len();
        let build_cost = if complement.is_some() {
            span.min(total.saturating_sub(span))
        } else {
            span
        };
        let rebuild_cost = old.as_ref().map_or(0, |range| range.keys.keys.len()) + build_cost;
        let range = match old {
            Some(mut range) if delta <= rebuild_cost => {
                // Counted only when the key actually enters or leaves, so
                // the overlap stays exact even if rows moved meanwhile.
                for row in difference(&rows, &old_rows).flatten() {
                    let key = key(row);
                    let in_base = self.base.contains(&key);
                    if range.keys.insert(key) && in_base {
                        range.overlap += 1;
                    }
                }
                for row in difference(&old_rows, &rows).flatten() {
                    let key = key(row);
                    let in_base = self.base.contains(&key);
                    if range.keys.remove(key) && in_base {
                        range.overlap = range.overlap.saturating_sub(1);
                    }
                }
                range.rows = rows;
                range
            }
            old => KeyRange::build(
                rows,
                old.map(|range| range.keys),
                &self.base,
                complement,
                total,
                &key,
            ),
        };
        let unchanged =
            same_range_selection(&old_rows, old_outside, &range.rows, range.outside(), || {
                !self.base.contains(&key(anchor_row))
            });
        self.range = Some(range);
        !unchanged
    }
}

impl KeyRange {
    /// Builds the keys of `rows` from scratch. Given the base's count of
    /// current rows, lists the rows outside instead when that is shorter.
    /// `reuse` donates its allocation.
    fn build(
        rows: Range<usize>,
        reuse: Option<KeySet>,
        base: &KeySet,
        complement: Option<usize>,
        total: usize,
        key: &impl Fn(usize) -> SelectionKey,
    ) -> Self {
        let mut keys = reuse.unwrap_or_default();
        keys.clear();
        let mut overlap = 0;
        let outside = total.saturating_sub(rows.len());
        match complement {
            Some(base_len) if rows.len() > outside => {
                keys.fill();
                let mut outside_in_base = 0;
                for row in (0..rows.start).chain(rows.end..total) {
                    let key = key(row);
                    outside_in_base += usize::from(base.contains(&key));
                    keys.keys.insert(key);
                }
                overlap = base_len - outside_in_base;
            }
            _ => {
                for row in rows.clone() {
                    let key = key(row);
                    overlap += usize::from(base.contains(&key));
                    keys.keys.insert(key);
                }
            }
        }
        Self {
            rows,
            keys,
            overlap,
        }
    }

    /// The rows of the range not in the base.
    fn outside(&self) -> usize {
        self.rows.len().saturating_sub(self.overlap)
    }
}

/// `a` minus `b`, as up to two ranges.
fn difference(a: &Range<usize>, b: &Range<usize>) -> impl Iterator<Item = Range<usize>> {
    let left = a.start..a.end.min(b.start);
    let right = a.start.max(b.end)..a.end;
    [left, right].into_iter().filter(|range| !range.is_empty())
}
