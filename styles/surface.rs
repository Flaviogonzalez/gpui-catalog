//! Superficies que comparten varios componentes.
use gpui::{App, Div, div, prelude::*, px};

use super::{colors::ColorStyled as _, tokens::Theme};

/// El marco de un campo: borde, alto y estados de foco, error y deshabilitado.
pub fn field(cx: &App, focused: bool, invalid: bool, disabled: bool) -> Div {
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(36.))
        .px_3()
        .rounded(Theme::read(cx).radius.md)
        .border_1()
        .border_input(cx)
        .when(focused, |this| this.border_ring(cx))
        .when(invalid, |this| this.border_destructive(cx))
        .bg_background(cx)
        .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
}

/// La superficie de lo que flota: listas, tarjetas y selectores.
pub fn popup(cx: &App) -> Div {
    let theme = Theme::read(cx);
    div()
        .flex()
        .flex_col()
        .rounded(theme.radius.md)
        .border_1()
        .border_border(cx)
        .bg_surface(cx)
        .text_surface_foreground(cx)
        .shadow(theme.shadow.md.clone())
}
