//! Widget builders for the Environment page. Deliberately mirror the request
//! list and header-grid builders (fonts, margins, colors, truncation) so the
//! page looks like the rest of the app.

use egui::{
    Button, CornerRadius, FontFamily, FontId, FontSelection, Label, Margin, RichText, TextEdit,
    vec2,
};

use crate::ui::theme::FrapiTheme;

/// A muted section heading (e.g. "ENVIRONMENTS"). Matches the request list's
/// heading style.
pub fn build_section_label(text: String, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .size(11.),
    )
    .selectable(false)
}

/// A search box, bound to a filter string. Mirrors the request list's search
/// field (JB Mono 10, overlay background).
pub fn build_search_textedit<'a>(
    text: &'a mut String,
    hint: &str,
    theme: &'a FrapiTheme,
) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(5))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            10.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text(hint.to_owned())
}

/// The container-name field. Larger, matching the detail-panel name inputs.
pub fn build_name_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(10))
        .text_color(theme.style().color().text().primary())
        .vertical_align(egui::Align::Center)
        .font(FontSelection::FontId(FontId::new(
            13.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

/// A blue "+" add button (containers and the new-variable row).
pub fn build_add_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("+")
            .color(theme.style().color().accents().blue())
            .size(15.),
    )
    .corner_radius(CornerRadius::same(6))
}

/// The ignore-case toggle for the table search: a **button** (not a checkbox)
/// that reads on/off through its fill, mirroring `build_settings_toggle_button`.
pub fn build_case_toggle_button(active: bool, theme: &'_ FrapiTheme) -> Button<'_> {
    let (fill, color) = if active {
        (
            theme.style().color().accents().blue_bg(),
            theme.style().color().accents().blue(),
        )
    } else {
        (
            theme.style().color().panel().overlay(),
            theme.style().color().text().muted(),
        )
    };
    Button::new(
        RichText::new("Aa")
            .color(color)
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            ))
            .size(12.),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(34., 26.))
}

/// Centered muted text for the empty editor (nothing selected).
pub fn build_empty_label(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text.to_owned())
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(13.),
    )
    .selectable(false)
}
