//! The Rules panel — the Rules tab body for the selected server (URL routes for
//! HTTP, body conditions for WebSocket).

use egui::Ui;

use crate::{state::FrapiState, ui::theme::FrapiTheme};

mod widget;

pub struct ServerRulesPanel {}

impl ServerRulesPanel {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let Some((kind, id)) = state.data().server().selected() else {
            return;
        };
        let mut actions = vec![];
        if let Some(entity) = state.data_mut().server_mut().list_mut(kind).get_mut(id) {
            entity.begin_edit();
            if let Some(data) = entity.editable_mut().draft_mut() {
                widget::draw_rules(ui, data, id, kind, theme, &mut actions);
            }
        }
        state.push_actions(actions);
    }
}
