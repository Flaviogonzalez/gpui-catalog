use std::time::Duration;

use gpui::{Modifiers, TestAppContext, div, prelude::*, px};

use super::{Log, cell, center, click, click_at, click_outside, mark, press, set, settle, stage};
use crate::components::{
    alert_dialog::{AlertDialog, DialogHandle},
    button::Button,
    hover_card::HoverCard,
    popover::Popover,
    sheet::{Sheet, SheetSide},
    toast::{self, Toast},
    tooltip::tooltip,
};

#[gpui::test]
fn an_alert_dialog_waits_for_an_answer(cx: &mut TestAppContext) {
    let (log, handle) = (Log::default(), DialogHandle::new(false));
    let cx = stage(cx, |_, _| {
        let (log, handle) = (log.clone(), handle.clone());
        move |_, _| {
            let (yes, no) = (log.clone(), log.clone());
            AlertDialog::new("alert", "Delete?", &handle)
                .on_confirm(move |_, _| yes.push("yes"))
                .on_cancel(move |_, _| no.push("no"))
                .into_any_element()
        }
    });
    let open = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| handle.open(window, cx));
        settle(cx);
    };
    open(cx);
    click_outside(cx);
    assert!(handle.is_open());
    press("escape", cx);
    assert!(!handle.is_open());
    assert_eq!(log.take(), ["no"]);
    // Enter answers with the focused button.
    open(cx);
    press("tab", cx);
    press("enter", cx);
    assert!(!handle.is_open());
    assert_eq!(log.take(), ["no"]);
    open(cx);
    press("tab", cx);
    press("tab", cx);
    press("enter", cx);
    assert!(!handle.is_open());
    assert_eq!(log.take(), ["yes"]);
}

#[gpui::test]
fn a_sheet_closes_and_returns_focus(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, cx| {
        let open = cell(false, cx);
        move |_, cx| {
            let (show, hide) = (open.clone(), open.clone());
            div()
                .child(
                    Button::new("open")
                        .child(mark("open", "Open"))
                        .on_click(move |_, _, cx| set(&show, true, cx)),
                )
                .child(
                    Sheet::new("sheet", "Filters", *open.read(cx))
                        .side(SheetSide::Left)
                        .on_open_change(move |open, _, cx| set(&hide, *open, cx))
                        .child(mark("content", "Content")),
                )
                .into_any_element()
        }
    });
    click("open", cx);
    let content = cx.debug_bounds("content").unwrap();
    assert!(
        content.left() >= px(0.) && content.left() < px(40.),
        "{content:?}"
    );
    click("content", cx);
    assert!(cx.debug_bounds("content").is_some());
    press("escape", cx);
    assert!(cx.debug_bounds("content").is_none());
    // The focus returned to the button.
    press("enter", cx);
    assert!(cx.debug_bounds("content").is_some());
    click_outside(cx);
    assert!(cx.debug_bounds("content").is_none());
}

#[gpui::test]
fn a_popover_opens_and_closes(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            div()
                .flex()
                .child(
                    Popover::new("popover")
                        .trigger(|_, _, _| mark("trigger", Button::new("trigger").child("View")))
                        .content(|_, _, _| mark("content", "Content")),
                )
                .into_any_element()
        }
    });
    click("trigger", cx);
    assert!(cx.debug_bounds("content").is_some());
    click("content", cx);
    assert!(cx.debug_bounds("content").is_some());
    press("escape", cx);
    assert!(cx.debug_bounds("content").is_none());
    click("trigger", cx);
    click_outside(cx);
    assert!(cx.debug_bounds("content").is_none());
}

#[gpui::test]
fn hover_card_and_tooltip_appear_under_the_mouse(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            div()
                .flex()
                .gap_8()
                .child(
                    HoverCard::new("card")
                        .trigger(mark("person", "Ana"))
                        .content(|_, _| mark("card", "Ana Pérez")),
                )
                .child(
                    div()
                        .id("save")
                        .debug_selector(|| "save".into())
                        .child("Save")
                        .tooltip(tooltip("Ctrl+S")),
                )
                .into_any_element()
        }
    });
    let person = center("person", cx);
    cx.simulate_mouse_move(person, None, Modifiers::default());
    cx.executor().advance_clock(Duration::from_secs(1));
    settle(cx);
    assert!(cx.debug_bounds("card").is_some());
    let save = center("save", cx);
    cx.simulate_mouse_move(save, None, Modifiers::default());
    cx.executor().advance_clock(Duration::from_secs(1));
    settle(cx);
    assert!(cx.debug_bounds("card").is_none());
}

#[gpui::test]
fn a_toast_runs_its_action_and_expires(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, _| |_, _| div().into_any_element());
    let show = |cx: &mut gpui::VisualTestContext| {
        let log = log.clone();
        cx.update(|window, cx| {
            let toast = Toast::new("Task deleted")
                .description("It can be recovered")
                .action("Undo", move |_, _| log.push("undo"));
            toast::show(toast, window, cx);
        });
        settle(cx);
    };
    // The notification is at the bottom right: "Undo", with the close button to its right.
    let corner = cx.update(|window, _| {
        let size = window.viewport_size();
        gpui::point(size.width, size.height)
    });
    let action = corner - gpui::point(px(16. + 17. + 28. + 12. + 40.), px(16. + 37.));
    show(cx);
    click_at(action, cx);
    assert_eq!(log.take(), ["undo"]);
    // Without the mouse over it, it goes away by itself.
    cx.simulate_mouse_move(gpui::point(px(5.), px(5.)), None, Modifiers::default());
    settle(cx);
    show(cx);
    for _ in 0..160 {
        cx.executor().advance_clock(Duration::from_millis(50));
        cx.run_until_parked();
    }
    settle(cx);
    click_at(action, cx);
    assert!(log.take().is_empty());
}
