use egui::{Color32, CornerRadius, Stroke, Ui, vec2};

use crate::ui::theme::FrapiTheme;

pub fn setup_fold_buttons(ui: &mut Ui) {
    // Full button reset first, so a folder header renders identically no matter
    // what style the preceding widget left behind. Without this, the very first
    // folder in an otherwise-empty tree keeps egui's default gray button fill
    // (there's no preceding request to reset `inactive.weak_bg_fill`), while
    // later folders — drawn after a request that already reset it — look right.
    setup_button_style(ui);
    ui.style_mut().visuals.widgets.hovered.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
}

pub fn setup_button_style(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
}

pub fn setup_textedit_search_style(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(6);
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
}

/// Setup header delete button
pub fn setup_request_add_style(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = theme.style().color().panel().surface();
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());

    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

/// Setup header delete button
pub fn setup_request_add_popup_style(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().selection();
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());

    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().panel().selection();
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
}
