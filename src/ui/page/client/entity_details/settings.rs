use egui::{Align, Color32, Frame, Layout, Margin, Panel, Ui, vec2};

use crate::state::actions::{DebugLevel, DebugMessage};
use crate::state::client::SelectedRequestEntitySettings;
use crate::ui::page::client::entity_details::settings::widget::builder::{
    build_header_label, build_play_button, build_textedit, build_textedit_multiline,
};
use crate::ui::page::client::entity_details::settings::widget::style::setup_description_text_edit;
use crate::ui::page::client::entity_details::settings::widget::{
    draw_authentication_settings, draw_body_settings, draw_request_header_settings,
    draw_request_settings, draw_request_settings_selector, draw_websocket_header_settings,
    draw_websocket_settings, draw_websocket_settings_selector, draw_ws_body,
};
use crate::{
    state::{FrapiState, actions::FrapiAction},
    ui::{
        page::client::entity_details::settings::widget::{
            builder::build_parents_chain, draw_breadcrumbs, draw_entity_name, draw_method_combobox,
            style::setup_url_text_edit,
        },
        theme::FrapiTheme,
    },
};
mod widget;

pub struct EntityDetailsSettings {}

impl EntityDetailsSettings {
    pub fn new() -> Self {
        Self {}
    }

    // TODO: fix bug when on switch folder <-> request panel size set to max
    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &mut FrapiTheme) {
        // If Entity is Folder we cant resize.
        Panel::top("entity-details-settings")
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin::same(10)),
            )
            .show_separator_line(true)
            .resizable(
                state.data().client().selected_is_request()
                    || state.data().client().selected_is_websocket(),
            )
            .default_size(ui.available_height() / 2.)
            .min_size(300.)
            .max_size(ui.available_height() - 100.)
            .show_inside(ui, |ui| {
                // Setting all available height so we can drag splitter even when no content.
                ui.set_min_height(ui.available_height());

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

                if draw_entity_name(entity, ui, theme).changed()
                    && !actions.contains(&FrapiAction::SelectedAsChanged)
                {
                    actions.push(FrapiAction::SelectedAsChanged);
                };

                if entity.kind.is_request() {
                    self.update_request_entity(ui, state, theme, &mut actions)
                } else if entity.kind.is_folder() {
                    self.update_folder_entity(ui, state, theme, &mut actions)
                } else if entity.kind.is_websocket() {
                    self.update_websocket_entity(ui, state, theme, &mut actions)
                };

                state.push_actions(actions);
            });
    }

    /// Wrapper for Request Entity
    fn update_folder_entity(
        &self,
        ui: &mut Ui,
        state: &mut FrapiState,
        theme: &FrapiTheme,
        actions: &mut Vec<FrapiAction>,
    ) {
        let (_, entity) = match state.data_mut().client_mut().get_selected_entity_mut() {
            Some(val) => val,
            None => return,
        };

        let folder_entity = match entity.kind.folder_draft_mut() {
            Some(val) => val,
            None => return,
        };

        ui.add_space(20.);
        ui.add(build_header_label("Description".into(), theme));

        setup_description_text_edit(ui, theme);

        if ui
            .add_sized(
                vec2(ui.available_width(), 300.),
                build_textedit_multiline(&mut folder_entity.description, theme),
            )
            .changed()
            && !actions.contains(&FrapiAction::SelectedAsChanged)
        {
            actions.push(FrapiAction::SelectedAsChanged);
        }
    }

    /// Wrapper for Request Entity
    fn update_request_entity(
        &self,
        ui: &mut Ui,
        state: &mut FrapiState,
        theme: &mut FrapiTheme,
        actions: &mut Vec<FrapiAction>,
    ) {
        // Currently active settings tab
        let currently_selected_settings =
            state.data().client().get_selected_entity_settings().clone();

        // Currently active request Body tab
        let currently_selected_settings_body = state
            .data()
            .client()
            .get_selected_entity_settings_body()
            .clone();

        let (_, entity) = match state.data_mut().client_mut().get_selected_entity_mut() {
            Some(val) => val,
            None => return,
        };

        let entity_is_busy = entity.is_busy();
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

            if ui
                .add_sized(vec2(46., 40.), build_play_button(theme, entity_is_busy))
                .clicked()
            {
                if entity_is_busy {
                    actions.push(FrapiAction::StopSelectedClient);
                } else {
                    actions.push(FrapiAction::StartSelectedClient);
                    actions.push(FrapiAction::ThrowDebug((
                        DebugLevel::Info,
                        DebugMessage::new(
                            format!(
                                "-> {}: {}",
                                request_entity.method.to_string().to_uppercase(),
                                request_entity.url
                            )
                            .as_str(),
                        ),
                    )));
                };
            }
        });

        ui.add_space(10.);

        // Draw Settings Selection and receiving new selection
        let new_entity_settings =
            draw_request_settings_selector(&currently_selected_settings, ui, theme);

        ui.add_space(10.);

        match &currently_selected_settings {
            SelectedRequestEntitySettings::Authentication => {
                draw_authentication_settings(request_entity, ui, theme, actions)
            }
            SelectedRequestEntitySettings::Headers => {
                draw_request_header_settings(request_entity, ui, theme, actions)
            }
            SelectedRequestEntitySettings::Body => draw_body_settings(
                request_entity,
                currently_selected_settings_body,
                ui,
                theme,
                actions,
            ),
            SelectedRequestEntitySettings::Settings => {
                draw_request_settings(request_entity, ui, theme, actions)
            }
        }

        if let Some(new_entity_settings) = new_entity_settings {
            state.action_switch_request_settings(new_entity_settings);
        };
    }

    fn update_websocket_entity(
        &self,
        ui: &mut Ui,
        state: &mut FrapiState,
        theme: &mut FrapiTheme,
        actions: &mut Vec<FrapiAction>,
    ) {
        // Currently active settings tab
        let currently_selected_settings =
            state.data().client().get_selected_entity_settings().clone();

        let selected_ws_message_idx = state
            .data()
            .client()
            .get_selected_entity_ws_message_idx()
            .clone();

        let (_, entity) = match state.data_mut().client_mut().get_selected_entity_mut() {
            Some(val) => val,
            None => return,
        };

        let entity_is_busy = entity.is_busy();

        let ws_entity = match entity.kind.websocket_draft_mut() {
            Some(val) => val,
            None => return,
        };

        ui.add_space(20.);
        // Draw URL and Play button
        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            setup_url_text_edit(ui, theme);

            if ui
                .add_sized(
                    vec2(ui.available_width() - 46., 36.),
                    build_textedit(&mut ws_entity.url, theme, None),
                )
                .changed()
                && !actions.contains(&FrapiAction::SelectedAsChanged)
            {
                actions.push(FrapiAction::SelectedAsChanged);
            }

            if ui
                .add_sized(vec2(46., 40.), build_play_button(theme, entity_is_busy))
                .clicked()
            {
                if entity_is_busy {
                    actions.push(FrapiAction::StopSelectedClient);
                } else {
                    actions.push(FrapiAction::StartSelectedClient);
                    actions.push(FrapiAction::ThrowDebug((
                        DebugLevel::Info,
                        DebugMessage::new(format!("-> WS: {}", ws_entity.url).as_str()),
                    )));
                };
            }
        });

        // Draw Settings Selection and receiving new selection
        let new_entity_settings =
            draw_websocket_settings_selector(&currently_selected_settings, ui, theme);

        ui.add_space(10.);

        // Draw Content of selected settings
        match &currently_selected_settings {
            SelectedRequestEntitySettings::Authentication => {}
            SelectedRequestEntitySettings::Headers => {
                draw_websocket_header_settings(ws_entity, ui, theme, actions)
            }
            SelectedRequestEntitySettings::Body => draw_ws_body(
                ws_entity,
                selected_ws_message_idx,
                entity_is_busy,
                ui,
                theme,
                actions,
            ),
            SelectedRequestEntitySettings::Settings => {
                draw_websocket_settings(ws_entity, ui, theme, actions)
            }
        }

        if let Some(new_entity_settings) = new_entity_settings {
            state.action_switch_request_settings(new_entity_settings);
        };

        // Draw Message
    }
}
