use std::time::Duration;

use gpui::{App, Entity, StyleRefinement, Window, prelude::*, relative};

use crate::ui::{
    headless::{
        motion::{PresencePhase, Transition},
        nav_stack,
        styled::StyledExt as _,
    },
    styles::{part::styled, tokens::Theme},
};

pub use crate::ui::headless::nav_stack::{NavMotion, NavOperation, NavStackEvent, NavStackState};

/// Pila de vistas. Las que se agregan entran por la derecha.
#[derive(IntoElement)]
pub struct NavStack {
    state: Entity<NavStackState>,
    style: StyleRefinement,
}

impl NavStack {
    pub fn new(state: &Entity<NavStackState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }
}

styled!(NavStack);

impl RenderOnce for NavStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        nav_stack::NavStack::new(&self.state)
            .transition(Transition::new(Duration::from_millis(200)))
            .relative()
            .size_full()
            .overflow_hidden()
            .item(|page, _, cx| {
                let background = Theme::read(cx).colors.background;
                let forward = page.operation() != Some(NavOperation::Pop);
                let entering = page.phase() != PresencePhase::Exiting;
                let away = if entering {
                    1. - page.progress()
                } else {
                    page.progress()
                };
                // La vista de arriba cruza todo el ancho; la de abajo acompaña un cuarto.
                let left = match (forward, entering) {
                    (true, true) | (false, false) => away,
                    (true, false) | (false, true) => -0.25 * away,
                };
                page.w_full()
                    .right_auto()
                    .left(relative(left))
                    .bg(background)
                    .into_any_element()
            })
            .refine_style(&self.style)
    }
}
