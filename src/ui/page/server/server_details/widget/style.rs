//! Shared style setup for the server-details widgets — flatten egui's default
//! button/input/dropdown visuals so the custom fills read cleanly. Mirrors the
//! client's `widget/style.rs`.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, Ui, style::StyleModifier, vec2};

use crate::ui::theme::FrapiTheme;

/// Style the ComboBox button (rounded, overlay fill, bordered).
pub(crate) fn setup_dropdown(ui: &mut Ui, theme: &FrapiTheme) {
    let overlay = theme.style().color().panel().overlay();
    let border = theme.style().color().border().default();

    ui.style_mut().spacing.button_padding = vec2(6., 6.);
    // Match the 30px input fields so the combo aligns with them on the same row.
    ui.style_mut().spacing.interact_size.y = 30.;

    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.corner_radius = CornerRadius::same(6);
    widgets.inactive.weak_bg_fill = overlay;
    widgets.inactive.bg_stroke = Stroke::new(1., border);

    widgets.hovered.corner_radius = CornerRadius::same(6);
    widgets.hovered.weak_bg_fill = overlay;
    widgets.hovered.bg_stroke = Stroke::new(1., border);

    widgets.active.corner_radius = CornerRadius::same(6);
    widgets.active.weak_bg_fill = overlay;
    widgets.active.bg_fill = overlay;
    widgets.active.bg_stroke = Stroke::new(1., border);

    widgets.open.corner_radius = CornerRadius::same(6);
    widgets.open.weak_bg_fill = overlay;
    widgets.open.bg_stroke = Stroke::new(1., theme.style().color().accents().blue());
}

/// Style the ComboBox popup (font, background, hover).
pub(crate) fn setup_dropdown_popup(theme: &FrapiTheme) -> StyleModifier {
    let font_family = FontFamily::Name(theme.style().font().jb_mono_regular().into());
    let bg_color = theme.style().color().panel().overlay();
    let hover_color = theme.style().color().panel().elevated();
    StyleModifier::new(move |style| {
        style.override_font_id = Some(FontId::new(11., font_family.clone()));
        style.visuals.window_fill = bg_color;
        style.visuals.widgets.hovered.bg_fill = hover_color;
        style.visuals.widgets.hovered.weak_bg_fill = hover_color;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    })
}

/// Borderless text inputs with a blue selection stroke.
pub(crate) fn setup_inputs(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

/// Transparent square "+"/"x" buttons: centered glyph, overlay hover fill.
pub(crate) fn setup_add_button(ui: &mut Ui, theme: &FrapiTheme) {
    let hover_fill = theme.style().color().panel().overlay();
    // Zero padding so the glyph is centered in the forced-size box.
    ui.style_mut().spacing.button_padding = vec2(0., 0.);
    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.inactive.bg_stroke = Stroke::NONE;
    visuals.hovered.weak_bg_fill = hover_fill;
    visuals.hovered.bg_stroke = Stroke::NONE;
    visuals.hovered.expansion = 0.;
    visuals.active.weak_bg_fill = hover_fill;
    visuals.active.expansion = 0.;
}

/// Style for the transparent underline tabs (mirrors the request tab selector).
pub(crate) fn setup_tab_selector(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.selection.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}
