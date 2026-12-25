//! El tema de la aplicación. Los tokens están definidos en `headless`, que también los usa.
use gpui::{App, Hsla};

use crate::ui::headless::theme;

pub use crate::ui::headless::{
    theme::ThemeAppearance,
    theme_tokens::{
        ColorTokens, RadiusTokens, SemanticThemeTokens as Theme, ShadowTokens, SpacingTokens,
        TextStyleToken, TypographyTokens,
    },
};

impl Theme {
    /// Un tema con esta paleta y las demás escalas por defecto.
    pub fn new(colors: ColorTokens) -> Self {
        Self {
            colors,
            shadow: ShadowTokens::elevations(gpui::black().opacity(0.12)),
            ..Self::default()
        }
    }

    pub fn read(cx: &App) -> &Self {
        &cx.global::<theme::Theme>().tokens
    }

    /// Pone el tema y vuelve a dibujar las ventanas abiertas.
    pub fn set(self, cx: &mut App) {
        let theme = theme::Theme::global_mut(cx);
        theme.appearance = if is_dark(self.colors.background) {
            ThemeAppearance::Dark
        } else {
            ThemeAppearance::Light
        };
        theme.tokens = self;
        cx.refresh_windows();
    }
}

fn is_dark(color: Hsla) -> bool {
    color.l < 0.5
}
