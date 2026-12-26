// Copied from gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) and trimmed.
//
//! Caret geometry for shaped lines that contain right-to-left text.
//!
//! GPUI's [`LineLayout::x_for_index`], [`LineLayout::index_for_x`] and
//! [`LineLayout::closest_index_for_x`] walk glyphs in paint order and assume
//! that a glyph's logical byte index and its x rise together. That holds for
//! left-to-right runs, but in a right-to-left run glyphs are painted left to
//! right while their source indices descend, so the scan collapses the caret at
//! the wrong end: the logical end of an RTL line resolves to the line's width,
//! which is its visual right edge, the *start*.
//!
//! [`BidiCaretMap`] rebuilds the mapping from the shaped glyph positions and the
//! line's Unicode bidi levels. A glyph in a right-to-left run has its caret
//! (the boundary before it in logical order) on its right edge; a glyph in a
//! left-to-right run has it on its left edge. Hit testing walks the glyphs in
//! paint order and picks the nearer edge.

use gpui::{Half as _, LineLayout, Pixels, px};
use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

/// One glyph in paint order, with the geometry the map needs.
#[derive(Clone, Copy, Debug)]
struct VisualGlyph {
    /// Left edge.
    x: Pixels,
    /// Right edge: the next glyph's left edge, or the line's width.
    right: Pixels,
    /// Logical byte offset of the glyph's source character.
    index: usize,
    /// Whether the glyph belongs to a right-to-left run.
    rtl: bool,
}

/// Maps logical byte offsets to visual x positions, and back, on one line.
#[derive(Clone, Debug)]
pub(crate) struct BidiCaretMap {
    /// Caret x for every byte boundary, `0..=len`.
    x_by_index: Vec<Pixels>,
    /// Glyphs in paint order.
    glyphs: Vec<VisualGlyph>,
    /// The distinct glyph source indices, ascending, to find a cluster's end.
    cluster_starts: Vec<usize>,
    len: usize,
    width: Pixels,
}

impl BidiCaretMap {
    /// Builds the map for `layout`, shaped from `text`.
    ///
    /// Returns `None` for a line without right-to-left text whose glyphs are
    /// already in byte order: there GPUI's own lookups are exact and cheaper.
    pub(crate) fn new(layout: &LineLayout, text: &str) -> Option<Self> {
        let len = layout.len;
        if len == 0 {
            return None;
        }

        let has_rtl = text
            .chars()
            .any(|c| matches!(bidi_class(c), BidiClass::R | BidiClass::AL | BidiClass::AN));
        let in_byte_order = layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .map(|glyph| glyph.index)
            .is_sorted();
        if !has_rtl && in_byte_order {
            return None;
        }

        let bidi = BidiInfo::new(text, None);
        if bidi.levels.is_empty() {
            return None;
        }
        let level_at = |index: usize| bidi.levels.get(index).copied().unwrap_or(Level::ltr());

        // Paint order is x order. Runs are stored in logical order, so the
        // glyphs of reordered runs are sorted rather than taken as they come.
        let mut raw: Vec<(Pixels, usize)> = layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .map(|glyph| (glyph.position.x, glyph.index.min(len)))
            .collect();
        if raw.is_empty() {
            return None;
        }
        raw.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        // The distinct glyph x positions, to give each glyph its right edge.
        let mut xs: Vec<Pixels> = raw.iter().map(|glyph| glyph.0).collect();
        xs.sort();
        xs.dedup();
        let right_of = |x: Pixels| match xs.binary_search(&x) {
            Ok(ix) => xs.get(ix + 1).copied().unwrap_or(layout.width.max(x)),
            Err(ix) => xs.get(ix).copied().unwrap_or(layout.width.max(x)),
        };

        let glyphs: Vec<VisualGlyph> = raw
            .iter()
            .map(|&(x, index)| VisualGlyph {
                x,
                right: right_of(x),
                index,
                rtl: level_at(index).is_rtl(),
            })
            .collect();

        // The boundary before a glyph: its right edge in an RTL run, its left
        // edge in an LTR one. Several glyphs may share an index (marks); keep
        // the edge on the outside of the cluster.
        let mut x_by_index: Vec<Option<Pixels>> = vec![None; len + 1];
        for glyph in &glyphs {
            let x = if glyph.rtl { glyph.right } else { glyph.x };
            x_by_index[glyph.index] = Some(match x_by_index[glyph.index] {
                Some(previous) if glyph.rtl => previous.max(x),
                Some(previous) => previous.min(x),
                None => x,
            });
        }

        // The end of the line: after the last character in logical order.
        let last_index = glyphs.iter().map(|glyph| glyph.index).max()?;
        if last_index < len {
            x_by_index[len] = Some(if level_at(last_index).is_rtl() {
                glyphs
                    .iter()
                    .filter(|glyph| glyph.index == last_index)
                    .map(|glyph| glyph.x)
                    .min()
                    .unwrap_or(px(0.))
            } else {
                glyphs
                    .iter()
                    .filter(|glyph| glyph.index == last_index)
                    .map(|glyph| glyph.right)
                    .max()
                    .unwrap_or(layout.width)
            });
        }

        // A boundary with no glyph of its own sits inside a ligature or an
        // unshaped byte sequence: snap it to the end of that cluster, the same
        // side an IME commit is snapped to.
        let mut next = None;
        for slot in x_by_index.iter_mut().rev() {
            match *slot {
                Some(x) => next = Some(x),
                None => *slot = next,
            }
        }
        let first = x_by_index
            .iter()
            .flatten()
            .next()
            .copied()
            .unwrap_or(px(0.));
        let x_by_index: Vec<Pixels> = x_by_index.into_iter().map(|x| x.unwrap_or(first)).collect();

        let mut cluster_starts: Vec<usize> = glyphs.iter().map(|glyph| glyph.index).collect();
        cluster_starts.sort_unstable();
        cluster_starts.dedup();

        Some(Self {
            x_by_index,
            glyphs,
            cluster_starts,
            len,
            width: layout.width,
        })
    }

    /// The width of the line.
    pub(crate) fn width(&self) -> Pixels {
        self.width
    }

    /// The caret x for a logical byte offset.
    pub(crate) fn x_for_index(&self, index: usize) -> Pixels {
        self.x_by_index[index.min(self.len)]
    }

    /// The logical byte offset closest to a visual x.
    pub(crate) fn closest_index_for_x(&self, x: Pixels) -> usize {
        let Some(first) = self.glyphs.first().copied() else {
            return 0;
        };
        let glyph = if x <= first.x {
            first
        } else {
            self.glyphs
                .iter()
                .rev()
                .find(|glyph| glyph.x <= x)
                .copied()
                .unwrap_or(first)
        };

        let mid = glyph.x + (glyph.right - glyph.x).half();
        let end = self.cluster_end(glyph.index);
        match (glyph.rtl, x < mid) {
            (true, true) | (false, false) => end,
            (true, false) | (false, true) => glyph.index,
        }
    }

    /// The first glyph index after the cluster that starts at `index`.
    fn cluster_end(&self, index: usize) -> usize {
        match self.cluster_starts.binary_search(&index) {
            Ok(ix) => self.cluster_starts.get(ix + 1).copied().unwrap_or(self.len),
            Err(ix) => self.cluster_starts.get(ix).copied().unwrap_or(self.len),
        }
    }
}
