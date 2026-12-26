//! What every component repeats: `Styled`, `ParentElement` and the accessible name.

use gpui::{AnyElement, SharedString};

/// The text in `children`, which is the name of the control for screen readers.
pub(crate) fn text_of(children: &mut [AnyElement]) -> Option<SharedString> {
    let text: Vec<_> = children
        .iter_mut()
        .filter_map(|child| {
            let shared = child.downcast_mut::<SharedString>().cloned();
            shared.or_else(|| {
                child
                    .downcast_mut::<&'static str>()
                    .map(|text| (*text).into())
            })
        })
        .collect();
    match text.as_slice() {
        [] => None,
        [text] => Some(text.clone()),
        several => Some(several.join(" ").into()),
    }
}

/// Implements `Styled` over the `style` field.
macro_rules! styled {
    ($($name:ident),+) => { $(
        impl gpui::Styled for $name {
            fn style(&mut self) -> &mut gpui::StyleRefinement {
                &mut self.style
            }
        }
    )+ };
}

/// Implements `ParentElement` over the `children` field.
macro_rules! parent {
    ($($name:ident),+) => { $(
        impl gpui::ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
                self.children.extend(elements);
            }
        }
    )+ };
}

/// A part of a component: a `div` with the styles of the theme, which takes more styles and children.
macro_rules! part {
    ($(#[$meta:meta])* $name:ident, |$base:ident, $cx:ident| $build:expr) => {
        $(#[$meta])*
        #[derive(gpui::IntoElement, Default)]
        pub struct $name {
            style: gpui::StyleRefinement,
            children: Vec<gpui::AnyElement>,
        }

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }
        }

        $crate::styles::part::styled!($name);
        $crate::styles::part::parent!($name);

        impl gpui::RenderOnce for $name {
            fn render(self, _: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
                use $crate::headless::styled::StyledExt as _;
                let $cx: &gpui::App = cx;
                let $base = gpui::div();
                $build.refine_style(&self.style).children(self.children)
            }
        }
    };
}

pub(crate) use {parent, part, styled};
