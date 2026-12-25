use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Context, ElementId, Entity, FocusHandle, Focusable as _, MouseButton, Pixels,
    ScrollHandle, SharedString, StyleRefinement, Subscription, Window, div, prelude::*, px,
};

use super::{
    icon::{Icon, IconName},
    option_list::{SelectOption, option_list, option_row, step},
};
use crate::ui::{
    headless::{
        actions::{SelectDown, SelectUp},
        combobox,
        element_ext::ElementExt as _,
        popup::Popup,
        styled::StyledExt as _,
        text_input::{InputEvent, TextInput, TextInputColors},
    },
    styles::{
        part::styled,
        surface::{field, popup},
        tokens::Theme,
    },
};

type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Lista desplegable con búsqueda. Los estilos se aplican al campo.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    label: SharedString,
    placeholder: SharedString,
    search_placeholder: SharedString,
    empty: SharedString,
    value: Option<SharedString>,
    disabled: bool,
    invalid: bool,
    options: Vec<SelectOption>,
    on_change: Option<Change>,
    style: StyleRefinement,
}

impl Combobox {
    /// `label` es el nombre del campo para lectores de pantalla.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            placeholder: "Elija una opción".into(),
            search_placeholder: "Buscar".into(),
            empty: "Sin resultados".into(),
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

    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// El texto cuando la búsqueda no encuentra nada.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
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

styled!(Combobox);

struct State {
    open: bool,
    active: Option<usize>,
    focus: FocusHandle,
    search: Entity<TextInput>,
    scroll: ScrollHandle,
    width: Rc<Cell<Pixels>>,
    /// Las opciones que se ven, en orden. Se actualizan al dibujar.
    shown: Vec<SharedString>,
    on_change: Option<Change>,
    _search: Subscription,
}

impl State {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(TextInput::new);
        Self {
            open: false,
            active: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            width: Rc::new(Cell::new(px(0.))),
            shown: Vec::new(),
            on_change: None,
            _search: cx.subscribe_in(&search, window, |this, _, event, window, cx| match event {
                InputEvent::Change => this.activate(Some(0), cx),
                InputEvent::Enter => {
                    if let Some(index) = this.active {
                        this.choose(index, window, cx);
                    }
                }
            }),
            search,
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        self.search
            .update(cx, |search, cx| search.set_value("", window, cx));
        self.activate(None, cx);
        if open {
            self.search.focus_handle(cx).focus(window, cx);
        } else {
            self.focus.focus(window, cx);
        }
    }

    fn activate(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.active = index;
        if let Some(index) = index {
            self.scroll.scroll_to_item(index);
        }
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.shown.get(index).cloned() else {
            return;
        };
        self.set_open(false, window, cx);
        if let Some(handler) = self.on_change.clone() {
            window.defer(cx, move |window, cx| handler(&value, window, cx));
        }
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, State::new);
        let query = state.read(cx).search.read(cx).value().to_lowercase();
        let options: Vec<_> = self
            .options
            .iter()
            .filter(|option| option.label.to_lowercase().contains(query.trim()))
            .collect();
        let selected = self
            .options
            .iter()
            .find(|option| Some(&option.value) == self.value.as_ref())
            .map(|option| option.label.clone());
        let colors = Theme::read(cx).colors;
        state.update(cx, |state, cx| {
            state.shown = options.iter().map(|option| option.value.clone()).collect();
            state.on_change = self.on_change;
            state.search.update(cx, |search, _| {
                search.set_placeholder(self.search_placeholder);
                search.set_colors(TextInputColors {
                    placeholder: colors.muted_foreground,
                    selection: colors.selection,
                });
            });
        });
        let State {
            open,
            active,
            focus,
            search,
            scroll,
            width,
            ..
        } = state.read(cx);
        let (open, active) = (*open && !self.disabled, *active);
        let (focus, search) = (focus.clone(), search.clone());
        let (scroll, width) = (scroll.clone(), width.clone());
        let theme = Theme::read(cx);

        let focused = open || focus.is_focused(window);
        let trigger = field(theme, focused, self.invalid, self.disabled)
            .relative()
            .justify_between()
            .gap_2()
            .when(!self.disabled, |this| this.cursor_pointer())
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(selected.is_none(), |this| {
                        this.text_color(colors.muted_foreground)
                    })
                    .child(selected.clone().unwrap_or(self.placeholder)),
            )
            .child(Icon::new(IconName::ChevronsUpDown).text_color(colors.muted_foreground))
            .on_prepaint({
                let width = width.clone();
                move |bounds, _, _| width.set(bounds.size.width)
            })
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
            let rows = options.iter().enumerate().map(|(index, option)| {
                let state = state.clone();
                option_row(
                    theme,
                    index,
                    option,
                    active == Some(index),
                    self.value.as_ref() == Some(&option.value),
                )
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.choose(index, window, cx));
                })
                .into_any_element()
            });
            let state = state.clone();
            anchored.content(
                popup(theme)
                    .id("combobox-popup")
                    .min_w(width.get())
                    .max_w(px(420.))
                    .on_mouse_down_out(move |_, window, cx| {
                        state.update(cx, |state, cx| state.set_open(false, window, cx));
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .h(px(36.))
                            .px_3()
                            .border_b_1()
                            .border_color(colors.border)
                            .child(Icon::new(IconName::Search).text_color(colors.muted_foreground))
                            .child(search),
                    )
                    .child(if options.is_empty() {
                        div()
                            .p_4()
                            .text_center()
                            .text_color(colors.muted_foreground)
                            .child(self.empty)
                            .into_any_element()
                    } else {
                        option_list(theme, &scroll, rows).into_any_element()
                    }),
            )
        } else {
            anchored
        };

        let step_by = |state: &Entity<State>, forward: bool, cx: &mut App| {
            state.update(cx, |state, cx| {
                if state.open {
                    let next = step(state.active, state.shown.len(), forward);
                    state.activate(next, cx);
                }
            });
        };
        let base = combobox::Combobox::new(self.id)
            .open(open)
            .disabled(self.disabled)
            .focus_handle(&focus)
            .accessibility_label(self.label)
            .on_open_change({
                let state = state.clone();
                move |open, window, cx| {
                    state.update(cx, |state, cx| state.set_open(open, window, cx));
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
            .child(match selected {
                Some(selected) => base.accessibility_value(selected),
                None => base,
            })
    }
}
