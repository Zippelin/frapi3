//! Shared, app-wide styling for dropdown menus so every ComboBox / popup reads
//! as the same component: overlay-filled rounded trigger with a border that
//! turns blue on hover/open, and an elevated, bordered popup panel with a
//! consistent item hover fill and a blue selected-item highlight.
//!
//! Callers keep their own sizing (`button_padding`, widths); only the visual
//! identity is shared here.

use egui::{
    Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Stroke, Ui, style::StyleModifier,
};

use crate::ui::theme::FrapiTheme;

/// Common corner radius for dropdown triggers and popup items.
const RADIUS: u8 = 6;

/// Frame for app popups / context menus: elevated, bordered, rounded. Pair with
/// [`dropdown_popup_style`] for the item styling.
pub fn popup_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(6))
}

/// Visual style for a dropdown/ComboBox trigger button. Does not touch
/// `button_padding` or `interact_size`, so each call site keeps its own height.
pub fn setup_dropdown_button(ui: &mut Ui, theme: &FrapiTheme) {
    let overlay = theme.style().color().panel().overlay();
    let border = theme.style().color().border().default();
    let blue = theme.style().color().accents().blue();
    let radius = CornerRadius::same(RADIUS);

    let widgets = &mut ui.style_mut().visuals.widgets;

    widgets.inactive.corner_radius = radius;
    widgets.inactive.weak_bg_fill = overlay;
    widgets.inactive.bg_stroke = Stroke::new(1., border);

    // Hover feedback: same fill, blue border.
    widgets.hovered.corner_radius = radius;
    widgets.hovered.weak_bg_fill = overlay;
    widgets.hovered.bg_stroke = Stroke::new(1., blue);
    widgets.hovered.expansion = 0.;

    widgets.active.corner_radius = radius;
    widgets.active.weak_bg_fill = overlay;
    widgets.active.bg_fill = overlay;
    widgets.active.bg_stroke = Stroke::new(1., blue);
    widgets.active.expansion = 0.;

    widgets.open.corner_radius = radius;
    widgets.open.weak_bg_fill = overlay;
    widgets.open.bg_stroke = Stroke::new(1., blue);
}

/// Visual style for the popup panel that a ComboBox opens: elevated bordered
/// panel, monospace items, overlay hover fill, blue selected highlight.
pub fn dropdown_popup_style(theme: &FrapiTheme) -> StyleModifier {
    popup_style_with_font(theme, 11.)
}

/// Same look as [`dropdown_popup_style`] but with a slightly larger font, for
/// word-label menus (e.g. the "+" create-entity menu).
pub fn menu_popup_style(theme: &FrapiTheme) -> StyleModifier {
    popup_style_with_font(theme, 13.)
}

/// Shared body of [`dropdown_popup_style`] and [`menu_popup_style`], which
/// differ only in item font size.
fn popup_style_with_font(theme: &FrapiTheme, font_size: f32) -> StyleModifier {
    let font_family = FontFamily::Name(theme.style().font().jb_mono_regular().into());
    let bg = theme.style().color().panel().elevated();
    let border = theme.style().color().border().default();
    let hover = theme.style().color().panel().overlay();
    let selected = theme.style().color().accents().blue_bg();
    let selected_text = theme.style().color().accents().blue();
    let item_radius = CornerRadius::same(4);

    StyleModifier::new(move |style| {
        style.override_font_id = Some(FontId::new(font_size, font_family.clone()));

        // Panel container.
        style.visuals.window_fill = bg;
        style.visuals.window_stroke = Stroke::new(1., border);
        style.visuals.window_corner_radius = CornerRadius::same(RADIUS);

        // Items. Clear the frame stroke in every state a popup item can be in,
        // so the highlight reads as a fill rather than an outlined box.
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            widget.bg_stroke = Stroke::NONE;
            widget.corner_radius = item_radius;
            widget.expansion = 0.;
        }
        style.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.hovered.bg_fill = hover;
        style.visuals.widgets.hovered.weak_bg_fill = hover;
        style.visuals.widgets.active.bg_fill = hover;
        style.visuals.widgets.active.weak_bg_fill = hover;

        // Selected item: blue-tinted fill, blue text.
        //
        // `selection.stroke` is not an outline here — egui's `button_style` uses
        // its *color* as the selected item's text color. Leaving it `NONE` makes
        // that text transparent, which reads as the label vanishing into the
        // highlight.
        style.visuals.selection.bg_fill = selected;
        style.visuals.selection.stroke = Stroke::new(1., selected_text);
    })
}
