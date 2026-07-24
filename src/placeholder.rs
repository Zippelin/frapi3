//! Environment-variable placeholders: the `{{CONTAINER.KEY}}` syntax shared by
//! the input-field highlighter and the send-time substitution.
//!
//! A placeholder is **well-formed** when it reads exactly `{{NAME.NAME}}` with
//! both names drawn from `[A-Z0-9_]` (uppercase, no spaces, one dot separator).
//! Well-formedness is purely syntactic — it says nothing about whether the
//! referenced value exists. The UI paints well-formed placeholders one color and
//! malformed ones another; substitution only ever touches well-formed ones.
//!
//! Like [`crate::ui::syntax`], scanning is a single hand-rolled pass producing
//! **contiguous** spans that cover every byte, so a caller can color each slice
//! without gaps. No regex crate is pulled in.

use std::collections::HashMap;
use std::ops::Range;

/// Classification of one contiguous span produced by [`scan`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaceholderKind {
    /// Ordinary text outside any `{{...}}`.
    Text,
    /// A well-formed `{{NAME.NAME}}` placeholder.
    Valid,
    /// A `{{...}}` region that is not well-formed (lowercase, spaces, no dot…).
    Invalid,
}

/// Split `text` into contiguous colored spans covering every byte exactly once.
///
/// Each `{{...}}` region becomes one [`PlaceholderKind::Valid`] or
/// [`PlaceholderKind::Invalid`] span (including its braces); everything between
/// regions is [`PlaceholderKind::Text`]. An unclosed `{{` runs to end-of-string
/// as `Text` — nothing to highlight until the user closes it.
///
/// # Returns
/// Spans in byte order; concatenating them reproduces `text`.
pub fn scan(text: &str) -> Vec<(Range<usize>, PlaceholderKind)> {
    let bytes = text.as_bytes();
    let mut spans: Vec<(Range<usize>, PlaceholderKind)> = Vec::new();
    // Start of the pending run of plain text not yet pushed.
    let mut text_start = 0;
    let mut i = 0;

    while i < bytes.len() {
        // A placeholder opens on `{{`.
        if bytes[i] == b'{' && i + 1 < bytes.len() && bytes[i + 1] == b'{' {
            // Find the closing `}}`.
            if let Some(close) = find_close(bytes, i + 2) {
                // Flush the plain text preceding this placeholder.
                if text_start < i {
                    spans.push((text_start..i, PlaceholderKind::Text));
                }
                let end = close + 2; // past the `}}`
                let inner = &text[i + 2..close];
                let kind = if is_well_formed(inner) {
                    PlaceholderKind::Valid
                } else {
                    PlaceholderKind::Invalid
                };
                spans.push((i..end, kind));
                i = end;
                text_start = end;
                continue;
            }
        }
        i += 1;
    }

    // Trailing plain text (also covers an unclosed `{{`).
    if text_start < bytes.len() {
        spans.push((text_start..bytes.len(), PlaceholderKind::Text));
    }
    spans
}

/// Substitute every well-formed placeholder in `input` using `map`.
///
/// A [`PlaceholderKind::Valid`] `{{NAME.KEY}}` is replaced with
/// `map.get("NAME.KEY")`, or the empty string when the key is absent (matching
/// is strict and uppercase — resolving a miss to nothing is intentional).
/// Malformed regions are left verbatim, since the UI already flagged them.
///
/// # Arguments
/// * `map` - lookup keyed by the fully-qualified `"NAME.KEY"`.
///
/// # Returns
/// A new string with substitutions applied.
pub fn substitute(input: &str, map: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(input.len());
    for (range, kind) in scan(input) {
        match kind {
            PlaceholderKind::Valid => {
                // Strip the surrounding `{{` / `}}` to get the lookup key.
                let key = &input[range.start + 2..range.end - 2];
                out.push_str(map.get(key).map(String::as_str).unwrap_or(""));
            }
            PlaceholderKind::Text | PlaceholderKind::Invalid => out.push_str(&input[range]),
        }
    }
    out
}

/// Byte index of the `{` that starts the closing `}}` at or after `from`, or
/// `None` if the region never closes. A stray `{{` inside is not special —
/// the first `}}` wins.
fn find_close(bytes: &[u8], from: usize) -> Option<usize> {
    let mut i = from;
    while i + 1 < bytes.len() {
        if bytes[i] == b'}' && bytes[i + 1] == b'}' {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Whether `inner` (the text between the braces) is `NAME.NAME` with both parts
/// non-empty and every byte in `[A-Z0-9_]` — no spaces, no lowercase.
fn is_well_formed(inner: &str) -> bool {
    let mut parts = inner.split('.');
    let (Some(container), Some(key), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    is_ident(container) && is_ident(key)
}

/// A non-empty run of uppercase ASCII letters, digits, or underscores.
fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn classifies_well_formed_and_malformed() {
        // Well-formed.
        for ok in ["{{API.HOST}}", "{{A.B}}", "{{A_1.B_2}}", "{{X.Y}}"] {
            let spans = scan(ok);
            assert_eq!(spans, vec![(0..ok.len(), PlaceholderKind::Valid)], "{ok}");
        }
        // Malformed: lowercase, space, missing dot, two dots, empty half.
        for bad in [
            "{{api.host}}",
            "{{A B.C}}",
            "{{ABC}}",
            "{{A.B.C}}",
            "{{.B}}",
            "{{A.}}",
        ] {
            let spans = scan(bad);
            assert_eq!(
                spans,
                vec![(0..bad.len(), PlaceholderKind::Invalid)],
                "{bad}"
            );
        }
    }

    #[test]
    fn splits_surrounding_text_into_contiguous_spans() {
        let text = "a{{API.HOST}}b";
        let spans = scan(text);
        assert_eq!(
            spans,
            vec![
                (0..1, PlaceholderKind::Text),
                (1..13, PlaceholderKind::Valid),
                (13..14, PlaceholderKind::Text),
            ]
        );
        // The spans tile the whole string with no gaps.
        assert_eq!(spans.first().unwrap().0.start, 0);
        assert_eq!(spans.last().unwrap().0.end, text.len());
    }

    #[test]
    fn handles_multiple_and_adjacent_placeholders() {
        let spans = scan("{{A.B}}{{C.D}}");
        assert_eq!(
            spans,
            vec![
                (0..7, PlaceholderKind::Valid),
                (7..14, PlaceholderKind::Valid),
            ]
        );
    }

    #[test]
    fn unclosed_braces_are_plain_text() {
        let text = "prefix {{API.HOST";
        assert_eq!(scan(text), vec![(0..text.len(), PlaceholderKind::Text)]);
    }

    #[test]
    fn substitute_replaces_hits_and_empties_misses() {
        let m = map(&[("API.HOST", "https://example.com")]);
        assert_eq!(substitute("{{API.HOST}}/v1", &m), "https://example.com/v1");
        // Well-formed but not in the map → empty.
        assert_eq!(substitute("x{{API.MISSING}}y", &m), "xy");
    }

    #[test]
    fn substitute_leaves_malformed_literal() {
        let m = map(&[("API.HOST", "v")]);
        // Lowercase is malformed; it must survive verbatim.
        assert_eq!(substitute("{{api.host}}", &m), "{{api.host}}");
    }

    #[test]
    fn substitute_handles_many_in_one_string() {
        let m = map(&[("A.B", "1"), ("C.D", "2")]);
        assert_eq!(substitute("{{A.B}}-{{C.D}}-{{A.B}}", &m), "1-2-1");
    }
}
