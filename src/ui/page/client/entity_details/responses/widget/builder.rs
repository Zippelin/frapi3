use egui::{Align, Button, FontFamily, FontId, FontSelection, Label, Margin, RichText, TextEdit};

use crate::ui::theme::FrapiTheme;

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

pub fn build_response_raw_text<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::multiline(text)
        .margin(Margin::same(12))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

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

pub fn build_response_request_title(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .size(12.)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .color(theme.style().color().text().secondary()),
    )
    .wrap()
}

pub fn build_response_request_value(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .size(12.)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .color(theme.style().color().text().primary()),
    )
    .wrap()
}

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
