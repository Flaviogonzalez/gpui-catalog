use gpui::{App, ElementId, StyleRefinement, Window, div, prelude::*, px};

use super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Icon, IconName},
};
use crate::ui::{
    headless::{
        pagination::{self, PaginationItem, PaginationState},
        styled::StyledExt as _,
    },
    styles::{part::styled, tokens::Theme},
};

/// Páginas, desde 1.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    state: PaginationState,
    style: StyleRefinement,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>, page: usize, pages: usize) -> Self {
        Self {
            id: id.into(),
            state: PaginationState::new(page, pages),
            style: StyleRefinement::default(),
        }
    }

    /// Cuántos números se ven como máximo.
    pub fn visible_pages(mut self, pages: usize) -> Self {
        self.state = self.state.visible_pages(pages);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state = self.state.disabled(disabled);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.state = self
            .state
            .on_change(move |page, window, cx| handler(&page, window, cx));
        self
    }
}

styled!(Pagination);

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = Theme::read(cx).colors.muted_foreground;
        let state = self.state;
        let step = |id: &'static str, label: &'static str, icon, page: Option<usize>| {
            let state = state.clone();
            Button::new(id)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .w(px(32.))
                .h(px(32.))
                .accessibility_label(label)
                .disabled(page.is_none() || state.is_disabled())
                .child(Icon::new(icon))
                .on_click(move |_, window, cx| {
                    if let Some(page) = page {
                        state.request_page(page, window, cx);
                    }
                })
        };
        let previous = step(
            "previous",
            "Página anterior",
            IconName::ChevronLeft,
            state.previous_page(),
        );
        let next = step(
            "next",
            "Página siguiente",
            IconName::ChevronRight,
            state.next_page(),
        );
        let pages = state.items().into_iter().map(|item| match item {
            PaginationItem::Page(page) => {
                let request = state.clone();
                Button::new(page)
                    .variant(if page == state.current_page() {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Ghost
                    })
                    .h(px(32.))
                    .min_w(px(32.))
                    .px_2()
                    .accessibility_label(format!("Página {page}"))
                    .disabled(state.is_disabled())
                    .child(page.to_string())
                    .on_click(move |_, window, cx| request.request_page(page, window, cx))
                    .into_any_element()
            }
            PaginationItem::Ellipsis(_) => div()
                .w(px(32.))
                .text_center()
                .text_color(muted)
                .child("…")
                .into_any_element(),
        });
        let children: Vec<_> = std::iter::once(previous.into_any_element())
            .chain(pages)
            .chain([next.into_any_element()])
            .collect();
        pagination::Pagination::new(self.id, state)
            .accessibility_label("Páginas")
            .flex()
            .items_center()
            .gap_1()
            .children(children)
            .refine_style(&self.style)
    }
}
