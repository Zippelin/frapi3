use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, Ui, style::StyleModifier, vec2};

use crate::ui::theme::FrapiTheme;

// Setup style for Breadcrumbs line
pub fn setup_breadcrumbs_separator(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
        (2., theme.style().color().border().subtle()).into()
}

// Setup Entity Name textedit
pub fn setup_name_text_edit(ui: &mut Ui, theme: &FrapiTheme) {
    let _ = theme;
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(8);

    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
}

// Setup Entity Name textedit
pub fn setup_description_text_edit(ui: &mut Ui, theme: &FrapiTheme) {
    let _ = theme;
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.selection.stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
}

// Setup style for URL textedit
pub fn setup_url_text_edit(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

// Setup style for combobox
pub fn setup_drop_down(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.button_padding = vec2(5., 11.);

    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());

    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.active.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.active.bg_fill = theme.style().color().panel().overlay();

    ui.style_mut().visuals.widgets.open.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.open.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.open.bg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

// Setup style for drop down menu
pub fn setup_drop_down_popup(theme: &FrapiTheme) -> StyleModifier {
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

/// Setup style for Request Selector
pub fn setup_settings_selector(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().clone().color().accents().blue());
}

/// Setup style for Request Selector
pub fn setup_settings_body_selector(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.selection.bg_fill = theme.style().clone().color().accents().blue_bg();
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().clone().color().accents().blue());
}

/// Setup header textedit space
pub fn setup_headers_textedit(ui: &mut Ui, theme: &FrapiTheme) {
    let _ = theme;
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    ui.style_mut().visuals.selection.stroke = Stroke::NONE;
}

/// Setup header delete button
pub fn setup_headers_delete(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = theme.style().color().panel().elevated();
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
}

/// Setup style for Request Selector
pub fn setup_formatter(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(5);
    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());

    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(5);
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());

    ui.style_mut().visuals.widgets.active.expansion = 0.;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(5);
    ui.style_mut().visuals.widgets.active.bg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

/// Setup TextEdit for Json Body
pub fn setup_settings_body_textedit(ui: &mut Ui, theme: &FrapiTheme) {
    let _ = theme;
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    ui.style_mut().visuals.selection.stroke = Stroke::NONE;
}

pub fn setup_bool_switch(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(3);
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(3);
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;

    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(3);
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
}

pub fn setup_message_item_button_style(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
}
