use gpui::{
    AnyElement, App, ElementId, SharedString, StyleRefinement, Window, div, prelude::*, px,
};

use super::icon::{Icon, IconName};
use crate::ui::{
    headless::{
        checkbox::{self, CheckboxIndicator},
        styled::StyledExt as _,
    },
    styles::{
        part::{parent, styled, text_of},
        tokens::Theme,
    },
};

pub use crate::ui::headless::checkbox::CheckboxState;

/// Casilla. Los hijos son su texto.
#[derive(IntoElement)]
pub struct Checkbox {
    base: checkbox::Checkbox,
    label: Option<SharedString>,
    state: CheckboxState,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: checkbox::Checkbox::new(id),
            label: None,
            state: CheckboxState::Unchecked,
            disabled: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    pub fn checked(self, checked: bool) -> Self {
        self.state(if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Nombre para lectores de pantalla. Por defecto, el texto de los hijos.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&CheckboxState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self
            .base
            .on_change(move |value, _, window, cx| handler(&value, window, cx));
        self
    }
}

styled!(Checkbox);
parent!(Checkbox);

impl RenderOnce for Checkbox {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let icon = match self.state {
            CheckboxState::Unchecked => None,
            CheckboxState::Checked => Some(IconName::Check),
            CheckboxState::Indeterminate => Some(IconName::Minus),
        };
        let label = self.label.or_else(|| text_of(&mut self.children));
        self.base
            .when_some(label, |this, label| this.accessibility_label(label))
            .state(self.state)
            .disabled(self.disabled)
            .flex()
            .items_center()
            .gap_2()
            .p(px(2.))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(theme.radius.md)
            .cursor_pointer()
            .focus_visible(|style| style.border_color(colors.ring))
            .styles(|styles| styles.disabled(|style| style.opacity(0.5).cursor_not_allowed()))
            .child(
                CheckboxIndicator::new()
                    .state(self.state)
                    .size(px(16.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .rounded(theme.radius.sm)
                    .border_color(colors.muted_foreground)
                    .when(icon.is_some(), |this| {
                        this.bg(colors.primary)
                            .border_color(colors.primary)
                            .text_color(colors.primary_foreground)
                    })
                    .children(icon.map(|icon| Icon::new(icon).size(px(12.)))),
            )
            .when(!self.children.is_empty(), |this| {
                this.child(div().min_w_0().children(self.children))
            })
            .refine_style(&self.style)
    }
}
