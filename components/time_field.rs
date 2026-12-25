use gpui::{App, ElementId, Entity, Focusable as _, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{styled::StyledExt as _, time_field},
    styles::{part::styled, surface::field, tokens::Theme},
};

pub use crate::ui::headless::time_field::{
    HourCycle, TimeFieldEvent, TimeFieldState, TimePrecision,
};

/// Campo de hora. Las flechas cambian la parte elegida y pasan de una a otra.
#[derive(IntoElement)]
pub struct TimeField {
    id: ElementId,
    state: Entity<TimeFieldState>,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl TimeField {
    pub fn new(id: impl Into<ElementId>, state: &Entity<TimeFieldState>) -> Self {
        Self {
            id: id.into(),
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

styled!(TimeField);

impl RenderOnce for TimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = self.state.focus_handle(cx).is_focused(window);
        field(Theme::read(cx), focused, self.invalid, self.disabled)
            .w(px(120.))
            .child(
                time_field::TimeField::new(self.id, &self.state)
                    .disabled(self.disabled)
                    .flex()
                    .flex_1()
                    .items_center()
                    .render_segment(|segment, state, _, cx| {
                        let theme = Theme::read(cx);
                        segment
                            .px(px(3.))
                            .rounded(theme.radius.sm)
                            .when(state.is_selected(), |this| {
                                this.bg(theme.colors.primary)
                                    .text_color(theme.colors.primary_foreground)
                            })
                            .into_any_element()
                    }),
            )
            .refine_style(&self.style)
    }
}
