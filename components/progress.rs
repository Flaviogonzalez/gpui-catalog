use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, ElementId, SharedString, StyleRefinement, Window,
    prelude::*, px, relative,
};

use crate::ui::{
    headless::{
        motion::{Transition, transition},
        progress::{self, ProgressIndicator, ProgressTrack},
        styled::StyledExt as _,
    },
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

/// Barra de progreso, de 0 a 100. Sin valor, muestra una espera sin final conocido.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    label: SharedString,
    value: Option<f32>,
    style: StyleRefinement,
}

impl Progress {
    /// `label` es el nombre para lectores de pantalla.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(0., 100.));
        self
    }
}

styled!(Progress);

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = transition(
            (self.id.clone(), "value"),
            self.value.unwrap_or_default(),
            Transition::new(Duration::from_millis(200)),
            window,
            cx,
        );
        let theme = Theme::read(cx);
        let indicator = ProgressIndicator::new()
            .h_full()
            .rounded(theme.radius.full)
            .bg_primary(cx);
        let base = progress::Progress::new(self.id).accessibility_label(self.label);
        let base = match self.value {
            Some(value) => base.value(value),
            None => base.indeterminate(true),
        };
        let track = ProgressTrack::new()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(theme.radius.full)
            .bg_secondary(cx);
        base.w_full()
            .h(px(8.))
            .child(match self.value {
                Some(_) => track.child(indicator.w(relative(shown / 100.))),
                None => track.child(
                    gpui::div()
                        .absolute()
                        .h_full()
                        .w(relative(0.4))
                        .child(indicator)
                        .with_animation(
                            "wait",
                            Animation::new(Duration::from_millis(1200)).repeat(),
                            |this, delta| this.left(relative(delta * 1.4 - 0.4)),
                        ),
                ),
            })
            .refine_style(&self.style)
    }
}
