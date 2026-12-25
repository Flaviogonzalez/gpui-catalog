// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
#![allow(clippy::all)]

use gpui::{
    AnyElement, App, Div, ImageSource, ImageStyle, InteractiveElement, Interactivity, IntoElement,
    ParentElement, RenderOnce, StyleRefinement, Styled, StyledImage, Window, div, img,
};
use smallvec::SmallVec;

use crate::ui::headless::styled::StyledExt as _;

/// An unstyled avatar root that renders its image slot or fallback slot.
#[derive(IntoElement)]
pub struct Avatar {
    base: Div,
    style: StyleRefinement,
    image: Option<AvatarImage>,
    fallback: Option<AvatarFallback>,
}

impl Avatar {
    pub fn new() -> Self {
        Self {
            base: div(),
            style: StyleRefinement::default(),
            image: None,
            fallback: None,
        }
    }

    pub fn image(mut self, image: AvatarImage) -> Self {
        self.image = Some(image);
        self
    }

    pub fn fallback(mut self, fallback: AvatarFallback) -> Self {
        self.fallback = Some(fallback);
        self
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Avatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for Avatar {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let content = self
            .image
            .map(IntoElement::into_any_element)
            .or_else(|| self.fallback.map(IntoElement::into_any_element));
        self.base.children(content).refine_style(&self.style)
    }
}

/// An unstyled avatar image slot.
#[derive(IntoElement)]
pub struct AvatarImage {
    image: gpui::Img,
    style: StyleRefinement,
}

impl AvatarImage {
    pub fn new(source: impl Into<ImageSource>) -> Self {
        Self {
            image: img(source),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for AvatarImage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The picture's own style, such as its fit, which GPUI's `Contain` is
/// unless set.
impl StyledImage for AvatarImage {
    fn image_style(&mut self) -> &mut ImageStyle {
        self.image.image_style()
    }
}

impl InteractiveElement for AvatarImage {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.image.interactivity()
    }
}

impl RenderOnce for AvatarImage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.image.refine_style(&self.style)
    }
}

/// An unstyled avatar fallback slot for initials or an application-owned icon.
#[derive(IntoElement)]
pub struct AvatarFallback {
    base: Div,
    style: StyleRefinement,
    children: SmallVec<[AnyElement; 1]>,
}

impl AvatarFallback {
    pub fn new() -> Self {
        Self {
            base: div(),
            style: StyleRefinement::default(),
            children: SmallVec::new(),
        }
    }
}

impl Default for AvatarFallback {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for AvatarFallback {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for AvatarFallback {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AvatarFallback {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.base.children(self.children).refine_style(&self.style)
    }
}
