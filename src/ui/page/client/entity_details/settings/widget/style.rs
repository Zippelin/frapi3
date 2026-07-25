//! Style setup for the entity settings panel.

use egui::{Color32, CornerRadius, Stroke, Ui, style::StyleModifier, vec2};

use crate::ui::page::client::widget::{for_interactive_states, setup_text_selection};
use crate::ui::theme::FrapiTheme;

/// Style the breadcrumb trail: the separator line, and crumbs that don't move
/// when hovered.
///
/// The crumbs must clear `bg_stroke` *here* rather than via `Button::stroke`.
/// egui keeps a bordered button the same size as an unbordered one by computing
/// `inner_margin = button_padding - bg_stroke.width` and then painting a stroke
/// of that width. Its default `bg_stroke` is 0px wide when inactive but 1px when
/// hovered/active, so overriding the stroke on the button — which only replaces
/// what is *painted*, after the margin was already shrunk — leaves the crumb 1px
/// smaller on hover and shifts the whole trail. Zeroing the width in the style
/// keeps the margin identical across states.
pub fn setup_breadcrumbs(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    // The separator between crumbs.
    ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
        (2., theme.style().color().border().subtle()).into();
    // The crumbs themselves.
    for_interactive_states(ui, |w| {
        w.bg_stroke = Stroke::NONE;
        w.expansion = 0.;
    });
}

/// Style the entity-name field: borderless until focused, then blue-outlined.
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

/// Style the description field: borderless, matching the name field.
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

/// Style the URL field: rounded and bordered, blue caret/selection.
///
/// When `glued` (its completion popup is open), the bottom corners are squared
/// so the field abuts the popup as one shape while keeping its full border — egui
/// draws the border following the corner radii, so the color always matches.
pub fn setup_url_text_edit(ui: &mut Ui, theme: &FrapiTheme, glued: bool) {
    let radius = if glued {
        CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        }
    } else {
        CornerRadius::same(8)
    };
    ui.style_mut().visuals.widgets.inactive.corner_radius = radius;

    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.corner_radius = radius;
    ui.style_mut().visuals.widgets.active.corner_radius = radius;
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

/// Style a ComboBox trigger with the shared app-wide dropdown visuals, keeping
/// this panel's taller padding.
pub fn setup_drop_down(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.button_padding = vec2(5., 11.);
    crate::ui::dropdown::setup_dropdown_button(ui, theme);
}

/// The shared app-wide dropdown popup style.
pub fn setup_drop_down_popup(theme: &FrapiTheme) -> StyleModifier {
    crate::ui::dropdown::dropdown_popup_style(theme)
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

/// Style the on/off checkbox in the settings rows.
pub fn setup_bool_switch(ui: &mut Ui, theme: &FrapiTheme) {
    let fg = Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::same(3);
        w.fg_stroke = fg;
        w.bg_stroke = Stroke::NONE;
    });
}

/// Style a websocket message row: transparent, so selection paints its own
/// background.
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
