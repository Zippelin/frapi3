//! Shared widget builders (Button / TextEdit / Frame / RichText) reused across
//! the server-details panels. Mirrors the client's `widget/builder.rs`.

use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, FontSelection, Frame, Margin,
    RichText, Stroke, TextEdit,
};

use crate::ui::theme::FrapiTheme;

/// A square "+" for adding a rule/condition/dataset.
pub(crate) fn build_add_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("+")
            .color(theme.style().color().accents().blue())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .size(15.),
    )
    .corner_radius(CornerRadius::same(6))
}

/// A square "x" for removing a row; turns red on hover.
pub(crate) fn build_delete_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("x")
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .corner_radius(CornerRadius::same(6))
}

/// A standard bordered input used across the server details panels.
pub(crate) fn build_value_textedit<'a>(
    text: &'a mut String,
    hint: &str,
    theme: &'a FrapiTheme,
) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(6))
        .vertical_align(Align::Center)
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            11.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text(hint.to_owned())
}

/// A muted field label.
pub(crate) fn build_field_label(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .selectable(false)
}

/// Styled selected-text for a ComboBox button.
pub(crate) fn build_dropdown_text(text: String, theme: &FrapiTheme) -> RichText {
    RichText::new(text)
        .color(theme.style().color().text().primary())
        .size(11.)
        .family(FontFamily::Name(
            theme.style().font().jb_mono_regular().into(),
        ))
}

/// Outer frame for the config header and tab panel.
pub(crate) fn build_section_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .inner_margin(Margin::same(14))
}

/// Transparent tab button — selection is shown by text color + the underline.
pub(crate) fn build_tab_button<'a>(
    label: &'a str,
    selected: bool,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    Button::selectable(
        selected,
        RichText::new(label)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .fill(Color32::TRANSPARENT)
}

/// Frame for the editable-combo suggestion popup.
pub(crate) fn build_suggestion_popup_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(6))
}
