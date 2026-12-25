//! Lo que se repite en cada componente: `Styled`, `ParentElement` y el nombre accesible.

use gpui::{AnyElement, SharedString};

/// El texto que hay entre `children`, que es el nombre del control para lectores de pantalla.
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

/// Implementa `Styled` sobre el campo `style`.
macro_rules! styled {
    ($($name:ident),+) => { $(
        impl gpui::Styled for $name {
            fn style(&mut self) -> &mut gpui::StyleRefinement {
                &mut self.style
            }
        }
    )+ };
}

/// Implementa `ParentElement` sobre el campo `children`.
macro_rules! parent {
    ($($name:ident),+) => { $(
        impl gpui::ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
                self.children.extend(elements);
            }
        }
    )+ };
}

/// Una parte de un componente: un `div` con estilos del tema, que admite más estilos e hijos.
macro_rules! part {
    ($(#[$meta:meta])* $name:ident, |$base:ident, $theme:ident| $build:expr) => {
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

        $crate::ui::styles::part::styled!($name);
        $crate::ui::styles::part::parent!($name);

        impl gpui::RenderOnce for $name {
            fn render(self, _: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
                use $crate::ui::headless::styled::StyledExt as _;
                let $theme = $crate::ui::styles::tokens::Theme::read(cx);
                let $base = gpui::div();
                $build.refine_style(&self.style).children(self.children)
            }
        }
    };
}

pub(crate) use {parent, part, styled};
