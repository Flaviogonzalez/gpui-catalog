use gpui::{
    App, ElementId, Entity, Focusable as _, Hsla, MouseButton, Rgba, SharedString, StyleRefinement,
    Window, div, hsla, prelude::*, px,
};

use super::slider::Slider;
use crate::ui::{
    headless::{
        color_picker::{self, ColorSwatch},
        input::Input,
        popup::Popup,
        styled::StyledExt as _,
    },
    styles::{
        part::styled,
        surface::{field, popup},
        tokens::Theme,
    },
};

pub use crate::ui::headless::color_picker::{ColorPickerEvent, ColorPickerState};

/// Campo para elegir un color: muestras, matiz, saturación, luz, opacidad y hexadecimal.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    state: Entity<ColorPickerState>,
    label: SharedString,
    placeholder: SharedString,
    swatches: Vec<Hsla>,
    disabled: bool,
    style: StyleRefinement,
}

impl ColorPicker {
    /// `label` es el nombre del campo para lectores de pantalla.
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<ColorPickerState>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: label.into(),
            placeholder: "Elija un color".into(),
            swatches: (0..8)
                .map(|step| hsla(step as f32 / 8., 0.75, 0.55, 1.))
                .collect(),
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn swatches(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.swatches = colors.into_iter().collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

styled!(ColorPicker);

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.state
            .update(cx, |state, cx| state.sync_pending_value(window, cx));
        let focus = self.state.focus_handle(cx);
        let state = self.state.read(cx);
        let open = state.is_open() && !self.disabled;
        let value = state.value();
        let hex_input = state.hex_input().clone();
        let sliders = state.sliders();
        let channels = [
            ("Matiz", sliders.hue().clone()),
            ("Saturación", sliders.saturation().clone()),
            ("Luz", sliders.lightness().clone()),
            ("Opacidad", sliders.alpha().clone()),
        ];
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let set_open = {
            let state = self.state.clone();
            move |open: bool, cx: &mut App| {
                state.update(cx, |state, cx| state.set_open(open, cx));
            }
        };

        let trigger = field(theme, focus.is_focused(window), false, self.disabled)
            .gap_2()
            .when(!self.disabled, |this| this.cursor_pointer())
            .child(
                div()
                    .size(px(18.))
                    .flex_none()
                    .rounded(theme.radius.sm)
                    .border_1()
                    .border_color(colors.border)
                    .when_some(value, |this, value| this.bg(value)),
            )
            .child(match value {
                Some(value) => div().child(hex(value)),
                None => div()
                    .text_color(colors.muted_foreground)
                    .child(self.placeholder),
            })
            .refine_style(&self.style)
            .when(!self.disabled, |this| {
                let set_open = set_open.clone();
                this.on_mouse_down(MouseButton::Left, move |_, _, cx| set_open(!open, cx))
            });

        let anchored = Popup::new("popup", trigger).w_full().offset(px(4.)).flip();
        let anchored = if open {
            let swatches = self.swatches.into_iter().enumerate().map(|(index, color)| {
                let state = self.state.clone();
                ColorSwatch::new(index, color)
                    .selected(value == Some(color))
                    .accessibility_label(hex(color))
                    .size(px(24.))
                    .rounded(theme.radius.sm)
                    .border_2()
                    .border_color(if value == Some(color) {
                        colors.foreground
                    } else {
                        gpui::transparent_black()
                    })
                    .bg(color)
                    .cursor_pointer()
                    .on_click(move |color, _, window, cx| {
                        state.update(cx, |state, cx| state.update_color(color, window, cx));
                    })
            });
            let set_open = set_open.clone();
            anchored.content(
                popup(theme)
                    .id("color-popup")
                    .w(px(280.))
                    .p_4()
                    .gap_3()
                    .on_mouse_down_out(move |_, _, cx| set_open(false, cx))
                    .child(div().flex().justify_between().children(swatches))
                    .children(channels.map(|(label, slider)| {
                        div()
                            .flex()
                            .flex_col()
                            .text_size(theme.typography.xs.size)
                            .child(label)
                            .child(Slider::new(&slider, label))
                    }))
                    .child({
                        let focused = hex_input.focus_handle(cx).is_focused(window);
                        field(theme, focused, false, false).child(Input::new(&hex_input))
                    }),
            )
        } else {
            anchored
        };
        color_picker::ColorPicker::new(self.id)
            .open(open)
            .disabled(self.disabled)
            .track_focus(&focus)
            .accessibility_label(self.label)
            .on_open_change(move |open, _, cx| set_open(open, cx))
            .w_full()
            .child(anchored)
    }
}

/// `#rrggbb`, o `#rrggbbaa` si no es opaco.
fn hex(color: Hsla) -> SharedString {
    let color: Rgba = color.into();
    let byte = |channel: f32| (channel * 255.).round() as u8;
    let (r, g, b, a) = (byte(color.r), byte(color.g), byte(color.b), byte(color.a));
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}").into()
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}").into()
    }
}

#[cfg(test)]
mod tests {
    use super::hex;

    #[test]
    fn writes_alpha_only_when_translucent() {
        assert_eq!(hex(gpui::red()), "#ff0000");
        assert_eq!(hex(gpui::black().opacity(0.5)), "#00000080");
    }
}
