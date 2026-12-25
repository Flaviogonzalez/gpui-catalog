use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, ElementId, Role, SharedString, StyleRefinement, Window, deferred, div, hsla,
    prelude::*, px, relative,
};

use crate::ui::{
    headless::{
        modal_focus::prepare_modal,
        motion::{Transition, transition},
        popup::{LayerScope, dialog_layer_base},
        sheet,
        styled::StyledExt as _,
    },
    styles::{
        colors::ColorStyled as _,
        part::{parent, styled},
        tokens::Theme,
    },
};

pub use super::dialog::{
    DialogBody as SheetBody, DialogDescription as SheetDescription, DialogFooter as SheetFooter,
    DialogHeader as SheetHeader, DialogTitle as SheetTitle,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Panel lateral modal. Hay que dibujarlo siempre, también cerrado, para que pueda devolver el foco.
#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    label: SharedString,
    open: bool,
    side: SheetSide,
    on_open_change: Option<OpenChange>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Sheet {
    /// `label` es el nombre del panel para lectores de pantalla.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, open: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            open,
            side: SheetSide::default(),
            on_open_change: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Escape y el clic afuera piden cerrarlo. Cambiar `open` queda a cargo de quien lo usa.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

styled!(Sheet);
parent!(Sheet);

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = prepare_modal(self.id.clone(), self.open, window, cx);
        let shown = transition(
            (self.id.clone(), "slide"),
            if self.open { 1. } else { 0. },
            Transition::new(Duration::from_millis(180)),
            window,
            cx,
        );
        let host = div().id(self.id);
        if !self.open && shown <= 0. {
            return host;
        }
        let theme = Theme::read(cx).clone();
        let away = relative(shown - 1.);
        let border = theme.colors.border;
        let surface = div()
            .id("surface")
            .role(Role::Dialog)
            .aria_label(self.label)
            .occlude()
            .absolute()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg_surface(cx)
            .text_surface_foreground(cx)
            .border_color(border)
            .shadow(theme.shadow.lg.clone())
            .map(|this| match self.side {
                SheetSide::Top => this.top_0().left_0().w_full().border_b_1(),
                SheetSide::Bottom => this.bottom_0().left_0().w_full().border_t_1(),
                SheetSide::Left => this.left_0().top_0().h_full().w(px(360.)).border_r_1(),
                SheetSide::Right => this.right_0().top_0().h_full().w(px(360.)).border_l_1(),
            })
            .refine_style(&self.style)
            .children(self.children);
        // El panel entra desde su borde: una caja del tamaño de la ventana lo lleva consigo.
        let slide = div()
            .absolute()
            .size_full()
            .map(|this| match self.side {
                SheetSide::Top => this.left_0().top(away),
                SheetSide::Bottom => this.left_0().bottom(away),
                SheetSide::Left => this.top_0().left(away),
                SheetSide::Right => this.top_0().right(away),
            })
            .child(surface);
        let base = sheet::Sheet::new(cx)
            .focus_handle(focus)
            .overlay_interactive(self.open)
            .overlay(
                div()
                    .absolute()
                    .size_full()
                    .bg(hsla(0., 0., 0., 0.5 * shown)),
            )
            .surface(slide);
        let base = match self.on_open_change {
            Some(handler) => base.request_close(move |window, cx| handler(&false, window, cx)),
            None => base,
        };
        let layer = dialog_layer_base(0);
        host.child(
            deferred(LayerScope {
                base: layer,
                inner: base.into_any_element(),
            })
            .with_priority(layer),
        )
    }
}
