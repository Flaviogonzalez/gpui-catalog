//! The theme of the application. The tokens are defined in `headless`, which also uses them.
use gpui::{App, Hsla};

use crate::headless::theme;

pub use crate::headless::{
    theme::ThemeAppearance,
    theme_tokens::{
        ColorTokens, RadiusTokens, SemanticThemeTokens as Theme, ShadowTokens, SpacingTokens,
        TextStyleToken, TypographyTokens,
    },
};

impl Theme {
    /// A theme with this palette and the default values for the other scales.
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

    /// Sets the theme and redraws the open windows.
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
