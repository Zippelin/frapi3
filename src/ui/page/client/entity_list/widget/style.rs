use egui::{Color32, Stroke, Ui, vec2};

pub fn setup_fold_buttons(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
}

pub fn setup_button_style(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
}
