// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
#![allow(clippy::all)]

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use gpui::{
    AccessibleAction, AnyElement, App, Element, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, InteractiveElement as _, IntoElement, KeyBinding, LayoutId, ParentElement,
    Position, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Style,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
};

use crate::ui::headless::actions::{Cancel, Confirm, SelectDown, SelectUp};
use crate::ui::headless::{a11y_disabled::A11yDisabledExt as _, styled::StyledExt as _};

const CONTEXT: &str = "Select";

#[doc(hidden)]
pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(
            "space",
            Confirm { secondary: false },
            Some("Select && !Input"),
        ),
        KeyBinding::new("up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("down", SelectDown, Some(CONTEXT)),
        KeyBinding::new("enter", Confirm { secondary: false }, Some(CONTEXT)),
        KeyBinding::new(
            if cx.platform_info().is_mac() {
                "cmd-enter"
            } else {
                "ctrl-enter"
            },
            Confirm { secondary: true },
            Some(CONTEXT),
        ),
        KeyBinding::new("escape", Cancel, Some(CONTEXT)),
    ]);
}

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// An unstyled controlled select root.
///
/// Applications own the trigger and popup presentation, the option collection,
/// and the selected value. This root owns combobox accessibility semantics,
/// keyboard opening and dismissal, and focus transfer between the trigger and
/// popup content.
///
/// GPUI marks the active option on the option element itself rather than on the
/// container, so the application marks its highlighted option with
/// `aria_active_descendant()`; this root cannot do it on the caller's behalf.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    base: gpui::Stateful<gpui::Div>,
    open: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    content_focus_handle: Option<FocusHandle>,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    accessibility_value: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
    key_context: &'static str,
    on_dismiss: Option<ActionHandler>,
    on_confirm: Option<ActionHandler>,
}

impl Select {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            id: id.clone(),
            base: div().id(id),
            open: false,
            disabled: false,
            focus_handle: None,
            content_focus_handle: None,
            accessibility_label: None,
            accessibility_id: None,
            accessibility_value: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
            on_open_change: None,
            key_context: CONTEXT,
            on_dismiss: None,
            on_confirm: None,
        }
    }

    /// Sets the application-controlled open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Prevents keyboard and accessible activation and removes the trigger from tab traversal.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Supplies the focus handle for the select trigger.
    pub fn focus_handle(mut self, focus_handle: &FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }

    /// Supplies the focus handle that receives keyboard navigation while open.
    pub fn content_focus_handle(mut self, focus_handle: &FocusHandle) -> Self {
        self.content_focus_handle = Some(focus_handle.clone());
        self
    }

    /// Sets the author-provided identifier exposed to accessibility clients (AXIdentifier on macOS, AutomationId on Windows, AT-SPI id on Linux).
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Sets the accessible name exposed by the controlled root.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the committed value exposed by the controlled root.
    ///
    /// Supply a readable selection title, not the current search query or cursor.
    pub fn accessibility_value(mut self, value: impl Into<SharedString>) -> Self {
        self.accessibility_value = Some(value.into());
        self
    }

    /// Handles requests to update the controlled open state.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    #[doc(hidden)]
    pub fn key_context(mut self, key_context: &'static str) -> Self {
        self.key_context = key_context;
        self
    }

    /// Handles a dismissal, however it was requested: the Cancel action, or
    /// the accessible activation that closes an open control.
    ///
    /// This runs before the controlled open state is asked to close, so a
    /// caller that commits its pending value on dismissal can still read that
    /// value here.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Handles the Confirm action while the select is open.
    ///
    /// Confirming a closed select opens it instead, so this never runs for
    /// that case.
    pub fn on_confirm(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }
}

impl Styled for Select {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Select {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let disabled = self.disabled;
        let focus_handle = self.focus_handle;
        let content_focus_handle = self.content_focus_handle;
        let on_open_change = self.on_open_change;
        let on_dismiss = self.on_dismiss;
        let on_confirm = self.on_confirm;

        // Every way of closing runs the same steps. A caller that tracks
        // dismissal has to see one however the popup was closed, and the
        // accessible activation closes exactly what Escape closes.
        let close: ActionHandler = Rc::new({
            let on_open_change = on_open_change.clone();
            let on_dismiss = on_dismiss.clone();
            let focus_handle = focus_handle.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(handler) = on_dismiss.as_ref() {
                    handler(window, cx);
                }
                if let Some(handler) = on_open_change.as_ref() {
                    handler(false, window, cx);
                }
                if let Some(handle) = focus_handle.as_ref() {
                    handle.focus(window, cx);
                }
            }
        });

        #[expect(
            clippy::redundant_clone,
            reason = "FocusHandle::clone refreshes tab metadata from the focus map"
        )]
        let focus_handle = focus_handle.clone().filter(|_| !disabled);

        // Opens the popup, or closes it the way Escape does. The root's
        // accessible activation and an editable trigger's both run it.
        let activate: ActionHandler = Rc::new({
            let on_open_change = on_open_change.clone();
            let content_focus_handle = content_focus_handle.clone();
            let close = close.clone();
            move |window: &mut Window, cx: &mut App| {
                if open {
                    close(window, cx);
                    return;
                }

                if let Some(handler) = on_open_change.as_ref() {
                    handler(true, window, cx);
                }
                if let Some(handle) = content_focus_handle.as_ref() {
                    handle.focus(window, cx);
                }
            }
        });

        // An editable trigger (an input inside the root) takes the combo box
        // role, expanded state and activation, so assistive technology sees
        // one control instead of an editor nested in a second combo box. The
        // editor claims them while it renders; the root follows on the frame
        // after, since it renders before its children.
        let claimed = window
            .use_keyed_state(
                ElementId::NamedChild(Arc::new(self.id.clone()), "editable-trigger".into()),
                cx,
                |_, _| Rc::new(Cell::new(false)),
            )
            .read(cx)
            .clone();
        let editor_owns_semantics = claimed.get();
        let trigger = Rc::new(EditableTrigger {
            open,
            disabled,
            label: self.accessibility_label.clone(),
            accessibility_id: self.accessibility_id.clone(),
            activate: activate.clone(),
            claimed: Cell::new(false),
        });

        self.base
            .when(!editor_owns_semantics, |this| {
                this.role(Role::ComboBox)
                    .aria_expanded(open)
                    .when_some(self.accessibility_label, |this, label| {
                        this.aria_label(label)
                    })
                    .when_some(self.accessibility_id, |this, id| this.accessibility_id(id))
                    .when_some(self.accessibility_value, |this, value| {
                        this.aria_value(value)
                    })
            })
            .key_context(self.key_context)
            .when_some(focus_handle, |this, handle| {
                this.track_focus(&handle.tab_stop(true))
            })
            .when(!disabled && !editor_owns_semantics, |this| {
                // Platform adapters may flatten the trigger child.
                // Expose activation on the semantic root itself.
                let activate = activate.clone();

                // Windows offers ExpandCollapse instead of Invoke for a combo box.
                // Only the action that changes the current state should activate it.
                let (change, unchanged) = if open {
                    (AccessibleAction::Collapse, AccessibleAction::Expand)
                } else {
                    (AccessibleAction::Expand, AccessibleAction::Collapse)
                };
                let mut change_state = Some(activate.clone());
                this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    activate(window, cx)
                })
                .on_a11y_action(change, move |_, window, cx| {
                    // Coalesce duplicate requests until the next frame, even
                    // when the owner declines the change.
                    if let Some(activate) = change_state.take() {
                        activate(window, cx);
                        window.refresh();
                    }
                })
                .on_a11y_action(unchanged, |_, _, _| {})
            })
            .on_action({
                let on_open_change = on_open_change.clone();
                let content_focus_handle = content_focus_handle.clone();
                move |_: &SelectUp, window, cx| {
                    if disabled {
                        cx.propagate();
                        return;
                    }

                    if !open {
                        if let Some(handler) = on_open_change.as_ref() {
                            handler(true, window, cx);
                        }
                    }

                    if let Some(handle) = content_focus_handle.as_ref() {
                        handle.focus(window, cx);
                    }
                    cx.propagate();
                }
            })
            .on_action({
                let on_open_change = on_open_change.clone();
                let content_focus_handle = content_focus_handle.clone();
                move |_: &SelectDown, window, cx| {
                    if disabled {
                        cx.propagate();
                        return;
                    }

                    if !open {
                        if let Some(handler) = on_open_change.as_ref() {
                            handler(true, window, cx);
                        }
                    }

                    if let Some(handle) = content_focus_handle.as_ref() {
                        handle.focus(window, cx);
                    }
                    cx.propagate();
                }
            })
            .on_action({
                let on_open_change = on_open_change.clone();
                move |_: &Confirm, window, cx| {
                    if disabled {
                        cx.propagate();
                        return;
                    }

                    if open {
                        if let Some(handler) = on_confirm.as_ref() {
                            handler(window, cx);
                        }
                    } else if let Some(handler) = on_open_change.as_ref() {
                        handler(true, window, cx);
                    }

                    if let Some(handle) = content_focus_handle.as_ref() {
                        handle.focus(window, cx);
                    }
                }
            })
            .on_action(move |_: &Cancel, window, cx| {
                if !open {
                    cx.propagate();
                    return;
                }

                cx.stop_propagation();
                close(window, cx);
            })
            .child(TriggerScope::Enter(trigger.clone()))
            .children(self.children)
            .child(TriggerScope::Exit(trigger, claimed))
            .refine_style(&self.style)
            .a11y_disabled(disabled)
    }
}

/// The select root an editor is rendering inside, if any.
pub(crate) struct EditableTrigger {
    open: bool,
    disabled: bool,
    label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    activate: ActionHandler,
    claimed: Cell<bool>,
}

impl EditableTrigger {
    pub(crate) fn open(&self) -> bool {
        self.open
    }

    pub(crate) fn disabled(&self) -> bool {
        self.disabled
    }

    pub(crate) fn label(&self) -> Option<&SharedString> {
        self.label.as_ref()
    }

    pub(crate) fn accessibility_id(&self) -> Option<&SharedString> {
        self.accessibility_id.as_ref()
    }

    pub(crate) fn activate(&self, window: &mut Window, cx: &mut App) {
        (self.activate)(window, cx)
    }

    /// Takes the combo box semantics from the root for this frame. Only the
    /// first editor gets them, so the root still exposes one control.
    pub(crate) fn claim(&self) -> bool {
        !self.claimed.replace(true)
    }
}

thread_local! {
    /// `None` marks a popup: editors inside it are not the root's trigger.
    static TRIGGERS: RefCell<Vec<Option<Rc<EditableTrigger>>>> = const { RefCell::new(Vec::new()) };
}

/// The innermost select root whose children are laid out right now.
///
/// `deferred` lays its child out in place, so a popup is still inside the
/// root's children; [`outside_triggers`] hides the root while it lays out, and
/// a search field inside the popup never takes the root's semantics.
pub(crate) fn editable_trigger() -> Option<Rc<EditableTrigger>> {
    TRIGGERS.with(|stack| stack.borrow().last().cloned().flatten())
}

/// Lays out a popup's content outside any select root's trigger scope.
pub(crate) fn outside_triggers<R>(f: impl FnOnce() -> R) -> R {
    TRIGGERS.with(|stack| stack.borrow_mut().push(None));
    let result = f();
    TRIGGERS.with(|stack| {
        let mut stack = stack.borrow_mut();
        if stack.last().is_some_and(Option::is_none) {
            stack.pop();
        }
    });
    result
}

/// Empty markers around the root's children: the first enters the root's
/// scope while the children lay out, the last leaves it and records whether an
/// editor claimed the semantics.
enum TriggerScope {
    Enter(Rc<EditableTrigger>),
    Exit(Rc<EditableTrigger>, Rc<Cell<bool>>),
}

impl Element for TriggerScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        match self {
            Self::Enter(trigger) => {
                trigger.claimed.set(false);
                TRIGGERS.with(|stack| stack.borrow_mut().push(Some(trigger.clone())));
            }
            Self::Exit(trigger, claimed) => {
                TRIGGERS.with(|stack| {
                    let mut stack = stack.borrow_mut();
                    if stack
                        .last()
                        .is_some_and(|top| top.as_ref().is_some_and(|top| Rc::ptr_eq(top, trigger)))
                    {
                        stack.pop();
                    }
                });
                if claimed.replace(trigger.claimed.get()) != trigger.claimed.get() {
                    window.refresh();
                }
            }
        }
        // Out of the flow, so the root lays out its children as before.
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: gpui::Bounds<gpui::Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: gpui::Bounds<gpui::Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}
