//! A reusable suggestion popup: a list of options anchored under a widget
//! (typically a text field), navigable by mouse and keyboard, styled like the
//! app's other dropdowns.
//!
//! Selection works by click or by keyboard — Up/Down move the highlight, Enter
//! chooses it. Because a focused single-line [`egui::TextEdit`] would otherwise
//! grab those keys (arrows move its caret, Enter blurs it), the navigation keys
//! must be taken *before* any field is drawn: call [`consume_navigation`] once
//! per frame at the top of the UI. [`show`] then reads the stashed intent.
//!
//! Two width policies (see [`Width`]): match the anchoring field, or fit the
//! longest option (capped to the screen edge, wrapping longer options).

use egui::{
    Align, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Key, Layout, Margin, Modifiers,
    Popup, PopupAnchor, Rect, Response, RichText, ScrollArea, Stroke, TextWrapMode, Ui, pos2,
};

use crate::ui::dropdown::dropdown_popup_style;
use crate::ui::theme::FrapiTheme;

/// Corner radius shared with the app's dropdowns.
const RADIUS: u8 = 6;
/// Inner margin around the popup content.
const MARGIN: i8 = 6;

/// How wide the popup should be.
#[derive(Clone, Copy)]
pub enum Width {
    /// Match the anchoring field's width — a plain list of options.
    Field,
    /// Fit the longest option (never narrower than the field), capped to the
    /// screen edge; options longer than the cap wrap. Good for partial-text
    /// completion where an option can be long.
    Content,
}

/// Per-option styling for [`show`] / [`field_dropdown`]. The default renders
/// options in the popup's ambient style; set `colors` to tint each option and
/// `size` for a larger font (e.g. the method dropdown coloring each verb).
#[derive(Clone, Default)]
pub struct ItemStyle {
    /// Text color per option, indexed like the options slice. Missing/empty
    /// entries fall back to the ambient color.
    pub colors: Vec<Color32>,
    /// Font size in points; `0.` keeps the popup default.
    pub size: f32,
}

/// The navigation keys pressed this frame while a suggestion popup was open.
#[derive(Clone, Copy, Default)]
struct Nav {
    down: bool,
    up: bool,
    enter: bool,
}

impl Nav {
    fn any(self) -> bool {
        self.down || self.up || self.enter
    }
}

/// egui-memory key holding the id of the field whose popup is currently open.
fn open_field_key() -> Id {
    Id::new("suggest-open-field")
}

/// Per-field key for the stashed [`Nav`] intent.
fn nav_key(field_id: Id) -> Id {
    field_id.with("suggest-nav")
}

/// Per-field key for the highlighted option index.
fn highlight_key(field_id: Id) -> Id {
    field_id.with("suggest-highlight")
}

/// Take the popup's navigation keys (Up/Down/Enter) before any text field can
/// act on them, and stash the intent for [`show`].
///
/// Call once per frame, at the top of the UI, before widgets are drawn. It only
/// does anything while a suggestion popup is open (a field registered itself via
/// [`show`] last frame), so ordinary Enter/arrow handling elsewhere is
/// unaffected.
pub fn consume_navigation(ui: &Ui) {
    let key = open_field_key();
    let open_field: Option<Id> = ui.data(|d| d.get_temp(key));
    // Clear it; `show` re-registers this frame if the popup is still open.
    ui.data_mut(|d| d.remove::<Id>(key));

    let Some(field_id) = open_field else {
        return;
    };

    let nav = ui.input_mut(|i| Nav {
        down: i.consume_key(Modifiers::NONE, Key::ArrowDown),
        up: i.consume_key(Modifiers::NONE, Key::ArrowUp),
        enter: i.consume_key(Modifiers::NONE, Key::Enter),
    });
    if nav.any() {
        ui.data_mut(|d| d.insert_temp(nav_key(field_id), nav));
    }
}

/// Show `options` in a popup anchored under `anchor` while `open`.
///
/// Handles keyboard navigation (via [`consume_navigation`]), mouse hover to move
/// the highlight, and click/Enter to choose. Re-focuses `anchor` after a choice.
///
/// # Arguments
/// * `preferred` - the option to focus by default (e.g. the one matching what's
///   typed). It becomes the highlight whenever it changes; between changes the
///   highlight follows the user's keyboard/mouse.
///
/// # Returns
/// The index of the option chosen this frame, or `None`.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    anchor: &Response,
    options: &[String],
    open: bool,
    preferred: usize,
    width: Width,
    item_style: &ItemStyle,
    theme: &FrapiTheme,
) -> Option<usize> {
    if !open || options.is_empty() {
        return None;
    }
    let n = options.len();
    let preferred = preferred.min(n - 1);
    let hl_key = highlight_key(anchor.id);
    let pref_key = anchor.id.with("suggest-preferred");

    // Focus the preferred option whenever it changes; otherwise keep where the
    // user's keyboard/mouse left the highlight.
    let mut highlight = if ui.data(|d| d.get_temp::<usize>(pref_key)) == Some(preferred) {
        ui.data(|d| d.get_temp::<usize>(hl_key))
            .unwrap_or(preferred)
            .min(n - 1)
    } else {
        preferred
    };
    ui.data_mut(|d| d.insert_temp(pref_key, preferred));

    // Register as the open field so `consume_navigation` grabs the keys next
    // frame, keeping them away from the focused text field.
    ui.data_mut(|d| d.insert_temp(open_field_key(), anchor.id));

    // Apply the navigation intent stashed at the top of this frame.
    let mut keyboard_choice = None;
    let mut used_keyboard = false;
    if let Some(nav) = ui.data(|d| d.get_temp::<Nav>(nav_key(anchor.id))) {
        if nav.down {
            highlight = (highlight + 1) % n;
            used_keyboard = true;
        }
        if nav.up {
            highlight = (highlight + n - 1) % n;
            used_keyboard = true;
        }
        if nav.enter {
            keyboard_choice = Some(highlight);
        }
        ui.data_mut(|d| d.remove::<Nav>(nav_key(anchor.id)));
    }

    // The field's border/expansion draws its frame ~1px inside its rect, so
    // shrink the anchor to match — otherwise the popup is a pixel or two wider
    // than the field's visible border.
    let field = anchor.rect.shrink2(egui::vec2(1., 0.));

    // Target visible width of the whole popup.
    let outer = match width {
        Width::Field => field.width(),
        Width::Content => content_width(ui, anchor, options, theme).max(field.width()),
    };
    // The frame draws its inner margin *around* the content, so the content must
    // be narrower by that much for the visible popup to equal `outer` (otherwise
    // the popup ends up wider than the field).
    let inner = (outer - 2. * MARGIN as f32).max(40.);

    // "Glued" look: the popup abuts the field (no gap) with square top corners
    // and — after drawing — no top border, so field + popup read as one widget.
    let fill = theme.style().color().panel().elevated();
    let frame = Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius {
            nw: 0,
            ne: 0,
            sw: RADIUS,
            se: RADIUS,
        })
        .inner_margin(Margin::same(MARGIN));

    let mut clicked = None;
    let popup = Popup::from_response(anchor)
        // Anchor to the field's visible rect (shrunk to its border), not the
        // larger interaction rect `from_response` uses by default — otherwise
        // the popup is positioned a couple px wider than the field's border.
        .anchor(PopupAnchor::ParentRect(field))
        .open(true)
        .gap(0.0)
        .frame(frame)
        .style(dropdown_popup_style(theme))
        .width(inner)
        .show(|ui| {
            // Force the width: a bare `.width()` is only a hint the ScrollArea
            // would shrink back to content, leaving the popup narrow.
            ui.set_min_width(inner);
            ScrollArea::vertical()
                .max_height(220.)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
                    ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                        for (i, option) in options.iter().enumerate() {
                            let mut rich = RichText::new(option);
                            if let Some(color) = item_style.colors.get(i).copied() {
                                rich = rich.color(color);
                            }
                            if item_style.size > 0. {
                                rich = rich.size(item_style.size);
                            }
                            let item = ui.selectable_label(i == highlight, rich);
                            if item.clicked() {
                                clicked = Some(i);
                            }
                            // Mouse moves the highlight, unless the keyboard just did.
                            if !used_keyboard && item.hovered() {
                                highlight = i;
                            }
                            if used_keyboard && i == highlight {
                                item.scroll_to_me(Some(Align::Center));
                            }
                        }
                    });
                });
        });

    // Erase the popup's top border so it glues seamlessly to the field above.
    if let Some(popup) = &popup {
        let rect = popup.response.rect;
        ui.ctx().layer_painter(popup.response.layer_id).rect_filled(
            Rect::from_min_max(rect.left_top(), pos2(rect.right(), rect.top() + 1.5)),
            CornerRadius::ZERO,
            fill,
        );
    }

    ui.data_mut(|d| d.insert_temp(hl_key, highlight));

    let choice = clicked.or(keyboard_choice);
    if choice.is_some() {
        anchor.request_focus();
        ui.data_mut(|d| {
            d.remove::<usize>(hl_key);
            d.remove::<usize>(pref_key);
            d.remove::<Id>(open_field_key());
        });
    }
    choice
}

/// A focus-driven suggestion dropdown for a text field: while `anchor` is
/// focused it lists `options`, focusing the one matching `text`, and returns the
/// chosen index. Unlike [`show`] it manages its own open state and caches the
/// options, so a click that blurs the field (egui reports `has_focus() == false`
/// that frame) still registers — the same trick the placeholder popup uses.
///
/// Meant to sit alongside the `{{…}}` completion popup on the same field: the
/// caller draws this only when that popup isn't taking the field, so at most one
/// of them renders per frame.
///
/// `toggle_open` is an explicit reopen signal (e.g. the method field's dropdown
/// caret): passing `true` re-arms the dropdown even while the field stays focused
/// after a pick, which the focus/type triggers alone can't do.
#[allow(clippy::too_many_arguments)]
pub fn field_dropdown(
    ui: &mut Ui,
    anchor: &Response,
    text: &str,
    options: &[String],
    width: Width,
    item_style: &ItemStyle,
    toggle_open: bool,
    theme: &FrapiTheme,
) -> Option<usize> {
    let open_key = anchor.id.with("field-dropdown-open");
    let opts_key = anchor.id.with("field-dropdown-opts");
    // Set on a pick to keep the dropdown closed afterwards (otherwise it would
    // re-arm every frame while the field stays focused). Cleared when the user
    // interacts again — types, leaves and re-enters, or hits the caret button.
    let suppress_key = anchor.id.with("field-dropdown-suppress");

    // An explicit toggle (the caret) reopens even on the still-focused field:
    // clear the suppression and make sure the field is focused so the cache
    // refreshes below.
    if toggle_open {
        ui.data_mut(|d| d.remove::<bool>(suppress_key));
        anchor.request_focus();
    }

    // While focused (or just reopened), cache the options + the match to focus +
    // the open flag.
    if anchor.has_focus() || toggle_open {
        let reinteracted = anchor.changed() || anchor.gained_focus() || toggle_open;
        if reinteracted {
            ui.data_mut(|d| d.remove::<bool>(suppress_key));
        }
        let suppressed = ui.data(|d| d.get_temp::<bool>(suppress_key)).unwrap_or(false);
        let preferred = preferred_match(text, options);
        ui.data_mut(|d| {
            d.insert_temp(open_key, !suppressed && !options.is_empty());
            d.insert_temp(opts_key, (options.to_vec(), preferred));
        });
    }

    // Render from the cache regardless of focus, so the click frame still works.
    let open = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
    let (cached, preferred) = ui.data(|d| d.get_temp::<(Vec<String>, usize)>(opts_key))?;
    if !open || cached.is_empty() {
        return None;
    }

    // `show` re-focuses the anchor on a pick; suppress the dropdown so it doesn't
    // immediately reopen on the still-focused field.
    let chosen = show(ui, anchor, &cached, true, preferred, width, item_style, theme);
    if chosen.is_some() {
        ui.data_mut(|d| {
            d.insert_temp(open_key, false);
            d.insert_temp(suppress_key, true);
        });
        return chosen;
    }
    // Close once focus has left without a pick (a click elsewhere dismisses it).
    if !anchor.has_focus() {
        ui.data_mut(|d| d.insert_temp(open_key, false));
    }
    None
}

/// Whether [`field_dropdown`]'s popup is currently open for the field `id`.
///
/// Reflects last frame's state, so a field can look it up *before* drawing (to
/// square its bottom corners while the dropdown is glued beneath it).
pub fn dropdown_is_open(ui: &Ui, id: Id) -> bool {
    ui.data(|d| d.get_temp::<bool>(id.with("field-dropdown-open")))
        .unwrap_or(false)
}

/// Index of the first option whose uppercase starts with `text`; `0` when the
/// text is empty or nothing matches (so the list stays focused at the top).
fn preferred_match(text: &str, options: &[String]) -> usize {
    let needle = text.trim().to_uppercase();
    if needle.is_empty() {
        return 0;
    }
    options
        .iter()
        .position(|o| o.to_uppercase().starts_with(&needle))
        .unwrap_or(0)
}

/// Width for [`Width::Content`]: the longest option plus padding, capped so the
/// popup (anchored at the field's left) stays on screen.
fn content_width(ui: &Ui, anchor: &Response, options: &[String], theme: &FrapiTheme) -> f32 {
    // Measure with the popup's own font (see `dropdown_popup_style`: JB Mono 11).
    let font = FontId::new(
        11.,
        FontFamily::Name(theme.style().font().jb_mono_regular().into()),
    );
    let longest = options
        .iter()
        .map(|option| {
            ui.painter()
                .layout_no_wrap(option.clone(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0_f32, f32::max);

    // Frame margin + item padding + a little slack for the scrollbar.
    let content = longest + 40.;
    let max = (ui.ctx().content_rect().right() - anchor.rect.left() - 8.).max(120.);
    content.min(max)
}
