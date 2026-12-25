use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, Pixels, Point, SharedString, StyleRefinement,
    TextAlign, Window, div, point, prelude::*, px,
};

use crate::ui::{
    headless::{
        plot::{
            AxisText, Grid, Plot, PlotAxis, PlotElement, TooltipState,
            scale::{Scale, ScaleBand, ScaleLinear},
            shape::{Arc, Area, Bar, Line, Pie},
        },
        styled::StyledExt as _,
    },
    styles::{part::styled, surface::popup, tokens::Theme},
};

/// Alto del renglón de etiquetas, debajo del gráfico.
const LABELS: f32 = 22.;
const LINES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Bar,
    Line,
    Area,
    Pie,
}

#[derive(Clone, Debug)]
struct Datum {
    label: SharedString,
    value: f64,
}

/// Gráfico de una serie. Al pasar el mouse muestra el valor. El alto se lo da quien lo usa.
#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    data: Vec<Datum>,
    color: Option<Hsla>,
    style: StyleRefinement,
}

impl Chart {
    /// `label` describe el gráfico para lectores de pantalla.
    pub fn bar(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, Kind::Bar)
    }

    pub fn line(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, Kind::Line)
    }

    pub fn area(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, Kind::Area)
    }

    /// Las porciones van de más a menos intensas, en el orden de los datos.
    pub fn pie(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label, Kind::Pie)
    }

    fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Kind) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            data: Vec::new(),
            color: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn data<L: Into<SharedString>>(mut self, data: impl IntoIterator<Item = (L, f64)>) -> Self {
        self.data = data
            .into_iter()
            .map(|(label, value)| Datum {
                label: label.into(),
                value,
            })
            .collect();
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

styled!(Chart);

impl RenderOnce for Chart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(Theme::read(cx).colors.primary);
        div()
            .w_full()
            .h(px(220.))
            .child(ChartPlot {
                id: self.id,
                label: self.label,
                kind: self.kind,
                data: self.data,
                color,
            })
            .refine_style(&self.style)
    }
}

struct ChartPlot {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    data: Vec<Datum>,
    color: Hsla,
}

impl IntoElement for ChartPlot {
    type Element = PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

impl ChartPlot {
    fn band(&self, bounds: Bounds<Pixels>) -> ScaleBand<usize> {
        ScaleBand::new(0..self.data.len(), [0., f32::from(bounds.size.width)])
            .padding_inner(0.3)
            .padding_outer(0.15)
    }

    /// Siempre incluye el cero.
    fn values(&self, bounds: Bounds<Pixels>) -> ScaleLinear<f64> {
        let bottom = (f32::from(bounds.size.height) - LABELS).max(0.);
        let values = self.data.iter().map(|datum| datum.value);
        ScaleLinear::new(values.chain([0.]), [bottom, 8.])
    }

    /// El centro de cada banda y la altura de su valor.
    fn points(&self, bounds: Bounds<Pixels>) -> Vec<(f32, f32)> {
        let band = self.band(bounds);
        let values = self.values(bounds);
        self.data
            .iter()
            .enumerate()
            .filter_map(|(index, datum)| {
                Some((
                    band.tick(&index)? + band.band_width() / 2.,
                    values.tick(&datum.value)?,
                ))
            })
            .collect()
    }

    fn pie(&self) -> Pie<Datum> {
        Pie::new().value(|datum: &Datum| Some(datum.value.max(0.) as f32))
    }

    fn arc(&self, bounds: Bounds<Pixels>) -> Arc {
        let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
        Arc::new().inner_radius(radius * 0.55).outer_radius(radius)
    }

    fn slice_color(&self, index: usize) -> Hsla {
        let steps = self.data.len().max(2) - 1;
        self.color.opacity(1. - 0.75 * index as f32 / steps as f32)
    }

    fn paint_axes(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let colors = Theme::read(cx).colors;
        let bottom = f32::from(bounds.size.height) - LABELS;
        let lines = (0..LINES).map(|line| px(8. + (bottom - 8.) * line as f32 / LINES as f32));
        Grid::new()
            .y(lines)
            .stroke(colors.border.opacity(0.6))
            .paint(&bounds, window);
        let labels = self
            .points(bounds)
            .into_iter()
            .zip(&self.data)
            .map(|((x, _), datum)| {
                AxisText::new(datum.label.clone(), px(x), colors.muted_foreground)
                    .align(TextAlign::Center)
            });
        let baseline = self.values(bounds).tick(&0.).unwrap_or(bottom);
        PlotAxis::new()
            .x(px(baseline))
            .stroke(colors.border)
            .paint(&bounds, window, cx);
        PlotAxis::new()
            .x(px(bottom))
            .x_axis(false)
            .x_label(labels)
            .paint(&bounds, window, cx);
    }
}

impl Plot for ChartPlot {
    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn accessibility_label(&self) -> Option<SharedString> {
        Some(self.label.clone())
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        if self.data.is_empty() {
            return;
        }
        if self.kind == Kind::Pie {
            let arc = self.arc(bounds);
            for slice in self.pie().arcs(&self.data) {
                arc.paint(&slice, self.slice_color(slice.index), &bounds, window);
            }
            return;
        }
        self.paint_axes(bounds, window, cx);
        let color = self.color;
        let points = self.points(bounds);
        let zero = self.values(bounds).tick(&0.).unwrap_or_default();
        match self.kind {
            Kind::Bar => {
                let width = self.band(bounds).band_width();
                Bar::new()
                    .data(points)
                    .band_width(width)
                    .cross(move |(x, _)| Some(*x - width / 2.))
                    .base(move |_| zero)
                    .value(|(_, y)| Some(*y))
                    .fill(move |_, _, _| color)
                    .corner_radii(px(4.))
                    .paint(&bounds, window, cx);
            }
            Kind::Line => Line::new()
                .data(points)
                .x(|(x, _)| Some(*x))
                .y(|(_, y)| Some(*y))
                .stroke(color)
                .stroke_width(px(2.))
                .paint(&bounds, window),
            Kind::Area => Area::new()
                .data(points)
                .x(|(x, _)| Some(*x))
                .y0(zero)
                .y1(|(_, y)| Some(*y))
                .fill(color.opacity(0.2))
                .stroke(color)
                .paint(&bounds, window),
            Kind::Pie => {}
        }
    }

    fn tooltip_state(
        &self,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _: &App,
    ) -> Option<TooltipState> {
        if self.kind == Kind::Pie {
            let arc = self.arc(bounds);
            let at = position.map(f32::from);
            let slices = self.pie().arcs(&self.data);
            let slice = slices
                .iter()
                .find(|slice| arc.contains(slice, at, &bounds))?;
            return Some(TooltipState::new(slice.index, position, Vec::new()));
        }
        let (index, (x, y)) =
            self.points(bounds)
                .into_iter()
                .enumerate()
                .min_by(|(_, (a, _)), (_, (b, _))| {
                    let distance = |x: f32| (x - f32::from(position.x)).abs();
                    distance(*a).total_cmp(&distance(*b))
                })?;
        let at = point(px(x), px(y));
        Some(TooltipState::new(index, at, vec![at]))
    }

    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let datum = self.data.get(state.index)?;
        let theme = Theme::read(cx);
        let dots = state
            .dots
            .iter()
            .filter(|_| self.kind != Kind::Bar)
            .map(|dot| {
                div()
                    .absolute()
                    .left(dot.x - px(4.))
                    .top(dot.y - px(4.))
                    .size(px(8.))
                    .rounded(theme.radius.full)
                    .border_2()
                    .border_color(theme.colors.background)
                    .bg(self.color)
            });
        let left = cursor.x > bounds.size.width / 2.;
        Some(
            div()
                .absolute()
                .size_full()
                .children(dots)
                .child(
                    popup(theme)
                        .absolute()
                        .top(cursor.y.max(px(0.)))
                        .map(|this| {
                            if left {
                                this.right(bounds.size.width - cursor.x + px(12.))
                            } else {
                                this.left(cursor.x + px(12.))
                            }
                        })
                        .px_3()
                        .py_1()
                        .text_size(theme.typography.xs.size)
                        .child(
                            div()
                                .text_color(theme.colors.muted_foreground)
                                .child(datum.label.clone()),
                        )
                        .child(datum.value.to_string()),
                )
                .into_any_element(),
        )
    }
}
