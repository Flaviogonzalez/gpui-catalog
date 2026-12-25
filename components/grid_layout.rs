use std::time::Duration;

use gpui::{App, ElementId, Entity, StyleRefinement, Window, div, prelude::*, px, rems};

use crate::ui::{
    headless::{grid_layout, motion::Transition, styled::StyledExt as _},
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

pub use crate::ui::headless::grid_layout::{
    GridArea, GridItem, GridLayoutEvent, GridLayoutState, grid_drag_handle,
};

/// Grilla con elementos que se arrastran y cambian de tamaño. Las posiciones van en el estado.
#[derive(IntoElement)]
pub struct GridLayout {
    id: ElementId,
    state: Entity<GridLayoutState>,
    items: Vec<GridItem>,
    row_height: f32,
    style: StyleRefinement,
}

impl GridLayout {
    pub fn new(id: impl Into<ElementId>, state: &Entity<GridLayoutState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            items: Vec::new(),
            row_height: 5.,
            style: StyleRefinement::default(),
        }
    }

    /// El `id` del elemento es el de su [`GridArea`].
    pub fn item(mut self, item: GridItem) -> Self {
        self.items.push(item);
        self
    }

    /// En `rem`.
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }
}

styled!(GridLayout);

impl RenderOnce for GridLayout {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = Theme::read(cx).radius;
        let items = self.items.into_iter().map(|item| {
            item.p_3()
                .overflow_hidden()
                .rounded(radius.lg)
                .border_1()
                .border_border(cx)
                .bg_surface(cx)
                .text_surface_foreground(cx)
        });
        grid_layout::GridLayout::new(self.id, &self.state)
            .w_full()
            .gap_3()
            .row_height(rems(self.row_height))
            .transition(Transition::new(Duration::from_millis(150)))
            .items(items)
            .dragging_item(|style| style.opacity(0.8).border_ring(cx))
            .selected_item(|style| style.border_ring(cx))
            .focused_item(|style| style.border_ring(cx))
            .placeholder(move |_, cx| {
                div()
                    .size_full()
                    .rounded(radius.lg)
                    .bg_muted(cx)
                    .into_any_element()
            })
            .resize_handle(|_, cx| {
                div()
                    .size(px(10.))
                    .border_r_2()
                    .border_b_2()
                    .border_muted_foreground(cx)
                    .into_any_element()
            })
            .refine_style(&self.style)
    }
}
