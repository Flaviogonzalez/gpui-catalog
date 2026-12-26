//! The text style and background of the theme, at the root of each window.
use gpui::{App, Context, Div, IntoElement, Render, Stateful, Styled as _, Window, div};

use super::{super::headless::root::RootPlugin, tokens::Theme};

pub use crate::headless::root::Root;

pub fn init(cx: &mut App) {
    Root::register_plugin(cx, |_, _| ThemeRoot);
}

struct ThemeRoot;

impl Render for ThemeRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl RootPlugin for ThemeRoot {
    fn style(&self, surface: &mut Stateful<Div>, _: &mut Window, cx: &mut App) {
        let theme = Theme::read(cx);
        let style = surface.style();
        style.background = Some(theme.colors.background.into());
        style.text.color = Some(theme.colors.foreground);
        style.text.font_family = Some(theme.typography.sans.clone());
        style.text.font_size = Some(theme.typography.sm.size.into());
        style.text.line_height = Some(theme.typography.sm.line_height.into());
    }

    fn has_open_layers(&self, _: &App) -> bool {
        false
    }
}
