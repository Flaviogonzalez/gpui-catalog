// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
#![allow(clippy::all)]

//! Selects text across the window, and copies it.
use gpui::{
    AnyElement, App, ClipboardItem, Context, InteractiveElement as _, IntoElement, KeyBinding,
    Modifiers, ParentElement as _, Render, Styled as _, Subscription, Window, div,
};

use crate::ui::headless::{
    input::Copy, root::Root, root::RootPlugin, text_selection::TextSelection,
    text_selection::TextSelectionLayer,
};

const CONTEXT: &str = "Root";

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", Copy, Some(CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-c", Copy, Some(CONTEXT)),
    ]);
    Root::register_plugin(cx, |window, cx| {
        let this = window.window_handle();
        TextSelectionRoot {
            // With nothing focused, no element inside the window gets the action.
            _unfocused_copy: cx.observe_keystrokes(move |_, event, window, cx| {
                let copies = event.action.is_none()
                    && event.keystroke.key == "c"
                    && event.keystroke.modifiers == Modifiers::secondary_key(cx);
                if copies && window.window_handle() == this && window.focused(cx).is_none() {
                    copy(window, cx);
                }
            }),
        }
    });
}

struct TextSelectionRoot {
    _unfocused_copy: Subscription,
}

/// Whether there was any text to copy.
fn copy(window: &mut Window, cx: &mut App) -> bool {
    let text = TextSelection::selected_text(window, cx).trim().to_string();
    if text.is_empty() {
        return false;
    }
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    true
}

impl Render for TextSelectionRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl RootPlugin for TextSelectionRoot {
    fn decorate(
        &self,
        surface: AnyElement,
        _: &Root,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        div()
            .size_full()
            .on_action(|_: &Copy, window, cx| {
                if !copy(window, cx) {
                    cx.propagate();
                }
            })
            .child(TextSelectionLayer)
            .child(surface)
    }

    fn has_open_layers(&self, _: &App) -> bool {
        false
    }
}
