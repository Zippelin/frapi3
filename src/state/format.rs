//! Dependency-free pretty-printer for XML and HTML request bodies — the markup
//! counterpart to the JSON `serde_json::to_string_pretty` used by the Format
//! button.
//!
//! It re-indents by tag nesting (2 spaces per level), collapses insignificant
//! whitespace, and keeps a `<tag>text</tag>` element on one line. XML is
//! validated for balanced tags (mismatches are reported like a JSON parse
//! error); HTML is treated leniently — void elements (`<br>`, `<img>`, …) need
//! no closing tag and unmatched closes are tolerated.
//!
//! It is intentionally simple: content of `<script>`, `<style>` and `<pre>` is
//! reflowed like any other text, so it is not byte-preserving.

/// Pretty-print XML. Returns an error on mismatched/unclosed tags.
pub fn format_xml(input: &str) -> Result<String, String> {
    format_markup(input, false)
}

/// Pretty-print HTML (lenient: void elements, tolerant of unmatched closes).
pub fn format_html(input: &str) -> Result<String, String> {
    format_markup(input, true)
}

/// HTML elements that never have a closing tag.
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// Whether `name` is an HTML void element (case-insensitive).
fn is_void(name: &str) -> bool {
    VOID_ELEMENTS.iter().any(|v| v.eq_ignore_ascii_case(name))
}

/// One lexical token of the markup stream. Tuple fields hold the parsed tag
/// `name` (where relevant) and the original `raw` slice, re-emitted verbatim.
enum Tok<'a> {
    /// Opening tag `<name ...>`: `(name, raw)`.
    Open(&'a str, &'a str),
    /// Closing tag `</name>`: `(name, raw)`.
    Close(&'a str, &'a str),
    /// Self-closing tag `<name/>`.
    SelfClose(&'a str),
    /// Comment `<!-- ... -->`.
    Comment(&'a str),
    /// Declaration/processing instruction (`<!DOCTYPE …>`, `<?xml …?>`).
    Decl(&'a str),
    /// Character data between tags.
    Text(&'a str),
}

/// Extract the element name from a tag's inner text (without `<`/`>`), ignoring
/// a leading `/` and any attributes.
fn tag_name(inner: &str) -> &str {
    inner
        .trim_start_matches('/')
        .trim_start()
        .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
        .next()
        .unwrap_or("")
}

/// Split the markup into a flat token stream. `<` (0x3C) can't be a UTF-8
/// continuation byte, so scanning text by byte stays on char boundaries.
fn scan(input: &str) -> Vec<Tok<'_>> {
    let bytes = input.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0;

    while i < n {
        if bytes[i] == b'<' {
            if input[i..].starts_with("<!--") {
                let end = input[i..].find("-->").map(|p| i + p + 3).unwrap_or(n);
                out.push(Tok::Comment(&input[i..end]));
                i = end;
                continue;
            }
            if input[i..].starts_with("<!") || input[i..].starts_with("<?") {
                let end = input[i..].find('>').map(|p| i + p + 1).unwrap_or(n);
                out.push(Tok::Decl(&input[i..end]));
                i = end;
                continue;
            }

            // A tag: find the matching '>' while ignoring quoted attribute values.
            let start = i;
            let mut j = i + 1;
            let mut quote = 0u8;
            while j < n {
                let c = bytes[j];
                if quote != 0 {
                    if c == quote {
                        quote = 0;
                    }
                } else if c == b'"' || c == b'\'' {
                    quote = c;
                } else if c == b'>' {
                    j += 1;
                    break;
                }
                j += 1;
            }
            let raw = &input[start..j.min(n)];
            let inner = raw.trim_start_matches('<').trim_end_matches('>');
            let name = tag_name(inner);

            if inner.starts_with('/') {
                out.push(Tok::Close(name, raw));
            } else if inner.trim_end().ends_with('/') {
                out.push(Tok::SelfClose(raw));
            } else {
                out.push(Tok::Open(name, raw));
            }
            i = j;
        } else {
            let start = i;
            while i < n && bytes[i] != b'<' {
                i += 1;
            }
            out.push(Tok::Text(&input[start..i]));
        }
    }
    out
}

/// Collapse runs of whitespace to single spaces and trim.
fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Re-indent a token stream by nesting depth (2 spaces/level), collapsing
/// insignificant whitespace and inlining `<tag>text</tag>`.
///
/// # Arguments
/// * `input` - the raw markup.
/// * `is_html` - lenient mode: honor void elements and tolerate unmatched closes.
///
/// # Returns
/// The formatted markup, or `Err(msg)` when `is_html` is `false` and a tag is
/// mismatched or left unclosed.
fn format_markup(input: &str, is_html: bool) -> Result<String, String> {
    let toks = scan(input);
    let mut lines: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut stack: Vec<String> = Vec::new();

    let push = |lines: &mut Vec<String>, depth: usize, content: String| {
        lines.push(format!("{}{}", "  ".repeat(depth), content));
    };

    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            Tok::Text(raw) => {
                let t = collapse_ws(raw);
                if !t.is_empty() {
                    push(&mut lines, depth, t);
                }
                i += 1;
            }
            Tok::Comment(raw) | Tok::Decl(raw) | Tok::SelfClose(raw) => {
                push(&mut lines, depth, raw.trim().to_string());
                i += 1;
            }
            Tok::Open(name, raw) => {
                // HTML void element: emit like a self-closing tag.
                if is_html && is_void(name) {
                    push(&mut lines, depth, raw.trim().to_string());
                    i += 1;
                    continue;
                }

                // Inline a `<tag>text</tag>` triple onto one line.
                if let (Some(Tok::Text(text)), Some(Tok::Close(cname, craw))) =
                    (toks.get(i + 1), toks.get(i + 2))
                {
                    let inner = collapse_ws(text);
                    if !inner.is_empty() && cname.eq_ignore_ascii_case(name) {
                        push(
                            &mut lines,
                            depth,
                            format!("{}{}{}", raw.trim(), inner, craw.trim()),
                        );
                        i += 3;
                        continue;
                    }
                }

                push(&mut lines, depth, raw.trim().to_string());
                depth += 1;
                stack.push((*name).to_string());
                i += 1;
            }
            Tok::Close(name, raw) => {
                if is_html {
                    if stack.last().is_some_and(|o| o.eq_ignore_ascii_case(name)) {
                        stack.pop();
                    }
                } else {
                    match stack.pop() {
                        Some(open) if open.eq_ignore_ascii_case(name) => {}
                        Some(open) => {
                            return Err(format!("Mismatched </{name}>, expected </{open}>"));
                        }
                        None => return Err(format!("Unexpected </{name}>")),
                    }
                }
                depth = depth.saturating_sub(1);
                push(&mut lines, depth, raw.trim().to_string());
                i += 1;
            }
        }
    }

    if !is_html && !stack.is_empty() {
        return Err(format!("Unclosed <{}>", stack.last().unwrap()));
    }

    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_nested_is_indented() {
        let src = "<root><a><b>1</b></a></root>";
        let out = format_xml(src).unwrap();
        assert_eq!(out, "<root>\n  <a>\n    <b>1</b>\n  </a>\n</root>");
    }

    #[test]
    fn xml_inlines_text_only_element() {
        let src = "<user><name>John Doe</name></user>";
        let out = format_xml(src).unwrap();
        assert_eq!(out, "<user>\n  <name>John Doe</name>\n</user>");
    }

    #[test]
    fn xml_collapses_whitespace_and_reflows() {
        let src = "<a>\n\n   <b>  x  </b>\n</a>";
        let out = format_xml(src).unwrap();
        assert_eq!(out, "<a>\n  <b>x</b>\n</a>");
    }

    #[test]
    fn xml_ignores_gt_inside_attributes() {
        let src = r#"<a t="1>2"><b>ok</b></a>"#;
        let out = format_xml(src).unwrap();
        assert_eq!(out, "<a t=\"1>2\">\n  <b>ok</b>\n</a>");
    }

    #[test]
    fn xml_reports_mismatch() {
        assert!(format_xml("<a><b></a></b>").is_err());
        assert!(format_xml("<a>").is_err());
    }

    #[test]
    fn html_void_elements_do_not_nest() {
        let src = "<div><br><img src=\"x\"><p>hi</p></div>";
        let out = format_html(src).unwrap();
        assert_eq!(out, "<div>\n  <br>\n  <img src=\"x\">\n  <p>hi</p>\n</div>");
    }

    #[test]
    fn html_tolerates_unmatched_close() {
        // Should not error even though the markup is not well-formed.
        assert!(format_html("<div>text</span>").is_ok());
    }

    #[test]
    fn self_closing_and_comment_kept() {
        let src = "<root><!-- note --><item/></root>";
        let out = format_xml(src).unwrap();
        assert_eq!(out, "<root>\n  <!-- note -->\n  <item/>\n</root>");
    }
}
