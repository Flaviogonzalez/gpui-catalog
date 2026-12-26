use gpui::{TestAppContext, div, prelude::*};

use super::{Log, cell, click, mark, press, set, settle, stage};
use crate::components::{
    accordion::{Accordion, AccordionItem},
    button::Button,
    checkbox::{Checkbox, CheckboxState},
    collapsible::Collapsible,
    link::Link,
    pagination::Pagination,
    radio_group::RadioGroup,
    switch::Switch,
    tabs::Tabs,
    toggle::{Toggle, ToggleGroup},
    toolbar::{Toolbar, ToolbarGroup, ToolbarSeparator},
};

#[gpui::test]
fn a_checkbox_toggles_with_mouse_and_keyboard(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (state, log) = (cell(CheckboxState::Unchecked, cx), log.clone());
        move |_, cx| {
            let (state, log, off) = (state.clone(), log.clone(), log.clone());
            div()
                .child(
                    Checkbox::new("on")
                        .state(*state.read(cx))
                        .child(mark("on", "I accept"))
                        .on_change(move |next, _, cx| {
                            log.push(format!("{next:?}"));
                            set(&state, *next, cx);
                        }),
                )
                .child(
                    Checkbox::new("off")
                        .disabled(true)
                        .child(mark("off", "No"))
                        .on_change(move |_, _, _| off.push("off")),
                )
                .into_any_element()
        }
    });
    click("on", cx);
    press("space", cx);
    click("off", cx);
    assert_eq!(log.take(), ["Checked", "Unchecked"]);
}

#[gpui::test]
fn a_switch_and_a_toggle_change(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, _| {
        let log = log.clone();
        move |_, _| {
            let (a, b) = (log.clone(), log.clone());
            div()
                .child(
                    Switch::new("switch")
                        .checked(true)
                        .child(mark("switch", "Notifications"))
                        .on_change(move |on, _, _| a.push(format!("switch {on}"))),
                )
                .child(
                    ToggleGroup::new("group").child(
                        Toggle::new("bold")
                            .child(mark("bold", "Bold"))
                            .on_change(move |on, _, _| b.push(format!("bold {on}"))),
                    ),
                )
                .into_any_element()
        }
    });
    click("switch", cx);
    click("bold", cx);
    assert_eq!(log.take(), ["switch false", "bold true"]);
}

#[gpui::test]
fn arrows_choose_in_a_radio_group(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (value, log) = (cell("a".to_owned(), cx), log.clone());
        move |_, cx| {
            let (target, log) = (value.clone(), log.clone());
            RadioGroup::new("radio")
                .value(value.read(cx).clone())
                .option("a", mark("a", "A"))
                .option("b", mark("b", "B"))
                .option("c", mark("c", "C"))
                .on_change(move |next, _, cx| {
                    log.push(next);
                    set(&target, next.to_string(), cx);
                })
                .into_any_element()
        }
    });
    click("b", cx);
    press("down", cx);
    press("down", cx);
    assert_eq!(log.take(), ["b", "c", "a"]);
}

#[gpui::test]
fn tabs_change_with_mouse_and_arrows(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (value, log) = (cell("one".to_owned(), cx), log.clone());
        move |_, cx| {
            let (target, log) = (value.clone(), log.clone());
            Tabs::new("tabs", value.read(cx).clone())
                .tab("one", mark("one", "One"))
                .disabled_tab("off", mark("off", "No"))
                .tab("two", mark("two", "Two"))
                .on_change(move |next, _, cx| {
                    log.push(next);
                    set(&target, next.to_string(), cx);
                })
                .into_any_element()
        }
    });
    click("two", cx);
    click("off", cx);
    click("one", cx);
    press("right", cx);
    press("enter", cx);
    let log = log.take();
    assert_eq!(log[..2], ["two", "one"]);
    assert_eq!(log.last().unwrap(), "two");
}

#[gpui::test]
fn accordion_and_collapsible_show_their_content(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, cx| {
        let open = cell(false, cx);
        move |_, cx| {
            let (target, shown) = (open.clone(), *open.read(cx));
            div()
                .child(
                    Accordion::new("accordion").child(
                        AccordionItem::new("item", mark("title", "Title"))
                            .open(shown)
                            .on_change(move |open, _, cx| set(&target, *open, cx))
                            .child(mark("panel", "Content")),
                    ),
                )
                .child(
                    Collapsible::new("collapsible")
                        .open(shown)
                        .child("Always")
                        .content(mark("collapsed", "Sometimes")),
                )
                .into_any_element()
        }
    });
    assert!(cx.debug_bounds("panel").is_none());
    assert!(cx.debug_bounds("collapsed").is_none());
    click("title", cx);
    assert!(cx.debug_bounds("panel").is_some());
    assert!(cx.debug_bounds("collapsed").is_some());
    click("title", cx);
    settle(cx);
    assert!(cx.debug_bounds("panel").is_none());
}

#[gpui::test]
fn pagination_moves_and_stops_at_the_ends(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (page, log) = (cell(1usize, cx), log.clone());
        move |_, cx| {
            let (target, log) = (page.clone(), log.clone());
            mark(
                "pages",
                div()
                    .flex()
                    .child(Pagination::new("pages", *page.read(cx), 3).on_change(
                        move |next, _, cx| {
                            log.push(next);
                            set(&target, *next, cx);
                        },
                    )),
            )
            .into_any_element()
        }
    });
    // The buttons are 32 px wide with 4 px between them.
    let start = cx.debug_bounds("pages").unwrap().origin;
    let at = |index: f32| start + gpui::point(gpui::px(16. + 36. * index), gpui::px(16.));
    super::click_at(at(0.), cx);
    assert!(log.take().is_empty());
    super::click_at(at(4.), cx);
    super::click_at(at(3.), cx);
    super::click_at(at(4.), cx);
    super::click_at(at(0.), cx);
    assert_eq!(log.take(), ["2", "3", "2"]);
}

#[gpui::test]
fn a_link_activates_and_a_toolbar_moves_with_arrows(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, _| {
        let log = log.clone();
        move |_, _| {
            let link = log.clone();
            let button = |id: &'static str| {
                let log = log.clone();
                Button::new(id)
                    .child(mark(id, id))
                    .on_click(move |_, _, _| log.push(id))
            };
            div()
                .child(
                    Link::new("link")
                        .child(mark("link", "See more"))
                        .on_activate(move |_, _, _| link.push("link")),
                )
                .child(
                    Toolbar::new("toolbar")
                        .child(ToolbarGroup::new("edit", "Editing").child(button("cut")))
                        .child(ToolbarSeparator::new())
                        .child(button("copy")),
                )
                .into_any_element()
        }
    });
    click("link", cx);
    click("cut", cx);
    press("right", cx);
    press("enter", cx);
    assert_eq!(log.take(), ["link", "cut", "copy"]);
}
