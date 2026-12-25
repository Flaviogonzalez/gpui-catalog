use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Axis, Context, Div, Empty, Entity, MouseButton, Render,
    SharedString, Stateful, Window, div, prelude::*, px,
};

use super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Icon, IconName},
    resizable,
};
use crate::ui::{
    headless::{
        dock::{
            self, DockAreaRenderer, DockContext, DragPanel, DropIndicator, TabGroupContext,
            TabGroupRenderer,
        },
        resizable::ResizeHandleContext,
    },
    styles::tokens::Theme,
};

pub use crate::ui::headless::dock::{
    DockArea, DockAreaState, DockEvent, DockLayout, DockPlacement, Panel, PanelEvent, PanelView,
};

type Title = Rc<dyn Fn(&dyn PanelView, &App) -> SharedString>;

/// Área de paneles. `title` da el texto de la pestaña de cada panel.
pub fn dock_area(
    id: impl Into<SharedString>,
    title: impl Fn(&dyn PanelView, &App) -> SharedString + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DockArea> {
    let skin = Rc::new(DockSkin {
        title: Rc::new(title),
    });
    let id = id.into();
    cx.new(|cx| DockArea::new(id, None, window, cx).with_renderer(skin))
}

#[derive(Clone)]
struct DockSkin {
    title: Title,
}

/// Lo que se arrastra al cambiar el tamaño de un lateral.
struct ResizeDock(DockPlacement);

struct NoPreview;

impl Render for NoPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl DockAreaRenderer for DockSkin {
    fn frame(&self, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        div().id("dock-area").bg(Theme::read(cx).colors.background)
    }

    fn render_split_handle(
        &self,
        handle: &ResizeHandleContext,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        resizable::handle()(handle, window, cx)
    }

    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        _: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let placement = dock.placement();
        let colors = Theme::read(cx).colors;
        let horizontal = placement.axis() == Axis::Horizontal;
        let handle = div()
            .id("resize")
            .absolute()
            .map(|this| match placement {
                DockPlacement::Left => this.right_0().top_0().h_full().w(px(6.)),
                DockPlacement::Bottom => this.top_0().left_0().w_full().h(px(6.)),
                DockPlacement::Right | DockPlacement::Center => {
                    this.left_0().top_0().h_full().w(px(6.))
                }
            })
            .map(|this| {
                if horizontal {
                    this.cursor_col_resize()
                } else {
                    this.cursor_row_resize()
                }
            })
            .occlude()
            .hover(|style| style.bg(colors.ring.opacity(0.4)))
            .on_drag(ResizeDock(placement), |_, _, _, cx| cx.new(|_| NoPreview))
            .on_drag_move::<ResizeDock>({
                let dock = dock.clone();
                move |event, window, cx| {
                    if event.drag(cx).0 == placement {
                        dock.resize_to(event.event.position, window, cx);
                    }
                }
            })
            .on_mouse_up_out(MouseButton::Left, {
                let dock = dock.clone();
                move |_, window, cx| dock.end_resize(window, cx)
            })
            .on_mouse_up(MouseButton::Left, {
                let dock = dock.clone();
                move |_, window, cx| dock.end_resize(window, cx)
            });
        div()
            .relative()
            .flex()
            .size_full()
            .border_color(colors.border)
            .map(|this| match placement {
                DockPlacement::Left => this.border_r_1(),
                DockPlacement::Right => this.border_l_1(),
                DockPlacement::Bottom => this.border_t_1(),
                DockPlacement::Center => this,
            })
            .child(content)
            .when(dock.is_open(), |this| this.child(handle))
            .into_any_element()
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(self.clone())
    }
}

/// La pestaña mientras se la arrastra.
struct DragPreview(SharedString);

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::read(cx);
        div()
            .px_3()
            .py_1()
            .rounded(theme.radius.md)
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.surface)
            .text_color(theme.colors.surface_foreground)
            .font_family(theme.typography.sans.clone())
            .text_size(theme.typography.sm.size)
            .child(self.0.clone())
    }
}

impl DockSkin {
    fn tab(&self, group: &Rc<TabGroupContext>, index: usize, cx: &App) -> Stateful<Div> {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let panel = &group.panels()[index];
        let id = panel.panel_id(cx);
        let title = (self.title)(&**panel, cx);
        let selected = group
            .active_panel()
            .is_some_and(|active| active.panel_id(cx) == id);
        let close = group.is_panel_closable(id, cx).then(|| {
            let group = group.clone();
            div()
                .id("close")
                .rounded(theme.radius.sm)
                .hover(|style| style.bg(colors.accent))
                .child(Icon::new(IconName::Close).size(px(14.)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    group.close(id, window, cx);
                })
        });
        let drag = group
            .is_draggable()
            .then(|| group.drag_panel(index, cx))
            .flatten();
        div()
            .id(("tab", index))
            .h_full()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .px_3()
            .border_r_1()
            .border_color(colors.border)
            .cursor_pointer()
            .text_color(colors.muted_foreground)
            .when(selected, |this| {
                this.bg(colors.background).text_color(colors.foreground)
            })
            .child(title.clone())
            .children(close)
            .on_click({
                let group = group.clone();
                move |_, window, cx| group.select_tab(index, window, cx)
            })
            .when(group.is_droppable(), |this| {
                let group = group.clone();
                this.drag_over::<DragPanel>(move |style, _, _, _| style.bg(colors.accent))
                    .on_drop(move |drag: &DragPanel, window, cx| {
                        group.drop_panel(drag.clone(), Some(index), true, window, cx);
                    })
            })
            .when_some(drag, |this, drag| {
                this.on_drag(drag, move |_, _, _, cx| {
                    cx.stop_propagation();
                    let title = title.clone();
                    cx.new(|_| DragPreview(title))
                })
            })
    }
}

impl TabGroupRenderer for DockSkin {
    fn render_tab_bar(&self, group: &TabGroupContext, _: &mut Window, cx: &mut App) -> AnyElement {
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let group = Rc::new(group.clone());
        let tabs: Vec<_> = (0..group.panels().len())
            .filter(|index| group.panels()[*index].visible(cx))
            .map(|index| self.tab(&group, index, cx))
            .collect();
        let zoomable =
            group.active_panel().is_some_and(|panel| panel.zoomable(cx)) && !group.is_collapsed();
        let zoom = zoomable.then(|| {
            let zoomed = group.is_zoomed();
            let group = group.clone();
            Button::new("zoom")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .w(px(26.))
                .h(px(26.))
                .accessibility_label(if zoomed { "Restaurar" } else { "Agrandar" })
                .child(Icon::new(if zoomed {
                    IconName::Minus
                } else {
                    IconName::Maximize
                }))
                .on_click(move |_, window, cx| group.toggle_zoom(window, cx))
        });
        let end = tabs.len();
        div()
            .id("tab-bar")
            .flex()
            .flex_none()
            .items_center()
            .h(px(34.))
            .w_full()
            .border_b_1()
            .border_color(colors.border)
            .bg(colors.muted)
            .text_size(theme.typography.sm.size)
            .children(tabs)
            .child(
                div()
                    .id("tab-bar-end")
                    .flex_1()
                    .h_full()
                    .when(group.is_droppable(), |this| {
                        let group = group.clone();
                        this.drag_over::<DragPanel>(move |style, _, _, _| style.bg(colors.accent))
                            .on_drop(move |drag: &DragPanel, window, cx| {
                                group.drop_panel(drag.clone(), Some(end), true, window, cx);
                            })
                    }),
            )
            .children(zoom.map(|zoom| div().px_1().child(zoom)))
            .into_any_element()
    }

    fn render_drop_indicator(
        &self,
        indicator: DropIndicator,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let to = indicator.to();
        let colors = Theme::read(cx).colors;
        Some(
            div()
                .absolute()
                .left(to.origin().x)
                .top(to.origin().y)
                .w(to.size().width)
                .h(to.size().height)
                .bg(colors.ring.opacity(0.2))
                .border_1()
                .border_color(colors.ring)
                .into_any_element(),
        )
    }
}
