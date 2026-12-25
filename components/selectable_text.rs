use gpui::{App, ElementId, SharedString, StyleRefinement, Window, div, prelude::*};

use crate::ui::{
    headless::{selectable_text, styled::StyledExt as _},
    styles::{part::styled, tokens::Theme},
};

/// Texto que se puede seleccionar y copiar.
#[derive(IntoElement)]
pub struct SelectableText {
    base: selectable_text::SelectableText,
    style: StyleRefinement,
}

impl SelectableText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            base: selectable_text::SelectableText::new(id, text),
            style: StyleRefinement::default(),
        }
    }
}

styled!(SelectableText);

impl RenderOnce for SelectableText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .child(self.base.selection_color(Theme::read(cx).colors.selection))
            .refine_style(&self.style)
    }
}
