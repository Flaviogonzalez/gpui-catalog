use gpui::{
    App, Axis, DefiniteLength, Entity, SharedString, StyleRefinement, Window, div, prelude::*, px,
    relative,
};

use crate::ui::{
    headless::{
        slider::{self, SliderIndicator, SliderThumb, SliderTrack},
        styled::StyledExt as _,
    },
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

pub use crate::ui::headless::slider::{SliderEvent, SliderState, SliderValue};

/// Deslizador. El rango, el paso y el valor van en el estado.
#[derive(IntoElement)]
pub struct Slider {
    state: Entity<SliderState>,
    label: SharedString,
    axis: Axis,
    disabled: bool,
    style: StyleRefinement,
}

impl Slider {
    /// `label` es el nombre del deslizador para lectores de pantalla.
    pub fn new(state: &Entity<SliderState>, label: impl Into<SharedString>) -> Self {
        Self {
            state: state.clone(),
            label: label.into(),
            axis: Axis::Horizontal,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

styled!(Slider);

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window
            .use_keyed_state(("slider-focus", self.state.entity_id()), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let focused = focus.is_focused(window);
        let (range, is_range) = {
            let state = self.state.read(cx);
            (state.percentage(), state.value().is_range())
        };
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let horizontal = self.axis == Axis::Horizontal;
        let thumb = |at: f32, start: bool| {
            let at: DefiniteLength = relative(at);
            SliderThumb::new(&self.state)
                .axis(self.axis)
                .start(start)
                .disabled(self.disabled)
                .absolute()
                .map(|this| {
                    if horizontal {
                        this.left(at).ml(px(-8.)).top(px(-5.))
                    } else {
                        this.bottom(at).mb(px(-8.)).left(px(-5.))
                    }
                })
                .size(px(16.))
                .rounded(theme.radius.full)
                .border_2()
                .border_color(if focused && !start {
                    colors.ring
                } else {
                    colors.primary
                })
                .bg_background(cx)
        };
        slider::Slider::new(&self.state)
            .axis(self.axis)
            .disabled(self.disabled)
            .accessibility_label(self.label)
            .track_focus(&focus.tab_stop(!self.disabled))
            .flex()
            .items_center()
            .justify_center()
            .when(horizontal, |this| this.w_full())
            .when(!horizontal, |this| this.h(px(140.)))
            .when(self.disabled, |this| this.opacity(0.5))
            .child(
                SliderTrack::new(&self.state)
                    .axis(self.axis)
                    .disabled(self.disabled)
                    .flex()
                    .items_center()
                    .justify_center()
                    .map(|this| {
                        if horizontal {
                            this.w_full().h(px(24.))
                        } else {
                            this.h_full().w(px(24.))
                        }
                    })
                    .child(
                        SliderIndicator::new(&self.state)
                            .relative()
                            .map(|this| {
                                if horizontal {
                                    this.w_full().h(px(6.))
                                } else {
                                    this.h_full().w(px(6.))
                                }
                            })
                            .rounded(theme.radius.full)
                            .bg_secondary(cx)
                            .child(
                                div()
                                    .absolute()
                                    .rounded(theme.radius.full)
                                    .bg_primary(cx)
                                    .map(|this| {
                                        let (from, to) =
                                            (relative(range.start), relative(1. - range.end));
                                        if horizontal {
                                            this.h_full().left(from).right(to)
                                        } else {
                                            this.w_full().bottom(from).top(to)
                                        }
                                    }),
                            )
                            .when(is_range, |this| this.child(thumb(range.start, true)))
                            .child(thumb(range.end, false)),
                    ),
            )
            .refine_style(&self.style)
    }
}
