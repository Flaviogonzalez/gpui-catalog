use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, SharedString, StyleRefinement,
    Window, prelude::*, px,
};

use crate::ui::{
    headless::{button, styled::StyledExt as _},
    styles::{
        part::{parent, styled, text_of},
        tokens::Theme,
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
    Icon,
}

#[derive(IntoElement)]
pub struct Button {
    base: button::Button,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
    variant: ButtonVariant,
    size: ButtonSize,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: button::Button::new(id),
            label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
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

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.base = self.base.track_focus(focus);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_click(handler);
        self
    }
}

styled!(Button);
parent!(Button);

impl RenderOnce for Button {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let label = self.label.or_else(|| text_of(&mut self.children));
        let base = self
            .base
            .when_some(label, |this, label| this.accessibility_label(label))
            .children(self.children)
            .gap_2()
            .flex_shrink_0()
            .rounded(theme.radius.md)
            .border_1()
            .border_color(gpui::transparent_black())
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .focus_visible(|style| style.border_color(colors.ring))
            .styles(|styles| styles.disabled(|style| style.opacity(0.5).cursor_not_allowed()));

        let base = match self.size {
            ButtonSize::Sm => base.h(px(32.)).px_3(),
            ButtonSize::Md => base.h(px(36.)).px_4(),
            ButtonSize::Lg => base.h(px(40.)).px_6(),
            ButtonSize::Icon => base.size(px(36.)),
        };

        match self.variant {
            ButtonVariant::Primary => base
                .bg(colors.primary)
                .text_color(colors.primary_foreground)
                .hover(|style| style.bg(colors.primary.opacity(0.9))),
            ButtonVariant::Secondary => base
                .bg(colors.secondary)
                .text_color(colors.secondary_foreground)
                .hover(|style| style.bg(colors.secondary.opacity(0.8))),
            ButtonVariant::Outline => base
                .border_color(colors.border)
                .bg(colors.background)
                .hover(|style| style.bg(colors.accent)),
            ButtonVariant::Ghost => base.hover(|style| style.bg(colors.accent)),
            ButtonVariant::Destructive => base
                .bg(colors.destructive)
                .text_color(gpui::white())
                .hover(|style| style.bg(colors.destructive.opacity(0.9))),
        }
        .refine_style(&self.style)
    }
}
