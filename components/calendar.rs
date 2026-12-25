use gpui::{App, ElementId, Entity, SharedString, StyleRefinement, Window, prelude::*, px};
use jiff::civil::Weekday;

use super::icon::{Icon, IconName};
use crate::ui::{
    headless::{
        calendar::{self, CalendarItemKind},
        styled::StyledExt as _,
    },
    styles::{part::styled, tokens::Theme},
};

pub use crate::ui::headless::calendar::{CalendarEvent, CalendarState, Date, Matcher};

const MONTHS: [&str; 12] = [
    "Enero",
    "Febrero",
    "Marzo",
    "Abril",
    "Mayo",
    "Junio",
    "Julio",
    "Agosto",
    "Septiembre",
    "Octubre",
    "Noviembre",
    "Diciembre",
];
/// Desde el domingo.
const WEEKDAYS: [&str; 7] = ["Do", "Lu", "Ma", "Mi", "Ju", "Vi", "Sá"];

/// Calendario. Un rango se elige con `Date::Range(None, None)` como fecha inicial del estado.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    state: Entity<CalendarState>,
    months: usize,
    style: StyleRefinement,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>, state: &Entity<CalendarState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            months: 1,
            style: StyleRefinement::default(),
        }
    }

    /// Cuántos meses seguidos se ven.
    pub fn months(mut self, months: usize) -> Self {
        self.months = months;
        self
    }
}

styled!(Calendar);

impl RenderOnce for Calendar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        calendar::Calendar::new(self.id, &self.state)
            .number_of_months(self.months)
            .first_day_of_week(Weekday::Monday)
            .label(label)
            .item(|item, state, _, cx| {
                let theme = Theme::read(cx);
                let colors = theme.colors;
                let kind = state.kind();
                let item = item
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(32.))
                    .rounded(theme.radius.md)
                    .text_size(theme.typography.sm.size);
                let item = match kind {
                    CalendarItemKind::Previous => {
                        let icon = Icon::new(IconName::ChevronLeft);
                        item.w(px(32.)).clear_children().child(icon)
                    }
                    CalendarItemKind::Next => {
                        let icon = Icon::new(IconName::ChevronRight);
                        item.w(px(32.)).clear_children().child(icon)
                    }
                    CalendarItemKind::Weekday => item
                        .w(px(36.))
                        .text_size(theme.typography.xs.size)
                        .text_color(colors.muted_foreground),
                    CalendarItemKind::Day => item.w(px(36.)),
                    CalendarItemKind::Month | CalendarItemKind::Year => item.px_2().my_1(),
                    CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle => {
                        item.px_2().font_weight(gpui::FontWeight::MEDIUM)
                    }
                };
                let toggles = matches!(
                    kind,
                    CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle
                );
                let clickable = kind != CalendarItemKind::Weekday && !state.is_disabled();
                item.when(state.is_muted(), |this| {
                    this.text_color(colors.muted_foreground)
                })
                .when(
                    state.is_disabled() && kind != CalendarItemKind::Weekday,
                    |this| this.opacity(0.4),
                )
                .when(state.is_today(), |this| {
                    this.border_1().border_color(colors.border)
                })
                .when(clickable, |this| {
                    let selected = state.is_active() && !toggles;
                    this.cursor_pointer().hover(move |style| {
                        style.bg(if selected {
                            colors.primary
                        } else {
                            colors.accent
                        })
                    })
                })
                .when(state.is_in_range(), |this| {
                    this.rounded_none().bg(colors.accent)
                })
                .when(state.is_active() && toggles, |this| {
                    this.bg(colors.secondary)
                })
                .when(state.is_active() && !toggles, |this| {
                    this.rounded(theme.radius.md)
                        .bg(colors.primary)
                        .text_color(colors.primary_foreground)
                })
                .into_any_element()
            })
            .gap_2()
            .refine_style(&self.style)
    }
}

fn label(kind: CalendarItemKind, value: i32) -> SharedString {
    let index = usize::try_from(value).unwrap_or_default();
    match kind {
        CalendarItemKind::Previous => "Anterior".into(),
        CalendarItemKind::Next => "Siguiente".into(),
        CalendarItemKind::Weekday => WEEKDAYS[index % 7].into(),
        CalendarItemKind::Month | CalendarItemKind::MonthToggle => {
            MONTHS[index.saturating_sub(1) % 12].into()
        }
        CalendarItemKind::Day | CalendarItemKind::Year | CalendarItemKind::YearToggle => {
            value.to_string().into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CalendarItemKind, label};

    #[test]
    fn names_months_and_weekdays() {
        assert_eq!(label(CalendarItemKind::Month, 1), "Enero");
        assert_eq!(label(CalendarItemKind::MonthToggle, 12), "Diciembre");
        assert_eq!(label(CalendarItemKind::Weekday, 0), "Do");
        assert_eq!(label(CalendarItemKind::Year, 2026), "2026");
    }
}
