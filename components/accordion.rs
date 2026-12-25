use std::time::Duration;

use gpui::{
    AnyElement, App, ElementId, FontWeight, SharedString, StyleRefinement, Window, div, prelude::*,
};

use super::icon::{Icon, IconName};
use crate::ui::{
    headless::{
        accordion::{self, AccordionHeader, AccordionTrigger},
        motion::{MotionReveal, Transition, transition},
        styled::StyledExt as _,
    },
    styles::{
        part::{parent, styled, text_of},
        tokens::Theme,
    },
};

/// Secciones que se abren y se cierran. Los hijos son [`AccordionItem`].
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

styled!(Accordion, AccordionItem);
parent!(Accordion, AccordionItem);

impl RenderOnce for Accordion {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        accordion::Accordion::new(self.id)
            .w_full()
            .flex()
            .flex_col()
            .children(self.children)
            .refine_style(&self.style)
    }
}

type Change = Box<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct AccordionItem {
    id: SharedString,
    title: AnyElement,
    open: bool,
    disabled: bool,
    on_change: Option<Change>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl AccordionItem {
    pub fn new(id: impl Into<SharedString>, title: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            title: title.into_any_element(),
            open: false,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for AccordionItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::from(self.id);
        let progress = transition(
            (id.clone(), "reveal"),
            if self.open { 1. } else { 0. },
            Transition::new(Duration::from_millis(150)),
            window,
            cx,
        );
        let theme = Theme::read(cx);
        let name = text_of(std::slice::from_mut(&mut self.title));
        let trigger = AccordionTrigger::new((id.clone(), "trigger"))
            .when_some(name, |this, name| this.aria_label(name))
            .flex()
            .flex_1()
            .items_center()
            .justify_between()
            .gap_4()
            .py_3()
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(theme.radius.md)
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(|style| style.text_color(theme.colors.muted_foreground))
            .focus_visible(|style| style.border_color(theme.colors.ring))
            .when(self.disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .child(self.title)
            .child(Icon::new(if self.open {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            }));
        let trigger = match self.on_change {
            Some(handler) => {
                trigger.on_change(move |open, _, window, cx| handler(&open, window, cx))
            }
            None => trigger,
        };
        accordion::AccordionItem::new()
            .open(self.open)
            .disabled(self.disabled)
            .flex()
            .flex_col()
            .border_b_1()
            .border_color(theme.colors.border)
            .header(AccordionHeader::new(trigger).flex())
            .child(MotionReveal::new(
                (id, "content"),
                progress,
                div()
                    .pb_4()
                    .text_color(theme.colors.muted_foreground)
                    .children(self.children)
                    .into_any_element(),
            ))
            .refine_style(&self.style)
    }
}
