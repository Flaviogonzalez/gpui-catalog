use gpui::{
    AnyElement, App, ElementId, Entity, Focusable as _, FontWeight, Role, SharedString,
    StyleRefinement, Window, div, prelude::*, px,
};

use super::{
    button::{Button, ButtonVariant},
    icon::{Icon, IconName},
    progress::Progress,
};
use crate::ui::{
    headless::{
        input::Input,
        questionnaire::{QuestionnaireChoiceControl, QuestionnaireValidationError},
        radio_group::RadioGroup,
        styled::StyledExt as _,
    },
    styles::{part::styled, surface::field, tokens::Theme},
};

pub use crate::ui::headless::questionnaire::{
    QuestionnaireChoiceDefinition, QuestionnaireEvent, QuestionnaireInputDefinition,
    QuestionnaireItemDefinition, QuestionnaireState, QuestionnaireSubmission,
};

/// Preguntas de a una, con progreso, validación y botones para moverse.
#[derive(IntoElement)]
pub struct Questionnaire {
    state: Entity<QuestionnaireState>,
    style: StyleRefinement,
}

impl Questionnaire {
    pub fn new(state: &Entity<QuestionnaireState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }

    fn choice(&self, item: &SharedString, value: &SharedString, cx: &App) -> Option<AnyElement> {
        let state = self.state.read(cx);
        let choice = state.choice_state(item, value)?;
        let definition = state.choice_definition(item, value)?;
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let multiple = state.item_state(item)?.is_multiple();
        let selected = choice.is_selected();
        let mark = div()
            .size(px(16.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(if selected {
                colors.primary
            } else {
                colors.muted_foreground
            })
            .rounded(if multiple {
                theme.radius.sm
            } else {
                theme.radius.full
            })
            .when(selected, |this| {
                this.bg(colors.primary)
                    .text_color(colors.primary_foreground)
                    .child(Icon::new(IconName::Check).size(px(12.)))
            });
        let content = div()
            .flex()
            .items_center()
            .gap_3()
            .p_3()
            .w_full()
            .rounded(theme.radius.md)
            .border_1()
            .border_color(if selected {
                colors.primary
            } else {
                colors.border
            })
            .when(!choice.is_disabled(), |this| {
                this.cursor_pointer().hover(|style| style.bg(colors.muted))
            })
            .when(choice.is_disabled(), |this| this.opacity(0.5))
            .child(mark)
            .child(
                div()
                    .child(definition.accessibility_label().clone())
                    .children(definition.description().map(|text| {
                        div()
                            .text_color(colors.muted_foreground)
                            .child(text.clone())
                    })),
            );
        let id = ElementId::from(SharedString::from(format!("{item}-{value}")));
        let control =
            QuestionnaireChoiceControl::new(&self.state, item.clone(), value.clone(), id, cx)?;
        Some(match control {
            QuestionnaireChoiceControl::Checkbox(checkbox) => checkbox
                .w_full()
                .rounded(theme.radius.md)
                .border_1()
                .border_color(gpui::transparent_black())
                .focus_visible(|style| style.border_color(colors.ring))
                .child(content)
                .into_any_element(),
            QuestionnaireChoiceControl::Radio(radio) => radio
                .w_full()
                .rounded(theme.radius.md)
                .border_1()
                .border_color(gpui::transparent_black())
                .focus_visible(|style| style.border_color(colors.ring))
                .child(content)
                .into_any_element(),
        })
    }

    fn answers(&self, item: &SharedString, window: &Window, cx: &App) -> Option<AnyElement> {
        let state = self.state.read(cx);
        let definition = state.item_definition(item)?;
        let choices: Vec<_> = definition
            .choices()
            .iter()
            .filter_map(|choice| self.choice(item, choice.value(), cx))
            .collect();
        let choices = (!choices.is_empty()).then(|| {
            let id = ElementId::from(SharedString::from(format!("choices-{item}")));
            if definition.is_multiple() {
                div()
                    .id(id)
                    .role(Role::Group)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(choices)
                    .into_any_element()
            } else {
                RadioGroup::new(id)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(choices)
                    .into_any_element()
            }
        });
        let input = state.input_state(item).map(|input| {
            let focused = input.focus_handle(cx).is_focused(window);
            let invalid = state.error(item).is_some();
            field(Theme::read(cx), focused, invalid, definition.is_disabled())
                .child(Input::new(&input))
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(choices)
                .children(input)
                .into_any_element(),
        )
    }

    fn button(
        &self,
        id: &'static str,
        label: &'static str,
        variant: ButtonVariant,
        run: fn(
            &mut QuestionnaireState,
            &mut Window,
            &mut gpui::Context<QuestionnaireState>,
        ) -> bool,
    ) -> Button {
        let state = self.state.clone();
        Button::new(id)
            .variant(variant)
            .child(label)
            .on_click(move |_, window, cx| {
                state.update(cx, |state, cx| run(state, window, cx));
            })
    }
}

styled!(Questionnaire);

impl RenderOnce for Questionnaire {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = Theme::read(cx);
        let colors = theme.colors;
        let progress = state.progress();
        let navigation = state.navigation_state();
        let id = ("questionnaire", self.state.entity_id());
        let Some(item) = state.current_item().cloned() else {
            return div().id(id);
        };
        let definition = state.item_definition(&item);
        let title = definition.map(|item| item.accessibility_label().clone());
        let description = definition.and_then(|item| item.description().cloned());
        let error = state.error(&item).map(|error| match error {
            QuestionnaireValidationError::Required | QuestionnaireValidationError::Unanswered => {
                SharedString::from("Esta respuesta es obligatoria")
            }
            QuestionnaireValidationError::Message(text) => text.clone(),
        });
        let keys = self.state.clone();
        div()
            .id(id)
            .track_focus(state.focus_handle())
            .on_key_down(move |event, window, cx| {
                crate::ui::headless::questionnaire::handle_key_down(&keys, event, window, cx);
            })
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_color(colors.muted_foreground)
                    .text_size(theme.typography.xs.size)
                    .child(format!("{} de {}", progress.current(), progress.total()))
                    .child(
                        Progress::new("progress", "Avance").value(
                            100. * progress.current() as f32 / progress.total().max(1) as f32,
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(title.map(|title| {
                        div()
                            .text_size(theme.typography.md.size)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title)
                    }))
                    .children(
                        description
                            .map(|text| div().text_color(colors.muted_foreground).child(text)),
                    ),
            )
            .children(self.answers(&item, window, cx))
            .children(error.map(|error| div().text_color(colors.destructive).child(error)))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .children(navigation.is_previous_visible().then(|| {
                        self.button(
                            "previous",
                            "Anterior",
                            ButtonVariant::Outline,
                            QuestionnaireState::go_previous,
                        )
                    }))
                    .child(div().flex_1())
                    .children(navigation.is_skip_visible().then(|| {
                        self.button(
                            "skip",
                            "Omitir",
                            ButtonVariant::Ghost,
                            QuestionnaireState::skip_current,
                        )
                    }))
                    .children(navigation.is_next_visible().then(|| {
                        self.button(
                            "next",
                            "Siguiente",
                            ButtonVariant::Primary,
                            QuestionnaireState::confirm_current,
                        )
                    }))
                    .children(navigation.is_submit_visible().then(|| {
                        self.button(
                            "submit",
                            "Enviar",
                            ButtonVariant::Primary,
                            QuestionnaireState::submit,
                        )
                    })),
            )
            .refine_style(&self.style)
    }
}
