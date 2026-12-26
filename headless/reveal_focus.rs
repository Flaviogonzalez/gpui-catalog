// Copied from gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) and trimmed.
#![allow(clippy::all)]

//! Reveal keyboard focus using the same dispatch path as the key bindings.
//! GPUI exposes a focus handle but not its layout bounds. The innermost
//! control supplies those bounds, then scroll owners adjust them inside out.
//! Keep this separate from prepaint autoscroll requests for selections/carets.

use std::{any::TypeId, cell::Cell, rc::Rc};

use gpui::{Action, App, Bounds, DispatchPhase, Pixels, Subscription, Window};

/// Compare focus across one navigation key dispatch, including bindings,
/// raw key handlers that stop propagation and Root's unfocused Tab fallback.
/// Keyboard modality alone would also catch later programmatic focus changes.
pub(crate) fn observe_navigation(window: &Window, cx: &mut App) -> Subscription {
    let handle = window.window_handle();
    let generation = Rc::new(Cell::new(0_u64));
    cx.intercept_keystrokes(move |event, window, cx| {
        if window.window_handle() != handle {
            return;
        }
        // More than one key can be dispatched before deferred effects run.
        // Only the last dispatch can still own the resulting focus.
        let current = generation.get().wrapping_add(1);
        generation.set(current);
        let key = &event.keystroke;
        let mods = key.modifiers;
        if mods.control
            || mods.alt
            || mods.platform
            || mods.function
            || !matches!(
                key.key.as_str(),
                "tab" | "left" | "right" | "up" | "down" | "home" | "end" | "pageup" | "pagedown"
            )
        {
            return;
        }

        let generation = generation.clone();
        let before = window.focused(cx).map(|focus| focus.downgrade());
        window.defer(cx, move |window, cx| {
            if generation.get() == current
                && window.last_input_was_keyboard()
                && let Some(focus) = window.focused(cx)
                && before.as_ref().is_none_or(|previous| previous != &focus)
            {
                focus.dispatch_action(&RevealFocus::default(), window, cx);
            }
        });
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Target {
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) clip: Bounds<Pixels>,
}

// This message lives for one synchronous dispatch. Listeners and their
// geometry live in GPUI's painted tree, including reused cached subtrees.
#[derive(Action, Clone, Default, PartialEq)]
#[action(no_json, no_register)]
pub(crate) struct RevealFocus(pub(crate) Cell<Option<Target>>);

pub(crate) fn on_reveal(window: &mut Window, f: impl Fn(&RevealFocus, &mut Window) + 'static) {
    window.on_action(
        TypeId::of::<RevealFocus>(),
        move |action, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                f(action.downcast_ref().unwrap(), window);
                cx.propagate();
            }
        },
    );
}

pub(crate) fn control(bounds: Bounds<Pixels>, window: &mut Window) {
    let clip = window.content_mask().bounds;
    on_reveal(window, move |request, _| {
        if request.0.get().is_none() {
            request.0.set(Some(Target { bounds, clip }));
        }
    });
}
