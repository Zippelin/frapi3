//! Drawing for the settings page: the "Options" card with the Export / Import
//! two-column grid, plus the rfd-backed file handlers its buttons trigger.

use egui::{ComboBox, CornerRadius, FontFamily, FontId, Frame, Margin, RichText, Stroke, Ui, vec2};

use crate::{
    i18n::{SelectedLocale, t},
    state::FrapiState,
    ui::{
        dropdown::{dropdown_popup_style, setup_dropdown_button},
        theme::FrapiTheme,
    },
};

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

            ui.add(build_section_title(&t("settings.options"), theme));
            ui.add_space(18.);

            // General: the language selector.
            ui.add(build_subsection_label(&t("settings.general"), theme));
            ui.add_space(12.);
            settings_rows(ui, "settings-general-grid", |ui| {
                ui.add(build_row_title(&t("settings.language"), theme));
                draw_language_combo(ui, state, theme);
                ui.end_row();

                // Reveal the folder holding settings.json in the OS file manager.
                ui.add(build_row_title(&t("settings.config_folder"), theme));
                if ui
                    .add(build_ghost_button(&t("settings.open_folder"), theme))
                    .clicked()
                {
                    state.open_config_dir();
                }
                ui.end_row();
            });
            ui.add_space(22.);

            // Sub-section label on its own line; the two-column block sits below.
            ui.add(build_subsection_label(&t("settings.export_import"), theme));
            ui.add_space(12.);

            settings_rows(ui, "settings-options-grid", |ui| {
                // Requests row.
                ui.add(build_row_title(&t("common.requests"), theme));
                ui.horizontal(|ui| {
                    if ui
                        .add(build_ghost_button(&t("common.export"), theme))
                        .clicked()
                    {
                        export_requests(state);
                    }
                    ui.add_space(8.);
                    if ui
                        .add(build_ghost_button(&t("common.import"), theme))
                        .clicked()
                    {
                        import_requests(state);
                    }
                });
                ui.end_row();

                // Servers row.
                ui.add(build_row_title(&t("common.servers"), theme));
                ui.horizontal(|ui| {
                    if ui
                        .add(build_ghost_button(&t("common.export"), theme))
                        .clicked()
                    {
                        export_servers(state);
                    }
                    ui.add_space(8.);
                    if ui
                        .add(build_ghost_button(&t("common.import"), theme))
                        .clicked()
                    {
                        import_servers(state);
                    }
                });
                ui.end_row();

                // Postman row: import only — we read a Postman collection export
                // and convert it; we don't write that format back out.
                ui.add(build_row_title(&t("settings.postman"), theme));
                ui.horizontal(|ui| {
                    if ui
                        .add(build_ghost_button(&t("common.import"), theme))
                        .clicked()
                    {
                        import_postman(state);
                    }
                });
                ui.end_row();
            });
        });
}

/// Left indent of a section's rows, under its sub-heading.
const ROW_INDENT: f32 = 16.;
/// Width of the label column; every section reserves the same, so the controls
/// line up down the page.
const LABEL_COL_WIDTH: f32 = 160.;
/// Gap between the label and control columns.
const COL_GAP: f32 = 24.;
/// Gap between rows.
const ROW_GAP: f32 = 16.;

/// Lay out one settings section's rows: label in column 1, control in column 2.
///
/// Every section goes through here, so the indent and column widths are
/// identical across sections — building a row by hand would drift out of
/// alignment with the rest.
///
/// # Arguments
/// * `id` - unique per section (grids track their column widths by id).
/// * `add_rows` - emits `label, control, ui.end_row()` per row.
fn settings_rows(ui: &mut Ui, id: &str, add_rows: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(ROW_INDENT);
        egui::Grid::new(id)
            .num_columns(2)
            .spacing(vec2(COL_GAP, ROW_GAP))
            .min_col_width(LABEL_COL_WIDTH)
            .show(ui, add_rows);
    });
}

/// Language dropdown. Styled through the shared `ui::dropdown` helpers so it
/// matches every other dropdown in the app. Isolated in `ui.scope` so the
/// combo's style tweaks don't leak into the buttons drawn afterwards.
fn draw_language_combo(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    ui.scope(|ui| {
        // Match the padding/height the other dropdowns use; the shared style
        // helper deliberately leaves sizing to the call site.
        ui.style_mut().spacing.button_padding = vec2(6., 6.);
        ui.style_mut().spacing.interact_size.y = 30.;
        setup_dropdown_button(ui, theme);
        let current = state.selected_locale;
        ComboBox::from_id_salt("settings-language")
            .selected_text(
                RichText::new(current.display_name())
                    .color(theme.style().color().text().primary())
                    .font(FontId::new(
                        13.,
                        FontFamily::Name(theme.style().font().dm_sans_regular().into()),
                    )),
            )
            .width(200.)
            .popup_style(dropdown_popup_style(theme))
            .show_ui(ui, |ui| {
                for locale in SelectedLocale::ALL {
                    if ui
                        .selectable_label(current == locale, locale.display_name())
                        .clicked()
                        && current != locale
                    {
                        state.action_set_locale(locale);
                    }
                }
            });
    });
}

// --- rfd-backed export / import handlers -------------------------------------

/// Ask for a path and write the client tree to it.
fn export_requests(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name("clients_export.json")
        .add_filter("JSON", &["json"])
        .save_file()
    {
        state.export_clients_file(path);
    }
}

/// Ask for a file and parse it, which opens the merge-strategy dialog.
fn import_requests(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    {
        state.begin_import_clients(path);
    }
}

/// Ask for a Postman collection file and import it into a new dated folder
/// (no merge-strategy prompt — see [`FrapiState::import_postman_collection`]).
fn import_postman(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    {
        state.import_postman_collection(path);
    }
}

/// Ask for a path and write the mock servers to it.
fn export_servers(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name("servers_export.json")
        .add_filter("JSON", &["json"])
        .save_file()
    {
        state.export_servers_file(path);
    }
}

/// Ask for a file and parse it, which opens the merge-strategy dialog.
fn import_servers(state: &mut FrapiState) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    {
        state.begin_import_servers(path);
    }
}
