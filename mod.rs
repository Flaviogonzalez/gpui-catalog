#![allow(dead_code, unused_imports)]
pub mod components;
pub mod headless;
pub mod styles;
pub mod themes;

/// Llamar una vez al arrancar, antes de abrir ventanas.
pub fn init(cx: &mut gpui::App) {
    headless::focus::init(cx);
    headless::dialog::init(cx);
    headless::input::init(cx);
    styles::root::init(cx);
    themes::light::light().set(cx);
}
