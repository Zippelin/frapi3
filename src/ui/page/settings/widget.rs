//! Drawing for the settings page: the "Options" card with the Export / Import
//! two-column grid, plus the rfd-backed file handlers its buttons trigger.

use egui::{CornerRadius, Frame, Margin, Stroke, Ui, vec2};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

pub(crate) mod builder;
pub(crate) mod style;

use builder::{build_ghost_button, build_row_title, build_section_title, build_subsection_label};
use style::setup_buttons_style;

/// The single "Options" card: a title, an "Export / Import" sub-heading and a
/// two-column grid (row labels | buttons).
pub(crate) fn draw_card(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(22))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            setup_buttons_style(ui, theme);

            ui.add(build_section_title("Options", theme));
            ui.add_space(18.);

            // Sub-section label on its own line; the two-column block sits below.
            ui.add(build_subsection_label("Export / Import", theme));
            ui.add_space(12.);

            // Indent the rows under the sub-section label.
            ui.horizontal(|ui| {
                ui.add_space(16.);
                egui::Grid::new("settings-options-grid")
                    .num_columns(2)
                    .spacing(vec2(24., 16.))
                    .min_col_width(160.)
                    .show(ui, |ui| {
                        // Requests row.
                        ui.add(build_row_title("Requests", theme));
                        ui.horizontal(|ui| {
                            if ui.add(build_ghost_button("Export", theme)).clicked() {
                                export_requests(state);
                            }
                            ui.add_space(8.);
                            if ui.add(build_ghost_button("Import", theme)).clicked() {
                                import_requests(state);
                            }
                        });
                        ui.end_row();

                        // Servers row.
                        ui.add(build_row_title("Servers", theme));
                        ui.horizontal(|ui| {
                            if ui.add(build_ghost_button("Export", theme)).clicked() {
                                export_servers(state);
                            }
                            ui.add_space(8.);
                            if ui.add(build_ghost_button("Import", theme)).clicked() {
                                import_servers(state);
                            }
                        });
                        ui.end_row();
                    });
            });
        });
}

// --- rfd-backed export / import handlers -------------------------------------

fn export_requests(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name("clients_export.json")
        .add_filter("JSON", &["json"])
        .save_file()
    {
        state.export_clients_file(path);
    }
}

fn import_requests(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    {
        state.begin_import_clients(path);
    }
}

fn export_servers(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name("servers_export.json")
        .add_filter("JSON", &["json"])
        .save_file()
    {
        state.export_servers_file(path);
    }
}

fn import_servers(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    {
        state.begin_import_servers(path);
    }
}
