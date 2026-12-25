// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
use gpui::{Hsla, hsla, rgba};

use crate::ui::styles::tokens::{ColorTokens, Theme};

/// Paleta oscura por defecto.
pub fn dark() -> Theme {
    Theme::new(ColorTokens {
        background: hsla(0., 0., 0.039, 1.),
        foreground: hsla(0., 0., 0.98, 1.),
        surface: hsla(0., 0., 0.039, 1.),
        surface_foreground: hsla(0., 0., 0.98, 1.),
        primary: hsla(0., 0., 0.98, 1.),
        primary_foreground: hsla(0., 0., 0.09, 1.),
        secondary: hsla(0., 0., 0.149, 1.),
        secondary_foreground: hsla(0., 0., 0.98, 1.),
        muted: hsla(0., 0., 0.149, 1.),
        muted_foreground: hsla(0., 0., 0.639, 1.),
        accent: hsla(0., 0., 0.149, 1.),
        accent_foreground: hsla(0., 0., 0.98, 1.),
        destructive: hsla(0., 0.906, 0.708, 1.),
        destructive_foreground: hsla(0., 0.722, 0.506, 1.),
        success: hsla(0.394, 0.692, 0.58, 1.),
        success_foreground: hsla(0.395, 0.762, 0.363, 1.),
        warning: hsla(0.133, 0.958, 0.531, 1.),
        warning_foreground: hsla(0.113, 0.961, 0.404, 1.),
        info: hsla(0.522, 0.857, 0.533, 1.),
        info_foreground: hsla(0.532, 0.914, 0.365, 1.),
        border: hsla(0., 0., 0.149, 1.),
        input: hsla(0., 0., 47. / 255., 1.),
        ring: hsla(0., 0., 0.451, 1.),
        selection: Hsla::from(rgba(0x1d4ed84d)),
    })
}
