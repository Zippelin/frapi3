//! The request/websocket settings panel: breadcrumbs, name, method + URL bar,
//! and the Auth / Headers / Body / Settings tabs below.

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
    i18n::t,
    state::{FrapiState, actions::FrapiAction},
    ui::{
        highlight,
        page::client::entity_details::settings::widget::{
            builder::build_parents_chain, draw_breadcrumbs, draw_entity_name, draw_method_combobox,
            style::setup_url_text_edit,
        },
        placeholder_input,
        theme::FrapiTheme,
    },
};
mod widget;

pub struct EntityDetailsSettings {}

impl EntityDetailsSettings {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &mut FrapiTheme) {
        // If Entity is Folder we cant resize.
        let is_resizable = state.data().client().selected_is_request()
            || state.data().client().selected_is_websocket();

        // Half-rate split: the settings panel absorbs only *half* of any change in
        // the window height (the response list below takes the rest), so it grows
        // and shrinks at half the window's rate. We compute the height ourselves
        // and feed it via `default_size`, clearing egui's remembered panel size so
        // that value is actually used; a separator drag is read back afterwards.
        let panel_id = egui::Id::new("entity-details-settings");
        let size_id = egui::Id::new("entity-details-settings-size");
        let prev_total_id = egui::Id::new("entity-details-settings-prev-total");
        let total = ui.available_height();
        let min = 300.0_f32.min(total * 0.9);
        let max = (total - 100.0).max(min);

        let stored_size = ui
            .ctx()
            .data_mut(|d| d.get_temp::<f32>(size_id))
            .unwrap_or(total * 0.5);
        let prev_total = ui
            .ctx()
            .data_mut(|d| d.get_temp::<f32>(prev_total_id))
            .unwrap_or(total);

        // Panel grows/shrinks at a quarter of the window's rate — i.e. half as
        // fast as a plain proportional (keep-the-fraction) split would.
        let desired = if is_resizable {
            (stored_size + 0.25 * (total - prev_total)).clamp(min, max)
        } else {
            (total / 2.).clamp(min, max)
        };

        if is_resizable {
            // Drop egui's stored size so `default_size` (our computed height) wins.
            ui.ctx()
                .data_mut(|d| d.remove::<egui::containers::panel::PanelState>(panel_id));
        }

        Panel::top(panel_id)
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin::same(10)),
            )
            .show_separator_line(true)
            .resizable(is_resizable)
            .default_size(desired)
            .min_size(min)
            .max_size(max)
            .show_inside(ui, |ui| {
                // Setting all available height so we can drag splitter even when no content.
                ui.set_min_height(ui.available_height());

                let selected_entity_id = match state.data().client().selected_entity_key() {
                    Some(val) => *val,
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

        // Read the panel height after showing (reflects any separator drag) and
        // store it, with the current total, as the anchor for the next frame. If
        // the read fails, fall back to `desired` so the height never collapses.
        if is_resizable {
            let actual = ui
                .ctx()
                .data_mut(|d| d.get_persisted::<egui::containers::panel::PanelState>(panel_id))
                .map(|s| s.rect.height())
                .unwrap_or(desired);
            ui.ctx().data_mut(|d| {
                d.insert_temp(size_id, actual);
                d.insert_temp(prev_total_id, total);
            });
        }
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
        ui.add(build_header_label(t("rs.description"), theme));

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

            // Square the field's bottom corners while its completion popup is
            // open, so field + popup read as one shape (border kept). Scoped so
            // the style tweak doesn't leak onto the play button beside it.
            let url_id = egui::Id::new("request-url-field");
            let url_glued = placeholder_input::popup_is_open(ui, url_id);
            let url_resp = ui
                .scope(|ui| {
                    setup_url_text_edit(ui, theme, url_glued);
                    let mut url_lay =
                        highlight::placeholder_layouter(theme, highlight::jb_mono(theme, 12.));
                    ui.add_sized(
                        vec2(ui.available_width() - 46., 36.),
                        build_textedit(&mut request_entity.url, theme, Some(&t("hint.url")))
                            .id(url_id)
                            .layouter(&mut url_lay),
                    )
                })
                .inner;
            let url_edited =
                placeholder_input::autocomplete(ui, &url_resp, &mut request_entity.url, theme);
            if (url_resp.changed() || url_edited)
                && !actions.contains(&FrapiAction::SelectedAsChanged)
            {
                actions.push(FrapiAction::SelectedAsChanged);
            }

            let play_clicked = ui
                .add_sized(vec2(46., 40.), build_play_button(theme, entity_is_busy))
                .clicked();
            // Enter in the address field fires the request too — unless a
            // completion popup ate the key to accept a suggestion (in which case
            // `key_pressed` is false, since `suggest::consume_navigation` took it).
            let url_submitted =
                url_resp.lost_focus() && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter));
            if play_clicked || url_submitted {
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

        let selected_ws_message_idx = *state.data().client().get_selected_entity_ws_message_idx();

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
            let ws_url_id = egui::Id::new("ws-url-field");
            let ws_url_glued = placeholder_input::popup_is_open(ui, ws_url_id);
            let ws_url_resp = ui
                .scope(|ui| {
                    setup_url_text_edit(ui, theme, ws_url_glued);
                    let mut ws_url_lay =
                        highlight::placeholder_layouter(theme, highlight::jb_mono(theme, 12.));
                    ui.add_sized(
                        vec2(ui.available_width() - 46., 36.),
                        build_textedit(&mut ws_entity.url, theme, Some(&t("hint.url")))
                            .id(ws_url_id)
                            .layouter(&mut ws_url_lay),
                    )
                })
                .inner;
            let ws_url_edited =
                placeholder_input::autocomplete(ui, &ws_url_resp, &mut ws_entity.url, theme);
            if (ws_url_resp.changed() || ws_url_edited)
                && !actions.contains(&FrapiAction::SelectedAsChanged)
            {
                actions.push(FrapiAction::SelectedAsChanged);
            }

            let play_clicked = ui
                .add_sized(vec2(46., 40.), build_play_button(theme, entity_is_busy))
                .clicked();
            // Enter in the address field connects too (see the HTTP note above).
            let url_submitted = ws_url_resp.lost_focus()
                && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter));
            if play_clicked || url_submitted {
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
