use gpui::{App, Entity, Focusable as _, StyleRefinement, Window, div, prelude::*, px};

use super::super::{
    headless::{input::TextInputColors, style::StyledExt as _},
    styles::tokens::Theme,
};

pub use super::super::headless::input::{InputEvent, TextInput, init};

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

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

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
        let theme = Theme::read(cx);
        let border = if self.invalid {
            theme.colors.destructive
        } else if focused {
            theme.colors.ring
        } else {
            theme.colors.input
        };
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.))
            .px_3()
            .rounded(theme.radius.md)
            .border_1()
            .border_color(border)
            .bg(theme.colors.background)
            .when(self.disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .child(self.state)
            .refine_style(&self.style)
    }
}
