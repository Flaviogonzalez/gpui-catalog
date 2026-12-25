use gpui::{
    App, Context, ElementId, Entity, FocusHandle, KeyBinding, MouseButton, SharedString,
    StyleRefinement, Subscription, Window, div, prelude::*, px,
};

use super::{
    calendar::{Calendar, CalendarEvent, CalendarState, Date},
    icon::{Icon, IconName},
};
use crate::ui::{
    headless::{
        actions::{Cancel, Confirm},
        date_picker,
        popup::Popup,
        styled::StyledExt as _,
    },
    styles::{
        part::styled,
        surface::{field, popup},
        tokens::Theme,
    },
};

const CLOSED: &str = "DatePicker";
const OPEN: &str = "DatePickerOpen";

/// Abierto, Enter y las flechas son del calendario.
pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", Confirm { secondary: false }, Some(CLOSED)),
        KeyBinding::new("space", Confirm { secondary: false }, Some(CLOSED)),
        KeyBinding::new("down", Confirm { secondary: false }, Some(CLOSED)),
        KeyBinding::new("escape", Cancel, Some(OPEN)),
    ]);
}

/// Campo que abre un calendario. Los estilos se aplican al campo.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    state: Entity<CalendarState>,
    label: Option<SharedString>,
    placeholder: SharedString,
    format: SharedString,
    months: usize,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl DatePicker {
    pub fn new(id: impl Into<ElementId>, state: &Entity<CalendarState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: None,
            placeholder: "Elija una fecha".into(),
            format: "%d/%m/%Y".into(),
            months: 1,
            disabled: false,
            invalid: false,
            style: StyleRefinement::default(),
        }
    }

    /// Nombre para lectores de pantalla. Por defecto, el texto que se ve sin fecha.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// En la notación de `strftime`.
    pub fn format(mut self, format: impl Into<SharedString>) -> Self {
        self.format = format.into();
        self
    }

    pub fn months(mut self, months: usize) -> Self {
        self.months = months;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

styled!(DatePicker);

struct State {
    open: bool,
    calendar: Entity<CalendarState>,
    focus: FocusHandle,
    _selected: Subscription,
}

impl State {
    fn new(calendar: Entity<CalendarState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            focus: cx.focus_handle(),
            _selected: cx.subscribe_in(&calendar, window, |this, _, event, window, cx| {
                let CalendarEvent::Selected(date) = event;
                if date.is_complete() {
                    this.set_open(false, window, cx);
                }
            }),
            calendar,
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        if open {
            let focus = self.calendar.read(cx).focus_handle.clone();
            focus.focus(window, cx);
        } else {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let calendar = self.state.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            State::new(calendar, window, cx)
        });
        let State { open, focus, .. } = state.read(cx);
        let (open, focus) = (*open && !self.disabled, focus.clone());
        let theme = Theme::read(cx);
        let date = self.state.read(cx).date();
        let shown = match date {
            Date::Range(Some(_), None) => date.format(&self.format),
            _ => date.format(&self.format).filter(|_| date.is_some()),
        };

        let label = self.label.unwrap_or_else(|| self.placeholder.clone());
        let name = match &shown {
            Some(date) => format!("{label}, {date}").into(),
            None => label,
        };
        let focused = open || focus.is_focused(window);
        let trigger = field(theme, focused, self.invalid, self.disabled)
            .justify_between()
            .gap_2()
            .when(!self.disabled, |this| this.cursor_pointer())
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(shown.is_none(), |this| {
                        this.text_color(theme.colors.muted_foreground)
                    })
                    .child(shown.unwrap_or(self.placeholder)),
            )
            .child(Icon::new(IconName::Calendar).text_color(theme.colors.muted_foreground))
            .refine_style(&self.style)
            .when(!self.disabled, |this| {
                let state = state.clone();
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.prevent_default();
                    state.update(cx, |state, cx| state.set_open(!open, window, cx));
                })
            });
        let anchored = Popup::new("popup", trigger).w_full().offset(px(4.)).flip();
        let anchored = if open {
            let state = state.clone();
            anchored.content(
                popup(theme)
                    .id("date-popup")
                    .p_3()
                    .on_mouse_down_out(move |_, window, cx| {
                        state.update(cx, |state, cx| state.set_open(false, window, cx));
                    })
                    .child(Calendar::new("calendar", &self.state).months(self.months)),
            )
        } else {
            anchored
        };
        date_picker::DatePicker::new(self.id, &focus)
            .open(open)
            .aria_label(name)
            .disabled(self.disabled)
            .key_context(if open { OPEN } else { CLOSED })
            .on_open_change(move |open, window, cx| {
                state.update(cx, |state, cx| state.set_open(open, window, cx));
            })
            .w_full()
            .child(anchored)
    }
}
