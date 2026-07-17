//! The log panel on the right of the Client page: timestamped messages from the
//! workers, filterable by level.

use egui::{ScrollArea, Ui};

use crate::{
    state::{
        FrapiState,
        actions::{DebugLevel, FrapiAction},
    },
    ui::{
        page::client::entity_log::widget::{
            draw_error_frame, draw_info_frame, draw_logs_title, draw_success_frame,
            draw_warning_frame,
        },
        theme::FrapiTheme,
    },
};
mod widget;

pub struct EntityLog {}

impl EntityLog {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let mut actions = vec![];

        draw_logs_title(
            state.log_filter(),
            state.data().client().right_panel_is_visible(),
            ui,
            theme,
            &mut actions,
        );

        ui.add_space(10.);
        ScrollArea::vertical().show(ui, |ui| {
            for (i, (level, message)) in state.log().iter().enumerate() {
                if !state.log_if_filtered(level) {
                    continue;
                }
                let response = match level {
                    DebugLevel::Info => draw_info_frame(message, ui, theme),
                    DebugLevel::Success => draw_success_frame(message, ui, theme),
                    DebugLevel::Error => draw_error_frame(message, ui, theme),
                    DebugLevel::Warning => draw_warning_frame(message, ui, theme),
                };

                if response.inner.clicked() {
                    actions.push(FrapiAction::RemoveLog(i));
                }
                ui.add_space(5.);
            }
        });

        state.push_actions(actions);
    }
}
