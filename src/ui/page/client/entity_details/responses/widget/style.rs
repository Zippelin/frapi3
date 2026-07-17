//! Style setup for the responses panel.

use egui::{Color32, CornerRadius, Stroke, Ui, vec2};

use crate::ui::page::client::widget::setup_text_selection;
use crate::ui::theme::FrapiTheme;

/// Setup style for Request Selector
pub fn setup_response_body_selector(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill =
        theme.style().clone().color().panel().hover();
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().clone().color().text().secondary());

    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.active.weak_bg_fill =
        theme.style().clone().color().panel().hover();

    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());

    ui.style_mut().visuals.selection.bg_fill = theme.style().clone().color().accents().blue_bg();
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().clone().color().accents().blue());
}
/// Setup TextEdit for Json Body
pub fn setup_response_raw_text_style(ui: &mut Ui, theme: &FrapiTheme) {
    let _ = theme;
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);

    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(6);
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.expansion = 0.;

    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.selection.bg_fill = theme.style().color().panel().hover();
}

/// Setup TextEdit for Json Body
pub fn setup_body_textedit(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;

    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    setup_text_selection(ui, theme);
}
