// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, App, FocusHandle, InteractiveElement as _, IntoElement, KeyBinding, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, actions, anchored, deferred, div, point,
    prelude::FluentBuilder as _, px,
};

use super::{focus::FocusTrapElement as _, style::StyledExt as _};

actions!(dialog, [Cancel]);

const CONTEXT: &str = "Dialog";
/// Paints above the popups of the window content.
const DIALOG_PRIORITY: usize = 1000;
type OpenChange = Rc<dyn Fn(bool, DialogChangeReason, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DialogChangeReason {
    BackdropPress,
    Cancel,
    Imperative,
}

/// Shared imperative handle for reading and changing a [`Dialog`]'s open state.
#[derive(Clone)]
pub struct DialogHandle {
    open: Rc<Cell<bool>>,
    on_open_change: Rc<RefCell<Option<OpenChange>>>,
}

impl DialogHandle {
    pub fn new(open: bool) -> Self {
        Self {
            open: Rc::new(Cell::new(open)),
            on_open_change: Rc::new(RefCell::new(None)),
        }
    }
    pub fn is_open(&self) -> bool {
        self.open.get()
    }
    /// Open the dialog. If its state changes, the registered
    /// [`Dialog::on_open_change`] callback runs synchronously.
    pub fn open(&self, window: &mut Window, cx: &mut App) {
        self.set_open(true, DialogChangeReason::Imperative, window, cx);
    }
    /// Close the dialog. If its state changes, the registered
    /// [`Dialog::on_open_change`] callback runs synchronously.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.set_open(false, DialogChangeReason::Imperative, window, cx);
    }
    pub(crate) fn set_open(
        &self,
        open: bool,
        reason: DialogChangeReason,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.open.replace(open) == open {
            return;
        }
        let callback = self.on_open_change.borrow().clone();
        if let Some(callback) = callback {
            callback(open, reason, window, cx);
        }
        window.refresh();
    }
}

fn request_open_change(
    handle: &Option<DialogHandle>,
    callback: &Option<OpenChange>,
    open: bool,
    reason: DialogChangeReason,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(handle) = handle {
        handle.set_open(open, reason, window, cx);
    } else if let Some(callback) = callback {
        callback(open, reason, window, cx);
    }
}

pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Cancel, Some(CONTEXT))]);
}

/// Unstyled modal host owning focus, keyboard actions, dismissal, and callback ordering.
#[derive(IntoElement)]
pub struct Dialog {
    style: StyleRefinement,
    focus: FocusHandle,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    accessibility_description: Option<SharedString>,
    keyboard: bool,
    overlay_closable: bool,
    backdrop: Option<AnyElement>,
    popup: Option<AnyElement>,
    children: Vec<AnyElement>,
    handle: Option<DialogHandle>,
    open: bool,
    on_open_change: Option<OpenChange>,
}

macro_rules! dialog_part {
    ($(#[$meta:meta])* $name:ident, $id:literal) => {
        dialog_part!($(#[$meta])* $name, $id, false);
    };
    ($(#[$meta:meta])* $name:ident, $id:literal, $occlude:literal) => {
        $(#[$meta])*
        #[derive(IntoElement)]
        pub struct $name {
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new() -> Self {
                Self {
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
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
            fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
                div()
                    .id($id)
                    // The popup sits over the backdrop, whose press dismisses
                    // the dialog, so it keeps presses on itself from falling through.
                    .when($occlude, |this| this.occlude())
                    .children(self.children)
                    .refine_style(&self.style)
            }
        }
    };
}

dialog_part!(
    /// Unstyled backdrop part rendered behind a dialog popup.
    DialogBackdrop,
    "dialog-backdrop"
);

dialog_part!(
    /// Unstyled popup part containing dialog content.
    DialogPopup,
    "dialog-popup",
    true
);

impl Dialog {
    pub fn new(cx: &mut App) -> Self {
        Self {
            style: StyleRefinement::default(),
            focus: cx.focus_handle(),
            accessibility_label: None,
            accessibility_id: None,
            accessibility_description: None,
            keyboard: true,
            overlay_closable: true,
            backdrop: None,
            popup: None,
            children: Vec::new(),
            handle: None,
            open: true,
            on_open_change: None,
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn handle(mut self, handle: DialogHandle) -> Self {
        if let Some(callback) = self.on_open_change.as_ref() {
            *handle.on_open_change.borrow_mut() = Some(callback.clone());
        }
        self.handle = Some(handle);
        self
    }
    /// Register a callback for the dialog's open and close actions.
    ///
    /// [`DialogHandle::open`] and [`DialogHandle::close`] call this
    /// synchronously when the state changes. Updating the same entity from
    /// both the caller and the callback can panic. Use [`Window::defer`] when
    /// the callback needs to update the entity already being updated:
    ///
    /// ```ignore
    /// let view = cx.entity().downgrade();
    /// Dialog::new(cx)
    ///     .handle(self.dialog.clone())
    ///     .on_open_change(move |open, _reason, window, cx| {
    ///         let view = view.clone();
    ///         window.defer(cx, move |_, cx| {
    ///             let _ = view.update(cx, |this, cx| {
    ///                 this.dialog_open = open;
    ///                 cx.notify();
    ///             });
    ///         });
    ///     })
    /// ```
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DialogChangeReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        let handler: OpenChange = Rc::new(handler);
        if let Some(handle) = self.handle.as_ref() {
            *handle.on_open_change.borrow_mut() = Some(handler.clone());
        }
        self.on_open_change = Some(handler);
        self
    }

    /// Sets the author-provided identifier exposed to accessibility clients (AXIdentifier on macOS, AutomationId on Windows, AT-SPI id on Linux).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    pub fn backdrop(mut self, element: impl IntoElement) -> Self {
        self.backdrop = Some(element.into_any_element());
        self
    }
    pub fn popup(mut self, element: impl IntoElement) -> Self {
        self.popup = Some(element.into_any_element());
        self
    }
    pub fn close_on_escape(mut self, value: bool) -> Self {
        self.keyboard = value;
        self
    }
    pub fn close_on_backdrop_press(mut self, value: bool) -> Self {
        self.overlay_closable = value;
        self
    }
    /// Names the dialog for accessibility clients (its title, typically).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
    /// Describes the dialog for accessibility clients, read after its name.
    #[doc(hidden)]
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.accessibility_description = Some(description.into());
        self
    }
    #[doc(hidden)]
    pub fn focus_handle(mut self, value: FocusHandle) -> Self {
        self.focus = value;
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
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let open = self
            .handle
            .as_ref()
            .map_or(self.open, DialogHandle::is_open);
        if !open {
            return div().into_any_element();
        }
        let overlay_closable = self.overlay_closable;
        let escape_handle = self.handle.clone();
        let backdrop_handle = self.handle.clone();
        let escape_change = self.on_open_change.clone();
        let backdrop_change = self.on_open_change.clone();
        let viewport = window.viewport_size();

        deferred(
            anchored().position(point(px(0.), px(0.))).child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(viewport.width)
                    .h(viewport.height)
                    // A popup in normal flow lands centered; `refine_style`
                    // below lets the caller lay the host out differently.
                    .flex()
                    .items_center()
                    .justify_center()
                    .id("dialog-host")
                    .role(Role::Dialog)
                    .when_some(self.accessibility_label.clone(), |this, label| {
                        this.aria_label(label)
                    })
                    .when_some(self.accessibility_id.clone(), |this, id| {
                        this.accessibility_id(id)
                    })
                    .when_some(self.accessibility_description.clone(), |this, text| {
                        this.aria_description(text)
                    })
                    // GPUI has no `aria_modal` setter. Modal tells assistive
                    // technology that content outside the dialog is inert.
                    .a11y_synthetic_children(|builder| builder.parent_node().set_modal())
                    .track_focus(&self.focus)
                    .focus_trap("dialog-host", &self.focus)
                    .when(self.keyboard, |this| this.key_context(CONTEXT))
                    .on_action(move |_: &Cancel, window, cx| {
                        request_open_change(
                            &escape_handle,
                            &escape_change,
                            false,
                            DialogChangeReason::Cancel,
                            window,
                            cx,
                        );
                    })
                    .when_some(self.backdrop, |this, backdrop| {
                        this.child(
                            div()
                                // The backdrop covers the host, so a caller's
                                // `absolute()` surface has a box to fill.
                                .absolute()
                                .inset_0()
                                .on_any_mouse_down(move |event, window, cx| {
                                    cx.stop_propagation();
                                    if event.button == MouseButton::Left && overlay_closable {
                                        request_open_change(
                                            &backdrop_handle,
                                            &backdrop_change,
                                            false,
                                            DialogChangeReason::BackdropPress,
                                            window,
                                            cx,
                                        );
                                    }
                                })
                                .child(backdrop),
                        )
                    })
                    .children(self.popup)
                    .children(self.children)
                    .refine_style(&self.style),
            ),
        )
        .with_priority(DIALOG_PRIORITY)
        .into_any_element()
    }
}
