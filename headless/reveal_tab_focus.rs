// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
#![allow(clippy::all)]

//! Scrolls the areas around a control to reveal it when it takes keyboard focus.

use std::rc::Rc;

use gpui::{App, InteractiveElement, Pixels, Window, px};

use crate::ui::headless::{
    reveal_focus::{RevealFocus, on_reveal},
    scrollbar::ScrollbarAxis,
    scrollbar::ScrollbarHandle,
};

/// A native ScrollHandle can report overflow even along a locked axis.
/// Lists scroll vertically. VirtualList owns its own axis and listener.
pub(crate) fn scroll_axes(child: &mut gpui::AnyElement) -> Option<ScrollbarAxis> {
    use gpui::{Div, Overflow, Stateful};
    if let Some(area) = child.downcast_mut::<Stateful<Div>>() {
        let overflow = &area.interactivity().base_style.overflow;
        return match (overflow.x, overflow.y) {
            (Some(Overflow::Scroll), Some(Overflow::Scroll)) => Some(ScrollbarAxis::Both),
            (Some(Overflow::Scroll), _) => Some(ScrollbarAxis::Horizontal),
            (_, Some(Overflow::Scroll)) => Some(ScrollbarAxis::Vertical),
            _ => None,
        };
    }
    if child
        .downcast_mut::<crate::ui::headless::virtual_list::VirtualList>()
        .is_some()
    {
        return None;
    }
    Some(ScrollbarAxis::Vertical)
}

pub(crate) fn viewport(window: &mut Window, handle: Rc<dyn ScrollbarHandle>, axis: ScrollbarAxis) {
    on_reveal(window, move |request, window| {
        request.scroll(handle.as_ref(), axis, window);
    });
}

// A scrollbar decoration is a sibling of the content. Only its parent
// participates in key dispatch, so Component attaches the handler there.
impl crate::ui::headless::scrollbar::Scrollbar {
    #[doc(hidden)]
    pub fn bind_scroll_parent<E: InteractiveElement>(
        parent: E,
        handle: Rc<dyn ScrollbarHandle>,
        axis: ScrollbarAxis,
    ) -> E {
        parent.on_action(move |request: &RevealFocus, window, cx| {
            request.scroll(handle.as_ref(), axis, window);
            cx.propagate();
        })
    }
}

impl RevealFocus {
    fn scroll(&self, handle: &dyn ScrollbarHandle, axis: ScrollbarAxis, window: &mut Window) {
        let Some(mut target) = self.0.get() else {
            return;
        };
        let viewport = handle.viewport_bounds();
        // Deferred popups keep the trigger's dispatch ancestors but escape
        // their clipping. Don't move the page underneath such a popup.
        if target.clip.intersect(&viewport) != target.clip {
            return;
        }
        let bounds = target.bounds;
        let offset = handle.offset();
        let mut next = offset;
        let content = handle.content_size();
        if axis.has_horizontal() {
            let dx = reveal_axis_shift(
                bounds.left(),
                bounds.right(),
                viewport.left(),
                viewport.right(),
            );
            next.x =
                (offset.x + dx).clamp((viewport.size.width - content.width).min(px(0.)), px(0.));
        }
        if axis.has_vertical() {
            let dy = reveal_axis_shift(
                bounds.top(),
                bounds.bottom(),
                viewport.top(),
                viewport.bottom(),
            );
            next.y =
                (offset.y + dy).clamp((viewport.size.height - content.height).min(px(0.)), px(0.));
        }
        if next != offset {
            handle.set_offset(next);
            target.bounds.origin += next - offset;
            window.refresh();
        }
        // An outer viewport only needs to reveal the portion visible inside
        // this one, even when the control is larger than the inner viewport.
        target.bounds = target.bounds.intersect(&viewport);
        self.0.set(Some(target));
    }
}

/// Computes the signed scroll-offset shift on one axis needed to bring
/// `[part_start, part_end]` into `[viewport_start, viewport_end]`.
///
/// Parts already within the viewport return `0`. Parts larger than the
/// viewport align their leading edge to `viewport_start`.
fn reveal_axis_shift(
    part_start: Pixels,
    part_end: Pixels,
    viewport_start: Pixels,
    viewport_end: Pixels,
) -> Pixels {
    let viewport_len = viewport_end - viewport_start;
    if viewport_len <= px(0.) {
        return px(0.);
    }
    let before = viewport_start - part_start;
    let after = part_end - viewport_end;
    let part_len = part_end - part_start;
    if before > px(0.) || part_len > viewport_len {
        before
    } else if after > px(0.) {
        -after
    } else {
        px(0.)
    }
}
