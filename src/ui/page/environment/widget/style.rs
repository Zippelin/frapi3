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

/// Rounded, borderless input styling for the standalone container-name field.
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

