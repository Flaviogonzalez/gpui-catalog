use gpui::{
    Entity, Focusable as _, Pixels, Point, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};

use super::{Log, cell, center, click, click_at, click_outside, mark, press, set, stage};
use crate::ui::components::{
    combobox::Combobox,
    dialog::{Dialog, DialogHandle},
    select::Select,
    tree::{Tree, TreeEvent, TreeItem, TreeState},
};

const FRUITS: [(&str, &str); 3] = [("p", "Pera"), ("m", "Manzana"), ("u", "Uva")];

fn select(value: &Entity<String>, log: &Log, cx: &gpui::App) -> Select {
    let (target, log) = (value.clone(), log.clone());
    let select = Select::new("fruit", "Fruta")
        .placeholder("Elija una fruta")
        .value(value.read(cx).clone())
        .on_change(move |next, _, cx| {
            log.push(next);
            set(&target, next.to_string(), cx);
        });
    FRUITS
        .into_iter()
        .fold(select, |select, (value, label)| select.option(value, label))
}

/// La fila `index` de la lista abierta debajo de un campo.
fn row(field: &'static str, index: f32, cx: &mut VisualTestContext) -> Point<Pixels> {
    let field = cx.debug_bounds(field).unwrap();
    point(
        field.left() + px(30.),
        field.bottom() + px(4. + 5. + 16. + 32. * index),
    )
}

#[gpui::test]
fn a_select_chooses_with_the_keyboard(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (value, log) = (cell(String::new(), cx), log.clone());
        move |_, cx| mark("field", select(&value, &log, cx)).into_any_element()
    });
    press("tab", cx);
    press("enter", cx);
    press("down", cx);
    press("down", cx);
    press("enter", cx);
    assert_eq!(log.take(), ["m"]);
    // Abre sobre lo elegido, y Escape cierra sin cambiarlo.
    press("enter", cx);
    press("down", cx);
    press("escape", cx);
    press("enter", cx);
    press("up", cx);
    press("enter", cx);
    assert_eq!(log.take(), ["p"]);
}

#[gpui::test]
fn a_select_chooses_with_the_mouse(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (value, log) = (cell(String::new(), cx), log.clone());
        move |_, cx| mark("field", select(&value, &log, cx)).into_any_element()
    });
    click("field", cx);
    let last = row("field", 2., cx);
    click_at(last, cx);
    assert_eq!(log.take(), ["u"]);
    // Un segundo clic en el campo la cierra, igual que un clic afuera.
    click("field", cx);
    click("field", cx);
    click_at(last, cx);
    click("field", cx);
    click_outside(cx);
    click_at(last, cx);
    assert!(log.take().is_empty());
}

#[gpui::test]
fn a_select_without_room_below_opens_above(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (value, log) = (cell(String::new(), cx), log.clone());
        move |_, cx| {
            div()
                .absolute()
                .bottom_0()
                .w(px(300.))
                .child(mark("field", select(&value, &log, cx)))
                .into_any_element()
        }
    });
    click("field", cx);
    let field = cx.debug_bounds("field").unwrap();
    // La última fila queda pegada al campo, del lado de arriba.
    click_at(field.origin + point(px(30.), px(-4. - 5. - 16.)), cx);
    assert_eq!(log.take(), ["u"]);
}

#[gpui::test]
fn escape_closes_the_list_before_the_dialog(cx: &mut TestAppContext) {
    let (log, handle) = (Log::default(), DialogHandle::new(false));
    let cx = stage(cx, |_, cx| {
        let (value, log, handle) = (cell(String::new(), cx), log.clone(), handle.clone());
        move |_, cx| {
            Dialog::new("dialog", "Prueba", &handle)
                .child(mark("field", select(&value, &log, cx)))
                .into_any_element()
        }
    });
    cx.update(|window, cx| handle.open(window, cx));
    super::settle(cx);
    click("field", cx);
    press("escape", cx);
    assert!(handle.is_open());
    // La lista se dibuja encima del diálogo.
    click("field", cx);
    let first = row("field", 0., cx);
    click_at(first, cx);
    assert_eq!(log.take(), ["p"]);
    assert!(handle.is_open());
    press("escape", cx);
    assert!(!handle.is_open());
}

#[gpui::test]
fn a_combobox_filters_and_returns_focus(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = stage(cx, |_, cx| {
        let (value, log) = (cell(String::new(), cx), log.clone());
        move |_, cx| {
            let (target, log) = (value.clone(), log.clone());
            let combobox = Combobox::new("fruit", "Fruta")
                .value(value.read(cx).clone())
                .on_change(move |next, _, cx| {
                    log.push(next);
                    set(&target, next.to_string(), cx);
                });
            mark(
                "field",
                FRUITS
                    .into_iter()
                    .fold(combobox, |field, (value, label)| field.option(value, label)),
            )
            .into_any_element()
        }
    });
    press("tab", cx);
    press("enter", cx);
    cx.simulate_input("uv");
    press("enter", cx);
    assert_eq!(log.take(), ["u"]);
    // El foco volvió al campo: Enter lo abre otra vez, con la búsqueda vacía.
    press("enter", cx);
    press("down", cx);
    press("down", cx);
    press("enter", cx);
    assert_eq!(log.take(), ["m"]);
    press("enter", cx);
    cx.simulate_input("zzz");
    press("enter", cx);
    press("escape", cx);
    assert!(log.take().is_empty());
    click("field", cx);
    let first = center("field", cx) + point(px(0.), px(18. + 4. + 37. + 5. + 16.));
    click_at(first, cx);
    assert_eq!(log.take(), ["p"]);
}

#[gpui::test]
fn a_tree_opens_folders_with_arrows(cx: &mut TestAppContext) {
    let log = Log::default();
    let mut state = None;
    let cx = stage(cx, |_, cx| {
        let tree = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("src", "src").child(TreeItem::new("main", "main.rs")),
                TreeItem::new("cargo", "Cargo.toml"),
            ])
        });
        let log = log.clone();
        cx.subscribe(&tree, move |_, event, _| match event {
            TreeEvent::Expanded(id) => log.push(format!("+{id}")),
            TreeEvent::Collapsed(id) => log.push(format!("-{id}")),
        })
        .detach();
        state = Some(tree.clone());
        move |_, _| div().size_full().child(Tree::new(&tree)).into_any_element()
    });
    let state = state.unwrap();
    cx.update(|window, cx| {
        let focus = state.focus_handle(cx);
        focus.focus(window, cx);
    });
    press("down", cx);
    press("right", cx);
    press("down", cx);
    let selected = |cx: &mut VisualTestContext| {
        state.read_with(cx, |state, _| {
            state.selected_item().map(|item| item.id.clone())
        })
    };
    assert_eq!(selected(cx).unwrap(), "main");
    press("up", cx);
    press("left", cx);
    assert_eq!(log.take(), ["+src", "-src"]);
    click_at(point(px(30.), px(15.)), cx);
    click_at(point(px(40.), px(45.)), cx);
    assert_eq!(selected(cx).unwrap(), "main");
    assert_eq!(log.take(), ["+src"]);
}
