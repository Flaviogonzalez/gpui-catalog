use gpui::{
    AnyElement, App, ElementId, FontWeight, SharedString, StyleRefinement, Window, div, hsla,
    prelude::*, px,
};

use crate::{
    headless::{
        dialog::{self, DialogBackdrop, DialogChangeReason, DialogPopup},
        modal_focus::prepare_modal,
        styled::StyledExt as _,
    },
    styles::{
        colors::ColorStyled as _,
        part::{parent, part, styled},
        tokens::Theme,
    },
};

pub use crate::headless::dialog::{DialogHandle, init};

type OpenChange = Box<dyn Fn(bool, DialogChangeReason, &mut Window, &mut App)>;

/// Modal dialog. It must always be rendered, even when closed, so that it can return the focus.
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    handle: DialogHandle,
    label: SharedString,
    style: StyleRefinement,
    closable: bool,
    on_open_change: Option<OpenChange>,
    children: Vec<AnyElement>,
}

impl Dialog {
    /// `label` is the name of the dialog for screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        handle: &DialogHandle,
    ) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            label: label.into(),
            style: StyleRefinement::default(),
            closable: true,
            on_open_change: None,
            children: Vec::new(),
        }
    }

    /// With `false`, neither Escape nor an outside click closes it.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DialogChangeReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }
}

styled!(Dialog);
parent!(Dialog);

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = prepare_modal(self.id.clone(), self.handle.is_open(), window, cx);
        let theme = Theme::read(cx).clone();
        let max_height = window.viewport_size().height - px(32.);
        let base = dialog::Dialog::new(cx)
            .focus_handle(focus)
            .handle(self.handle)
            .accessibility_label(self.label)
            .close_on_escape(self.closable)
            .close_on_backdrop_press(self.closable)
            .p_4()
            .backdrop(DialogBackdrop::new().size_full().bg(hsla(0., 0., 0., 0.5)))
            .popup(
                DialogPopup::new()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .w_full()
                    .max_w(px(480.))
                    .max_h(max_height)
                    .p_6()
                    .rounded(theme.radius.lg)
                    .border_1()
                    .border_border(cx)
                    .bg_surface(cx)
                    .text_surface_foreground(cx)
                    .shadow(theme.shadow.lg.clone())
                    .refine_style(&self.style)
                    .children(self.children),
            );
        let base = match self.on_open_change {
            Some(handler) => base.on_open_change(handler),
            None => base,
        };
        div().id(self.id).child(base)
    }
}

part!(DialogHeader, |base, _cx| base.flex().flex_col().gap_2());
part!(DialogTitle, |base, cx| base
    .text_size(Theme::read(cx).typography.lg.size)
    .line_height(Theme::read(cx).typography.lg.line_height)
    .font_weight(FontWeight::SEMIBOLD));
part!(DialogDescription, |base, cx| base.text_muted_foreground(cx));
part!(
    /// The only part of the dialog that scrolls when the content does not fit.
    DialogBody,
    |base, _cx| base
        .id("dialog-body")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
);
part!(DialogFooter, |base, _cx| base.flex().justify_end().gap_2());
