//! Editor assistance for `{{CONTAINER.KEY}}` placeholders in the fields that
//! accept them (request URL, headers, auth, mock-server URI).
//!
//! Two behaviors, layered on top of the existing highlighting without changing
//! how a field is built:
//! * **Auto-pairing** — typing the second `{` of `{{` inserts a matching `}}`
//!   and keeps the caret between them.
//! * **Completion** — while the caret is inside a `{{…}}`, a popup lists the
//!   available container names (before the dot) or that container's keys (after
//!   it); clicking one inserts it.
//!
//! The caret is read and moved through [`TextEditState`] by the field's response
//! id, so call sites keep their `ui.add_sized(build_*(…))` exactly as they are.
//! The available containers/keys are published once per frame into egui memory
//! by [`publish_suggestions`] (from `FrapiUI::update`, which has the state) and
//! read back here, so the deeply-nested field draw fns don't need a new
//! parameter.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Id, Rect, Response, Stroke, Ui, pos2,
    text::{CCursor, CCursorRange},
    widgets::text_edit::TextEditState,
};

use crate::ui::theme::FrapiTheme;

/// Per-container `(name, keys)` used to populate the completion popup.
pub type EnvSuggestions = Vec<(String, Vec<String>)>;

/// egui-memory key under which the current frame's [`EnvSuggestions`] live.
fn suggestions_id() -> Id {
    Id::new("env-suggestions-snapshot")
}

/// Publish the container/key snapshot for this frame. Call once, where the state
/// is in scope, before the fields are drawn.
pub fn publish_suggestions(ui: &Ui, snapshot: EnvSuggestions) {
    ui.data_mut(|d| d.insert_temp(suggestions_id(), Arc::new(snapshot)));
}

fn read_suggestions(ui: &Ui) -> Arc<EnvSuggestions> {
    ui.data(|d| d.get_temp::<Arc<EnvSuggestions>>(suggestions_id()))
        .unwrap_or_default()
}

/// What the popup needs to render and to apply a click, cached in egui memory so
/// the popup survives the click frame — clicking an item blurs the TextEdit, and
/// without the cache the field's `has_focus()` would already be false and the
/// popup would vanish before the click is handled.
#[derive(Clone)]
struct PopupState {
    picks: Vec<Pick>,
    placeholder: Context,
    /// Index of the option matching what's typed, to focus in the popup.
    preferred: usize,
}

/// Handle auto-pairing and completion for the field that produced `resp`, whose
/// buffer is `text`. Call immediately after the field's `add_sized`.
///
/// # Returns
/// `true` when it edited `text` (so the caller raises its usual change action);
/// the edit is applied to the buffer and shows next frame.
pub fn autocomplete(ui: &mut Ui, resp: &Response, text: &mut String, theme: &FrapiTheme) -> bool {
    let ctx = ui.ctx().clone();
    let open_key = resp.id.with("placeholder-popup-open");
    let state_key = resp.id.with("placeholder-popup-state");

    // 1. While the field is focused, refresh: auto-pair, recompute the context
    //    and suggestions, and cache them + the open flag. When unfocused we skip
    //    this and rely on the cache, so a click that steals focus still works.
    if resp.has_focus()
        && let Some(edit_state) = TextEditState::load(&ctx, resp.id)
        && let Some(range) = edit_state.cursor.char_range()
    {
        let caret_byte = byte_of_char(text, range.primary.index);

        // Auto-pair: typing the second `{` closes the braces, caret unchanged.
        if resp.changed()
            && let Some(at) = autopair_at(text, caret_byte)
        {
            text.insert_str(at, "}}");
            set_caret(&ctx, resp.id, edit_state, range.primary.index);
            ui.data_mut(|d| d.insert_temp(open_key, false));
            return true;
        }

        let placeholder = context(text, caret_byte);
        let picks = placeholder
            .as_ref()
            .map(|p| options(text, p, &read_suggestions(ui)))
            .unwrap_or_default();
        let preferred = placeholder
            .as_ref()
            .map(|p| preferred(text, p, &picks))
            .unwrap_or(0);
        let should_open = !picks.is_empty();
        ui.data_mut(|d| {
            d.insert_temp(open_key, should_open);
            if let Some(placeholder) = placeholder {
                d.insert_temp(
                    state_key,
                    PopupState {
                        picks,
                        placeholder,
                        preferred,
                    },
                );
            }
        });
    }

    // 2. Draw the popup from the cached state. This runs regardless of focus, so
    //    the frame where a click blurs the field still renders and handles it.
    let open = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
    let Some(popup) = ui.data(|d| d.get_temp::<PopupState>(state_key)) else {
        return false;
    };
    if !open {
        return false;
    }

    // Render through the shared suggestion widget (mouse + keyboard), matching
    // the field's width; options longer than it wrap.
    let labels: Vec<String> = popup.picks.iter().map(|p| p.label().to_owned()).collect();
    let chosen = crate::ui::suggest::show(
        ui,
        resp,
        &labels,
        true,
        popup.preferred,
        crate::ui::suggest::Width::Field,
        theme,
    );

    if let Some(idx) = chosen {
        let (new_text, caret_byte) = match &popup.picks[idx] {
            Pick::Container(name) => apply_container(text, &popup.placeholder, name),
            Pick::Key(key) => apply_key(text, &popup.placeholder, key),
        };
        *text = new_text;
        let caret_char = char_of_byte(text, caret_byte);
        // Restore focus and caret; the next focused frame recomputes whether the
        // popup stays open (container → keys) or closes (key → done).
        resp.request_focus();
        if let Some(edit_state) = TextEditState::load(&ctx, resp.id) {
            set_caret(&ctx, resp.id, edit_state, caret_char);
        }
        return true;
    }

    // No choice this frame. If focus has left the field, close the popup so a
    // click elsewhere dismisses it.
    if !resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(open_key, false));
    }
    false
}

/// Whether the completion popup is currently open for the field `id`.
fn popup_is_open(ui: &Ui, id: Id) -> bool {
    ui.data(|d| d.get_temp::<bool>(id.with("placeholder-popup-open")))
        .unwrap_or(false)
}

/// When the completion popup is open under `resp`, paint over the field's bottom
/// so it reads as glued to the popup below: square bottom corners and no bottom
/// border. Call at the field's site right after [`autocomplete`].
///
/// # Arguments
/// * `fill` - the field's own background, so the correction blends in.
/// * `stroke` - the field's side border, continued straight to the bottom;
///   `Stroke::NONE` when the field has no border.
/// * `radius` - how much bottom rounding to cover.
pub fn glue_field_bottom(ui: &Ui, resp: &Response, fill: Color32, stroke: Stroke, radius: f32) {
    if !popup_is_open(ui, resp.id) {
        return;
    }
    let r = resp.rect;
    let painter = ui.painter();
    // Cover the rounded bottom corners and the bottom border with the field bg.
    painter.rect_filled(
        Rect::from_min_max(
            pos2(r.left(), r.bottom() - radius),
            pos2(r.right(), r.bottom() + 1.),
        ),
        CornerRadius::ZERO,
        fill,
    );
    // Continue the side borders straight to the bottom (no bottom edge drawn).
    if stroke.width > 0. {
        painter.vline(
            r.left() + stroke.width / 2.,
            (r.bottom() - radius)..=r.bottom(),
            stroke,
        );
        painter.vline(
            r.right() - stroke.width / 2.,
            (r.bottom() - radius)..=r.bottom(),
            stroke,
        );
    }
}

/// Move the field's caret to `caret_char` and persist it (takes effect next
/// frame, once the buffer edit has been laid out).
fn set_caret(ctx: &egui::Context, id: Id, mut state: TextEditState, caret_char: usize) {
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(caret_char))));
    state.store(ctx, id);
}

// --- Pure logic (unit-tested below) ------------------------------------------

/// One completion candidate.
#[derive(Clone, Debug, PartialEq)]
enum Pick {
    /// A container name; inserting it appends a `.`.
    Container(String),
    /// A key within the current container.
    Key(String),
}

impl Pick {
    fn label(&self) -> &str {
        match self {
            Pick::Container(s) | Pick::Key(s) => s,
        }
    }
}

/// The open placeholder the caret sits in.
#[derive(Clone, Debug, PartialEq)]
struct Context {
    /// Byte offset just past the opening `{{`.
    inner_start: usize,
    /// Byte offset of the caret.
    caret_byte: usize,
    /// Byte offset where the inner content ends: the `}}` when `closed`, else
    /// where the run stops (a following `{{`, or end of string).
    inner_end: usize,
    /// Whether a real `}}` closes this placeholder at `inner_end`.
    closed: bool,
    /// Byte offset of the first `.` in `[inner_start, inner_end)`, when present.
    dot: Option<usize>,
}

impl Context {
    /// Whether the caret is in the key part (past the dot).
    fn in_key(&self) -> bool {
        self.dot.is_some_and(|d| self.caret_byte > d)
    }
}

/// Byte offset of char index `char_idx` (clamped to `text.len()`).
fn byte_of_char(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(text.len())
}

/// Number of chars before byte offset `byte`.
fn char_of_byte(text: &str, byte: usize) -> usize {
    text[..byte].chars().count()
}

/// If the caret sits directly after `{{` and isn't already followed by a brace,
/// the byte offset at which to insert the closing `}}`.
fn autopair_at(text: &str, caret_byte: usize) -> Option<usize> {
    let before = &text[..caret_byte];
    if before.ends_with("{{") && !text[caret_byte..].starts_with('}') {
        Some(caret_byte)
    } else {
        None
    }
}

/// The open placeholder around the caret, or `None` when the caret is outside a
/// `{{…}}` (no unclosed `{{` before it).
fn context(text: &str, caret_byte: usize) -> Option<Context> {
    let before = &text[..caret_byte];
    let open = before.rfind("{{")?;
    let inner_start = open + 2;
    // A `}}` between the braces and the caret means the caret is past a closed
    // placeholder, not inside an open one.
    if text[inner_start..caret_byte].contains("}}") {
        return None;
    }
    // The placeholder ends at the first `}}` after the caret — unless another
    // `{{` opens first, in which case this one is unclosed.
    let after = &text[caret_byte..];
    let (inner_end, closed) = match (after.find("}}"), after.find("{{")) {
        (Some(c), Some(o)) if o < c => (caret_byte, false),
        (Some(c), _) => (caret_byte + c, true),
        (None, Some(_)) => (caret_byte, false),
        (None, None) => (text.len(), false),
    };
    let dot = text[inner_start..inner_end]
        .find('.')
        .map(|d| inner_start + d);
    Some(Context {
        inner_start,
        caret_byte,
        inner_end,
        closed,
        dot,
    })
}

/// Every candidate for the caret's placeholder: all container names before the
/// dot, or all keys of the named container after it. No prefix filtering — the
/// full list is shown and the match is focused (see [`preferred`]). Names/keys
/// are returned verbatim (already uppercase).
fn options(text: &str, ctx: &Context, env: &EnvSuggestions) -> Vec<Pick> {
    if ctx.in_key() {
        let dot = ctx.dot.expect("in_key implies a dot");
        let container = text[ctx.inner_start..dot].to_uppercase();
        env.iter()
            .find(|(name, _)| name.to_uppercase() == container)
            .map(|(_, keys)| keys.iter().map(|k| Pick::Key(k.clone())).collect())
            .unwrap_or_default()
    } else {
        env.iter()
            .map(|(name, _)| Pick::Container(name.clone()))
            .collect()
    }
}

/// Index of the option matching what's typed so far, so the popup can focus it.
/// Falls back to `0` when nothing is typed or nothing matches.
fn preferred(text: &str, ctx: &Context, picks: &[Pick]) -> usize {
    let prefix = if ctx.in_key() {
        text[ctx.dot.expect("in_key implies a dot") + 1..ctx.caret_byte].to_uppercase()
    } else {
        text[ctx.inner_start..ctx.caret_byte].to_uppercase()
    };
    if prefix.is_empty() {
        return 0;
    }
    picks
        .iter()
        .position(|p| p.label().to_uppercase().starts_with(&prefix))
        .unwrap_or(0)
}

/// Byte where the text trailing the placeholder begins (past its `}}`).
fn tail_start(ctx: &Context) -> usize {
    if ctx.closed {
        ctx.inner_end + 2
    } else {
        ctx.inner_end
    }
}

/// Replace the whole container part with `name.`, keeping any existing `.key`
/// and the closing braces. Leaves the caret just after the dot so the key menu
/// opens next.
///
/// # Returns
/// `(new_text, caret_byte)`.
fn apply_container(text: &str, ctx: &Context, name: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len() + name.len() + 4);
    out.push_str(&text[..ctx.inner_start]);
    out.push_str(name);
    out.push('.');
    let caret = out.len();
    match ctx.dot {
        // Keep the existing `.key…}}` (its dot is replaced by the one above).
        Some(dot) => out.push_str(&text[dot + 1..]),
        // No dot yet: close the placeholder and keep whatever trailed it.
        None => {
            out.push_str("}}");
            out.push_str(&text[tail_start(ctx)..]);
        }
    }
    (out, caret)
}

/// Replace the whole key part with `key`, ensure the placeholder is closed, and
/// leave the caret just past the `}}` (a completed reference).
///
/// # Returns
/// `(new_text, caret_byte)`.
fn apply_key(text: &str, ctx: &Context, key: &str) -> (String, usize) {
    let dot = ctx.dot.expect("apply_key requires a dot in the context");
    let mut out = String::with_capacity(text.len() + key.len() + 2);
    out.push_str(&text[..dot + 1]);
    out.push_str(key);
    out.push_str("}}");
    let caret = out.len();
    out.push_str(&text[tail_start(ctx)..]);
    (out, caret)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> EnvSuggestions {
        vec![
            ("API".into(), vec!["HOST".into(), "TOKEN".into()]),
            ("DB".into(), vec!["URL".into()]),
        ]
    }

    #[test]
    fn autopair_only_right_after_double_brace() {
        assert_eq!(autopair_at("{{", 2), Some(2));
        assert_eq!(autopair_at("x{{", 3), Some(3));
        // Already closed → no pairing.
        assert_eq!(autopair_at("{{}}", 2), None);
        // Not right after `{{`.
        assert_eq!(autopair_at("{a", 2), None);
        assert_eq!(autopair_at("{{a", 3), None);
    }

    #[test]
    fn context_detects_open_placeholder_and_dot() {
        // Inside an unclosed run, no dot.
        assert_eq!(
            context("{{AP", 4),
            Some(Context {
                inner_start: 2,
                caret_byte: 4,
                inner_end: 4,
                closed: false,
                dot: None,
            })
        );
        // Inside a closed placeholder, caret mid-key: the whole `}}` is tracked.
        assert_eq!(
            context("{{API.HO}}", 8),
            Some(Context {
                inner_start: 2,
                caret_byte: 8,
                inner_end: 8,
                closed: true,
                dot: Some(5),
            })
        );
        // Outside: caret past a closed placeholder.
        assert_eq!(context("{{API.HOST}}/v1", 15), None);
        // Outside: no braces at all.
        assert_eq!(context("plain", 5), None);
    }

    /// Options at the caret, deriving the context from the text.
    fn options_at(text: &str, caret: usize, env: &EnvSuggestions) -> Vec<Pick> {
        options(text, &context(text, caret).unwrap(), env)
    }

    /// Preferred index at the caret.
    fn preferred_at(text: &str, caret: usize, env: &EnvSuggestions) -> usize {
        let ctx = context(text, caret).unwrap();
        preferred(text, &ctx, &options(text, &ctx, env))
    }

    #[test]
    fn options_show_all_regardless_of_prefix() {
        let env = env();
        // Container list is complete even when a prefix is typed.
        assert_eq!(
            options_at("{{A", 3, &env),
            vec![Pick::Container("API".into()), Pick::Container("DB".into())]
        );
        // Every key of the container, prefix notwithstanding.
        assert_eq!(
            options_at("{{API.T", 7, &env),
            vec![Pick::Key("HOST".into()), Pick::Key("TOKEN".into())]
        );
    }

    #[test]
    fn preferred_focuses_the_match() {
        let env = env();
        assert_eq!(preferred_at("{{D", 3, &env), 1); // DB
        assert_eq!(preferred_at("{{A", 3, &env), 0); // API
        assert_eq!(preferred_at("{{", 2, &env), 0); // no prefix → first
        assert_eq!(preferred_at("{{API.T", 7, &env), 1); // TOKEN
    }

    #[test]
    fn apply_container_inserts_name_dot_and_closes() {
        // `{{AP|}}` → choose API.
        let ctx = context("{{AP}}", 4).unwrap();
        let (out, caret) = apply_container("{{AP}}", &ctx, "API");
        assert_eq!(out, "{{API.}}");
        assert_eq!(caret, 6); // right after the dot
    }

    #[test]
    fn apply_container_adds_close_when_missing() {
        let ctx = context("{{AP", 4).unwrap();
        let (out, caret) = apply_container("{{AP", &ctx, "API");
        assert_eq!(out, "{{API.}}");
        assert_eq!(&out[caret..], "}}");
    }

    #[test]
    fn apply_container_keeps_existing_key() {
        // `{{AP|.HOST}}` → choose API: the `.HOST}}` survives.
        let ctx = context("{{AP.HOST}}", 4).unwrap();
        let (out, _) = apply_container("{{AP.HOST}}", &ctx, "API");
        assert_eq!(out, "{{API.HOST}}");
    }

    #[test]
    fn apply_key_replaces_whole_key_not_just_up_to_caret() {
        // Regression: caret in the *middle* of the key must replace the entire
        // key, not insert (which used to yield `{{API.HOSTST}}`).
        let ctx = context("{{API.HOST}}", 8).unwrap(); // caret at `HO|ST`
        let (out, caret) = apply_key("{{API.HOST}}", &ctx, "HOST");
        assert_eq!(out, "{{API.HOST}}");
        assert_eq!(caret, out.len()); // just past `}}`
    }

    #[test]
    fn apply_key_completes_and_moves_past_braces() {
        // `{{API.HO|}}` → choose HOST.
        let ctx = context("{{API.HO}}", 8).unwrap();
        let (out, caret) = apply_key("{{API.HO}}", &ctx, "HOST");
        assert_eq!(out, "{{API.HOST}}");
        assert_eq!(caret, out.len()); // just past `}}`
    }

    #[test]
    fn char_byte_roundtrip_handles_multibyte() {
        let s = "å{{"; // 'å' is 2 bytes
        // caret after `{{` is char index 3, byte index 4.
        assert_eq!(byte_of_char(s, 3), 4);
        assert_eq!(char_of_byte(s, 4), 3);
    }
}
