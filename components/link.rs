use gpui::{App, ClickEvent, ElementId, SharedString, StyleRefinement, Window, prelude::*};

use crate::ui::{
    headless::{link, styled::StyledExt as _},
    styles::{
        part::{parent, styled, text_of},
        tokens::Theme,
    },
};

/// Enlace. Con `href`, abre la dirección en el navegador.
#[derive(IntoElement)]
pub struct Link {
    base: link::Link,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl Link {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: link::Link::new(id),
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.base = self.base.href(href);
        self
    }

    /// Nombre para lectores de pantalla. Por defecto, el texto de los hijos.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.base = self.base.disabled(disabled);
        self
    }

    pub fn on_activate(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_activate(handler);
        self
    }
}

styled!(Link);
parent!(Link);

impl RenderOnce for Link {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let label = self.label.or_else(|| text_of(&mut self.children));
        self.base
            .when_some(label, |this, label| this.accessibility_label(label))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(theme.radius.sm)
            .underline()
            .text_color(theme.colors.foreground)
            .cursor_pointer()
            .hover(|style| style.text_color(theme.colors.muted_foreground))
            .focus_visible(|style| style.border_color(theme.colors.ring))
            .styles(|styles| styles.disabled(|style| style.opacity(0.5).cursor_not_allowed()))
            .children(self.children)
            .refine_style(&self.style)
    }
}
