//! Style setup for the log panel.

use egui::{Color32, CornerRadius, Stroke, Ui};

use crate::ui::theme::FrapiTheme;

/// Style the level filter chips.
pub fn setup_logs_title_filter_buttons(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
    ui.style_mut().visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());

    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
    ui.style_mut().visuals.widgets.hovered.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().border().strong());

    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(10);
    ui.style_mut().visuals.widgets.active.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.active.bg_stroke =
        Stroke::new(1., theme.style().color().border().strong());
}

/// Style the "Clear" button in the log header.
pub fn setup_logs_title_clear_button(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.hovered.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().accents().red_bg();
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().accents().red());
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().accents().red_bg();
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().accents().red());
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
}

/// Style the panel show/hide chevron.
pub fn setup_toggle_panel_button(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.hovered.bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
}
