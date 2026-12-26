// Copied from gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) and trimmed.
#![allow(clippy::all)]

//! Accessibility-safe caching for retained views.
//!
//! [`AnyView::cached`] replays a view's recorded prepaint and paint ranges on a
//! cache hit. The default GPUI engine does not replay the accessibility nodes
//! recorded with those ranges, so a cached subtree drops out of the
//! accessibility tree on the frame after a hit (#4335). While a screen reader
//! is connected, render the view uncached: the extra work only applies to
//! users running assistive technology.

use gpui::{
    AnyElement, AnyView, IntoElement, ParentElement as _, StyleRefinement, Styled as _, Window, div,
};

/// Embed `view` as a cached element unless accessibility is active.
///
/// The uncached branch keeps the layout `style` asks for, so connecting a
/// screen reader does not move the content.
pub fn cached_unless_a11y(view: AnyView, style: StyleRefinement, window: &Window) -> AnyElement {
    if window.is_a11y_active() {
        let mut container = div();
        *container.style() = style;
        container.child(view).into_any_element()
    } else {
        view.cached(style).into_any_element()
    }
}
