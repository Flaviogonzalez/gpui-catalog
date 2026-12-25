use gpui::{App, Entity, Focusable as _, SharedString, StyleRefinement, Window, prelude::*, px};

use super::icon::{Icon, IconName};
use crate::ui::{
    headless::{button::Button, input::Input, number_input, styled::StyledExt as _},
    styles::{part::styled, surface::field, tokens::Theme},
};

pub use crate::ui::headless::{input::InputState, number_input::NumberStep};

/// Campo numérico. El mínimo, el máximo y el paso van en el estado.
#[derive(IntoElement)]
pub struct NumberInput {
    state: Entity<InputState>,
    label: SharedString,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl NumberInput {
    /// `label` es el nombre del campo para lectores de pantalla.
    pub fn new(state: &Entity<InputState>, label: impl Into<SharedString>) -> Self {
        Self {
            state: state.clone(),
            label: label.into(),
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

styled!(NumberInput);

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.state
            .update(cx, |state, cx| state.set_disabled(self.disabled, cx));
        let focused = self.state.focus_handle(cx).is_focused(window);
        let theme = Theme::read(cx);
        let (colors, radius) = (theme.colors, theme.radius.sm);
        let button = move |button: Button, icon| {
            button
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .text_color(colors.muted_foreground)
                .hover(|style| style.bg(colors.accent).text_color(colors.accent_foreground))
                .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
                .child(Icon::new(icon))
        };
        field(theme, focused, self.invalid, self.disabled)
            .px_1()
            .child(
                number_input::NumberInput::new(&self.state)
                    .disabled(self.disabled)
                    .accessibility_label(self.label)
                    .size_full()
                    .decrement_button(move |base| button(base, IconName::Minus))
                    .increment_button(move |base| button(base, IconName::Plus))
                    .input(gpui::div().flex_1().px_2().child(Input::new(&self.state))),
            )
            .refine_style(&self.style)
    }
}
