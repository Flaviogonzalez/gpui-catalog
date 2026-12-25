#![allow(dead_code, unused_imports)]
pub mod components;
pub mod headless;
pub mod styles;
pub mod themes;

/// Llamar una vez al arrancar, antes de abrir ventanas.
pub fn init(cx: &mut gpui::App) {
    headless::focus_trap::init(cx);
    headless::layout_direction::init(cx);
    headless::select::init(cx);
    headless::dialog::init(cx);
    headless::global_state::GlobalState::init(cx);
    headless::input::init(cx);
    headless::color_picker::init(cx);
    headless::combobox::init(cx);
    headless::grid_layout::init(cx);
    headless::popover::init(cx);
    headless::reduce_motion::init(cx);
    headless::root::init(cx);
    headless::text_selection_root::init(cx);
    headless::text::init(cx);
    headless::sheet::init(cx);
    headless::text_input::init(cx);
    headless::time_field::init(cx);
    headless::tree::init(cx);
    themes::light::light().set(cx);
    styles::root::init(cx);
    components::date_picker::init(cx);
    components::toast::init(cx);
}
