//! Los nombres que reciben los lectores de pantalla.
use gpui::{TestAppContext, div, prelude::*};

use super::stage;
use crate::ui::components::{
    accordion::{Accordion, AccordionItem},
    button::Button,
    calendar::CalendarState,
    checkbox::Checkbox,
    date_picker::DatePicker,
    icon::{Icon, IconName},
    link::Link,
    radio_group::RadioGroup,
    switch::Switch,
    tabs::Tabs,
    toggle::Toggle,
};

#[gpui::test]
fn text_children_name_their_control(cx: &mut TestAppContext) {
    let cx = stage(cx, |window, cx| {
        let calendar = cx.new(|cx| CalendarState::new(window, cx));
        move |_, _| {
            div()
                .child(Button::new("a").child("botón"))
                .child(
                    Button::new("b")
                        .child("Borrar")
                        .child(format!("{} filas", 3)),
                )
                .child(Button::new("c").child("×").accessibility_label("Cerrar"))
                .child(
                    Button::new("d")
                        .child(Icon::new(IconName::Close))
                        .child("Quitar"),
                )
                .child(Checkbox::new("e").child("casilla"))
                .child(Switch::new("f").child("interruptor"))
                .child(Toggle::new("g").child("negrita"))
                .child(Link::new("h").child("enlace"))
                .child(Tabs::new("i", "x").tab("x", "pestaña"))
                .child(RadioGroup::new("j").option("x", "opción"))
                .child(Accordion::new("k").child(AccordionItem::new("x", "sección")))
                .child(DatePicker::new("l", &calendar).placeholder("Vence"))
                .into_any_element()
        }
    });
    cx.simulate_accessibility_activation();
    super::settle(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let missing: Vec<_> = [
        "botón",
        "Borrar 3 filas",
        "Cerrar",
        "Quitar",
        "casilla",
        "interruptor",
        "negrita",
        "enlace",
        "pestaña",
        "opción",
        "sección",
        "Vence",
    ]
    .into_iter()
    .filter(|name| !tree.contains(&format!("\"{name}\"")))
    .collect();
    assert!(missing.is_empty(), "faltan {missing:?} en {tree}");
}
