use std::{ops::Range, rc::Rc};

use gpui::{
    App, Axis, Context, ElementId, Entity, Pixels, Render, Window, div, prelude::*, px, size,
};

use super::scroll_area::scrollbar;
use crate::ui::{headless::virtual_list::v_virtual_list, styles::tokens::Theme};

pub use crate::ui::headless::virtual_list::VirtualListScrollHandle;

/// Lista larga con su barra: dibuja sólo las filas a la vista. Cada alto puede ser distinto.
pub fn virtual_list<V: Render, R: IntoElement>(
    id: impl Into<ElementId>,
    view: Entity<V>,
    heights: impl IntoIterator<Item = Pixels>,
    scroll: &VirtualListScrollHandle,
    cx: &App,
    rows: impl Fn(&mut V, Range<usize>, &mut Window, &mut Context<V>) -> Vec<R> + 'static,
) -> impl IntoElement {
    let sizes = heights
        .into_iter()
        .map(|height| size(px(0.), height))
        .collect();
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(
            v_virtual_list(view, id, Rc::new(sizes), rows)
                .size_full()
                .track_scroll(scroll),
        )
        .child(scrollbar(scroll, Axis::Vertical, Theme::read(cx)))
}
