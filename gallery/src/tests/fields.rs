use gpui::{Entity, Focusable, TestAppContext, VisualTestContext, div, point, prelude::*, px};
use jiff::civil::date;

use super::{Log, center, click, click_at, mark, press, settle, stage};
use crate::components::{
    calendar::{CalendarState, Date},
    color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState},
    date_picker::DatePicker,
    editor::{Editor, EditorState},
    number_input::{InputState, NumberInput},
    otp_input::{OtpEvent, OtpInput, OtpState},
    slider::{Slider, SliderEvent, SliderState, SliderValue},
    textarea::{Textarea, TextareaState},
    time_field::{TimeField, TimeFieldState},
};

fn focus<T: Focusable>(state: &Entity<T>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let focus = state.focus_handle(cx);
        focus.focus(window, cx);
    });
    settle(cx);
}

#[gpui::test]
fn a_slider_moves_with_arrows_and_the_mouse(cx: &mut TestAppContext) {
    let log = Log::default();
    let mut state = None;
    let cx = stage(cx, |_, cx| {
        let slider = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(10.)
                .default_value(50.)
        });
        let log = log.clone();
        cx.subscribe(&slider, move |_, event, _| {
            if let SliderEvent::Change(value) = event {
                log.push(value.end());
            }
        })
        .detach();
        state = Some(slider.clone());
        move |_, _| {
            div()
                .w(px(300.))
                .child(mark("slider", Slider::new(&slider, "Volume")))
                .into_any_element()
        }
    });
    press("tab", cx);
    press("right", cx);
    press("left", cx);
    press("left", cx);
    assert_eq!(log.take(), ["60", "50", "40"]);
    let at = center("slider", cx) + point(px(150. - 30.), px(0.));
    click_at(at, cx);
    assert_eq!(log.take(), ["90"]);
    state.unwrap().read_with(cx, |state, _| {
        assert_eq!(state.value(), SliderValue::Single(90.));
    });
}

#[gpui::test]
fn a_number_input_steps_inside_its_bounds(cx: &mut TestAppContext) {
    let mut state = None;
    let cx = stage(cx, |window, cx| {
        let number = cx.new(|cx| {
            InputState::new(window, cx)
                .min(0.)
                .max(3.)
                .step(2.)
                .default_value("1")
        });
        state = Some(number.clone());
        move |_, _| {
            div()
                .w(px(200.))
                .child(mark("number", NumberInput::new(&number, "Quantity")))
                .into_any_element()
        }
    });
    let state = state.unwrap();
    let value = |cx: &mut VisualTestContext| state.read_with(cx, |state, _| state.value());
    focus(&state, cx);
    press("up", cx);
    assert_eq!(value(cx), "3");
    press("up", cx);
    assert_eq!(value(cx), "3");
    let minus = cx.debug_bounds("number").unwrap();
    click_at(minus.origin + point(px(18.), px(18.)), cx);
    assert_eq!(value(cx), "1");
}

#[gpui::test]
fn an_otp_input_completes(cx: &mut TestAppContext) {
    let log = Log::default();
    let mut state = None;
    let cx = stage(cx, |window, cx| {
        let otp = cx.new(|cx| OtpState::new(4, window, cx));
        let log = log.clone();
        cx.subscribe(&otp, move |otp, event, cx| {
            if let OtpEvent::Complete = event {
                log.push(otp.read(cx).value());
            }
        })
        .detach();
        state = Some(otp.clone());
        move |_, _| {
            div()
                .child(mark("otp", OtpInput::new(&otp)))
                .into_any_element()
        }
    });
    let at = cx.debug_bounds("otp").unwrap().origin + point(px(10.), px(10.));
    click_at(at, cx);
    cx.simulate_input("12x3");
    settle(cx);
    assert!(log.take().is_empty());
    cx.simulate_input("4");
    settle(cx);
    assert_eq!(log.take(), ["1234"]);
}

#[gpui::test]
fn a_time_field_types_by_parts(cx: &mut TestAppContext) {
    let mut state = None;
    let cx = stage(cx, |window, cx| {
        let time = cx.new(|cx| TimeFieldState::new(window, cx));
        state = Some(time.clone());
        move |_, _| TimeField::new("time", &time).into_any_element()
    });
    let state = state.unwrap();
    focus(&state, cx);
    cx.simulate_keystrokes("1 4 3 0");
    press("up", cx);
    state.read_with(cx, |state, _| {
        assert_eq!((state.time().hour(), state.time().minute()), (14, 31));
    });
}

#[gpui::test]
fn a_date_picker_closes_when_the_date_is_complete(cx: &mut TestAppContext) {
    let mut states = None;
    let cx = stage(cx, |window, cx| {
        let day = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(date(2026, 3, 10), window, cx);
            state
        });
        let range = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            let from = Some(date(2026, 3, 10));
            state.set_date(Date::Range(from, from), window, cx);
            state
        });
        states = Some((day.clone(), range.clone()));
        move |_, _| {
            div()
                .w(px(240.))
                .child(mark("day", DatePicker::new("day", &day)))
                .child(mark("range", DatePicker::new("range", &range)))
                .into_any_element()
        }
    });
    let (day, range) = states.unwrap();
    press("tab", cx);
    press("enter", cx);
    press("right", cx);
    press("enter", cx);
    day.read_with(cx, |state, _| {
        assert_eq!(state.date(), Date::Single(Some(date(2026, 3, 11))));
    });
    // Closed: the arrow key no longer reaches the calendar.
    press("right enter escape", cx);
    day.read_with(cx, |state, _| {
        assert_eq!(state.date(), Date::Single(Some(date(2026, 3, 11))));
    });

    click("range", cx);
    // Second week, Tuesday and Thursday: 42 px of header, 32 of weekdays and 32 per week.
    let field = cx.debug_bounds("range").unwrap();
    let cell = |week: f32, day: f32| {
        point(
            field.left() + px(13. + 18. + 36. * day),
            field.bottom() + px(4. + 13. + 32. + 8. + 32. + 16. + 32. * week),
        )
    };
    click_at(cell(2., 1.), cx);
    range.read_with(cx, |state, _| assert!(!state.date().is_complete()));
    click_at(cell(2., 3.), cx);
    range.read_with(cx, |state, _| {
        assert_eq!(
            state.date(),
            Date::Range(Some(date(2026, 3, 10)), Some(date(2026, 3, 12)))
        );
    });
}

#[gpui::test]
fn a_color_picker_takes_a_swatch(cx: &mut TestAppContext) {
    let log = Log::default();
    let mut state = None;
    let cx = stage(cx, |window, cx| {
        let color = cx.new(|cx| ColorPickerState::new(window, cx));
        let log = log.clone();
        cx.subscribe(&color, move |_, event, _| {
            let ColorPickerEvent::Change(color) = event;
            log.push(color.is_some());
        })
        .detach();
        state = Some(color.clone());
        move |_, _| {
            div()
                .w(px(280.))
                .child(mark(
                    "color",
                    ColorPicker::new("color", &color, "Color").swatches([gpui::red()]),
                ))
                .into_any_element()
        }
    });
    click("color", cx);
    let state = state.unwrap();
    assert!(state.read_with(cx, |state, _| state.is_open()));
    let field = cx.debug_bounds("color").unwrap();
    click_at(
        field.bottom_left() + point(px(17. + 12.), px(4. + 17. + 12.)),
        cx,
    );
    assert_eq!(log.take(), ["true"]);
    state.read_with(cx, |state, _| {
        assert_eq!(state.value(), Some(gpui::red()));
    });
    press("escape", cx);
    assert!(!state.read_with(cx, |state, _| state.is_open()));
}

#[gpui::test]
fn textarea_and_editor_take_several_lines(cx: &mut TestAppContext) {
    let mut states = None;
    let cx = stage(cx, |window, cx| {
        let text = cx.new(|cx| TextareaState::new(window, cx).rows(3));
        let code = cx.new(|cx| EditorState::new(window, cx).line_number(true));
        states = Some((text.clone(), code.clone()));
        move |_, _| {
            div()
                .w(px(300.))
                .child(Textarea::new(&text))
                .child(Editor::new(&code))
                .into_any_element()
        }
    });
    let (text, code) = states.unwrap();
    focus(&text, cx);
    cx.simulate_input("one");
    press("enter", cx);
    cx.simulate_input("two");
    text.read_with(cx, |state, _| assert_eq!(state.value(), "one\ntwo"));
    focus(&code, cx);
    cx.simulate_input("fn main() {}");
    press("enter", cx);
    code.read_with(cx, |state, _| {
        assert!(
            state.value().starts_with("fn main() {}"),
            "{}",
            state.value()
        );
        assert!(state.value().contains('\n'));
    });
}
