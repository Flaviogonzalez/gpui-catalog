use gpui::{App, Entity, Focusable as _, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{input, styled::StyledExt as _},
    styles::{part::styled, surface::field, tokens::Theme},
};

pub use crate::ui::headless::input::{EditorState, InputEvent};

/// Editor de código. El lenguaje, los números de línea y el resaltado van en el estado.
#[derive(IntoElement)]
pub struct Editor {
    state: Entity<EditorState>,
    style: StyleRefinement,
}

impl Editor {
    pub fn new(state: &Entity<EditorState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }
}

styled!(Editor);

impl RenderOnce for Editor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = self.state.focus_handle(cx).is_focused(window);
        let theme = Theme::read(cx);
        field(theme, focused, false, false)
            .h(px(240.))
            .p_0()
            .items_start()
            .overflow_hidden()
            .font_family(theme.typography.mono.clone())
            .text_size(theme.typography.mono_md.size)
            .line_height(theme.typography.mono_md.line_height)
            .child(input::Editor::new(&self.state))
            .refine_style(&self.style)
    }
}
