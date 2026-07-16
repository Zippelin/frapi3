use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, Ui, style::StyleModifier, vec2};

use crate::ui::page::client::widget::{for_interactive_states, setup_text_selection};
use crate::ui::theme::FrapiTheme;

// Setup style for Breadcrumbs line
pub fn setup_breadcrumbs_separator(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
        (2., theme.style().color().border().subtle()).into()
}

// Setup Entity Name textedit
pub fn setup_name_text_edit(ui: &mut Ui, theme: &FrapiTheme) {
    // Clear the border on every non-focused state (including `active`, so the
    // default light stroke doesn't flash white while clicking before focus).
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::same(8);
        w.bg_stroke = Stroke::NONE;
    });
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;

    // egui draws a focused TextEdit's frame with `selection.stroke`: a steady blue
    // outline while the name field is focused (and a readable blue selection).
    ui.style_mut().visuals.selection.bg_fill = theme.style().color().accents().blue_bg();
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1.0, theme.style().color().accents().blue());
}

// Setup Entity Name textedit
pub fn setup_description_text_edit(ui: &mut Ui, theme: &FrapiTheme) {
    // Clear the border on every interactive state — including `active`, so the
    // default frame stroke doesn't flash for a frame when the field is clicked.
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::same(8);
        w.bg_stroke = Stroke::NONE;
    });
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    setup_text_selection(ui, theme);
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
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    for_interactive_states(ui, |w| w.corner_radius = CornerRadius::ZERO);
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    setup_text_selection(ui, theme);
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
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    for_interactive_states(ui, |w| w.corner_radius = CornerRadius::ZERO);
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    setup_text_selection(ui, theme);
}

pub fn setup_bool_switch(ui: &mut Ui, theme: &FrapiTheme) {
    let fg = Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::same(3);
        w.fg_stroke = fg;
        w.bg_stroke = Stroke::NONE;
    });
}

pub fn setup_message_item_button_style(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
}

/// Transparent add ("+") button that fills on hover.
pub fn setup_ws_add_button(ui: &mut Ui, theme: &FrapiTheme) {
    let hover_fill = theme.style().color().panel().overlay();

    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.inactive.bg_stroke = Stroke::NONE;
    visuals.inactive.corner_radius = CornerRadius::same(6);

    visuals.hovered.weak_bg_fill = hover_fill;
    visuals.hovered.bg_stroke = Stroke::NONE;
    visuals.hovered.corner_radius = CornerRadius::same(6);
    visuals.hovered.expansion = 0.;

    visuals.active.weak_bg_fill = hover_fill;
    visuals.active.bg_stroke = Stroke::NONE;
    visuals.active.corner_radius = CornerRadius::same(6);
    visuals.active.expansion = 0.;
}
