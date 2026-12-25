use gpui::{TestAppContext, div, prelude::*};

use super::{settle, stage};
use crate::ui::{
    components::{
        avatar::Avatar,
        calendar::{Calendar, CalendarState},
        icon::{Icon, IconName},
        progress::Progress,
        table::{Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow},
    },
    themes::{dark::dark, light::light},
};

/// Los que sólo se dibujan, en los dos temas.
#[gpui::test]
fn static_components_draw_in_both_themes(cx: &mut TestAppContext) {
    let cx = stage(cx, |window, cx| {
        let calendar = cx.new(|cx| CalendarState::new(window, cx));
        move |_, _| {
            div()
                .child(Avatar::new("Ana Pérez"))
                .child(Icon::new(IconName::Search))
                .child(Progress::new("known", "Carga").value(40.))
                .child(Progress::new("unknown", "Carga"))
                .child(Calendar::new("calendar", &calendar).months(2))
                .child(
                    Table::new("table")
                        .child(
                            TableHeader::new("header").child(
                                TableRow::new("titles", 0)
                                    .child(TableHead::new("name", 0).child("Nombre")),
                            ),
                        )
                        .child(TableBody::new("body").child(
                            TableRow::new("row", 1).child(TableCell::new("name", 0).child("Ana")),
                        ))
                        .child(TableCaption::new("caption").child("Personas")),
                )
                .into_any_element()
        }
    });
    cx.update(|_, cx| dark().set(cx));
    settle(cx);
    cx.update(|_, cx| light().set(cx));
    settle(cx);
}
