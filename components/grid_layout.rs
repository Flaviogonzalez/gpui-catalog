use std::time::Duration;

use gpui::{App, ElementId, Entity, StyleRefinement, Window, div, prelude::*, px, rems};

use crate::ui::{
    headless::{grid_layout, motion::Transition, styled::StyledExt as _},
    styles::{part::styled, tokens::Theme},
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
        let theme = Theme::read(cx).clone();
        let (colors, radius) = (theme.colors, theme.radius);
        let items = self.items.into_iter().map(|item| {
            item.p_3()
                .overflow_hidden()
                .rounded(radius.lg)
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .text_color(colors.surface_foreground)
        });
        grid_layout::GridLayout::new(self.id, &self.state)
            .w_full()
            .gap_3()
            .row_height(rems(self.row_height))
            .transition(Transition::new(Duration::from_millis(150)))
            .items(items)
            .dragging_item(|style| style.opacity(0.8).border_color(colors.ring))
            .selected_item(|style| style.border_color(colors.ring))
            .focused_item(|style| style.border_color(colors.ring))
            .placeholder(move |_, _| {
                div()
                    .size_full()
                    .rounded(radius.lg)
                    .bg(colors.muted)
                    .into_any_element()
            })
            .resize_handle(move |_, _| {
                div()
                    .size(px(10.))
                    .border_r_2()
                    .border_b_2()
                    .border_color(colors.muted_foreground)
                    .into_any_element()
            })
            .refine_style(&self.style)
    }
}
