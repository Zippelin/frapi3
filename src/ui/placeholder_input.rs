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
    Id, Popup, Response, ScrollArea, Ui,
    text::{CCursor, CCursorRange},
    widgets::text_edit::TextEditState,
};

use crate::ui::dropdown::{dropdown_popup_style, popup_frame};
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
            .map(|p| suggestions(text, p, &read_suggestions(ui)))
            .unwrap_or_default();
        let should_open = !picks.is_empty();
        ui.data_mut(|d| {
            d.insert_temp(open_key, should_open);
            if let Some(placeholder) = placeholder {
                d.insert_temp(state_key, PopupState { picks, placeholder });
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

    let chosen = Popup::from_response(resp)
        .open(true)
        .frame(popup_frame(theme))
        .style(dropdown_popup_style(theme))
        .width(resp.rect.width())
        .show(|ui| {
            let mut chosen: Option<Pick> = None;
            ScrollArea::vertical().max_height(220.).show(ui, |ui| {
                for pick in &popup.picks {
                    if ui.selectable_label(false, pick.label()).clicked() {
                        chosen = Some(pick.clone());
                    }
                }
            });
            chosen
        })
        .and_then(|inner| inner.inner);

    if let Some(pick) = chosen {
        let (new_text, caret_byte) = match pick {
            Pick::Container(name) => apply_container(text, &popup.placeholder, &name),
            Pick::Key(key) => apply_key(text, &popup.placeholder, &key),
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

    // No click this frame. If focus has left the field (and didn't land on an
    // item above), close the popup so a click elsewhere dismisses it.
    if !resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(open_key, false));
    }
    false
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
    /// Byte offset of the `.` separating container from key, when present.
    dot: Option<usize>,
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
    let inner = &text[inner_start..caret_byte];
    // A `}}` between the braces and the caret means the caret is past a closed
    // placeholder, not inside an open one.
    if inner.contains("}}") {
        return None;
    }
    let dot = inner.find('.').map(|d| inner_start + d);
    Some(Context {
        inner_start,
        caret_byte,
        dot,
    })
}

/// Candidates for the caret's placeholder: container names before the dot, that
/// container's keys after it. Prefix-matched case-insensitively; names/keys are
/// returned verbatim (already uppercase).
fn suggestions(text: &str, ctx: &Context, env: &EnvSuggestions) -> Vec<Pick> {
    match ctx.dot {
        None => {
            let prefix = text[ctx.inner_start..ctx.caret_byte].to_uppercase();
            env.iter()
                .filter(|(name, _)| name.to_uppercase().starts_with(&prefix))
                .map(|(name, _)| Pick::Container(name.clone()))
                .collect()
        }
        Some(dot) => {
            let container = text[ctx.inner_start..dot].to_uppercase();
            let key_prefix = text[dot + 1..ctx.caret_byte].to_uppercase();
            env.iter()
                .find(|(name, _)| name.to_uppercase() == container)
                .map(|(_, keys)| {
                    keys.iter()
                        .filter(|k| k.to_uppercase().starts_with(&key_prefix))
                        .map(|k| Pick::Key(k.clone()))
                        .collect()
                })
                .unwrap_or_default()
        }
    }
}

/// Insert `"}}"` at `caret` unless the text there already closes the placeholder.
fn ensure_close(mut s: String, caret: usize) -> String {
    if !s[caret..].starts_with("}}") {
        s.insert_str(caret, "}}");
    }
    s
}

/// Replace the typed container prefix with `name.`, leaving the caret right after
/// the dot so the key menu opens next.
///
/// # Returns
/// `(new_text, caret_byte)`.
fn apply_container(text: &str, ctx: &Context, name: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len() + name.len() + 3);
    out.push_str(&text[..ctx.inner_start]);
    out.push_str(name);
    out.push('.');
    let caret = out.len();
    out.push_str(&text[ctx.caret_byte..]);
    let out = ensure_close(out, caret);
    (out, caret)
}

/// Replace the typed key prefix with `key`, ensure the placeholder is closed,
/// and leave the caret just past the `}}` (a completed reference).
///
/// # Returns
/// `(new_text, caret_byte)`.
fn apply_key(text: &str, ctx: &Context, key: &str) -> (String, usize) {
    let dot = ctx.dot.expect("apply_key requires a dot in the context");
    let mut out = String::with_capacity(text.len() + key.len() + 2);
    out.push_str(&text[..dot + 1]);
    out.push_str(key);
    let after_key = out.len();
    out.push_str(&text[ctx.caret_byte..]);
    let out = ensure_close(out, after_key);
    // Past the closing braces `ensure_close` guarantees at `after_key`.
    (out, after_key + 2)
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
        // Inside, no dot.
        assert_eq!(
            context("{{AP", 4),
            Some(Context {
                inner_start: 2,
                caret_byte: 4,
                dot: None
            })
        );
        // Inside, with dot.
        assert_eq!(
            context("{{API.HO", 8),
            Some(Context {
                inner_start: 2,
                caret_byte: 8,
                dot: Some(5)
            })
        );
        // Outside: caret past a closed placeholder.
        assert_eq!(context("{{API.HOST}}/v1", 15), None);
        // Outside: no braces at all.
        assert_eq!(context("plain", 5), None);
    }

    /// `suggestions` at the caret, deriving the context from the text.
    fn suggest_at(text: &str, caret: usize, env: &EnvSuggestions) -> Vec<Pick> {
        suggestions(text, &context(text, caret).unwrap(), env)
    }

    #[test]
    fn suggestions_filter_by_prefix() {
        let env = env();
        // Container prefix.
        assert_eq!(
            suggest_at("{{A", 3, &env),
            vec![Pick::Container("API".into())]
        );
        // Empty prefix → all containers.
        assert_eq!(
            suggest_at("{{", 2, &env),
            vec![Pick::Container("API".into()), Pick::Container("DB".into())]
        );
        // Keys of a container.
        assert_eq!(
            suggest_at("{{API.T", 7, &env),
            vec![Pick::Key("TOKEN".into())]
        );
    }

    #[test]
    fn apply_container_inserts_name_dot_and_closes() {
        // `{{AP|}}` → click API.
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
    fn apply_key_completes_and_moves_past_braces() {
        // `{{API.HO|}}` → click HOST.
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
