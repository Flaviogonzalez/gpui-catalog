//! Los colores del tema como métodos de estilo: `.bg_primary(cx)`, `.text_primary(cx)` y
//! `.border_primary(cx)`.
use gpui::{App, Styled};

use super::tokens::Theme;

macro_rules! colors {
    ($($token:ident, $bg:ident, $text:ident, $border:ident;)+) => {
        pub trait ColorStyled: Styled + Sized {
            $(
                fn $bg(self, cx: &App) -> Self {
                    self.bg(Theme::read(cx).colors.$token)
                }
                fn $text(self, cx: &App) -> Self {
                    self.text_color(Theme::read(cx).colors.$token)
                }
                fn $border(self, cx: &App) -> Self {
                    self.border_color(Theme::read(cx).colors.$token)
                }
            )+
        }
    };
}

impl<E: Styled> ColorStyled for E {}

colors! {
    background, bg_background, text_background, border_background;
    foreground, bg_foreground, text_foreground, border_foreground;
    surface, bg_surface, text_surface, border_surface;
    surface_foreground, bg_surface_foreground, text_surface_foreground, border_surface_foreground;
    primary, bg_primary, text_primary, border_primary;
    primary_foreground, bg_primary_foreground, text_primary_foreground, border_primary_foreground;
    secondary, bg_secondary, text_secondary, border_secondary;
    secondary_foreground, bg_secondary_foreground, text_secondary_foreground, border_secondary_foreground;
    muted, bg_muted, text_muted, border_muted;
    muted_foreground, bg_muted_foreground, text_muted_foreground, border_muted_foreground;
    accent, bg_accent, text_accent, border_accent;
    accent_foreground, bg_accent_foreground, text_accent_foreground, border_accent_foreground;
    destructive, bg_destructive, text_destructive, border_destructive;
    destructive_foreground, bg_destructive_foreground, text_destructive_foreground, border_destructive_foreground;
    success, bg_success, text_success, border_success;
    success_foreground, bg_success_foreground, text_success_foreground, border_success_foreground;
    warning, bg_warning, text_warning, border_warning;
    warning_foreground, bg_warning_foreground, text_warning_foreground, border_warning_foreground;
    info, bg_info, text_info, border_info;
    info_foreground, bg_info_foreground, text_info_foreground, border_info_foreground;
    border, bg_border, text_border, border_border;
    input, bg_input, text_input, border_input;
    ring, bg_ring, text_ring, border_ring;
    selection, bg_selection, text_selection, border_selection;
}
