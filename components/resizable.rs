use std::rc::Rc;

use gpui::{Axis, ElementId, div, prelude::*, px};

use crate::{
    headless::resizable::{self, ResizeHandleRenderer},
    styles::tokens::Theme,
};

pub use crate::headless::resizable::{
    ResizablePanel, ResizablePanelGroup, ResizableState, resizable_panel,
};

/// Panels side by side.
pub fn h_resizable(id: impl Into<ElementId>) -> ResizablePanelGroup {
    resizable::h_resizable(id).with_handle_appearance(handle())
}

/// Panels stacked vertically.
pub fn v_resizable(id: impl Into<ElementId>) -> ResizablePanelGroup {
    resizable::v_resizable(id).with_handle_appearance(handle())
}

/// The line between two panels, thicker while in use.
pub fn handle() -> ResizeHandleRenderer {
    Rc::new(|handle, _, cx| {
        let colors = Theme::read(cx).colors;
        let color = if handle.is_active() {
            colors.ring
        } else {
            colors.border
        };
        let size = px(if handle.is_active() { 2. } else { 1. });
        let line = div().flex_none().bg(color);
        Some(
            match handle.axis() {
                Axis::Horizontal => line.w(size).h_full(),
                Axis::Vertical => line.h(size).w_full(),
            }
            .into_any_element(),
        )
    })
}
