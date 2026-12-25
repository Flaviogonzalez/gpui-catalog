use gpui::{App, FontWeight, ImageSource, SharedString, StyleRefinement, Window, prelude::*, px};

use crate::ui::{
    headless::{
        avatar::{self, AvatarFallback, AvatarImage},
        styled::StyledExt as _,
    },
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

/// Imagen de una persona, o sus iniciales si no tiene.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    image: Option<ImageSource>,
    style: StyleRefinement,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            image: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn image(mut self, image: impl Into<ImageSource>) -> Self {
        self.image = Some(image.into());
        self
    }
}

styled!(Avatar);

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        let base = avatar::Avatar::new()
            .size(px(36.))
            .flex_none()
            .overflow_hidden()
            .rounded(theme.radius.full)
            .fallback(
                AvatarFallback::new()
                    .size_full()
                    // `overflow_hidden` recorta en rectángulo, sin las esquinas redondeadas.
                    .rounded(theme.radius.full)
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg_muted(cx)
                    .text_muted_foreground(cx)
                    .text_size(theme.typography.xs.size)
                    .font_weight(FontWeight::MEDIUM)
                    .child(initials(&self.name)),
            );
        match self.image {
            Some(image) => base.image(
                AvatarImage::new(image)
                    .size_full()
                    .rounded(theme.radius.full),
            ),
            None => base,
        }
        .refine_style(&self.style)
    }
}

/// Las iniciales de la primera y la última palabra.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|word| word.chars().next());
    let last = words.next_back().and_then(|word| word.chars().next());
    first
        .into_iter()
        .chain(last)
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn takes_first_and_last_initials() {
        assert_eq!(super::initials("ana maría pérez"), "AP");
        assert_eq!(super::initials("Ñandú"), "Ñ");
        assert_eq!(super::initials(" "), "");
    }
}
