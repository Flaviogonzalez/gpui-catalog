use gpui::{AnyElement, App, Axis, ElementId, SharedString, StyleRefinement, Window, prelude::*};

use crate::ui::{
    headless::{styled::StyledExt as _, toolbar},
    styles::{
        part::{parent, part, styled},
        tokens::Theme,
    },
};

/// Barra de controles. Las flechas pasan de uno a otro.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    axis: Axis,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Horizontal,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }
}

styled!(Toolbar, ToolbarGroup);
parent!(Toolbar, ToolbarGroup);

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::read(cx);
        toolbar::Toolbar::new(self.id)
            .axis(self.axis)
            .flex()
            .when(self.axis == Axis::Vertical, |this| this.flex_col())
            .items_center()
            .gap_1()
            .p_1()
            .border_1()
            .border_color(theme.colors.border)
            .rounded(theme.radius.md)
            .bg(theme.colors.surface)
            .children(self.children)
            .refine_style(&self.style)
    }
}

#[derive(IntoElement)]
pub struct ToolbarGroup {
    id: ElementId,
    label: SharedString,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ToolbarGroup {
    /// `label` es el nombre del grupo para lectores de pantalla.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl RenderOnce for ToolbarGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        toolbar::ToolbarGroup::new(self.id)
            .label(self.label)
            .gap_1()
            .children(self.children)
            .refine_style(&self.style)
    }
}

part!(ToolbarSeparator, |base, theme| base
    .w_px()
    .h_5()
    .mx_1()
    .bg(theme.colors.border));
