use gpui::{
    App, ElementId, FontWeight, SharedString, StyleRefinement, Window, div, prelude::*, rems,
};

use crate::ui::{
    headless::{
        styled::StyledExt as _,
        text::{TextView, TextViewStyle},
    },
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

/// Texto con formato, que se puede seleccionar y copiar.
#[derive(IntoElement)]
pub struct Markdown {
    view: TextView,
    style: StyleRefinement,
}

impl Markdown {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            view: TextView::markdown(id, text),
            style: StyleRefinement::default(),
        }
    }

    pub fn html(id: impl Into<ElementId>, html: impl Into<SharedString>) -> Self {
        Self {
            view: TextView::html(id, html),
            style: StyleRefinement::default(),
        }
    }

    /// Cambia el `TextView` de adentro: enlaces, extensiones, bloques de código.
    pub fn with_view(mut self, change: impl FnOnce(TextView) -> TextView) -> Self {
        self.view = change(self.view);
        self
    }
}

styled!(Markdown);

impl RenderOnce for Markdown {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let style = TextViewStyle::default()
            .with_foreground(colors.foreground)
            .with_muted_foreground(colors.muted_foreground)
            .with_link(colors.primary)
            .with_selection(colors.selection)
            .with_code_background(colors.muted)
            .with_border(colors.border)
            .with_paragraph_gap(rems(0.75))
            .with_heading(|level| {
                StyleRefinement::default()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(rems(match level {
                        1 => 1.5,
                        2 => 1.25,
                        3 => 1.125,
                        _ => 1.,
                    }))
            })
            .with_code_block(
                StyleRefinement::default()
                    .p_3()
                    .rounded(theme.radius.md)
                    .bg_muted(cx)
                    .font_family(theme.typography.mono.clone()),
            );
        div()
            .w_full()
            .child(self.view.style(style).selectable(true))
            .refine_style(&self.style)
    }
}
