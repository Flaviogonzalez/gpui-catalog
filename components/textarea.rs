use gpui::{App, Entity, Focusable as _, StyleRefinement, Window, prelude::*};

use crate::ui::{
    headless::{input, styled::StyledExt as _},
    styles::{part::styled, surface::field, tokens::Theme},
};

pub use crate::ui::headless::input::{InputEvent, TextareaState};

/// Campo de texto de varias líneas. El estado define cuántas se ven.
#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl Textarea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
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

styled!(Textarea);

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.state
            .update(cx, |state, cx| state.set_disabled(self.disabled, cx));
        let focused = self.state.focus_handle(cx).is_focused(window);
        field(Theme::read(cx), focused, self.invalid, self.disabled)
            .h_auto()
            .py_2()
            .child(input::Textarea::new(&self.state))
            .refine_style(&self.style)
    }
}
