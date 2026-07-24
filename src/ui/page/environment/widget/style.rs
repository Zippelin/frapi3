//! Style setup for the Environment page. Mirrors the request-list item/search
//! styles and the request header-grid input/delete styles.

use egui::{Color32, CornerRadius, Stroke, Ui};

use crate::ui::page::client::widget::{for_interactive_states, setup_text_selection};
use crate::ui::theme::FrapiTheme;

/// Style the search box: rounded, borderless, blue selection (copy of the
/// request list's `setup_textedit_search_style`).
pub fn setup_search_style(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
    for_interactive_states(ui, |w| {
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = CornerRadius::same(6);
    });
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
}

/// Strip egui's default button chrome so a container row paints its own
/// background (the hover/selection frame is drawn by hand). Mirrors the request
/// list's `setup_button_style`.
pub fn setup_item_button(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
}

/// Style the container-name and table-cell inputs: square (grid cells), no
/// border, readable text selection. The elevated cell fill plus 1px grid gaps
/// produce the table borders.
pub fn setup_inputs(ui: &mut Ui, theme: &FrapiTheme) {
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::ZERO;
        w.bg_stroke = Stroke::NONE;
    });
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    setup_text_selection(ui, theme);
}

/// Rounded variant of [`setup_inputs`] for the standalone name field.
pub fn setup_name_input(ui: &mut Ui, theme: &FrapiTheme) {
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::same(6);
        w.bg_stroke = Stroke::NONE;
    });
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    setup_text_selection(ui, theme);
}

/// Style the blue "+" add button: transparent, filling faintly on hover.
pub fn setup_add_button(ui: &mut Ui, theme: &FrapiTheme) {
    let hover = theme.style().color().panel().overlay();
    for_interactive_states(ui, |w| {
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = CornerRadius::same(6);
        w.expansion = 0.;
    });
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = hover;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = hover;
}

/// Style the table row's "x" delete button: elevated fill, red text on hover.
/// Mirrors the request header grid's `setup_headers_delete`.
pub fn setup_row_delete(ui: &mut Ui, theme: &FrapiTheme) {
    let elevated = theme.style().color().panel().elevated();
    for_interactive_states(ui, |w| {
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = CornerRadius::ZERO;
        w.expansion = 0.;
    });
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = elevated;
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = elevated;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().accents().red());
    ui.style_mut().visuals.widgets.active.weak_bg_fill = elevated;
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().accents().red());
}
