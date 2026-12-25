use std::rc::Rc;

use gpui::{App, ElementId, SharedString, StyleRefinement, Window, div, hsla, prelude::*, px};

use super::{
    button::{Button, ButtonVariant},
    dialog::{DialogDescription, DialogFooter, DialogHeader, DialogTitle},
};
use crate::ui::{
    headless::{
        actions::{Cancel, Confirm},
        alert_dialog::{self, AlertDialogBackdrop, AlertDialogPopup},
        modal_focus::prepare_modal,
        styled::StyledExt as _,
    },
    styles::{part::styled, tokens::Theme},
};

pub use crate::ui::headless::dialog::DialogHandle;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Diálogo que se cierra respondiendo: confirmar o cancelar. Un clic afuera no lo cierra.
///
/// Igual que `Dialog`, hay que dibujarlo siempre, también cerrado.
#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    handle: DialogHandle,
    title: SharedString,
    description: Option<SharedString>,
    confirm: SharedString,
    cancel: SharedString,
    destructive: bool,
    on_confirm: Option<Handler>,
    on_cancel: Option<Handler>,
    style: StyleRefinement,
}

impl AlertDialog {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        handle: &DialogHandle,
    ) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            title: title.into(),
            description: None,
            confirm: "Aceptar".into(),
            cancel: "Cancelar".into(),
            destructive: false,
            on_confirm: None,
            on_cancel: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn confirm_text(mut self, text: impl Into<SharedString>) -> Self {
        self.confirm = text.into();
        self
    }

    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.cancel = text.into();
        self
    }

    /// El botón de confirmar usa el color de las acciones que borran.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn on_confirm(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

styled!(AlertDialog);

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = prepare_modal(self.id.clone(), self.handle.is_open(), window, cx);
        let theme = Theme::read(cx).clone();
        let (on_confirm, on_cancel) = (self.on_confirm, self.on_cancel);
        let popup = AlertDialogPopup::new()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .max_w(px(440.))
            .p_6()
            .rounded(theme.radius.lg)
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.surface)
            .text_color(theme.colors.surface_foreground)
            .shadow(theme.shadow.lg.clone())
            .refine_style(&self.style)
            .child(
                DialogHeader::new()
                    .child(DialogTitle::new().child(self.title.clone()))
                    .children(
                        self.description
                            .clone()
                            .map(|text| DialogDescription::new().child(text)),
                    ),
            )
            .child(
                DialogFooter::new()
                    .child(
                        Button::new("cancel")
                            .variant(ButtonVariant::Outline)
                            .child(self.cancel)
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(Cancel), cx);
                            }),
                    )
                    .child(
                        Button::new("confirm")
                            .variant(if self.destructive {
                                ButtonVariant::Destructive
                            } else {
                                ButtonVariant::Primary
                            })
                            .child(self.confirm)
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(Confirm { secondary: false }), cx);
                            }),
                    ),
            );
        let base = alert_dialog::AlertDialog::new(cx)
            .focus_handle(focus)
            .handle(self.handle)
            .accessibility_label(self.title)
            .on_ok(move |_, window, cx| {
                if let Some(handler) = &on_confirm {
                    handler(window, cx);
                }
                true
            })
            .on_cancel(move |_, window, cx| {
                if let Some(handler) = &on_cancel {
                    handler(window, cx);
                }
                true
            })
            .p_4()
            .backdrop(
                AlertDialogBackdrop::new()
                    .size_full()
                    .bg(hsla(0., 0., 0., 0.5)),
            )
            .popup(popup);
        div().id(self.id).child(match self.description {
            Some(description) => base.accessibility_description(description),
            None => base,
        })
    }
}
