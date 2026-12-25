use std::rc::Rc;

use gpui::{Anchor, AnyElement, App, ElementId, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{hover_card, styled::StyledExt as _},
    styles::{part::styled, surface::popup, tokens::Theme},
};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Tarjeta que aparece al pasar el mouse. Los estilos se aplican a la tarjeta.
#[derive(IntoElement)]
pub struct HoverCard {
    base: hover_card::HoverCard,
    content: Option<Content>,
    style: StyleRefinement,
}

impl HoverCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: hover_card::HoverCard::new(id),
            content: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.base = self.base.anchor(anchor);
        self
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.base = self.base.trigger(trigger);
        self
    }

    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Rc::new(move |window, cx| {
            content(window, cx).into_any_element()
        }));
        self
    }
}

styled!(HoverCard);

impl RenderOnce for HoverCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (content, style) = (self.content, self.style);
        self.base.content(move |_, window, cx| {
            popup(Theme::read(cx))
                .id("card")
                .w(px(280.))
                .p_4()
                .my_1()
                .children(content.map(|content| content(window, cx)))
                .refine_style(&style)
        })
    }
}
