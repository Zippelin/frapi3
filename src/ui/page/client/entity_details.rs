//! Details of the selected entity: its settings (URL, auth, headers, body) above
//! the list of responses it has received.

use egui::Ui;

use crate::{
    state::FrapiState,
    ui::{
        page::client::entity_details::{
            responses::EntityDetailsResponses, settings::EntityDetailsSettings,
        },
        theme::FrapiTheme,
    },
};
pub(crate) mod responses;
mod settings;
mod widget;

pub struct EntityDetails {
    settings_panel: EntityDetailsSettings,
    responses_panel: EntityDetailsResponses,
}

impl EntityDetails {
    pub fn new() -> Self {
        Self {
            settings_panel: EntityDetailsSettings::new(),
            responses_panel: EntityDetailsResponses::new(),
        }
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &mut FrapiTheme) {
        if state.data().client().selected_is_folder() {
            self.settings_panel.update(ui, state, theme);
        } else if state.data().client().selected_is_request() {
            self.settings_panel.update(ui, state, theme);
            self.responses_panel.update(ui, state, theme);
        } else if state.data().client().selected_is_websocket() {
            self.settings_panel.update(ui, state, theme);
            self.responses_panel.update(ui, state, theme);
        }
    }
}
