//! Widget builders for the settings page (labels + the ghost button). Mirrors
//! the client's `widget/builder.rs`.

use egui::{Button, CornerRadius, FontFamily, FontId, RichText, vec2};

use crate::ui::theme::FrapiTheme;

/// Main heading for a settings section (e.g. "Options").
pub(crate) fn build_section_title(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().primary())
            .font(FontId::new(
                18.,
                FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
            )),
    )
    .selectable(false)
}

/// Small header for a group of settings, sitting on its own line above the grid.
pub(crate) fn build_subsection_label(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().secondary())
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
            )),
    )
    .selectable(false)
}

/// Row label in the two-column grid (e.g. "Requests").
pub(crate) fn build_row_title(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().secondary())
            .font(FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
            )),
    )
    .selectable(false)
}

/// Bordered ghost button. No explicit fill/stroke: appearance comes from the
/// per-state widget visuals set in `setup_buttons_style`, so it reacts to hover
/// and press.
pub(crate) fn build_ghost_button<'a>(label: &str, theme: &'a FrapiTheme) -> Button<'a> {
    Button::new(
        RichText::new(label.to_owned())
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ))
            .color(theme.style().color().text().secondary()),
    )
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(84., 30.))
}
