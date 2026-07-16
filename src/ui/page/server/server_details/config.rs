//! The server config panel — the fixed-height header above the Rules/Responses
//! tabs (name, port, bind toggle, enable/disable, WebSocket clients).

use egui::{Panel, Ui};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

use crate::ui::page::server::server_details::widget::builder::build_section_frame;

mod widget;

/// Fixed height of the config header — identical for HTTP and WebSocket so the
/// tab panel below lines up between the two kinds.
const HEADER_HEIGHT: f32 = 224.;

pub struct ServerConfigPanel {}

impl ServerConfigPanel {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let Some((kind, id)) = state.data().server().selected() else {
            return;
        };

        Panel::top("server-details-header")
            .frame(build_section_frame(theme))
            .resizable(false)
            .min_size(HEADER_HEIGHT)
            .max_size(HEADER_HEIGHT)
            .default_size(HEADER_HEIGHT)
            .show_inside(ui, |ui| {
                let mut actions = vec![];
                if let Some(entity) = state.data_mut().server_mut().list_mut(kind).get_mut(id) {
                    entity.begin_edit();
                    widget::draw_config_header(ui, entity, id, kind, theme, &mut actions);
                }
                state.push_actions(actions);
            });
    }
}
