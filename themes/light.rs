// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
use gpui::{Hsla, hsla, rgba};

use super::super::styles::tokens::{ColorTokens, Theme};

/// Paleta clara por defecto.
pub fn light() -> Theme {
    Theme::new(ColorTokens {
        background: hsla(0., 0., 1., 1.),
        foreground: hsla(0., 0., 0.039, 1.),
        surface: hsla(0., 0., 1., 1.),
        surface_foreground: hsla(0., 0., 0.039, 1.),
        primary: hsla(0., 0., 0.09, 1.),
        primary_foreground: hsla(0., 0., 0.98, 1.),
        secondary: hsla(0., 0., 0.898, 1.),
        secondary_foreground: hsla(0., 0., 0.09, 1.),
        muted: hsla(0., 0., 0.961, 1.),
        muted_foreground: hsla(0., 0., 0.451, 1.),
        accent: hsla(0., 0., 0.961, 1.),
        accent_foreground: hsla(0., 0., 0.09, 1.),
        destructive: hsla(0., 0.842, 0.602, 1.),
        destructive_foreground: hsla(0., 0., 0.98, 1.),
        border: hsla(0., 0., 0.898, 1.),
        input: hsla(0., 0., 0.898, 1.),
        ring: hsla(0., 0., 0.639, 1.),
        selection: Hsla::from(rgba(0x55a0fc4d)),
    })
}
