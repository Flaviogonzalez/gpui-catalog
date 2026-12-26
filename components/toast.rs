//! Notifications stacked in the corner of the window. `show` adds them from anywhere.
use std::{rc::Rc, time::Duration};

use gpui::{
    Anchor, App, Context, Entity, FontWeight, IntoElement, Render, Role, SharedString, Task,
    Window, deferred, div, prelude::*, px,
};

use super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Icon, IconName},
};
use crate::{
    headless::{
        popup::TOP_PRIORITY,
        root::{Root, RootPlugin},
        toast::ToastTransitionStatus,
        toast::{self, ToastManager, ToastMotion, ToastOptions, ToastStack, ToastStackState},
    },
    styles::{colors::ColorStyled as _, tokens::Theme},
};

const TICK: Duration = Duration::from_millis(50);
const VISIBLE: usize = 3;

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    action: Option<(SharedString, Action)>,
    timeout: Option<Duration>,
    destructive: bool,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            action: None,
            timeout: Some(Duration::from_secs(5)),
            destructive: false,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }

    /// How long it stays visible. With `None`, until it is closed. The time stops while the
    /// mouse is over it.
    pub fn timeout(mut self, timeout: Option<Duration>) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }
}

pub fn init(cx: &mut App) {
    Root::register_plugin(cx, |_, _| ToastLayer {
        toasts: ToastManager::new(ToastMotion::sonner()),
        stack: ToastStackState::default(),
        next: 0,
        ticking: None,
    });
}

/// Shows a notification in the window.
pub fn show(toast: Toast, window: &mut Window, cx: &mut App) {
    if let Some(layer) = layer(window, cx) {
        layer.update(cx, |layer, cx| layer.push(toast, window, cx));
    }
}

/// Closes all the notifications of the window.
pub fn dismiss_all(window: &mut Window, cx: &mut App) {
    if let Some(layer) = layer(window, cx) {
        layer.update(cx, |layer, cx| {
            layer.toasts.dismiss_all(cx.background_executor().now());
            cx.notify();
        });
    }
}

fn layer(window: &Window, cx: &App) -> Option<Entity<ToastLayer>> {
    Root::read(window, cx).plugin::<ToastLayer>()
}

struct ToastLayer {
    toasts: ToastManager<usize, Toast>,
    stack: ToastStackState,
    next: usize,
    ticking: Option<Task<()>>,
}

impl ToastLayer {
    fn push(&mut self, toast: Toast, window: &mut Window, cx: &mut Context<Self>) {
        let options = ToastOptions {
            timeout: toast.timeout,
        };
        self.toasts
            .push(self.next, toast, options, cx.background_executor().now());
        self.next += 1;
        if self.ticking.is_none() {
            self.ticking = Some(cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    let more = this.update(cx, |this, cx| {
                        let paused = this.stack.is_expanded();
                        if this
                            .toasts
                            .advance(cx.background_executor().now(), paused)
                            .changed
                        {
                            cx.notify();
                        }
                        if this.toasts.is_empty() {
                            this.ticking = None;
                        }
                        !this.toasts.is_empty()
                    });
                    if !more.unwrap_or(false) {
                        break;
                    }
                }
            }));
        }
        cx.notify();
    }

    fn dismiss(&mut self, id: usize, cx: &mut Context<Self>) {
        self.toasts.dismiss(&id, cx.background_executor().now());
        cx.notify();
    }

    fn render_toast(
        &self,
        id: usize,
        toast: &Toast,
        status: ToastTransitionStatus,
        covered: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let action = toast.action.clone().map(|(label, handler)| {
            Button::new("action")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .child(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.dismiss(id, cx);
                    let handler = handler.clone();
                    window.defer(cx, move |window, cx| handler(window, cx));
                }))
        });
        toast::Toast::new(("toast", id))
            .transition_status(status)
            .role(Role::Status)
            .aria_label(toast.title.clone())
            .occlude()
            .w_full()
            .p_4()
            .rounded(theme.radius.lg)
            .border_1()
            .border_color(if toast.destructive {
                colors.destructive
            } else {
                colors.border
            })
            .bg_surface(cx)
            .text_surface_foreground(cx)
            .shadow(theme.shadow.lg.clone())
            .when(status == ToastTransitionStatus::Ending, |this| {
                this.opacity(0.)
            })
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_3()
                    // Only the edge of the covered ones is visible.
                    .when(covered, |this| this.opacity(0.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(toast.title.clone()),
                            )
                            .children(
                                toast
                                    .description
                                    .clone()
                                    .map(|text| div().text_muted_foreground(cx).child(text)),
                            ),
                    )
                    .children(action)
                    .child(
                        Button::new("close")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .w(px(28.))
                            .h(px(28.))
                            .accessibility_label("Close")
                            .child(Icon::new(IconName::Close))
                            .on_click(cx.listener(move |this, _, _, cx| this.dismiss(id, cx))),
                    ),
            )
    }
}

impl Render for ToastLayer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.toasts.is_empty() {
            return div().into_any_element();
        }
        let mut stack =
            ToastStack::new("toasts", self.stack.clone()).placement(Anchor::BottomRight);
        let visible: Vec<_> = self.toasts.visible(VISIBLE).collect();
        let front = visible.last().map(|(id, ..)| **id);
        let expanded = self.stack.is_expanded();
        for (id, toast, status) in visible {
            let covered = !expanded && front != Some(*id);
            let toast = self.render_toast(*id, toast, status, covered, cx);
            stack = stack.item(("toast", *id), toast);
        }
        deferred(
            div()
                .absolute()
                .right_4()
                .bottom_4()
                .w(px(360.))
                .child(stack.w_full()),
        )
        .with_priority(TOP_PRIORITY)
        .into_any_element()
    }
}

impl RootPlugin for ToastLayer {
    fn has_open_layers(&self, _: &App) -> bool {
        !self.toasts.is_empty()
    }
}
