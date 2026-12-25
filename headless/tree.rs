// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
#![allow(clippy::all)]

use gpui::StatefulInteractiveElement as _;
use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    AnyElement, App, AppContext as _, ClickEvent, Context, ElementId, Entity, EventEmitter,
    FocusHandle, Focusable, InteractiveElement, IntoElement, KeyBinding, Modifiers, MouseButton,
    ParentElement, Render, RenderOnce, SharedString, StyleRefinement, Styled,
    UniformListScrollHandle, Window, div, prelude::FluentBuilder as _, uniform_list,
};

use crate::ui::headless::{
    actions::{
        Confirm, ExtendSelectionDown, ExtendSelectionUp, SelectDown, SelectLeft, SelectRight,
        SelectUp,
    },
    input::SelectAll,
    layout_direction::LayoutDirection,
    selection::{SelectionEvents, SelectionKey, SelectionModel, SelectionSource},
    styled::StyledExt as _,
};

const CONTEXT: &str = "Tree";

#[doc(hidden)]
pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("down", SelectDown, Some(CONTEXT)),
        KeyBinding::new("left", SelectLeft, Some(CONTEXT)),
        KeyBinding::new("right", SelectRight, Some(CONTEXT)),
        KeyBinding::new("shift-up", ExtendSelectionUp, Some(CONTEXT)),
        KeyBinding::new("shift-down", ExtendSelectionDown, Some(CONTEXT)),
        KeyBinding::new(
            if cx.platform_info().is_mac() {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            SelectAll,
            Some(CONTEXT),
        ),
    ]);
}

#[doc(hidden)]
pub const fn key_context() -> &'static str {
    CONTEXT
}

struct TreeItemState {
    expanded: bool,
    disabled: bool,
    folder: bool,
}

/// A tree item with a stable id, display label, children, and shared state.
#[derive(Clone)]
pub struct TreeItem {
    pub id: SharedString,
    pub label: SharedString,
    pub children: Vec<TreeItem>,
    state: Rc<RefCell<TreeItemState>>,
}

/// A flat representation of a tree item with its depth.
#[derive(Clone)]
pub struct TreeEntry {
    item: TreeItem,
    depth: usize,
}

impl TreeEntry {
    pub fn new(item: TreeItem, depth: usize) -> Self {
        Self { item, depth }
    }

    #[inline]
    pub fn item(&self) -> &TreeItem {
        &self.item
    }

    #[inline]
    pub fn depth(&self) -> usize {
        self.depth
    }

    #[inline]
    pub fn is_root(&self) -> bool {
        self.depth == 0
    }

    #[inline]
    pub fn is_folder(&self) -> bool {
        self.item.is_folder()
    }

    #[inline]
    pub fn is_expanded(&self) -> bool {
        self.item.is_expanded()
    }

    #[inline]
    pub fn is_disabled(&self) -> bool {
        self.item.is_disabled()
    }
}

/// Event emitted by a tree when user-visible expansion state changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEvent {
    Expanded(SharedString),
    Collapsed(SharedString),
}

impl TreeItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
            state: Rc::new(RefCell::new(TreeItemState {
                expanded: false,
                disabled: false,
                folder: false,
            })),
        }
    }

    pub fn child(mut self, child: TreeItem) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = TreeItem>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn expanded(self, expanded: bool) -> Self {
        self.state.borrow_mut().expanded = expanded;
        self
    }

    pub fn disabled(self, disabled: bool) -> Self {
        self.state.borrow_mut().disabled = disabled;
        self
    }

    /// Marks this item as a folder even when it has no children yet, such as
    /// an empty directory or a branch whose children are loaded on expand.
    ///
    /// Passing `false` clears the explicit flag; an item with children is
    /// still treated as a folder.
    pub fn folder(self, folder: bool) -> Self {
        self.state.borrow_mut().folder = folder;
        self
    }

    #[inline]
    pub fn is_folder(&self) -> bool {
        self.state.borrow().folder || !self.children.is_empty()
    }

    pub fn is_disabled(&self) -> bool {
        self.state.borrow().disabled
    }

    #[inline]
    pub fn is_expanded(&self) -> bool {
        self.state.borrow().expanded
    }

    /// Returns the target's ancestors from nearest parent to root.
    pub fn ancestors(&self, target_id: &SharedString) -> Option<Vec<TreeItem>> {
        self.ancestor_refs(target_id)
            .map(|path| path.into_iter().cloned().collect())
    }

    /// Like [`Self::ancestors`], but borrows the ancestors instead of
    /// deep-cloning each one's subtree.
    fn ancestor_refs(&self, target_id: &SharedString) -> Option<Vec<&TreeItem>> {
        if self.id == *target_id {
            return Some(Vec::new());
        }

        for child in &self.children {
            if let Some(mut path) = child.ancestor_refs(target_id) {
                path.push(self);
                return Some(path);
            }
        }

        None
    }
}

/// The interaction state supplied while rendering a visible tree entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeEntryState {
    selected: bool,
    previous_selected: bool,
    next_selected: bool,
    right_clicked: bool,
}

impl TreeEntryState {
    #[inline]
    pub fn is_selected(self) -> bool {
        self.selected
    }

    /// Whether the entry drawn right before this one is selected too; only
    /// set on a selected entry of a [`TreeState::multiple`] tree.
    #[inline]
    pub fn is_previous_selected(self) -> bool {
        self.previous_selected
    }

    /// Whether the entry drawn right after this one is selected too; only
    /// set on a selected entry of a [`TreeState::multiple`] tree.
    #[inline]
    pub fn is_next_selected(self) -> bool {
        self.next_selected
    }

    #[inline]
    pub fn is_right_clicked(self) -> bool {
        self.right_clicked
    }
}

type RenderItem = dyn Fn(usize, &TreeEntry, TreeEntryState, &mut Window, &mut App) -> AnyElement;

/// The visible entries as rows of a [`SelectionModel`], keyed by item id.
struct TreeRows<'a>(&'a [TreeEntry]);

impl SelectionSource for TreeRows<'_> {
    fn row_count(&self) -> usize {
        self.0.len()
    }

    fn row_key(&self, row: usize) -> Option<SelectionKey> {
        self.0
            .get(row)
            .map(|entry| SelectionKey::from(entry.item.id.clone()))
    }
}

/// Behavior and interaction state for a virtualized tree.
pub struct TreeState {
    focus_handle: FocusHandle,
    entries: Vec<TreeEntry>,
    scroll_handle: UniformListScrollHandle,
    /// The selected entry, or with [`Self::multiple`] the lead entry the
    /// keyboard moves from, selected or not.
    selected_ix: Option<usize>,
    /// Used only with [`Self::multiple`].
    selection: SelectionModel,
    selection_events: Entity<SelectionEvents>,
    right_clicked_ix: Option<usize>,
    render_item: Rc<RenderItem>,
    list_style: StyleRefinement,
}

impl EventEmitter<TreeEvent> for TreeState {}

impl Focusable for TreeState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TreeState {
    pub fn new(cx: &mut App) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            entries: Vec::new(),
            scroll_handle: UniformListScrollHandle::default(),
            selected_ix: None,
            selection: SelectionModel::new().keyed(true),
            selection_events: cx.new(|_| SelectionEvents::new()),
            right_clicked_ix: None,
            render_item: Rc::new(|_, _, _, _, _| div().into_any_element()),
            list_style: StyleRefinement::default(),
        }
    }

    /// Allows more than one selected entry, default is `false`.
    ///
    /// A secondary-click (⌘ on macOS, Ctrl elsewhere) adds or removes an
    /// entry without expanding it, Shift-click and Shift+Up/Down select a
    /// range, and ⌘A / Ctrl+A selects every entry, including those in
    /// collapsed folders and those added later. Entries keep their selection
    /// by item id while folders expand and collapse.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.selection.set_multiple(multiple);
        self
    }

    /// Returns the entity that emits [`SelectionChange`] when the multiple
    /// selection changes; read it with [`Self::selected_indices`].
    ///
    /// [`SelectionChange`]: crate::SelectionChange
    pub fn selection_events(&self) -> &Entity<SelectionEvents> {
        &self.selection_events
    }

    pub(crate) fn is_multiple(&self) -> bool {
        self.selection.is_multiple()
    }

    /// The selected entries in display order.
    ///
    /// Entries hidden in a collapsed folder are left out but stay selected,
    /// and show it again when the folder expands. A disabled entry is never
    /// selected. Scans the visible entries with [`Self::multiple`].
    pub fn selected_indices(&self) -> Vec<usize> {
        if self.is_multiple() {
            let mut rows = self.selection.selected_rows(&TreeRows(&self.entries));
            rows.retain(|&ix| !self.entries[ix].is_disabled());
            rows
        } else {
            self.selected_ix.into_iter().collect()
        }
    }

    /// Replaces the selection with the entries at `indices`; the first
    /// becomes the anchor of the next Shift range and the last the lead.
    ///
    /// With [`Self::multiple`] disabled entries are skipped; without it only
    /// the last entry is selected.
    pub fn set_selected_indices(
        &mut self,
        indices: impl IntoIterator<Item = usize>,
        cx: &mut Context<Self>,
    ) {
        let len = self.entries.len();
        let indices = indices.into_iter().filter(|ix| *ix < len);
        if !self.is_multiple() {
            let ix = indices.last();
            if ix != self.selected_ix {
                self.set_selected_index(ix, cx);
            }
            return;
        }
        let entries = &self.entries;
        let indices =
            indices.filter(|ix| entries.get(*ix).is_some_and(|entry| !entry.is_disabled()));
        let changed = self.selection.select_rows(indices, &TreeRows(entries));
        self.sync_lead();
        self.selection_changed(changed, cx);
    }

    pub fn items(mut self, items: impl Into<Vec<TreeItem>>) -> Self {
        self.replace_items(items.into());
        self
    }

    pub fn set_items(&mut self, items: impl Into<Vec<TreeItem>>, cx: &mut Context<Self>) {
        let multiple = self.is_multiple();
        let selection_changed = multiple
            && (!self.selection.is_empty(&TreeRows(&self.entries))
                || self.selection.lead().is_some());
        self.replace_items(items.into());
        self.selected_ix = None;
        self.right_clicked_ix = None;
        if multiple {
            self.selection = SelectionModel::new().keyed(true).multiple(true);
        }
        if selection_changed {
            self.selection_events
                .update(cx, SelectionEvents::emit_change);
        }
        cx.notify();
    }

    /// The selected entry. With [`Self::multiple`], the lead entry while it
    /// is selected.
    pub fn selected_index(&self) -> Option<usize> {
        if self.is_multiple() && !self.is_lead_selected() {
            return None;
        }
        self.selected_ix
    }

    /// Selects only the entry at `ix`, or clears the selection with `None`.
    pub fn set_selected_index(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        if self.is_multiple() {
            self.select_only(ix, cx);
            return;
        }
        self.selected_ix = ix;
        cx.notify();
    }

    pub fn set_selected_item(&mut self, item: Option<&TreeItem>, cx: &mut Context<Self>) {
        let ix = if let Some(item) = item {
            let mut ix = self.index_of(&item.id);
            if ix.is_none() {
                self.expand_ancestors(item.id.clone(), cx);
                ix = self.index_of(&item.id);
            }
            ix
        } else {
            None
        };
        if self.is_multiple() {
            self.select_only(ix, cx);
            return;
        }
        self.selected_ix = ix;
        cx.notify();
    }

    pub fn selected_item(&self) -> Option<&TreeItem> {
        self.selected_index()
            .and_then(|ix| self.entries.get(ix).map(TreeEntry::item))
    }

    pub fn selected_entry(&self) -> Option<&TreeEntry> {
        self.selected_index().and_then(|ix| self.entries.get(ix))
    }

    fn is_lead_selected(&self) -> bool {
        self.selected_ix
            .and_then(|ix| self.entries.get(ix))
            .is_some_and(|entry| !entry.is_disabled())
            && self
                .selection
                .lead()
                .is_some_and(|lead| self.selection.contains(lead))
    }

    /// Whether the entry at `ix` is drawn selected. With [`Self::multiple`]
    /// a disabled entry never is, though a Select All or Shift range spans
    /// it, as an `NSTableView` row that cannot be selected.
    fn is_entry_selected(&self, ix: usize) -> bool {
        if self.is_multiple() {
            self.entries
                .get(ix)
                .is_some_and(|entry| !entry.is_disabled())
                && self
                    .selection
                    .is_row_selected(ix, || TreeRows(&self.entries).row_key(ix))
        } else {
            self.selected_ix == Some(ix)
        }
    }

    /// Selects only `ix` in a multiple selection, or clears it with `None`.
    fn select_only(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        let changed = match ix.filter(|ix| *ix < self.entries.len()) {
            Some(ix) => self.selection.select_only(ix, &TreeRows(&self.entries)),
            None => self.selection.clear(&TreeRows(&self.entries)),
        };
        if ix.is_some() {
            self.selected_ix = ix;
        }
        self.selection_changed(changed, cx);
    }

    /// Takes the lead entry from the selection model.
    fn sync_lead(&mut self) {
        self.selected_ix = self.selection.lead_row(&TreeRows(&self.entries));
    }

    fn selection_changed(&mut self, changed: bool, cx: &mut Context<Self>) {
        if changed {
            self.selection_events
                .update(cx, SelectionEvents::emit_change);
            cx.notify();
        }
    }

    pub fn entry(&self, ix: usize) -> Option<&TreeEntry> {
        self.entries.get(ix)
    }

    pub fn scroll_handle(&self) -> &UniformListScrollHandle {
        &self.scroll_handle
    }

    pub fn scroll_to_item(&mut self, ix: usize, strategy: gpui::ScrollStrategy) {
        self.scroll_handle.scroll_to_item(ix, strategy);
    }

    pub fn index_of(&self, id: &SharedString) -> Option<usize> {
        self.entries.iter().position(|entry| &entry.item.id == id)
    }

    pub fn reveal_item(
        &mut self,
        id: &SharedString,
        strategy: gpui::ScrollStrategy,
        cx: &mut Context<Self>,
    ) {
        self.expand_ancestors(id.clone(), cx);
        if let Some(ix) = self.index_of(id) {
            self.scroll_to_item(ix, strategy);
        }
    }

    pub fn focus(&mut self, window: &mut Window, cx: &mut App) {
        self.focus_handle.focus(window, cx);
    }

    fn replace_items(&mut self, items: Vec<TreeItem>) {
        self.entries.clear();
        for item in items {
            self.push_root(item);
        }
    }

    fn expand_ancestors(&mut self, target_id: SharedString, cx: &mut Context<Self>) {
        // Entries are in depth-first order, so the root containing the target
        // precedes every descendant entry whose subtree could also contain it.
        let ancestors = self
            .entries
            .iter()
            .filter(|entry| entry.is_root())
            .find_map(|entry| entry.item.ancestor_refs(&target_id))
            .unwrap_or_default();

        if ancestors.is_empty() {
            return;
        }

        for ancestor in ancestors.into_iter().rev() {
            if !ancestor.is_expanded() {
                ancestor.state.borrow_mut().expanded = true;
                cx.emit(TreeEvent::Expanded(ancestor.id.clone()));
            }
        }
        self.rebuild_entries();
    }

    /// Moves an owned root item into the entries, flattening its visible
    /// descendants by reference so the root's subtree is not cloned.
    fn push_root(&mut self, mut item: TreeItem) {
        let children = if item.is_expanded() {
            std::mem::take(&mut item.children)
        } else {
            Vec::new()
        };

        let ix = self.entries.len();
        self.entries.push(TreeEntry::new(item, 0));
        if !children.is_empty() {
            for child in &children {
                self.add_entry(child, 1);
            }
            self.entries[ix].item.children = children;
        }
    }

    fn add_entry(&mut self, item: &TreeItem, depth: usize) {
        self.entries.push(TreeEntry::new(item.clone(), depth));
        if item.is_expanded() {
            for child in &item.children {
                self.add_entry(child, depth + 1);
            }
        }
    }

    fn toggle_expand(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(entry) = self.entries.get(ix) else {
            return;
        };
        // A disabled entry is inert: the pointer path skips it when rendering,
        // and the keyboard path lands here, so the guard belongs here too.
        if !entry.is_folder() || entry.is_disabled() {
            return;
        }

        let expanded = !entry.is_expanded();
        let id = entry.item.id.clone();
        entry.item.state.borrow_mut().expanded = expanded;
        cx.emit(if expanded {
            TreeEvent::Expanded(id)
        } else {
            TreeEvent::Collapsed(id)
        });
        self.right_clicked_ix = None;
        self.rebuild_entries();
    }

    fn rebuild_entries(&mut self) {
        // Rebuilding can insert or remove entries before the selected and
        // right-clicked ones, so keep those by id instead of by index.
        let selected_id = self
            .selected_ix
            .and_then(|ix| self.entries.get(ix))
            .map(|entry| entry.item.id.clone());
        let right_clicked_id = self
            .right_clicked_ix
            .and_then(|ix| self.entries.get(ix))
            .map(|entry| entry.item.id.clone());

        let roots = std::mem::take(&mut self.entries)
            .into_iter()
            .filter(TreeEntry::is_root)
            .map(|entry| entry.item)
            .collect::<Vec<_>>();
        self.replace_items(roots);

        self.selected_ix = selected_id.and_then(|id| self.index_of(&id));
        self.right_clicked_ix = right_clicked_id.and_then(|id| self.index_of(&id));
        if self.is_multiple() {
            self.selection.invalidate_rows(self.entries.len());
        }
    }

    fn on_action_confirm(&mut self, _: &Confirm, _: &mut Window, cx: &mut Context<Self>) {
        if self
            .selected_ix
            .and_then(|ix| self.entries.get(ix).map(|entry| (ix, entry.is_folder())))
            .is_some_and(|(ix, is_folder)| {
                if is_folder {
                    self.toggle_expand(ix, cx);
                }
                is_folder
            })
        {
            cx.notify();
        }
    }

    // The arrow toward the end edge expands and the one toward the start
    // collapses: Right and Left in LTR, Left and Right in RTL.
    fn on_action_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        let expand = LayoutDirection::global(cx).is_rtl();
        self.set_selected_expanded(expand, cx);
    }

    fn on_action_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        let expand = !LayoutDirection::global(cx).is_rtl();
        self.set_selected_expanded(expand, cx);
    }

    fn set_selected_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        if let Some(ix) = self.selected_ix
            && self
                .entries
                .get(ix)
                .is_some_and(|entry| entry.is_folder() && entry.is_expanded() != expanded)
        {
            self.toggle_expand(ix, cx);
            cx.notify();
        }
    }

    fn on_action_up(&mut self, _: &SelectUp, _: &mut Window, cx: &mut Context<Self>) {
        self.select_adjacent_entry(false, cx);
    }

    fn on_action_down(&mut self, _: &SelectDown, _: &mut Window, cx: &mut Context<Self>) {
        self.select_adjacent_entry(true, cx);
    }

    fn on_action_extend_up(
        &mut self,
        _: &ExtendSelectionUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.extend_to_adjacent_entry(false, cx);
    }

    fn on_action_extend_down(
        &mut self,
        _: &ExtendSelectionDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.extend_to_adjacent_entry(true, cx);
    }

    fn on_action_select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        // The model counts disabled entries, which are never selected, so ask
        // whether an enabled one was not.
        let adds_entry = (0..self.entries.len())
            .any(|ix| !self.entries[ix].is_disabled() && !self.is_entry_selected(ix));
        let changed = self.selection.select_all(&TreeRows(&self.entries)) && adds_entry;
        self.selection_changed(changed, cx);
    }

    /// Moves the lead to the next enabled entry and selects the range from
    /// the anchor to it. Stops at the ends instead of wrapping, so a range
    /// never jumps across the whole tree.
    fn extend_to_adjacent_entry(&mut self, forward: bool, cx: &mut Context<Self>) {
        let len = self.entries.len();
        let Some(lead) = self.selected_ix.filter(|ix| *ix < len) else {
            self.select_adjacent_entry(forward, cx);
            return;
        };
        let next = if forward {
            (lead + 1..len).find(|ix| !self.entries[*ix].is_disabled())
        } else {
            (0..lead).rev().find(|ix| !self.entries[*ix].is_disabled())
        };
        let Some(ix) = next else {
            return;
        };
        let changed = self
            .selection
            .extend_to(ix, false, &TreeRows(&self.entries));
        self.selected_ix = Some(ix);
        self.scroll_handle.scroll_to_item(
            ix,
            if forward {
                gpui::ScrollStrategy::Bottom
            } else {
                gpui::ScrollStrategy::Top
            },
        );
        self.selection_changed(changed, cx);
    }

    /// Select the next enabled entry in the asked direction, wrapping at the
    /// ends.
    ///
    /// A disabled entry is skipped, as the pointer path and the other roving
    /// widgets (`Tabs`, `RadioGroup`, the menu) already skip theirs: the
    /// selection must not rest on an entry nothing can activate. When every
    /// entry is disabled the selection stays where it is.
    fn select_adjacent_entry(&mut self, forward: bool, cx: &mut Context<Self>) {
        let len = self.entries.len();
        if len == 0 {
            return;
        }
        let step = if forward { 1 } else { len - 1 };
        let mut ix = match self.selected_ix {
            Some(ix) if ix < len => (ix + step) % len,
            // Nothing is selected, or the selection is past a rebuilt list:
            // start from the matching end.
            _ if forward => 0,
            _ => len - 1,
        };
        for _ in 0..len {
            if !self.entries[ix].is_disabled() {
                if self.is_multiple() {
                    let changed = self.selection.select_only(ix, &TreeRows(&self.entries));
                    if changed {
                        self.selection_events
                            .update(cx, SelectionEvents::emit_change);
                    }
                }
                self.selected_ix = Some(ix);
                self.scroll_handle.scroll_to_item(
                    ix,
                    if forward {
                        gpui::ScrollStrategy::Bottom
                    } else {
                        gpui::ScrollStrategy::Top
                    },
                );
                cx.notify();
                return;
            }
            ix = (ix + step) % len;
        }
    }

    fn on_entry_click(&mut self, ix: usize, modifiers: Modifiers, cx: &mut Context<Self>) {
        // The click closes the row menu, so its outline goes with it.
        self.right_clicked_ix = None;
        if self.is_multiple() {
            let rows = TreeRows(&self.entries);
            let secondary = modifiers.secondary(cx);
            let changed = if modifiers.shift {
                self.selection.extend_to(ix, secondary, &rows)
            } else if secondary {
                self.selection.toggle(ix, &rows)
            } else {
                self.selection.select_only(ix, &rows)
            };
            self.selected_ix = Some(ix);
            if changed {
                self.selection_events
                    .update(cx, SelectionEvents::emit_change);
            }
            // A modified click edits the selection; only a plain click opens
            // or closes a folder.
            if modifiers.shift || secondary {
                cx.notify();
                return;
            }
        } else {
            self.selected_ix = Some(ix);
        }
        self.toggle_expand(ix, cx);
        cx.notify();
    }
}

impl Render for TreeState {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let render_item = self.render_item.clone();
        uniform_list("entries", self.entries.len(), {
            cx.processor(move |state, visible_range: Range<usize>, window, cx| {
                visible_range
                    .map(|ix| {
                        let entry = &state.entries[ix];
                        let selected = state.is_entry_selected(ix);
                        let joined = selected && state.is_multiple();
                        let entry_state = TreeEntryState {
                            selected,
                            previous_selected: joined && ix > 0 && state.is_entry_selected(ix - 1),
                            next_selected: joined
                                && ix + 1 < state.entries.len()
                                && state.is_entry_selected(ix + 1),
                            right_clicked: Some(ix) == state.right_clicked_ix,
                        };
                        div()
                            .id(ix)
                            .role(gpui::Role::TreeItem)
                            .aria_label(entry.item().label.clone())
                            .aria_selected(entry_state.selected)
                            .when(entry.is_folder(), |this| {
                                this.aria_expanded(entry.is_expanded())
                            })
                            .child((render_item)(ix, entry, entry_state, window, cx))
                            .when(!entry.is_disabled(), |this| {
                                // Select and toggle on a full click, like `List` and `Table`
                                // rows, so a press that is dragged away leaves the entry alone.
                                this.on_click(cx.listener(
                                    move |state, event: &ClickEvent, _, cx| {
                                        state.on_entry_click(ix, event.modifiers(), cx);
                                    },
                                ))
                                .on_mouse_down(
                                    MouseButton::Right,
                                    cx.listener(move |state, _, _, cx| {
                                        state.right_clicked_ix = Some(ix);
                                        cx.notify();
                                    }),
                                )
                            })
                    })
                    .collect()
            })
        })
        .track_scroll(&self.scroll_handle)
        .refine_style(&self.list_style)
    }
}

/// An unstyled, virtualized tree element.
///
/// A click on an entry, a press and release on that same entry, selects it
/// and expands or collapses it when it is a folder. Click handlers in the
/// content from [`Tree::item`] run first, so they still see the previous
/// selection. To drag entries, use `on_drag` on that content: a press that
/// starts a drag is not a click.
#[derive(IntoElement)]
pub struct Tree {
    id: ElementId,
    state: Entity<TreeState>,
    style: StyleRefinement,
    list_style: StyleRefinement,
    render_item: Rc<RenderItem>,
}

impl Tree {
    pub fn new(state: &Entity<TreeState>) -> Self {
        Self {
            id: ElementId::Name(format!("tree-{}", state.entity_id()).into()),
            state: state.clone(),
            style: StyleRefinement::default(),
            list_style: StyleRefinement::default(),
            render_item: Rc::new(|_, _, _, _, _| div().into_any_element()),
        }
    }

    /// Supplies the application-owned content for each visible entry.
    pub fn item<R>(mut self, render_item: R) -> Self
    where
        R: Fn(usize, &TreeEntry, TreeEntryState, &mut Window, &mut App) -> AnyElement + 'static,
    {
        self.render_item = Rc::new(render_item);
        self
    }

    /// Applies caller-owned presentation to the internal virtual list.
    pub fn list_style(mut self, style: StyleRefinement) -> Self {
        self.list_style = style;
        self
    }
}

impl Styled for Tree {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus_handle, right_clicked, multiple) = {
            let state = self.state.read(cx);
            (
                state.focus_handle.clone(),
                state.right_clicked_ix.is_some(),
                state.is_multiple(),
            )
        };
        self.state.update(cx, |state, _| {
            state.render_item = self.render_item;
            state.list_style = self.list_style;
        });

        div()
            .id(self.id)
            .when(right_clicked, |this| {
                let state = self.state.clone();
                this.on_mouse_down_out(move |_, _, cx| {
                    state.update(cx, |state, cx| {
                        state.right_clicked_ix = None;
                        cx.notify();
                    });
                })
            })
            .role(gpui::Role::Tree)
            .key_context(CONTEXT)
            .track_focus(&focus_handle)
            .on_action(window.listener_for(&self.state, TreeState::on_action_confirm))
            .on_action(window.listener_for(&self.state, TreeState::on_action_left))
            .on_action(window.listener_for(&self.state, TreeState::on_action_right))
            .on_action(window.listener_for(&self.state, TreeState::on_action_up))
            .on_action(window.listener_for(&self.state, TreeState::on_action_down))
            .when(multiple, |this| {
                this.on_action(window.listener_for(&self.state, TreeState::on_action_extend_up))
                    .on_action(window.listener_for(&self.state, TreeState::on_action_extend_down))
                    .on_action(window.listener_for(&self.state, TreeState::on_action_select_all))
            })
            .child(self.state)
            .refine_style(&self.style)
    }
}
