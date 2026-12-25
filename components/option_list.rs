//! Opciones y filas que comparten `select` y `combobox`.
use gpui::{
    AnyElement, ElementId, Role, ScrollHandle, SharedString, Stateful, div, prelude::*, px,
};

use super::icon::{Icon, IconName};
use crate::ui::styles::tokens::Theme;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub value: SharedString,
    pub label: SharedString,
}

/// El índice de al lado, dando la vuelta en los extremos.
pub fn step(active: Option<usize>, count: usize, forward: bool) -> Option<usize> {
    match (active, count) {
        (_, 0) => None,
        (None, _) => Some(if forward { 0 } else { count - 1 }),
        (Some(index), _) if forward => Some((index + 1) % count),
        (Some(index), _) => Some((index + count - 1) % count),
    }
}

pub fn option_list(
    theme: &Theme,
    scroll: &ScrollHandle,
    rows: impl IntoIterator<Item = AnyElement>,
) -> impl IntoElement {
    div()
        .id("options")
        .role(Role::ListBox)
        .track_scroll(scroll)
        .overflow_y_scroll()
        .max_h(px(260.))
        .p_1()
        .flex()
        .flex_col()
        .text_size(theme.typography.sm.size)
        .children(rows)
}

pub fn option_row(
    theme: &Theme,
    id: impl Into<ElementId>,
    option: &SelectOption,
    active: bool,
    selected: bool,
) -> Stateful<gpui::Div> {
    let colors = theme.colors;
    div()
        .id(id)
        .role(Role::ListBoxOption)
        .aria_label(option.label.clone())
        .aria_selected(selected)
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        .py(px(6.))
        .rounded(theme.radius.sm)
        .cursor_pointer()
        .hover(|style| style.bg(colors.accent).text_color(colors.accent_foreground))
        .when(active, |this| {
            this.bg(colors.accent).text_color(colors.accent_foreground)
        })
        .child(div().min_w_0().truncate().child(option.label.clone()))
        .children(selected.then(|| Icon::new(IconName::Check)))
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn steps_around_the_ends() {
        assert_eq!(step(None, 3, true), Some(0));
        assert_eq!(step(None, 3, false), Some(2));
        assert_eq!(step(Some(2), 3, true), Some(0));
        assert_eq!(step(Some(0), 3, false), Some(2));
        assert_eq!(step(Some(0), 0, true), None);
    }
}
