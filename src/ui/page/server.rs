//! The Server page: the two server lists (HTTP and WebSocket) on the left, the
//! selected server's configuration and rules on the right.

use egui::{CentralPanel, Frame, Margin, Panel, Ui, vec2};

use crate::{
    state::{FrapiState, server::entity::ServerKind},
    ui::{
        page::client::{
            entity_log::EntityLog,
            widget::{builder::build_right_panel_toggle_button, invisible_spacer},
        },
        theme::FrapiTheme,
    },
};

mod server_details;
mod server_list;

use server_details::ServerDetails;

pub struct ServerPage {
    entity_log: EntityLog,
    details: ServerDetails,
}

impl Default for ServerPage {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerPage {
    pub fn new() -> Self {
        Self {
            entity_log: EntityLog::new(),
            details: ServerDetails::new(),
        }
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        // Left: server lists — HTTP on top, WebSocket below, both resizable.
        Panel::left("server-list-panel")
            .frame(panel_frame_surface(theme))
            .min_size(240.)
            .default_size(300.)
            .max_size(ui.content_rect().size().x / 2.)
            .show_inside(ui, |ui| {
                let half = ui.available_height() / 2.;
                let max_top = (ui.available_height() - 140.).max(140.);

                Panel::top("server-list-http")
                    .frame(section_frame_bottom())
                    .resizable(true)
                    .show_separator_line(true)
                    .min_size(140.)
                    .default_size(half)
                    .max_size(max_top)
                    .show_inside(ui, |ui| {
                        server_list::draw(ui, state, theme, ServerKind::Http);
                    });

                CentralPanel::default()
                    .frame(section_frame_top())
                    .show_inside(ui, |ui| {
                        server_list::draw(ui, state, theme, ServerKind::Websocket);
                    });
            });

        // Right: shared log panel (collapsible), mirroring the client page.
        if state.data().client().right_panel_is_visible() {
            Panel::right("server-log")
                .frame(panel_frame_surface(theme))
                .min_size(250.)
                .default_size(250.)
                .max_size(ui.content_rect().size().x / 2.)
                .show_inside(ui, |ui| {
                    invisible_spacer(ui);
                    self.entity_log.update(ui, state, theme);
                });
        } else {
            Panel::right("server-log")
                .frame(panel_frame_surface(theme))
                .min_size(20.)
                .default_size(20.)
                .resizable(false)
                .show_inside(ui, |ui| {
                    if ui
                        .add_sized(
                            vec2(20., 20.),
                            build_right_panel_toggle_button(false, theme),
                        )
                        .clicked()
                    {
                        state.action_toggle_right_panel();
                    }
                });
        }

        // Center: server details (config header + tabs).
        CentralPanel::default()
            .frame(panel_center_frame_surface(theme))
            .show_inside(ui, |ui| {
                self.details.update(ui, state, theme);
            });
    }
}

/// Frame for the Server page's side panel.
fn panel_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .inner_margin(Margin::same(10))
}

/// Frame for the Server page's center panel.
fn panel_center_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new().fill(theme.style().color().panel().elevated())
}

/// Frame for the lower list section (WebSocket servers).
fn section_frame_bottom() -> Frame {
    Frame::new().inner_margin(Margin {
        left: 0,
        right: 0,
        top: 0,
        bottom: 8,
    })
}

/// Frame for the upper list section (HTTP servers).
fn section_frame_top() -> Frame {
    Frame::new().inner_margin(Margin {
        left: 0,
        right: 0,
        top: 8,
        bottom: 0,
    })
}
