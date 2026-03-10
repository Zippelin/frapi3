use egui::{Align, Layout, Ui, vec2};

use crate::{
    state::{FrapiState, actions::FrapiAction, client::SelectedRequestEntitySettings},
    ui::{
        page::client::entity_details::widget::{
            builder::{build_parents_chain, build_play_button, build_textedit},
            draw_authentication_settings, draw_breadcrumbs, draw_entity_name, draw_method_combobox,
            draw_settings_selector,
            style::setup_url_text_edit,
        },
        theme::FrapiTheme,
    },
};
mod widget;

pub struct EntityDetails {}

impl EntityDetails {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let selected_entity_id = match state.data().client().selected_entity_key() {
            Some(val) => val.clone(),
            None => return,
        };

        let parents_chain = build_parents_chain(selected_entity_id, state);
        let mut actions: Vec<FrapiAction> = vec![];

        draw_breadcrumbs(parents_chain, ui, &mut actions, theme);

        let entity = match state
            .data_mut()
            .client_mut()
            .tree_mut()
            .get_node_mut(selected_entity_id)
        {
            Some(val) => val,
            None => return,
        };

        entity.kind.begin_edit();

        if draw_entity_name(entity, ui, theme).changed() {
            actions.push(FrapiAction::SelectedAsChanged);
        };

        if entity.kind.is_request() {
            self.update_request_entity(ui, state, theme, &mut actions)
        }

        state.push_actions(actions);
    }

    fn update_request_entity(
        &self,
        ui: &mut Ui,
        state: &mut FrapiState,
        theme: &FrapiTheme,
        actions: &mut Vec<FrapiAction>,
    ) {
        let currently_selected_settings =
            state.data().client().get_selected_entity_settings().clone();

        let (_, entity) = match state.data_mut().client_mut().get_selected_entity_mut() {
            Some(val) => val,
            None => return,
        };

        let request_entity = match entity.kind.request_draft_mut() {
            Some(val) => val,
            None => return,
        };

        ui.add_space(20.);
        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            let old_selected_method = request_entity.method.clone();

            draw_method_combobox(request_entity, ui, theme);

            if old_selected_method != request_entity.method
                && !actions.contains(&FrapiAction::SelectedAsChanged)
            {
                actions.push(FrapiAction::SelectedAsChanged);
            }

            setup_url_text_edit(ui, theme);

            if ui
                .add_sized(
                    vec2(ui.available_width() - 46., 36.),
                    build_textedit(&mut request_entity.url, theme, None),
                )
                .changed()
                && !actions.contains(&FrapiAction::SelectedAsChanged)
            {
                actions.push(FrapiAction::SelectedAsChanged);
            }

            ui.add_sized(vec2(46., 36.), build_play_button(theme))
        });

        ui.add_space(10.);

        // Draw Settings Selection and receiving new selection
        let new_entity_settings = draw_settings_selector(&currently_selected_settings, ui, theme);

        ui.add_space(10.);

        match &currently_selected_settings {
            SelectedRequestEntitySettings::Authentication => {
                draw_authentication_settings(request_entity, ui, theme, actions)
            }
            SelectedRequestEntitySettings::Headers => {}
            SelectedRequestEntitySettings::Body => {}
            SelectedRequestEntitySettings::Settings => {}
        }

        if let Some(new_entity_settings) = new_entity_settings {
            state.action_switch_request_settings(new_entity_settings);
        };
    }
}
