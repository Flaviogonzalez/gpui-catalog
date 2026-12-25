use gpui::{App, PathBuilder, Pixels, StyleRefinement, Window, canvas, div, point, prelude::*, px};

use crate::ui::{headless::styled::StyledExt as _, styles::part::styled};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Calendar,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronsUpDown,
    Close,
    Maximize,
    Minus,
    Plus,
    Search,
}

impl IconName {
    /// Trazos sobre una grilla de 24 × 24.
    fn strokes(self) -> &'static [&'static [(f32, f32)]] {
        match self {
            Self::Calendar => &[
                &[(4., 5.), (20., 5.), (20., 21.), (4., 21.), (4., 5.)],
                &[(4., 10.), (20., 10.)],
                &[(8., 2.5), (8., 6.5)],
                &[(16., 2.5), (16., 6.5)],
            ],
            Self::Check => &[&[(4., 12.5), (9.5, 18.), (20., 6.5)]],
            Self::ChevronDown => &[&[(6., 9.), (12., 15.), (18., 9.)]],
            Self::ChevronLeft => &[&[(15., 6.), (9., 12.), (15., 18.)]],
            Self::ChevronRight => &[&[(9., 6.), (15., 12.), (9., 18.)]],
            Self::ChevronUp => &[&[(6., 15.), (12., 9.), (18., 15.)]],
            Self::ChevronsUpDown => &[
                &[(7., 9.), (12., 4.), (17., 9.)],
                &[(7., 15.), (12., 20.), (17., 15.)],
            ],
            Self::Close => &[&[(6., 6.), (18., 18.)], &[(18., 6.), (6., 18.)]],
            Self::Maximize => &[
                &[(14., 4.), (20., 4.), (20., 10.)],
                &[(10., 20.), (4., 20.), (4., 14.)],
                &[(20., 4.), (13.5, 10.5)],
                &[(4., 20.), (10.5, 13.5)],
            ],
            Self::Minus => &[&[(5., 12.), (19., 12.)]],
            Self::Plus => &[&[(5., 12.), (19., 12.)], &[(12., 5.), (12., 19.)]],
            Self::Search => &[
                &[
                    (17., 10.5),
                    (15.1, 15.1),
                    (10.5, 17.),
                    (5.9, 15.1),
                    (4., 10.5),
                    (5.9, 5.9),
                    (10.5, 4.),
                    (15.1, 5.9),
                    (17., 10.5),
                ],
                &[(15.3, 15.3), (20.5, 20.5)],
            ],
        }
    }
}

/// Ícono de trazo, del color del texto. No necesita archivos.
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    style: StyleRefinement,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            style: StyleRefinement::default(),
        }
    }
}

styled!(Icon);

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let name = self.name;
        div()
            .size(px(16.))
            .flex_none()
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let color = window.text_style().color;
                        let scale = bounds.size.width / 24.;
                        for points in name.strokes() {
                            let points = points
                                .iter()
                                .map(|(x, y)| bounds.origin + point(scale * *x, scale * *y));
                            if let Some(path) = stroke(points) {
                                window.paint_path(path, color);
                            }
                        }
                    },
                )
                .size_full(),
            )
            .refine_style(&self.style)
    }
}

fn stroke(mut points: impl Iterator<Item = gpui::Point<Pixels>>) -> Option<gpui::Path> {
    let mut path = PathBuilder::stroke(px(1.5));
    path.move_to(points.next()?);
    for point in points {
        path.line_to(point);
    }
    path.build().ok()
}
