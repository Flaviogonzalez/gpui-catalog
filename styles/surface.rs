//! Superficies que comparten varios componentes.
use gpui::{Div, div, prelude::*, px};

use super::tokens::Theme;

/// El marco de un campo: borde, alto y estados de foco, error y deshabilitado.
pub fn field(theme: &Theme, focused: bool, invalid: bool, disabled: bool) -> Div {
    let border = if invalid {
        theme.colors.destructive
    } else if focused {
        theme.colors.ring
    } else {
        theme.colors.input
    };
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(36.))
        .px_3()
        .rounded(theme.radius.md)
        .border_1()
        .border_color(border)
        .bg(theme.colors.background)
        .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
}

/// La superficie de lo que flota: listas, tarjetas y selectores.
pub fn popup(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(theme.radius.md)
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.surface)
        .text_color(theme.colors.surface_foreground)
        .shadow(theme.shadow.md.clone())
}
