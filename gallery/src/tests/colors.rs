//! Los colores del tema y de la paleta en la cadena de estilos.
use gpui::{StyleRefinement, Styled, TestAppContext, prelude::*};

use crate::ui::{
    components::button::Button,
    styles::{
        colors::ColorStyled,
        palette::{PaletteStyled, red_500, slate_50},
        tokens::Theme,
    },
    themes::{dark::dark, light::light},
};

#[gpui::test]
fn theme_colors_follow_the_active_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for theme in [light(), dark()] {
            theme.set(cx);
            let colors = Theme::read(cx).colors;
            let style = StyleRefinement::default()
                .bg_success(cx)
                .text_muted_foreground(cx)
                .border_ring(cx);
            assert_eq!(style.background, Some(colors.success.into()));
            assert_eq!(style.text.color, Some(colors.muted_foreground));
            assert_eq!(style.border_color, Some(colors.ring));
        }
    });
}

#[test]
fn palette_colors_apply_to_each_property() {
    let rgb = gpui::Rgba::from(red_500());
    let bytes = [rgb.r, rgb.g, rgb.b].map(|channel| (channel * 255.).round());
    assert_eq!(bytes, [239., 68., 68.]);
    let style = StyleRefinement::default()
        .bg_red_500()
        .text_white()
        .border_slate_50();
    assert_eq!(style.background, Some(red_500().into()));
    assert_eq!(style.text.color, Some(gpui::white()));
    assert_eq!(style.border_color, Some(slate_50()));
}

#[gpui::test]
fn components_and_hover_accept_them(cx: &mut TestAppContext) {
    cx.update(|cx| {
        light().set(cx);
        let mut button = Button::new("a").bg_info(cx).text_white();
        let info = Theme::read(cx).colors.info;
        assert_eq!(button.style().background, Some(info.into()));
        let _ = gpui::div().hover(|style| style.bg_accent(cx).border_red_500());
    });
}
