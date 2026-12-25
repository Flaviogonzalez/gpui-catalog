use gpui::{App, Entity, Focusable as _, StyleRefinement, Window, div, prelude::*, px};

use crate::ui::{
    headless::{styled::StyledExt as _, text_input::TextInputColors},
    styles::{part::styled, surface::field, tokens::Theme},
};

pub use crate::ui::headless::text_input::{InputEvent, TextInput, init};

#[derive(IntoElement)]
pub struct Input {
    state: Entity<TextInput>,
    style: StyleRefinement,
    disabled: bool,
    invalid: bool,
}

impl Input {
    pub fn new(state: &Entity<TextInput>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
            disabled: false,
            invalid: false,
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

styled!(Input);

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::read(cx).colors;
        self.state.update(cx, |state, _| {
            state.set_disabled(self.disabled);
            state.set_colors(TextInputColors {
                placeholder: colors.muted_foreground,
                selection: colors.selection,
            });
        });
        let focused = self.state.focus_handle(cx).is_focused(window);
        field(Theme::read(cx), focused, self.invalid, self.disabled)
            .child(self.state)
            .refine_style(&self.style)
    }
}
