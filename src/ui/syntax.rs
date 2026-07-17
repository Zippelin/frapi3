//! Lightweight, allocation-frugal syntax tokenizer used by the virtualized text
//! view. It turns a string into **contiguous** colored spans (every byte is
//! covered exactly once), so a caller can slice the spans for any sub-range and
//! know the color of each piece. Tokenizing is done per small unit (a logical
//! line, or a single visible slice for huge lines), never over the whole
//! document — that is what keeps the highlighted view as fast as the plain one.

use std::ops::Range;

use egui::Color32;

/// Language of the text being displayed, derived from the request body type or
/// the response `Content-Type`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Language {
    #[default]
    None,
    Json,
    Xml,
    Html,
}

impl Language {
    /// Best-effort language from a `Content-Type` header value.
    pub fn from_content_type(content_type: &str) -> Language {
        let ct = content_type.to_ascii_lowercase();
        if ct.contains("json") {
            Language::Json
        } else if ct.contains("html") {
            Language::Html
        } else if ct.contains("xml") {
            Language::Xml
        } else {
            Language::None
        }
    }
}

/// Semantic classification of a span. Mapped to a concrete color at paint time
/// so the token cache stays theme-independent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Text,
    Punct,
    Key,
    Str,
    Number,
    Keyword,
    TagName,
    AttrName,
    Comment,
}

/// Concrete color for a token kind, per theme brightness.
pub fn token_color(kind: TokenKind, is_light: bool) -> Color32 {
    if is_light {
        match kind {
            TokenKind::Text => Color32::from_rgb(0x24, 0x29, 0x2e),
            TokenKind::Punct => Color32::from_rgb(0x6e, 0x77, 0x81),
            TokenKind::Key => Color32::from_rgb(0x00, 0x55, 0xcc),
            TokenKind::Str => Color32::from_rgb(0xa3, 0x15, 0x15),
            TokenKind::Number => Color32::from_rgb(0x0b, 0x69, 0x2e),
            TokenKind::Keyword => Color32::from_rgb(0x00, 0x33, 0xb3),
            TokenKind::TagName => Color32::from_rgb(0x22, 0x86, 0x3a),
            TokenKind::AttrName => Color32::from_rgb(0x6f, 0x42, 0xc1),
            TokenKind::Comment => Color32::from_rgb(0x6a, 0x73, 0x7d),
        }
    } else {
        match kind {
            TokenKind::Text => Color32::from_rgb(0xd4, 0xd4, 0xd4),
            TokenKind::Punct => Color32::from_rgb(0x80, 0x80, 0x80),
            TokenKind::Key => Color32::from_rgb(0x9c, 0xdc, 0xfe),
            TokenKind::Str => Color32::from_rgb(0xce, 0x91, 0x78),
            TokenKind::Number => Color32::from_rgb(0xb5, 0xce, 0xa8),
            TokenKind::Keyword => Color32::from_rgb(0x56, 0x9c, 0xd6),
            TokenKind::TagName => Color32::from_rgb(0x56, 0x9c, 0xd6),
            TokenKind::AttrName => Color32::from_rgb(0x9c, 0xdc, 0xfe),
            TokenKind::Comment => Color32::from_rgb(0x6a, 0x99, 0x55),
        }
    }
}

/// Tokenize `text` for `lang` into contiguous spans covering every byte.
pub fn tokenize(text: &str, lang: Language) -> Vec<(Range<usize>, TokenKind)> {
    match lang {
        Language::None => vec![(0..text.len(), TokenKind::Text)],
        Language::Json => tokenize_json(text),
        Language::Xml | Language::Html => tokenize_markup(text),
    }
}

/// Byte length of the first char at the start of `s` (1 if empty).
fn first_char_len(s: &str) -> usize {
    s.chars().next().map_or(1, |c| c.len_utf8())
}

/// Whether a byte can start a JSON token (string, structure, number or one of
/// `true`/`false`/`null`). Everything else is skipped as whitespace.
fn is_json_significant(b: u8) -> bool {
    matches!(
        b,
        b'"' | b'{' | b'}' | b'[' | b']' | b':' | b',' | b'-' | b'0'..=b'9' | b't' | b'f' | b'n'
    )
}

/// Tokenize JSON for highlighting.
///
/// Lenient by design: this colors text as it's typed, so malformed input is
/// never an error — unrecognized bytes just fall through untyped. A string
/// followed by `:` is reported as a key rather than a value.
///
/// # Returns
/// Contiguous byte ranges covering `text`, each tagged with its kind.
fn tokenize_json(text: &str) -> Vec<(Range<usize>, TokenKind)> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0;

    while i < n {
        match bytes[i] {
            b'"' => {
                // String literal (escapes handled). 0x22/0x5c can't be UTF-8
                // continuation bytes, so scanning by byte is boundary-safe.
                let start = i;
                i += 1;
                while i < n {
                    match bytes[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
                let end = i.min(n);
                // Key if the next non-space char is a ':'.
                let mut j = end;
                while j < n && matches!(bytes[j], b' ' | b'\t') {
                    j += 1;
                }
                let kind = if j < n && bytes[j] == b':' {
                    TokenKind::Key
                } else {
                    TokenKind::Str
                };
                out.push((start..end, kind));
            }
            b'{' | b'}' | b'[' | b']' | b':' | b',' => {
                out.push((i..i + 1, TokenKind::Punct));
                i += 1;
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                i += 1;
                while i < n && matches!(bytes[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                    i += 1;
                }
                out.push((start..i, TokenKind::Number));
            }
            b't' if text[i..].starts_with("true") => {
                out.push((i..i + 4, TokenKind::Keyword));
                i += 4;
            }
            b'f' if text[i..].starts_with("false") => {
                out.push((i..i + 5, TokenKind::Keyword));
                i += 5;
            }
            b'n' if text[i..].starts_with("null") => {
                out.push((i..i + 4, TokenKind::Keyword));
                i += 4;
            }
            _ => {
                // Whitespace / anything else: a plain-text run up to the next
                // significant byte (advancing by whole chars).
                let start = i;
                i += first_char_len(&text[i..]);
                while i < n && !is_json_significant(bytes[i]) {
                    i += first_char_len(&text[i..]);
                }
                out.push((start..i, TokenKind::Text));
            }
        }
    }
    out
}

/// Whether a byte can appear in a tag or attribute name.
fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':' | b'.')
}

/// Tokenize XML/HTML for highlighting: tags, attribute names and values,
/// comments and the text between them.
///
/// Lenient like [`tokenize_json`] — unterminated tags simply run to the end of
/// the input rather than erroring.
///
/// # Returns
/// Contiguous byte ranges covering `text`, each tagged with its kind.
fn tokenize_markup(text: &str) -> Vec<(Range<usize>, TokenKind)> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0;

    while i < n {
        if bytes[i] == b'<' {
            // Comment.
            if text[i..].starts_with("<!--") {
                let end = text[i..].find("-->").map(|p| i + p + 3).unwrap_or(n);
                out.push((i..end, TokenKind::Comment));
                i = end;
                continue;
            }

            // '<' plus an optional '/', '!' or '?'.
            let mut j = i + 1;
            if j < n && matches!(bytes[j], b'/' | b'!' | b'?') {
                j += 1;
            }
            out.push((i..j, TokenKind::Punct));
            i = j;

            // Tag name.
            let name_start = i;
            while i < n && is_name_byte(bytes[i]) {
                i += 1;
            }
            if i > name_start {
                out.push((name_start..i, TokenKind::TagName));
            }

            // Attributes until '>'.
            while i < n && bytes[i] != b'>' {
                let b = bytes[i];
                if b == b'"' || b == b'\'' {
                    let start = i;
                    i += 1;
                    while i < n && bytes[i] != b {
                        i += 1;
                    }
                    if i < n {
                        i += 1;
                    }
                    out.push((start..i, TokenKind::Str));
                } else if b == b'=' || b == b'/' {
                    out.push((i..i + 1, TokenKind::Punct));
                    i += 1;
                } else if b.is_ascii_whitespace() {
                    let start = i;
                    while i < n && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    out.push((start..i, TokenKind::Text));
                } else if is_name_byte(b) {
                    let start = i;
                    while i < n && is_name_byte(bytes[i]) {
                        i += 1;
                    }
                    out.push((start..i, TokenKind::AttrName));
                } else {
                    let cl = first_char_len(&text[i..]);
                    out.push((i..i + cl, TokenKind::Text));
                    i += cl;
                }
            }
            if i < n && bytes[i] == b'>' {
                out.push((i..i + 1, TokenKind::Punct));
                i += 1;
            }
        } else {
            // Text run up to the next '<'.
            let start = i;
            while i < n && bytes[i] != b'<' {
                i += first_char_len(&text[i..]);
            }
            out.push((start..i, TokenKind::Text));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every tokenizer must cover the whole input contiguously (no gaps/overlap).
    fn assert_covers(text: &str, spans: &[(Range<usize>, TokenKind)]) {
        let mut pos = 0;
        for (r, _) in spans {
            assert_eq!(r.start, pos, "gap/overlap in {text:?}");
            assert!(r.end >= r.start);
            pos = r.end;
        }
        assert_eq!(pos, text.len(), "spans don't reach end of {text:?}");
    }

    #[test]
    fn json_spans_are_contiguous_and_classified() {
        let src = r#"{ "name": "ok", "n": 12, "b": true, "z": null }"#;
        let spans = tokenize(src, Language::Json);
        assert_covers(src, &spans);
        // "name" is followed by ':' → Key; "ok" is a value → Str.
        let kinds: Vec<_> = spans.iter().map(|(r, k)| (&src[r.clone()], *k)).collect();
        assert!(kinds.contains(&("\"name\"", TokenKind::Key)));
        assert!(kinds.contains(&("\"ok\"", TokenKind::Str)));
        assert!(
            kinds
                .iter()
                .any(|(t, k)| *t == "12" && *k == TokenKind::Number)
        );
        assert!(
            kinds
                .iter()
                .any(|(t, k)| *t == "true" && *k == TokenKind::Keyword)
        );
        assert!(
            kinds
                .iter()
                .any(|(t, k)| *t == "null" && *k == TokenKind::Keyword)
        );
    }

    #[test]
    fn markup_spans_are_contiguous() {
        let src = r#"<a href="x">hi</a><!-- c -->"#;
        let spans = tokenize(src, Language::Html);
        assert_covers(src, &spans);
        let kinds: Vec<_> = spans.iter().map(|(r, k)| (&src[r.clone()], *k)).collect();
        assert!(kinds.contains(&("a", TokenKind::TagName)));
        assert!(kinds.contains(&("href", TokenKind::AttrName)));
        assert!(kinds.contains(&("\"x\"", TokenKind::Str)));
        assert!(
            kinds
                .iter()
                .any(|(t, k)| *t == "<!-- c -->" && *k == TokenKind::Comment)
        );
    }

    #[test]
    fn unicode_text_is_boundary_safe() {
        let src = "{ \"emoji\": \"héllo→世界\" }";
        let spans = tokenize(src, Language::Json);
        assert_covers(src, &spans);
    }
}
