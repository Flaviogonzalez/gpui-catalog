use gpui::{App, Entity, StyleRefinement, Window, div, prelude::*, px};

use super::icon::{Icon, IconName};
use crate::{
    headless::{styled::StyledExt as _, tree},
    styles::{colors::ColorStyled as _, part::styled, tokens::Theme},
};

pub use crate::headless::tree::{TreeEvent, TreeItem, TreeState};

/// Tree with folders. The arrow keys move through it.
#[derive(IntoElement)]
pub struct Tree {
    state: Entity<TreeState>,
    style: StyleRefinement,
}

impl Tree {
    pub fn new(state: &Entity<TreeState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }
}

styled!(Tree);

impl RenderOnce for Tree {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        tree::Tree::new(&self.state)
            .item(|_, entry, state, _, cx| {
                let theme = Theme::read(cx);
                let folder = entry.is_folder().then(|| {
                    Icon::new(if entry.is_expanded() {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .text_muted_foreground(cx)
                });
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .h(px(30.))
                    .pl(px(8. + 16. * entry.depth() as f32))
                    .pr_2()
                    .rounded(theme.radius.sm)
                    .cursor_pointer()
                    .hover(|style| style.bg_muted(cx))
                    .when(state.is_selected(), |this| {
                        this.bg_accent(cx).text_accent_foreground(cx)
                    })
                    .when(entry.is_disabled(), |this| this.opacity(0.5))
                    .child(div().size(px(16.)).flex_none().children(folder))
                    .child(div().min_w_0().truncate().child(entry.item().label.clone()))
                    .into_any_element()
            })
            // The list measures the visible rows: without a height it draws none.
            .list_style(StyleRefinement::default().size_full())
            .size_full()
            .refine_style(&self.style)
    }
}
