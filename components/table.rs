use gpui::{AnyElement, App, ElementId, FontWeight, StyleRefinement, Window, prelude::*};

use crate::ui::{
    headless::{styled::StyledExt as _, table},
    styles::{
        colors::ColorStyled as _,
        part::{parent, styled},
        tokens::Theme,
    },
};

/// Una parte de la tabla sobre su primitivo, con estilos del tema.
macro_rules! table_part {
    ($(#[$meta:meta])* $name:ident($($arg:ident: $type:ty),*), |$base:ident, $cx:ident| $build:expr) => {
        $(#[$meta])*
        #[derive(IntoElement)]
        pub struct $name {
            base: table::$name,
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new(id: impl Into<ElementId>, $($arg: $type),*) -> Self {
                Self {
                    base: table::$name::new(id, $($arg),*),
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }
        }

        styled!($name);
        parent!($name);

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let $cx: &App = cx;
                let $base = self.base;
                $build.children(self.children).refine_style(&self.style)
            }
        }
    };
}

table_part!(
    /// Tabla. Las columnas reparten el ancho en partes iguales, salvo que la celda diga otra cosa.
    Table(),
    |base, cx| base
        .flex()
        .flex_col()
        .w_full()
        .text_size(Theme::read(cx).typography.sm.size)
);
table_part!(TableHeader(), |base, cx| base
    .flex()
    .flex_col()
    .text_muted_foreground(cx));
table_part!(TableBody(), |base, _cx| base.flex().flex_col());
table_part!(
    /// `row` es su posición, desde 0, contando el encabezado.
    TableRow(row: usize),
    |base, cx| base
        .flex()
        .w_full()
        .border_b_1()
        .border_border(cx)
);
table_part!(
    /// `column` es su posición, desde 0.
    TableHead(column: usize),
    |base, _cx| base
        .flex_1()
        .min_w_0()
        .px_3()
        .py_2()
        .font_weight(FontWeight::MEDIUM)
);
table_part!(
    /// `column` es su posición, desde 0.
    TableCell(column: usize),
    |base, _cx| base.flex_1().min_w_0().px_3().py_2()
);
table_part!(TableCaption(), |base, cx| base
    .pt_3()
    .text_center()
    .text_muted_foreground(cx));
