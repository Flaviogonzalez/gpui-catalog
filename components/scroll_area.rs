use gpui::{
    AnyElement, App, Axis, ElementId, ScrollHandle, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    headless::{
        scrollbar::{Scrollbar, ScrollbarAxis, ScrollbarHandle, ScrollbarMode},
        styled::StyledExt as _,
    },
    styles::{
        part::{parent, styled},
        tokens::Theme,
    },
};

/// Scrollable area with its scrollbar. The caller sets its size. The padding and layout
/// apply to the content, so they scroll with it.
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    axis: Axis,
    handle: Option<ScrollHandle>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            handle: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

styled!(ScrollArea);
parent!(ScrollArea);

/// Takes out of `style` what lays out the children.
fn take_content_style(style: &mut StyleRefinement) -> StyleRefinement {
    StyleRefinement {
        display: style.display.take(),
        padding: std::mem::take(&mut style.padding),
        gap: std::mem::take(&mut style.gap),
        flex_direction: style.flex_direction.take(),
        flex_wrap: style.flex_wrap.take(),
        align_items: style.align_items.take(),
        align_content: style.align_content.take(),
        justify_content: style.justify_content.take(),
        ..Default::default()
    }
}

impl RenderOnce for ScrollArea {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = window
            .use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let handle = self.handle.unwrap_or(own);
        let content = take_content_style(&mut self.style);
        div()
            .relative()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(
                div()
                    .id(self.id)
                    .size_full()
                    .track_scroll(&handle)
                    .map(|this| match self.axis {
                        Axis::Vertical => this.overflow_y_scroll(),
                        Axis::Horizontal => this.overflow_x_scroll(),
                    })
                    .refine_style(&content)
                    .children(self.children),
            )
            .child(scrollbar(&handle, self.axis, Theme::read(cx)))
            .refine_style(&self.style)
    }
}

/// Only the scrollbar, for lists that handle their own scrolling. It goes inside a `relative` element.
pub fn scrollbar<H: ScrollbarHandle + Clone>(
    handle: &H,
    axis: Axis,
    theme: &Theme,
) -> impl IntoElement {
    let color = theme.colors.muted_foreground;
    div().absolute().inset_0().child(
        Scrollbar::new(handle)
            .axis(match axis {
                Axis::Vertical => ScrollbarAxis::Vertical,
                Axis::Horizontal => ScrollbarAxis::Horizontal,
            })
            .mode(ScrollbarMode::Hover)
            .styles(|styles| {
                styles
                    .thumb(|thumb| {
                        thumb
                            .bg(color.opacity(0.35))
                            .width(px(6.))
                            .inset(px(3.))
                            .radius(px(3.))
                    })
                    .thumb_hover(|thumb| thumb.bg(color.opacity(0.55)))
                    .thumb_active(|thumb| thumb.bg(color.opacity(0.7)))
            }),
    )
}
