//! The names that screen readers receive.
use gpui::{TestAppContext, div, prelude::*};

use super::stage;
use crate::components::{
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
                .child(Button::new("a").child("button text"))
                .child(
                    Button::new("b")
                        .child("Delete")
                        .child(format!("{} rows", 3)),
                )
                .child(Button::new("c").child("×").accessibility_label("Close"))
                .child(
                    Button::new("d")
                        .child(Icon::new(IconName::Close))
                        .child("Remove"),
                )
                .child(Checkbox::new("e").child("checkbox text"))
                .child(Switch::new("f").child("switch text"))
                .child(Toggle::new("g").child("bold"))
                .child(Link::new("h").child("link text"))
                .child(Tabs::new("i", "x").tab("x", "tab text"))
                .child(RadioGroup::new("j").option("x", "option text"))
                .child(Accordion::new("k").child(AccordionItem::new("x", "section text")))
                .child(DatePicker::new("l", &calendar).placeholder("Due date"))
                .into_any_element()
        }
    });
    cx.simulate_accessibility_activation();
    super::settle(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let missing: Vec<_> = [
        "button text",
        "Delete 3 rows",
        "Close",
        "Remove",
        "checkbox text",
        "switch text",
        "bold",
        "link text",
        "tab text",
        "option text",
        "section text",
        "Due date",
    ]
    .into_iter()
    .filter(|name| !tree.contains(&format!("\"{name}\"")))
    .collect();
    assert!(missing.is_empty(), "missing {missing:?} in {tree}");
}
