use gpui::{
    App, Entity, Focusable as _, MouseButton, StyleRefinement, Window, div, prelude::*, px,
};

use crate::ui::{
    headless::{otp_input, styled::StyledExt as _},
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

pub use crate::ui::headless::otp_input::{OtpEvent, OtpState};

/// Código de un solo uso, en casillas.
#[derive(IntoElement)]
pub struct OtpInput {
    state: Entity<OtpState>,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl OtpInput {
    pub fn new(state: &Entity<OtpState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            invalid: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

styled!(OtpInput);

impl RenderOnce for OtpInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = self.state.focus_handle(cx);
        let focused = focus.is_focused(window) && !self.disabled;
        let state = self.state.read(cx);
        let cursor = state.cursor_visible(cx);
        let typed: Vec<char> = state.value().chars().collect();
        let at = typed.len().min(state.len().saturating_sub(1));
        let masked = state.is_masked();
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let cells = (0..state.len()).map(|index| {
            let current = focused && index == at;
            let typed = typed.get(index).copied();
            let focus = focus.clone();
            div()
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.radius.md)
                .border_1()
                .border_color(if self.invalid {
                    colors.destructive
                } else if current {
                    colors.ring
                } else {
                    colors.input
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    focus.focus(window, cx);
                })
                .children(typed.map(|typed| if masked { '•' } else { typed }.to_string()))
                .when(typed.is_none() && current && cursor, |this| {
                    this.child(div().w_px().h(px(16.)).bg_foreground(cx))
                })
        });
        otp_input::OtpInput::new(&self.state)
            .disabled(self.disabled)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .when(self.disabled, |this| this.opacity(0.5))
                    .children(cells),
            )
            .refine_style(&self.style)
    }
}
