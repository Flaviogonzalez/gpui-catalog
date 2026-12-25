use std::rc::Rc;

use gpui::{AnyElement, App, ElementId, SharedString, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{styled::StyledExt as _, tabs},
    styles::{
        part::{styled, text_of},
        tokens::Theme,
    },
};

type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Pestañas. Las flechas pasan de una a otra. El contenido lo dibuja quien las usa.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    value: SharedString,
    tabs: Vec<(SharedString, AnyElement, bool)>,
    on_change: Option<Change>,
    style: StyleRefinement,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            tabs: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn tab(mut self, value: impl Into<SharedString>, label: impl IntoElement) -> Self {
        self.tabs
            .push((value.into(), label.into_any_element(), false));
        self
    }

    pub fn disabled_tab(mut self, value: impl Into<SharedString>, label: impl IntoElement) -> Self {
        self.tabs
            .push((value.into(), label.into_any_element(), true));
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

styled!(Tabs);

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let count = self.tabs.len();
        tabs::Tabs::new(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .p(px(3.))
            .rounded(theme.radius.lg)
            .bg(colors.muted)
            .text_color(colors.muted_foreground)
            .children(self.tabs.into_iter().enumerate().map(
                |(index, (value, mut label, disabled))| {
                    let name = text_of(std::slice::from_mut(&mut label));
                    let tab = tabs::Tab::new(value.clone())
                        .selected(value == self.value)
                        .disabled(disabled)
                        .set_position(index + 1, count)
                        .when_some(name, |this, name| this.accessibility_label(name))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .h(px(28.))
                        .px_3()
                        .rounded(theme.radius.md)
                        .border_1()
                        .border_color(gpui::transparent_black())
                        .cursor_pointer()
                        .focus_visible(|style| style.border_color(colors.ring))
                        .styles(|styles| {
                            styles
                                .selected(|style| {
                                    style.bg(colors.background).text_color(colors.foreground)
                                })
                                .disabled(|style| style.opacity(0.5).cursor_not_allowed())
                        })
                        .child(label);
                    match self.on_change.clone() {
                        Some(handler) => tab.on_click(move |_, window, cx| {
                            handler(&value, window, cx);
                        }),
                        None => tab,
                    }
                },
            ))
            .refine_style(&self.style)
    }
}
