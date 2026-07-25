//! Builders and lookup tables specific to the Responses panel: the multiline
//! body editor, common header keys/values and the status-code list.

use egui::{FontFamily, FontId, FontSelection, Margin, TextEdit};

use crate::ui::theme::FrapiTheme;

/// The dataset body editor.
pub(crate) fn build_body_multiline<'a>(
    text: &'a mut String,
    theme: &'a FrapiTheme,
) -> TextEdit<'a> {
    TextEdit::multiline(text)
        .margin(Margin::same(8))
        .code_editor()
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            11.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

/// Common HTTP status codes with their reason phrase.
pub(crate) const STATUS_CODES: &[(u16, &str)] = &[
    (200, "OK"),
    (201, "Created"),
    (202, "Accepted"),
    (204, "No Content"),
    (301, "Moved Permanently"),
    (302, "Found"),
    (303, "See Other"),
    (304, "Not Modified"),
    (307, "Temporary Redirect"),
    (308, "Permanent Redirect"),
    (400, "Bad Request"),
    (401, "Unauthorized"),
    (403, "Forbidden"),
    (404, "Not Found"),
    (405, "Method Not Allowed"),
    (406, "Not Acceptable"),
    (409, "Conflict"),
    (410, "Gone"),
    (415, "Unsupported Media Type"),
    (422, "Unprocessable Entity"),
    (429, "Too Many Requests"),
    (500, "Internal Server Error"),
    (501, "Not Implemented"),
    (502, "Bad Gateway"),
    (503, "Service Unavailable"),
    (504, "Gateway Timeout"),
];
