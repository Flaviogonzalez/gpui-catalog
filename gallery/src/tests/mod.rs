//! El comportamiento de cada componente, con teclado y mouse simulados.
mod colors;
mod data;
mod fields;
mod input_dialog;
mod lists;
mod names;
mod overlays;
mod smoke;
mod toggles;

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, App, Context, Entity, KeyUpEvent, Keystroke, Modifiers, Pixels, Point, Render,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};

use crate::styles::root::Root;

type Draw = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Una ventana que dibuja lo que cada test le pasa.
pub struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

/// Lo que los controles avisan, en orden.
#[derive(Clone, Default)]
pub struct Log(Rc<RefCell<Vec<String>>>);

impl Log {
    pub fn push(&self, entry: impl std::fmt::Display) {
        self.0.borrow_mut().push(entry.to_string());
    }

    pub fn take(&self) -> Vec<String> {
        self.0.take()
    }
}

/// Abre una ventana. `build` crea los estados y devuelve cómo dibujarlos.
pub fn stage<D>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut App) -> D,
) -> &mut VisualTestContext
where
    D: Fn(&mut Window, &mut App) -> AnyElement + 'static,
{
    cx.update(crate::registry::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let draw = build(window, cx);
        let view = cx.new(|_| Stage(Box::new(draw)));
        Root::new(view, window, cx)
    });
    cx.update(|window, _| window.activate_window());
    settle(cx);
    cx
}

/// Deja terminar tareas y animaciones.
pub fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(250));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
}

/// Marca un elemento para encontrarlo con [`center`].
pub fn mark(name: &'static str, element: impl IntoElement) -> impl IntoElement {
    div().debug_selector(move || name.into()).child(element)
}

pub fn center(name: &'static str, cx: &mut VisualTestContext) -> Point<Pixels> {
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("{name} no está a la vista"))
        .center()
}

pub fn click(name: &'static str, cx: &mut VisualTestContext) {
    let at = center(name, cx);
    click_at(at, cx);
}

pub fn click_at(at: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

/// Un punto vacío, lejos de los controles.
pub fn click_outside(cx: &mut VisualTestContext) {
    let at = cx.update(|window, _| {
        let size = window.viewport_size();
        point(size.width - px(4.), size.height - px(4.))
    });
    click_at(at, cx);
}

/// Aprieta y suelta: los controles se activan al soltar la tecla.
pub fn press(keys: &'static str, cx: &mut VisualTestContext) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
    }
    settle(cx);
}

/// Un valor que los controles leen y escriben.
pub fn cell<T: Clone + 'static>(value: T, cx: &mut App) -> Entity<T> {
    cx.new(|_| value)
}

pub fn set<T: 'static>(cell: &Entity<T>, value: T, cx: &mut App) {
    cell.update(cx, |cell, cx| {
        *cell = value;
        cx.notify();
    });
    cx.refresh_windows();
}
