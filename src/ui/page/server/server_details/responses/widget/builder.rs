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

/// Common response-header names for the key dropdown.
pub(crate) const COMMON_HEADER_KEYS: &[&str] = &[
    "Content-Type",
    "Cache-Control",
    "Content-Length",
    "Content-Encoding",
    "Content-Disposition",
    "Set-Cookie",
    "Access-Control-Allow-Origin",
    "Access-Control-Allow-Methods",
    "Access-Control-Allow-Headers",
    "ETag",
    "Last-Modified",
    "Location",
    "Server",
    "Date",
    "Vary",
    "Connection",
    "Retry-After",
    "WWW-Authenticate",
    "X-Content-Type-Options",
    "X-Frame-Options",
];

/// Common values for a given response header (empty if none well-known).
pub(crate) fn common_header_values(key: &str) -> &'static [&'static str] {
    match key.to_ascii_lowercase().as_str() {
        "content-type" => &[
            "application/json",
            "text/html; charset=utf-8",
            "text/plain; charset=utf-8",
            "application/xml",
            "application/octet-stream",
            "text/css",
            "application/javascript",
            "multipart/form-data",
        ],
        "cache-control" => &[
            "no-cache",
            "no-store",
            "max-age=3600",
            "public, max-age=31536000",
            "private",
            "must-revalidate",
        ],
        "content-encoding" => &["gzip", "br", "deflate", "identity"],
        "connection" => &["keep-alive", "close"],
        "access-control-allow-origin" => &["*"],
        "access-control-allow-methods" => &["GET, POST, PUT, PATCH, DELETE, OPTIONS"],
        "access-control-allow-headers" => &["Content-Type, Authorization"],
        "vary" => &["Accept-Encoding", "Origin", "Accept"],
        "x-content-type-options" => &["nosniff"],
        "x-frame-options" => &["DENY", "SAMEORIGIN"],
        "content-disposition" => &["inline", "attachment"],
        "www-authenticate" => &["Bearer", "Basic"],
        _ => &[],
    }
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
