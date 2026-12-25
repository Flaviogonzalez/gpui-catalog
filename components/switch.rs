use std::time::Duration;

use gpui::{AnyElement, App, ElementId, SharedString, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{
        motion::{Transition, transition},
        styled::StyledExt as _,
        switch::{self, SwitchThumb, SwitchTrack},
    },
    styles::{
        colors::ColorStyled as _,
        part::{parent, styled, text_of},
        tokens::Theme,
    },
};

/// Interruptor. Los hijos son su texto.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    base: switch::Switch,
    label: Option<SharedString>,
    checked: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: switch::Switch::new(id.clone()),
            label: None,
            id,
            checked: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.base = self.base.disabled(disabled);
        self
    }

    /// Nombre para lectores de pantalla. Por defecto, el texto de los hijos.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.base = self
            .base
            .on_change(move |value, _, window, cx| handler(&value, window, cx));
        self
    }
}

styled!(Switch);
parent!(Switch);

impl RenderOnce for Switch {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let position = transition(
            (self.id.clone(), "thumb"),
            if self.checked { 1. } else { 0. },
            Transition::new(Duration::from_millis(120)),
            window,
            cx,
        );
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let label = self.label.or_else(|| text_of(&mut self.children));
        self.base
            .when_some(label, |this, label| this.accessibility_label(label))
            .checked(self.checked)
            .flex()
            .items_center()
            .gap_2()
            .p(px(2.))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(theme.radius.md)
            .cursor_pointer()
            .focus_visible(|style| style.border_ring(cx))
            .styles(|styles| styles.disabled(|style| style.opacity(0.5).cursor_not_allowed()))
            .child(
                SwitchTrack::new((self.id, "track"))
                    .checked(self.checked)
                    .w(px(32.))
                    .h(px(18.))
                    .flex_none()
                    .p(px(2.))
                    .rounded(theme.radius.full)
                    .bg(if self.checked {
                        colors.primary
                    } else {
                        colors.muted_foreground.opacity(0.4)
                    })
                    .child(
                        SwitchThumb::new(self.checked)
                            .size(px(14.))
                            .ml(px(14.) * position)
                            .rounded(theme.radius.full)
                            .bg_background(cx),
                    ),
            )
            .children(self.children)
            .refine_style(&self.style)
    }
}
