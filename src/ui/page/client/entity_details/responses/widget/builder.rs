//! Widget builders for the responses panel (labels, cells, selector buttons).

use egui::{Align, Button, FontFamily, FontId, FontSelection, Label, Margin, RichText, TextEdit};

use crate::ui::theme::FrapiTheme;

/// The muted "RESPONSES" heading above the list.
pub fn build_header_label(text: String, theme: &FrapiTheme) -> Label {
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

/// Button for Response Info part
pub fn build_response_selector_button<'a>(
    name: &'a str,
    is_selected: bool,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    Button::selectable(
        is_selected,
        RichText::new(name)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
}

/// Column heading in a response's headers table.
pub fn build_response_headers_title(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .color(theme.style().color().text().secondary())
            .size(12.)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            )),
    )
    .selectable(false)
    .halign(Align::Center)
}

/// A cell in a response's headers table; wraps rather than truncating.
pub fn build_response_headers_cell(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .size(11.)
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            )),
    )
    .halign(Align::Min)
    .wrap()
}

/// Section heading in the saved-request view.
pub fn build_response_request_title(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .size(11.)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .color(theme.style().color().text().secondary()),
    )
}

/// A value in the saved-request view; wraps rather than truncating.
pub fn build_response_request_value(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .size(11.)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .color(theme.style().color().text().primary()),
    )
    .wrap()
}

/// Read-only multiline field used to show a saved request's body.
pub fn build_textedit_settings_body_multiline<'a>(
    text: &'a mut String,
    theme: &'a FrapiTheme,
) -> TextEdit<'a> {
    TextEdit::multiline(text)
        .margin(Margin::same(12))
        .text_color(theme.style().color().accents().green())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}
