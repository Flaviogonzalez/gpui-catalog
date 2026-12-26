use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, Entity, FocusHandle, Focusable as _, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};

use crate::{
    components::{
        button::Button,
        dialog::{Dialog, DialogHandle},
        input::{Input, InputEvent, TextInput},
    },
    styles::root::Root,
};

struct Harness {
    input: Entity<TextInput>,
    inner: Entity<TextInput>,
    dialog: DialogHandle,
    trigger: FocusHandle,
    disabled: bool,
    clicks: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let button = |id: &'static str| {
            let clicks = self.clicks.clone();
            Button::new(id)
                .child(id)
                .on_click(move |_, _, _| clicks.borrow_mut().push(id))
        };
        div()
            .size_full()
            .child(Input::new(&self.input).disabled(self.disabled).w(px(200.)))
            .child(button("trigger").track_focus(&self.trigger))
            .child(button("off").disabled(true))
            .child(
                Dialog::new("dialog", "Test", &self.dialog)
                    .child(Input::new(&self.inner))
                    .child(button("accept")),
            )
    }
}

fn mount(cx: &mut TestAppContext) -> (Entity<Harness>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::registry::init(cx);
    });
    let slot = Rc::new(RefCell::new(None));
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| Harness {
            input: cx.new(TextInput::new),
            inner: cx.new(TextInput::new),
            dialog: DialogHandle::new(false),
            trigger: cx.focus_handle(),
            disabled: false,
            clicks: Rc::default(),
        });
        slot.replace(Some(view.clone()));
        Root::new(view, window, cx)
    });
    let view = slot.take().unwrap();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (view, cx)
}

fn focus_input(view: &Entity<Harness>, cx: &mut VisualTestContext) {
    let input = view.read_with(cx, |view, _| view.input.clone());
    cx.update(|window, cx| input.focus_handle(cx).focus(window, cx));
    cx.run_until_parked();
}

fn value(view: &Entity<Harness>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| view.input.read(cx).value().to_string())
}

fn word(key: &str) -> String {
    let modifier = if cfg!(target_os = "macos") {
        "alt"
    } else {
        "ctrl"
    };
    format!("{modifier}-{key}")
}

/// Presses and releases: a button activates when the key is released.
fn press(key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
}

/// Replaces `secondary` with Cmd or Ctrl.
fn command(keys: &str) -> String {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    keys.replace("secondary", modifier)
}

#[gpui::test]
fn types_and_deletes_by_word(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    focus_input(&view, cx);
    cx.simulate_input("camión ñandú  sur");
    cx.simulate_keystrokes(&word("backspace"));
    assert_eq!(value(&view, cx), "camión ñandú  ");
    cx.simulate_keystrokes(&word("backspace"));
    assert_eq!(value(&view, cx), "camión ");
    cx.simulate_keystrokes("home");
    cx.simulate_keystrokes(&word("delete"));
    assert_eq!(value(&view, cx), " ");
    cx.simulate_keystrokes("backspace backspace");
    assert_eq!(value(&view, cx), " ");
}

#[gpui::test]
fn moves_and_selects_by_word(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    focus_input(&view, cx);
    cx.simulate_input("one two three");
    cx.simulate_keystrokes(&format!("home {} {}", word("right"), word("shift-right")));
    cx.simulate_input("X");
    assert_eq!(value(&view, cx), "oneX three");
    cx.simulate_keystrokes(&word("left"));
    cx.simulate_input("Y");
    assert_eq!(value(&view, cx), "YoneX three");
    cx.simulate_keystrokes("shift-end backspace");
    assert_eq!(value(&view, cx), "Y");
}

#[gpui::test]
fn undoes_and_redoes(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    focus_input(&view, cx);
    cx.simulate_input("hello");
    cx.simulate_keystrokes(&command("secondary-z"));
    assert_eq!(value(&view, cx), "");
    cx.simulate_keystrokes(&command("secondary-shift-z"));
    assert_eq!(value(&view, cx), "hello");
    cx.simulate_keystrokes(&command("secondary-z secondary-z"));
    assert_eq!(value(&view, cx), "");
}

#[gpui::test]
fn copies_cuts_and_pastes_one_line(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    focus_input(&view, cx);
    cx.simulate_input("abc");
    cx.simulate_keystrokes(&command("secondary-a secondary-x"));
    assert_eq!(value(&view, cx), "");
    cx.simulate_keystrokes(&command("secondary-v secondary-v"));
    assert_eq!(value(&view, cx), "abcabc");
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("1\r\n2\n3".into()));
    cx.simulate_keystrokes(&command("secondary-a secondary-v"));
    assert_eq!(value(&view, cx), "1 2 3");
}

#[gpui::test]
fn emits_change_and_enter(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    let events = Rc::new(RefCell::new(Vec::new()));
    let input = view.read_with(cx, |view, _| view.input.clone());
    let _subscription = cx.update(|_, cx| {
        let events = events.clone();
        cx.subscribe(&input, move |_, event: &InputEvent, _| {
            events.borrow_mut().push(event.clone())
        })
    });
    focus_input(&view, cx);
    cx.simulate_input("a");
    cx.simulate_keystrokes("left enter");
    assert_eq!(*events.borrow(), [InputEvent::Change, InputEvent::Enter]);
}

#[gpui::test]
fn double_click_selects_a_word_and_scrolled_text_maps_to_the_pointer(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    let click = |x: f32, count: usize, cx: &mut VisualTestContext| {
        cx.simulate_event(MouseDownEvent {
            position: point(px(x), px(18.)),
            modifiers: Modifiers::default(),
            button: MouseButton::Left,
            click_count: count,
            first_mouse: false,
        });
        cx.simulate_mouse_up(
            point(px(x), px(18.)),
            MouseButton::Left,
            Modifiers::default(),
        );
    };
    click(20., 1, cx);
    cx.simulate_input("one two");
    click(20., 2, cx);
    cx.simulate_input("X");
    assert_eq!(value(&view, cx), "X two");

    // Wider than the field: the end is visible, so a click on the right lands
    // near the end, and one on the left lands far from the start.
    cx.simulate_keystrokes(&command("secondary-a"));
    cx.simulate_input(&"a".repeat(200));
    click(185., 1, cx);
    cx.simulate_input("|");
    let end = value(&view, cx).find('|').unwrap();
    assert!(end > 190, "{end}");
    click(15., 1, cx);
    cx.simulate_input("<");
    let start = value(&view, cx).find('<').unwrap();
    assert!(start > 100 && start < end, "{start}");
}

#[gpui::test]
fn a_disabled_input_ignores_typing_and_tab(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    view.update(cx, |view, cx| {
        view.disabled = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_click(point(px(20.), px(18.)), Modifiers::default());
    cx.simulate_input("x");
    assert_eq!(value(&view, cx), "");
    cx.simulate_keystrokes("tab");
    let trigger = view.read_with(cx, |view, _| view.trigger.clone());
    cx.update(|window, _| assert!(trigger.is_focused(window)));
}

#[gpui::test]
fn a_dialog_traps_tab_and_returns_focus(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    let (trigger, inner, handle, clicks) = view.read_with(cx, |view, cx| {
        (
            view.trigger.clone(),
            view.inner.focus_handle(cx),
            view.dialog.clone(),
            view.clicks.clone(),
        )
    });
    cx.update(|window, cx| {
        trigger.focus(window, cx);
        handle.open(window, cx);
    });
    cx.run_until_parked();

    cx.simulate_keystrokes("tab");
    cx.update(|window, _| assert!(inner.is_focused(window)));
    // Enter in the field does not close the dialog.
    cx.simulate_keystrokes("enter");
    assert!(handle.is_open());
    cx.simulate_keystrokes("tab");
    press("enter", cx);
    assert_eq!(*clicks.borrow(), ["accept"]);
    cx.simulate_keystrokes("tab");
    cx.update(|window, _| assert!(inner.is_focused(window)));
    cx.simulate_keystrokes("shift-tab");
    press("space", cx);
    assert_eq!(*clicks.borrow(), ["accept", "accept"]);

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!handle.is_open());
    cx.update(|window, _| assert!(trigger.is_focused(window)));
}

#[gpui::test]
fn a_dialog_closes_only_from_the_backdrop(cx: &mut TestAppContext) {
    let (view, cx) = mount(cx);
    let handle = view.read_with(cx, |view, _| view.dialog.clone());
    cx.update(|window, cx| handle.open(window, cx));
    cx.run_until_parked();
    let center = cx.update(|window, _| {
        let size = window.viewport_size();
        point(size.width / 2., size.height / 2.)
    });
    cx.simulate_click(center, Modifiers::default());
    assert!(handle.is_open());
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::default());
    cx.run_until_parked();
    assert!(!handle.is_open());
}
