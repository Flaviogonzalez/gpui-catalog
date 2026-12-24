use gpui::{
    AnyElement, App, ElementId, FontWeight, SharedString, StyleRefinement, Window, div, hsla,
    prelude::*, px,
};

use super::super::{
    headless::{
        dialog::{self, DialogBackdrop, DialogChangeReason, DialogPopup},
        focus::prepare_modal,
        style::StyledExt as _,
    },
    styles::tokens::Theme,
};

pub use super::super::headless::dialog::{DialogHandle, init};

type OpenChange = Box<dyn Fn(bool, DialogChangeReason, &mut Window, &mut App)>;

/// Diálogo modal. Hay que dibujarlo siempre, también cerrado, para que pueda devolver el foco.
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
    /// `label` es el nombre del diálogo para lectores de pantalla.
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

    /// Con `false`, ni Escape ni un clic afuera lo cierran.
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

impl Styled for Dialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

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
                    .border_color(theme.colors.border)
                    .bg(theme.colors.surface)
                    .text_color(theme.colors.surface_foreground)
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

macro_rules! part {
    ($(#[$meta:meta])* $name:ident, |$base:ident, $theme:ident| $build:expr) => {
        $(#[$meta])*
        #[derive(IntoElement, Default)]
        pub struct $name {
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let $theme = Theme::read(cx);
                let $base = div();
                $build.refine_style(&self.style).children(self.children)
            }
        }
    };
}

part!(DialogHeader, |base, _theme| base.flex().flex_col().gap_2());
part!(DialogTitle, |base, theme| base
    .text_size(theme.typography.lg.size)
    .line_height(theme.typography.lg.line_height)
    .font_weight(FontWeight::SEMIBOLD));
part!(DialogDescription, |base, theme| base
    .text_color(theme.colors.muted_foreground));
part!(
    /// Única parte del diálogo que scrollea cuando el contenido no entra.
    DialogBody,
    |base, _theme| base
        .id("dialog-body")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
);
part!(DialogFooter, |base, _theme| base
    .flex()
    .justify_end()
    .gap_2());
