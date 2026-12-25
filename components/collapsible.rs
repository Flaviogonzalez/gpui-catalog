use std::time::Duration;

use gpui::{AnyElement, App, ElementId, StyleRefinement, Window, prelude::*};

use crate::ui::{
    headless::{
        collapsible,
        motion::{Transition, transition},
        styled::StyledExt as _,
    },
    styles::part::{parent, styled},
};

/// Los hijos se ven siempre; `content`, sólo si está abierto.
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: bool,
    content: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            content: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

styled!(Collapsible);
parent!(Collapsible);

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = transition(
            (self.id.clone(), "reveal"),
            if self.open { 1. } else { 0. },
            Transition::new(Duration::from_millis(150)),
            window,
            cx,
        );
        let base = collapsible::Collapsible::new()
            .flex()
            .flex_col()
            .open(self.open)
            .reveal((self.id, "content"), progress)
            .children(self.children);
        match self.content {
            Some(content) => base.content(content),
            None => base,
        }
        .refine_style(&self.style)
    }
}
