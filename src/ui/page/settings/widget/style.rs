//! Style setup for the settings widgets. Mirrors the client's `widget/style.rs`.

use egui::{Color32, CornerRadius, Stroke, Ui};

use crate::ui::theme::FrapiTheme;

/// Bordered ghost buttons: transparent at rest, overlay fill + blue border on
/// hover, and a stronger fill when pressed.
pub(crate) fn setup_buttons_style(ui: &mut Ui, theme: &FrapiTheme) {
    let overlay = theme.style().color().panel().overlay();
    let hover = theme.style().color().panel().hover();
    let border = theme.style().color().border().default();
    let blue = theme.style().color().accents().blue();

    let visuals = &mut ui.style_mut().visuals.widgets;

    visuals.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.inactive.bg_stroke = Stroke::new(1., border);
    visuals.inactive.corner_radius = CornerRadius::same(6);

    visuals.hovered.weak_bg_fill = overlay;
    visuals.hovered.bg_fill = overlay;
    visuals.hovered.bg_stroke = Stroke::new(1., blue);
    visuals.hovered.corner_radius = CornerRadius::same(6);
    visuals.hovered.expansion = 0.;

    visuals.active.weak_bg_fill = hover;
    visuals.active.bg_fill = hover;
    visuals.active.bg_stroke = Stroke::new(1., blue);
    visuals.active.corner_radius = CornerRadius::same(6);
    visuals.active.expansion = 0.;
}
