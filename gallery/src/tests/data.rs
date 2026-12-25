use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Modifiers, MouseButton, Render,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};

use super::{Log, center, click, click_at, mark, press, settle, stage};
use crate::ui::{
    components::{
        chart::Chart,
        dock::{DockLayout, DockPlacement, Panel, PanelEvent, dock_area},
        grid_layout::{GridArea, GridItem, GridLayout, GridLayoutState},
        markdown::Markdown,
        nav_stack::{NavMotion, NavStack, NavStackState},
        questionnaire::{
            Questionnaire, QuestionnaireChoiceDefinition, QuestionnaireEvent,
            QuestionnaireItemDefinition, QuestionnaireState,
        },
        resizable::{h_resizable, resizable_panel},
        scroll_area::ScrollArea,
        selectable_text::SelectableText,
        virtual_list::{VirtualListScrollHandle, virtual_list},
    },
    headless::dock::PanelView,
};

fn drag(
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
    cx: &mut VisualTestContext,
) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(from, None, none);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    for step in 1..=4 {
        let at = from + (to - from) * (step as f32 / 4.);
        cx.simulate_mouse_move(at, MouseButton::Left, none);
        settle(cx);
    }
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(cx);
}

#[gpui::test]
fn text_is_selected_and_copied(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            div()
                .w(px(400.))
                .child(mark("plain", SelectableText::new("plain", "Texto simple")))
                .child(mark(
                    "rich",
                    Markdown::new("rich", "Una **palabra** fuerte"),
                ))
                .into_any_element()
        }
    });
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };
    let copied = |name: &'static str, cx: &mut VisualTestContext| {
        let bounds = cx.debug_bounds(name).unwrap();
        let y = bounds.center().y;
        drag(
            point(bounds.left() + px(1.), y),
            point(bounds.right() - px(1.), y),
            cx,
        );
        cx.simulate_keystrokes(copy);
        cx.read_from_clipboard().and_then(|item| item.text())
    };
    assert_eq!(copied("plain", cx).as_deref(), Some("Texto simple"));
    assert_eq!(copied("rich", cx).as_deref(), Some("Una palabra fuerte"));
}

struct Rows {
    scroll: VirtualListScrollHandle,
    drawn: Rc<Cell<(usize, usize)>>,
}

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawn = self.drawn.clone();
        div().w(px(200.)).h(px(200.)).child(virtual_list(
            "rows",
            cx.entity(),
            (0..1000).map(|_| px(20.)),
            &self.scroll,
            cx,
            move |_, range, _, _| {
                drawn.set((range.start, range.end));
                range
                    .map(|row| div().h(px(20.)).child(row.to_string()))
                    .collect()
            },
        ))
    }
}

#[gpui::test]
fn a_virtual_list_draws_only_what_is_visible(cx: &mut TestAppContext) {
    let drawn = Rc::new(Cell::new((0, 0)));
    let scroll = VirtualListScrollHandle::new();
    let cx = stage(cx, |_, cx| {
        let rows = cx.new(|_| Rows {
            scroll: scroll.clone(),
            drawn: drawn.clone(),
        });
        move |_, _| rows.clone().into_any_element()
    });
    let (start, end) = drawn.get();
    assert!(start == 0 && (10..30).contains(&end), "{start}..{end}");
    scroll.scroll_to_item(500, gpui::ScrollStrategy::Top);
    settle(cx);
    let (start, end) = drawn.get();
    assert!(start > 480 && start <= 500 && end < 540, "{start}..{end}");
}

#[gpui::test]
fn a_scroll_area_moves_its_content(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            ScrollArea::new("area")
                .w(px(200.))
                .h(px(100.))
                .children((0..20).map(|row| div().h(px(20.)).child(row.to_string())))
                .child(mark("last", "Final"))
                .into_any_element()
        }
    });
    let before = cx.debug_bounds("last").unwrap().top();
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(50.), px(50.)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-1000.))),
        ..Default::default()
    });
    settle(cx);
    let after = cx.debug_bounds("last").unwrap().top();
    assert!(before > px(300.) && after < px(100.), "{before} {after}");
}

#[gpui::test]
fn a_scroll_area_scrolls_its_padding_and_keeps_gaps(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            let row = |name| {
                div()
                    .flex_none()
                    .h(px(80.))
                    .debug_selector(move || name)
                    .child("Fila")
            };
            ScrollArea::new("area")
                .w(px(200.))
                .h(px(100.))
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(row("first".into()))
                .child(row("second".into()))
                .into_any_element()
        }
    });
    let (first, second) = (
        cx.debug_bounds("first").unwrap(),
        cx.debug_bounds("second").unwrap(),
    );
    assert_eq!(first.top(), px(16.));
    assert_eq!(second.top() - first.bottom(), px(16.));
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(50.), px(50.)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-1000.))),
        ..Default::default()
    });
    settle(cx);
    assert_eq!(cx.debug_bounds("second").unwrap().bottom(), px(84.));
}

#[gpui::test]
fn a_resizable_panel_follows_its_handle(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            div()
                .w(px(600.))
                .h(px(200.))
                .child(
                    h_resizable("panels")
                        .child(
                            resizable_panel()
                                .size(px(200.))
                                .child(div().size_full().debug_selector(|| "left".into())),
                        )
                        .child(resizable_panel().child(div().size_full())),
                )
                .into_any_element()
        }
    });
    let left = cx.debug_bounds("left").unwrap();
    assert_eq!(left.size.width, px(200.));
    drag(
        point(left.right(), px(100.)),
        point(left.right() + px(80.), px(100.)),
        cx,
    );
    let width = cx.debug_bounds("left").unwrap().size.width;
    assert!((width - px(280.)).abs() < px(3.), "{width}");
}

#[gpui::test]
fn charts_draw_and_answer_the_mouse(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        |_, _| {
            let data = [("Lun", 3.), ("Mar", -2.), ("Mié", 7.)];
            div()
                .children([
                    mark("bar", Chart::bar("bar", "Barras").data(data).h(px(120.))),
                    mark("line", Chart::line("line", "Línea").data(data).h(px(120.))),
                    mark("area", Chart::area("area", "Área").data(data).h(px(120.))),
                    mark("pie", Chart::pie("pie", "Torta").data(data).h(px(120.))),
                    mark("empty", Chart::bar("empty", "Vacío").h(px(20.))),
                ])
                .into_any_element()
        }
    });
    for name in ["bar", "line", "area", "pie", "empty"] {
        let bounds = cx.debug_bounds(name).unwrap();
        for x in [0.2, 0.5, 0.8] {
            let at = bounds.origin + point(bounds.size.width * x, bounds.size.height * 0.5);
            cx.simulate_mouse_move(at, None, Modifiers::default());
            settle(cx);
        }
    }
}

struct Page(&'static str);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        mark(self.0, self.0)
    }
}

#[gpui::test]
fn a_nav_stack_goes_and_comes_back(cx: &mut TestAppContext) {
    let mut state = None;
    let cx = stage(cx, |_, cx| {
        let stack = cx.new(|cx| {
            let mut stack = NavStackState::new();
            stack.push(cx.new(|_| Page("root")), NavMotion::Immediate, cx);
            stack
        });
        state = Some(stack.clone());
        move |_, _| {
            div()
                .size_full()
                .child(NavStack::new(&stack))
                .into_any_element()
        }
    });
    let state = state.unwrap();
    assert!(cx.debug_bounds("root").is_some());
    state.update(cx, |stack, cx| {
        let page = cx.new(|_| Page("detail"));
        stack.push(page, NavMotion::Animated, cx);
    });
    settle(cx);
    assert_eq!(cx.debug_bounds("detail").unwrap().left(), px(0.));
    assert!(cx.debug_bounds("root").is_none());
    state.update(cx, |stack, cx| {
        stack.pop(NavMotion::Animated, cx);
    });
    settle(cx);
    assert_eq!(cx.debug_bounds("root").unwrap().left(), px(0.));
    assert!(cx.debug_bounds("detail").is_none());
}

#[gpui::test]
fn a_questionnaire_validates_and_submits(cx: &mut TestAppContext) {
    let log = Log::default();
    let mut state = None;
    let cx = stage(cx, |_, cx| {
        let choice =
            |value: &str| QuestionnaireChoiceDefinition::new(value.to_owned(), value.to_owned());
        let items = vec![
            QuestionnaireItemDefinition::new("one", "¿Una?")
                .with_required(true)
                .with_choices([choice("a"), choice("b")]),
            QuestionnaireItemDefinition::new("many", "¿Varias?")
                .with_multiple(true)
                .with_choices([choice("c"), choice("d")]),
        ];
        let questions = cx.new(|cx| QuestionnaireState::new(items, cx).unwrap());
        let log = log.clone();
        cx.subscribe(&questions, move |_, event, _| {
            if let QuestionnaireEvent::Submit(answers) = event {
                let one = answers.answer("one").unwrap().choices().join(",");
                let many = answers.answer("many").unwrap().choices().join(",");
                log.push(format!("{one} {many}"));
            }
        })
        .detach();
        state = Some(questions.clone());
        move |_, _| Questionnaire::new(&questions).into_any_element()
    });
    let state = state.unwrap();
    let current = |cx: &mut VisualTestContext| {
        state.read_with(cx, |state, _| state.current_item().cloned().unwrap())
    };
    let run =
        |f: fn(&mut QuestionnaireState, &mut Window, &mut Context<QuestionnaireState>) -> bool,
         cx: &mut VisualTestContext| {
            let done = cx.update(|window, cx| state.update(cx, |state, cx| f(state, window, cx)));
            settle(cx);
            done
        };
    assert!(!run(QuestionnaireState::confirm_current, cx));
    assert_eq!(current(cx), "one");
    assert!(state.read_with(cx, |state, _| state.error("one").is_some()));
    state.update(cx, |state, cx| {
        state.activate_choice("one", "b", cx).unwrap()
    });
    if current(cx) == "one" {
        run(QuestionnaireState::confirm_current, cx);
    }
    assert_eq!(current(cx), "many");
    for value in ["c", "d"] {
        state.update(cx, |state, cx| {
            state.activate_choice("many", value, cx).unwrap()
        });
    }
    run(QuestionnaireState::submit, cx);
    assert_eq!(log.take(), ["b c,d"]);
}

#[gpui::test]
fn a_grid_moves_an_item_by_dragging(cx: &mut TestAppContext) {
    let mut state = None;
    let cx = stage(cx, |_, cx| {
        let grid = cx.new(|cx| {
            GridLayoutState::new(cx).cols(4).default_areas([
                GridArea::new("a").col(0).row(0).col_span(2).row_span(2),
                GridArea::new("b").col(2).row(0).col_span(2).row_span(2),
            ])
        });
        state = Some(grid.clone());
        move |_, _| {
            div()
                .w(px(800.))
                .child(
                    GridLayout::new("grid", &grid)
                        .item(GridItem::new("a").child(mark("a", "A")))
                        .item(GridItem::new("b").child(mark("b", "B"))),
                )
                .into_any_element()
        }
    });
    let (a, b) = (center("a", cx), center("b", cx));
    drag(a, b, cx);
    let column = state
        .unwrap()
        .read_with(cx, |state, _| state.area("a").unwrap().col);
    assert_eq!(column, 2);
}

struct Tool {
    name: &'static str,
    focus: FocusHandle,
}

impl Tool {
    fn build(name: &'static str, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self {
            name,
            focus: cx.focus_handle(),
        })
    }
}

impl EventEmitter<PanelEvent> for Tool {}

impl Focusable for Tool {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Panel for Tool {
    fn panel_name(&self) -> &'static str {
        self.name
    }
}

impl Render for Tool {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        mark(self.name, self.name)
    }
}

#[gpui::test]
fn a_dock_changes_tabs_and_moves_panels(cx: &mut TestAppContext) {
    let mut area = None;
    let cx = stage(cx, |window, cx| {
        let title = |panel: &dyn PanelView, cx: &App| panel.panel_name(cx).into();
        let dock = dock_area("dock", title, window, cx);
        dock.update(cx, |dock, cx| {
            let center = DockLayout::h_split()
                .child(
                    DockLayout::tabs()
                        .panel(Tool::build("one", cx))
                        .panel(Tool::build("two", cx)),
                    None,
                )
                .child(DockLayout::tabs().panel(Tool::build("three", cx)), None);
            dock.set_center(center, window, cx);
            let side = DockLayout::tabs().panel(Tool::build("side", cx));
            dock.set_dock(DockPlacement::Left, side, window, cx);
        });
        area = Some(dock.clone());
        move |_, _| div().size_full().child(dock.clone()).into_any_element()
    });
    let area = area.unwrap();
    for name in ["side", "one", "three"] {
        assert!(cx.debug_bounds(name).is_some(), "{name}");
    }
    assert!(cx.debug_bounds("two").is_none());
    let one = cx.debug_bounds("one").unwrap().origin;
    // La segunda pestaña, sobre el contenido del grupo.
    let second = one + point(px(95.), px(-17.));
    click_at(second, cx);
    assert!(cx.debug_bounds("two").is_some());
    assert!(cx.debug_bounds("one").is_none());

    // Al arrastrarla al centro del otro grupo, pasa a ser una de sus pestañas.
    let three = cx.debug_bounds("three").unwrap();
    let target = point(three.center().x, three.top() + px(500.));
    drag(second, target, cx);
    assert!(cx.debug_bounds("two").is_some());
    assert!(cx.debug_bounds("one").is_some());
    assert!(cx.debug_bounds("three").is_none());

    // El lateral cambia de ancho con su borde.
    let width = |cx: &mut VisualTestContext| {
        area.read_with(cx, |area, _| area.dock_size(DockPlacement::Left).unwrap())
    };
    let before = width(cx);
    drag(
        point(before - px(3.), px(300.)),
        point(before + px(57.), px(300.)),
        cx,
    );
    let after = width(cx);
    assert!(after > before + px(40.), "{before} {after}");
    press("escape", cx);
    click("side", cx);
}
