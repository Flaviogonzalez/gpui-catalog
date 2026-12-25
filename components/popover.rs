use std::rc::Rc;

use gpui::{Anchor, AnyElement, App, Context, ElementId, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{popover, styled::StyledExt as _},
    styles::{part::styled, surface::popup, tokens::Theme},
};

pub use crate::ui::headless::popover::PopoverState;

type Trigger = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type Content = Rc<dyn Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

/// Superficie que se abre al hacer clic en `trigger`. Los estilos se aplican a la superficie.
#[derive(IntoElement)]
pub struct Popover {
    base: popover::Popover,
    trigger: Option<Trigger>,
    content: Option<Content>,
    style: StyleRefinement,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: popover::Popover::new(id).offset(px(4.)),
            trigger: None,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.base = self.base.anchor(anchor);
        self
    }

    /// Recibe si está abierto.
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(bool, &Window, &App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |open, window, cx| {
            trigger(open, window, cx).into_any_element()
        }));
        self
    }

    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    ) -> Self {
        self.content = Some(Rc::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.base = self.base.open(open);
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_open_change(handler);
        self
    }
}

styled!(Popover);

impl RenderOnce for Popover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (content, style) = (self.content, self.style);
        let base = self.base.content(move |state, window, cx| {
            let content = content.map(|content| content(state, window, cx));
            popup(Theme::read(cx))
                .w(px(280.))
                .p_4()
                .children(content)
                .refine_style(&style)
        });
        match self.trigger {
            Some(trigger) => base.trigger_with(trigger),
            None => base,
        }
    }
}
