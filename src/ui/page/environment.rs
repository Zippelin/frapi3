//! The Environment page: the container list on the left, the selected
//! container's name and key/value table in the center.
//!
//! Mirrors the Client page's master/detail composition (a `Panel::left` list
//! plus a `CentralPanel` editor) and reuses its panel frames, so it sits inside
//! the app's existing visual language rather than introducing a new one.

use egui::{CentralPanel, Frame, Margin, Panel, Ui};

use crate::{
    state::FrapiState,
    ui::{
        page::client::widget::{invisible_spacer, panel_frame_surface},
        theme::FrapiTheme,
    },
};

pub(crate) mod widget;

/// Left container-list width, matching the Client page's request list.
const LIST_MIN_WIDTH: f32 = 220.;

pub struct EnvironmentPage {}

impl Default for EnvironmentPage {
    fn default() -> Self {
        Self::new()
    }
}

impl EnvironmentPage {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        Panel::left("env-container-list")
            .frame(panel_frame_surface(theme))
            .min_size(LIST_MIN_WIDTH)
            .default_size(LIST_MIN_WIDTH)
            .max_size(ui.content_rect().size().x / 2.)
            .show_inside(ui, |ui| {
                invisible_spacer(ui);
                widget::draw_container_list(ui, state, theme);
            });

        // Center editor: elevated fill with a comfortable inner margin so the
        // name field and table don't butt against the panel edges.
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme.style().color().panel().elevated())
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show_inside(ui, |ui| {
                widget::draw_editor(ui, state, theme);
            });
    }
}
