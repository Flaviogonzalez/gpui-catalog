/// Initializes the installed items. Call it before opening windows.
pub fn init(cx: &mut gpui::App) {
    crate::headless::focus_trap::init(cx);
    crate::headless::layout_direction::init(cx);
    crate::headless::select::init(cx);
    crate::headless::dialog::init(cx);
    crate::headless::global_state::GlobalState::init(cx);
    crate::headless::input::init(cx);
    crate::headless::color_picker::init(cx);
    crate::headless::combobox::init(cx);
    crate::headless::grid_layout::init(cx);
    crate::headless::popover::init(cx);
    crate::headless::reduce_motion::init(cx);
    crate::headless::root::init(cx);
    crate::headless::text_selection_root::init(cx);
    crate::headless::text::init(cx);
    crate::headless::sheet::init(cx);
    crate::headless::text_input::init(cx);
    crate::headless::time_field::init(cx);
    crate::headless::tree::init(cx);
    crate::themes::light::light().set(cx);
    crate::styles::root::init(cx);
    crate::components::date_picker::init(cx);
    crate::components::toast::init(cx);
}
