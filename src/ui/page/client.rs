//! The Client page: the request list on the left, the details of the selected
//! entity in the middle, and the collapsible log panel on the right.

use egui::{CentralPanel, Panel, Ui, vec2};

use crate::{
    state::FrapiState,
    ui::{
        page::client::{
            entity_details::EntityDetails,
            entity_list::EntityList,
            entity_log::EntityLog,
            widget::{
                builder::build_right_panel_toggle_button, invisible_spacer,
                panel_center_frame_surface, panel_frame_surface,
            },
        },
        theme::FrapiTheme,
    },
};

mod entity_details;
mod entity_list;
pub mod entity_log;
pub mod widget;

pub struct ClientPage {
    entity_list: EntityList,
    entity_details: EntityDetails,
    entity_log: EntityLog,
}

impl Default for ClientPage {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientPage {
    pub fn new() -> Self {
        Self {
            entity_list: EntityList::new(),
            entity_details: EntityDetails::new(),
            entity_log: EntityLog::new(),
        }
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &mut FrapiTheme) {
        Panel::left("entity-list")
            .frame(panel_frame_surface(theme))
            .min_size(200.)
            .default_size(200.)
            .max_size(ui.content_rect().size().x / 2.)
            .show_inside(ui, |ui| {
                invisible_spacer(ui);
                self.entity_list.update(ui, state, theme);
            });

        if state.data().client().right_panel_is_visible() {
            Panel::right("entity-log")
                .frame(panel_frame_surface(theme))
                .min_size(250.)
                .default_size(250.)
                .max_size(ui.content_rect().size().x / 2.)
                .show_inside(ui, |ui| {
                    invisible_spacer(ui);
                    self.entity_log.update(ui, state, theme);
                });
        } else {
            Panel::right("entity-log")
                .frame(panel_frame_surface(theme))
                .min_size(20.)
                .default_size(20.)
                .resizable(false)
                .show_inside(ui, |ui| {
                    if ui
                        .add_sized(
                            vec2(20., 20.),
                            build_right_panel_toggle_button(
                                state.data().client().right_panel_is_visible(),
                                theme,
                            ),
                        )
                        .clicked()
                    {
                        state.action_toggle_right_panel();
                    }
                });
        }

        CentralPanel::default()
            .frame(panel_center_frame_surface(theme))
            .show_inside(ui, |ui| {
                invisible_spacer(ui);
                self.entity_details.update(ui, state, theme);
            });
    }
}
