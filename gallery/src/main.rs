#[path = "../../components/mod.rs"]
mod components;
#[path = "../../headless/mod.rs"]
mod headless;
mod registry;
#[path = "../../styles/mod.rs"]
mod styles;
#[cfg(test)]
mod tests;
#[path = "../../themes/mod.rs"]
mod themes;

use gpui::{Context, Entity, Window, WindowOptions, div, prelude::*, px};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        dialog::{
            Dialog, DialogBody, DialogDescription, DialogFooter, DialogHandle, DialogHeader,
            DialogTitle,
        },
        input::{Input, InputEvent, TextInput},
    },
    styles::root::Root,
    themes::{dark::dark, light::light},
};

struct Gallery {
    dark: bool,
    saved: Option<String>,
    name: Entity<TextInput>,
    disabled: Entity<TextInput>,
    dialog: DialogHandle,
}

impl Gallery {
    fn new(cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            TextInput::new(cx)
                .label("Nombre")
                .placeholder("Escriba un nombre")
        });
        cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        Self {
            dark: false,
            saved: None,
            name,
            disabled: cx.new(|cx| {
                TextInput::new(cx)
                    .label("Deshabilitado")
                    .default_value("Deshabilitado")
            }),
            dialog: DialogHandle::new(false),
        }
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.dark = !self.dark;
        if self.dark {
            dark().set(cx);
        } else {
            light().set(cx);
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.name.read(cx).value();
        let (open, cancel, save) = (
            self.dialog.clone(),
            self.dialog.clone(),
            self.dialog.clone(),
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("primary").child("Primary"))
                    .child(
                        Button::new("secondary")
                            .variant(ButtonVariant::Secondary)
                            .child("Secondary"),
                    )
                    .child(
                        Button::new("outline")
                            .variant(ButtonVariant::Outline)
                            .child("Outline"),
                    )
                    .child(
                        Button::new("ghost")
                            .variant(ButtonVariant::Ghost)
                            .child("Ghost"),
                    )
                    .child(
                        Button::new("destructive")
                            .variant(ButtonVariant::Destructive)
                            .child("Destructive"),
                    )
                    .child(Button::new("disabled").disabled(true).child("Disabled")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Button::new("sm").size(ButtonSize::Sm).child("Sm"))
                    .child(Button::new("lg").size(ButtonSize::Lg).child("Lg"))
                    .child(
                        Button::new("theme")
                            .variant(ButtonVariant::Outline)
                            .child(if self.dark {
                                "Tema claro"
                            } else {
                                "Tema oscuro"
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w(px(320.))
                    .child(Input::new(&self.disabled).disabled(true))
                    .child(
                        Button::new("open")
                            .child("Abrir diálogo")
                            .on_click(move |_, window, cx| open.open(window, cx)),
                    )
                    .children(self.saved.clone().map(|name| format!("Guardado: {name}"))),
            )
            .child(
                Dialog::new("edit", "Editar nombre", &self.dialog)
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child("Editar nombre"))
                            .child(
                                DialogDescription::new().child(
                                    "Tab queda adentro; Escape o un clic afuera lo cierran.",
                                ),
                            ),
                    )
                    .child(
                        DialogBody::new().child(Input::new(&self.name).invalid(value.is_empty())),
                    )
                    .child(
                        DialogFooter::new()
                            .child(
                                Button::new("cancel")
                                    .variant(ButtonVariant::Outline)
                                    .child("Cancelar")
                                    .on_click(move |_, window, cx| cancel.close(window, cx)),
                            )
                            .child(
                                Button::new("save")
                                    .disabled(value.is_empty())
                                    .child("Guardar")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.saved = Some(this.name.read(cx).value().to_string());
                                        save.close(window, cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx| {
        registry::init(cx);
        cx.open_window(WindowOptions::default(), |window, cx| {
            let view = cx.new(Gallery::new);
            cx.new(|cx| Root::new(view, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
