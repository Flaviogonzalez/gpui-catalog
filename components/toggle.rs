use gpui::{App, Axis, ElementId, SharedString, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{styled::StyledExt as _, toggle, toggle_group},
    styles::{
        part::{parent, styled, text_of},
        tokens::Theme,
    },
};

/// Botón que queda apretado.
#[derive(IntoElement)]
pub struct Toggle {
    base: toggle::Toggle,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: toggle::Toggle::new(id),
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.base = self.base.pressed(pressed);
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

styled!(Toggle, ToggleGroup);
parent!(Toggle, ToggleGroup);

impl RenderOnce for Toggle {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let label = self.label.or_else(|| text_of(&mut self.children));
        self.base
            .when_some(label, |this, label| this.accessibility_label(label))
            .h(px(32.))
            .px_3()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(theme.radius.md)
            .cursor_pointer()
            .hover(|style| style.bg(colors.muted))
            .focus_visible(|style| style.border_color(colors.ring))
            .styles(|styles| {
                styles
                    .pressed(|style| {
                        style
                            .bg(colors.secondary)
                            .text_color(colors.secondary_foreground)
                    })
                    .disabled(|style| style.opacity(0.5).cursor_not_allowed())
            })
            .children(self.children)
            .refine_style(&self.style)
    }
}

/// Fila de [`Toggle`].
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    axis: Axis,
    style: StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl ToggleGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Horizontal,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        toggle_group::ToggleGroup::new(self.id)
            .axis(self.axis)
            .flex()
            .when(self.axis == Axis::Vertical, |this| this.flex_col())
            .gap_1()
            .p(px(2.))
            .border_1()
            .border_color(theme.colors.border)
            .rounded(theme.radius.md)
            .children(self.children)
            .refine_style(&self.style)
    }
}
