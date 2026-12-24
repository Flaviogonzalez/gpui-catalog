// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
use gpui::{
    Action, AnyView, App, Context, InteractiveElement, IntoElement, KeyBinding, ParentElement,
    Render, Styled, Subscription, Window, actions, div,
};

use super::{super::headless::focus::advance_focus, tokens::Theme};

actions!(root, [Tab, TabPrev]);
const CONTEXT: &str = "Root";

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", Tab, Some(CONTEXT)),
        KeyBinding::new("shift-tab", TabPrev, Some(CONTEXT)),
    ]);
}

/// First view of every window: runs Tab navigation and applies the theme's base text style.
pub struct Root {
    view: AnyView,
    /// Runs Tab and Shift-Tab while nothing in the window is focused. GPUI
    /// dispatches a keystroke from the focused element, or from the window's
    /// root element when nothing is focused, which is above the root's key
    /// context.
    _unfocused_tab: Subscription,
}

impl Root {
    pub fn new(view: impl Into<AnyView>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let window_handle = window.window_handle();
        let unfocused_tab = cx.observe_keystrokes(move |_, event, window, cx| {
            // Only a key no binding took, in this window, with nothing focused.
            if event.action.is_some()
                || window.window_handle() != window_handle
                || window.focused(cx).is_some()
            {
                return;
            }
            let bound_to = |action: &dyn Action, cx: &App| {
                cx.key_bindings()
                    .borrow()
                    .bindings_for_action(action)
                    .any(|binding| {
                        binding.match_keystrokes(std::slice::from_ref(&event.keystroke))
                            == Some(false)
                    })
            };
            if bound_to(&Tab, cx) {
                advance_focus(window, cx, Window::focus_next);
            } else if bound_to(&TabPrev, cx) {
                advance_focus(window, cx, Window::focus_prev);
            }
        });
        Self {
            view: view.into(),
            _unfocused_tab: unfocused_tab,
        }
    }

    fn on_action_tab(&mut self, _: &Tab, window: &mut Window, cx: &mut Context<Self>) {
        advance_focus(window, cx, Window::focus_next);
    }

    fn on_action_tab_prev(&mut self, _: &TabPrev, window: &mut Window, cx: &mut Context<Self>) {
        advance_focus(window, cx, Window::focus_prev);
    }
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::read(cx).clone();
        div()
            .id("root")
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::on_action_tab))
            .on_action(cx.listener(Self::on_action_tab_prev))
            .relative()
            .size_full()
            .bg(theme.colors.background)
            .text_color(theme.colors.foreground)
            .font_family(theme.typography.sans.clone())
            .text_size(theme.typography.sm.size)
            .line_height(theme.typography.sm.line_height)
            .child(self.view.clone())
    }
}
