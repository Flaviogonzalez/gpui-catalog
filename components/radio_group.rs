use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, SharedString, StyleRefinement, Window, div, prelude::*, px,
};

use crate::ui::{
    headless::{radio::Radio, radio_group, styled::StyledExt as _},
    styles::{
        colors::ColorStyled as _,
        part::{styled, text_of},
        tokens::Theme,
    },
};

type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Opciones excluyentes. Las flechas pasan de una a otra.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    axis: Axis,
    value: Option<SharedString>,
    disabled: bool,
    options: Vec<(SharedString, AnyElement)>,
    on_change: Option<Change>,
    style: StyleRefinement,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            value: None,
            disabled: false,
            options: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn option(mut self, value: impl Into<SharedString>, label: impl IntoElement) -> Self {
        self.options.push((value.into(), label.into_any_element()));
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

styled!(RadioGroup);

impl RenderOnce for RadioGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let count = self.options.len();
        radio_group::RadioGroup::new(self.id)
            .axis(self.axis)
            .flex()
            .gap_2()
            .when(self.axis == Axis::Vertical, |this| this.flex_col())
            .children(
                self.options
                    .into_iter()
                    .enumerate()
                    .map(|(index, (value, mut label))| {
                        let name = text_of(std::slice::from_mut(&mut label));
                        let checked = self.value.as_ref() == Some(&value);
                        let radio = Radio::new(value.clone())
                            .checked(checked)
                            .disabled(self.disabled)
                            .set_position(index + 1, count)
                            .when_some(name, |this, name| this.accessibility_label(name))
                            .flex()
                            .items_center()
                            .gap_2()
                            .p(px(2.))
                            .border_1()
                            .border_color(gpui::transparent_black())
                            .rounded(theme.radius.md)
                            .cursor_pointer()
                            .focus_visible(|style| style.border_ring(cx))
                            .styles(|styles| {
                                styles.disabled(|style| style.opacity(0.5).cursor_not_allowed())
                            })
                            .child(
                                div()
                                    .size(px(16.))
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme.radius.full)
                                    .border_1()
                                    .border_color(if checked {
                                        colors.primary
                                    } else {
                                        colors.muted_foreground
                                    })
                                    .when(checked, |this| {
                                        this.child(
                                            div()
                                                .size(px(8.))
                                                .rounded(theme.radius.full)
                                                .bg_primary(cx),
                                        )
                                    }),
                            )
                            .child(label);
                        match self.on_change.clone() {
                            Some(handler) => {
                                radio.on_change(move |_, _, window, cx| handler(&value, window, cx))
                            }
                            None => radio,
                        }
                    }),
            )
            .refine_style(&self.style)
    }
}
