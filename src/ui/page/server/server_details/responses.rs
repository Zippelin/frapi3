//! The Responses panel — the Responses tab body for the selected server
//! (dataset list + the selected dataset's editor).

use egui::Ui;

use crate::{state::FrapiState, ui::theme::FrapiTheme};

mod widget;

pub struct ServerResponsesPanel {}

impl ServerResponsesPanel {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let Some((kind, id)) = state.data().server().selected() else {
            return;
        };
        let selected_idx = state.data().server().selected_response_idx();
        let can_paste = state.has_dataset_clipboard();
        let mut actions = vec![];
        if let Some(entity) = state.data_mut().server_mut().list_mut(kind).get_mut(id) {
            entity.begin_edit();
            if let Some(data) = entity.editable_mut().draft_mut() {
                widget::draw_responses(
                    ui,
                    data,
                    id,
                    selected_idx,
                    kind,
                    can_paste,
                    theme,
                    &mut actions,
                );
            }
        }
        state.push_actions(actions);
    }
}
