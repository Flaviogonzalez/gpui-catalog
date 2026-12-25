use gpui::{AnyView, App, Context, SharedString, Window, prelude::*};

use crate::ui::{
    headless::tooltip,
    styles::{surface::popup, tokens::Theme},
};

struct Tooltip(SharedString);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::read(cx);
        tooltip::Tooltip::new("tooltip")
            .font_family(theme.typography.sans.clone())
            .text_size(theme.typography.xs.size)
            .line_height(theme.typography.xs.line_height)
            .child(
                popup(theme)
                    .px_2()
                    .py_1()
                    .bg(theme.colors.foreground)
                    .border_color(theme.colors.foreground)
                    .text_color(theme.colors.background)
                    .child(self.0.clone()),
            )
    }
}

/// Para `.tooltip(tooltip("Guardar"))`, en cualquier elemento con `id`.
pub fn tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Tooltip(text.clone())).into()
}
