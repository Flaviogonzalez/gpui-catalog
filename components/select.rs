use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Context, ElementId, FocusHandle, MouseButton, Pixels, ScrollHandle, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use super::{
    icon::{Icon, IconName},
    option_list::{SelectOption, option_list, option_row, step},
};
use crate::ui::{
    headless::{
        actions::{SelectDown, SelectUp},
        element_ext::ElementExt as _,
        popup::Popup,
        select,
        styled::StyledExt as _,
    },
    styles::{
        part::styled,
        surface::{field, popup},
        tokens::Theme,
    },
};

type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Lista desplegable. Los estilos se aplican al campo.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    label: SharedString,
    placeholder: SharedString,
    value: Option<SharedString>,
    disabled: bool,
    invalid: bool,
    options: Vec<SelectOption>,
    on_change: Option<Change>,
    style: StyleRefinement,
}

impl Select {
    /// `label` es el nombre del campo para lectores de pantalla.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            placeholder: "Elija una opción".into(),
            value: None,
            disabled: false,
            invalid: false,
            options: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn option(
        mut self,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.options.push(SelectOption {
            value: value.into(),
            label: label.into(),
        });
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

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

styled!(Select);

struct State {
    open: bool,
    active: Option<usize>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    width: Rc<Cell<Pixels>>,
}

impl State {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            active: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            width: Rc::new(Cell::new(px(0.))),
        }
    }

    fn set_open(&mut self, open: bool, selected: Option<usize>, cx: &mut Context<Self>) {
        self.open = open;
        self.activate(selected, cx);
    }

    fn activate(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.active = index;
        if let Some(index) = index {
            self.scroll.scroll_to_item(index);
        }
        cx.notify();
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| State::new(cx));
        let selected = self
            .options
            .iter()
            .position(|option| Some(&option.value) == self.value.as_ref());
        let count = self.options.len();
        let State {
            open,
            active,
            focus,
            scroll,
            width,
        } = state.read(cx);
        let (open, active) = (*open && !self.disabled, *active);
        let (focus, scroll, width) = (focus.clone(), scroll.clone(), width.clone());
        let theme = Theme::read(cx);
        let shown = selected.map(|index| self.options[index].label.clone());

        let choose = {
            let state = state.clone();
            let values: Vec<_> = self.options.iter().map(|o| o.value.clone()).collect();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| state.set_open(false, None, cx));
                if let (Some(handler), Some(value)) = (&self.on_change, values.get(index)) {
                    handler(value, window, cx);
                }
            })
        };

        let trigger = field(theme, focus.is_focused(window), self.invalid, self.disabled)
            .relative()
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
                    .child(shown.clone().unwrap_or(self.placeholder)),
            )
            .child(Icon::new(IconName::ChevronDown).text_color(theme.colors.muted_foreground))
            .on_prepaint({
                let width = width.clone();
                move |bounds, _, _| width.set(bounds.size.width)
            })
            .refine_style(&self.style)
            .when(!self.disabled, |this| {
                let state = state.clone();
                this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    state.update(cx, |state, cx| state.set_open(!open, selected, cx));
                })
            });

        let anchored = Popup::new("popup", trigger).w_full().offset(px(4.)).flip();
        let anchored = if open {
            let state = state.clone();
            let rows = self.options.iter().enumerate().map(|(index, option)| {
                let choose = choose.clone();
                option_row(
                    theme,
                    index,
                    option,
                    active == Some(index),
                    selected == Some(index),
                )
                .on_click(move |_, window, cx| choose(index, window, cx))
                .into_any_element()
            });
            anchored.content(
                popup(theme)
                    .id("select-popup")
                    .min_w(width.get())
                    .max_w(px(420.))
                    .on_mouse_down_out(move |_, _, cx| {
                        state.update(cx, |state, cx| state.set_open(false, None, cx));
                    })
                    .child(option_list(theme, &scroll, rows)),
            )
        } else {
            anchored
        };

        let step_by = move |state: &gpui::Entity<State>, forward: bool, cx: &mut App| {
            state.update(cx, |state, cx| {
                if open {
                    state.activate(step(state.active, count, forward), cx);
                }
            });
        };
        let base = select::Select::new(self.id)
            .open(open)
            .disabled(self.disabled)
            .focus_handle(&focus)
            .accessibility_label(self.label)
            .on_open_change({
                let state = state.clone();
                move |open, _, cx| {
                    state.update(cx, |state, cx| state.set_open(open, selected, cx));
                }
            })
            .on_confirm(move |window, cx| {
                if let Some(index) = active {
                    choose(index, window, cx);
                }
            })
            .w_full()
            .child(anchored);
        div()
            .w_full()
            .on_action({
                let state = state.clone();
                move |_: &SelectUp, _, cx| step_by(&state, false, cx)
            })
            .on_action(move |_: &SelectDown, _, cx| step_by(&state, true, cx))
            .child(match shown {
                Some(shown) => base.accessibility_value(shown),
                None => base,
            })
    }
}
