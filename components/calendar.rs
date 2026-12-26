use gpui::{App, ElementId, Entity, SharedString, StyleRefinement, Window, prelude::*, px};
use jiff::civil::Weekday;

use super::icon::{Icon, IconName};
use crate::{
    headless::{
        calendar::{self, CalendarItemKind},
        styled::StyledExt as _,
    },
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

pub use crate::headless::calendar::{CalendarEvent, CalendarState, Date, Matcher};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// From Sunday.
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// Calendar. With `Date::Range(None, None)` as the initial date of the state, it selects a range.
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

    /// How many consecutive months are shown.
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
                        .text_muted_foreground(cx),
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
                item.when(state.is_muted(), |this| this.text_muted_foreground(cx))
                    .when(
                        state.is_disabled() && kind != CalendarItemKind::Weekday,
                        |this| this.opacity(0.4),
                    )
                    .when(state.is_today(), |this| this.border_1().border_border(cx))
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
                        this.rounded_none().bg_accent(cx)
                    })
                    .when(state.is_active() && toggles, |this| this.bg_secondary(cx))
                    .when(state.is_active() && !toggles, |this| {
                        this.rounded(theme.radius.md)
                            .bg_primary(cx)
                            .text_primary_foreground(cx)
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
        CalendarItemKind::Previous => "Previous".into(),
        CalendarItemKind::Next => "Next".into(),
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
        assert_eq!(label(CalendarItemKind::Month, 1), "January");
        assert_eq!(label(CalendarItemKind::MonthToggle, 12), "December");
        assert_eq!(label(CalendarItemKind::Weekday, 0), "Su");
        assert_eq!(label(CalendarItemKind::Year, 2026), "2026");
    }
}
