//! Virtualized read-only text view for response bodies.
//!
//! The view virtualizes at the level of *visual rows* (soft-wrapped lines), not
//! logical lines. With a monospace font, a logical line of `n` chars wrapped to
//! `w` chars per row occupies `ceil(n / w)` visual rows — pure arithmetic, so we
//! never have to lay out a whole line to know its height. Each frame we lay out
//! and paint only the visible visual rows, each of which is a small slice of a
//! logical line. This stays cheap even when the entire body is a single giant
//! line (minified JSON), which is the case that made naive per-line layout hang.
//!
//! Lines soft-wrap to the widget width (no horizontal scroll); logically it is
//! still one line, so selection is tracked by (logical line, column) and copy
//! only inserts `\n` between logical lines.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    num::NonZeroUsize,
    ops::Range,
    sync::Arc,
};

use egui::{
    Button, Color32, Event, FontFamily, FontId, Key, Painter, Popup, Pos2, Rect, ScrollArea, Sense,
    Stroke, Ui, pos2, text::LayoutJob, vec2,
};
use lru::LruCache;

use crate::{
    i18n::t,
    ui::{
        syntax::{Language, TokenKind, token_color, tokenize},
        theme::FrapiTheme,
    },
};

/// Tab key inserts this (soft tab); a literal `\t` would break the monospace
/// char-grid the view relies on for caret/selection math.
const TAB: &str = "  ";

/// Logical lines longer than this are not whole-line tokenized+cached; instead
/// each visible slice is tokenized on the fly. Keeps giant one-liners (minified
/// JSON) cheap, matching the view's "work ∝ visible rows" invariant.
const MAX_LINE_HIGHLIGHT: usize = 8192;

/// Syntax-highlighting parameters threaded to the painter.
struct Highlight {
    lang: Language,
    is_light: bool,
    cache_id: egui::Id,
}

/// Per-logical-line token spans, cached by (line content hash, language) so a
/// visible line is tokenized at most once regardless of how many frames or
/// visual rows it spans.
#[derive(Clone)]
struct HlCache(LruCache<(u64, Language), Arc<Vec<(Range<usize>, TokenKind)>>>);

impl Default for HlCache {
    fn default() -> Self {
        Self(LruCache::new(NonZeroUsize::new(1024).unwrap()))
    }
}

/// Hash a line's text to key its cached highlight spans.
fn hash_str(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Token spans for a whole logical line, memoized in egui memory.
fn cached_line_spans(
    ui: &mut Ui,
    cache_id: egui::Id,
    line: &str,
    lang: Language,
) -> Arc<Vec<(Range<usize>, TokenKind)>> {
    let key = (hash_str(line), lang);
    ui.data_mut(|d| {
        let cache = d.get_temp_mut_or_default::<HlCache>(cache_id);
        if let Some(v) = cache.0.get(&key) {
            return v.clone();
        }
        let v = Arc::new(tokenize(line, lang));
        cache.0.put(key, v.clone());
        v
    })
}

/// Append the part of each span within byte range `[lo, hi)` of `base` to `job`,
/// coloring by token kind.
fn append_spans(
    job: &mut LayoutJob,
    base: &str,
    spans: &[(Range<usize>, TokenKind)],
    lo: usize,
    hi: usize,
    font_id: &FontId,
    is_light: bool,
) {
    for (r, kind) in spans {
        let s = r.start.max(lo);
        let e = r.end.min(hi);
        if e <= s {
            continue;
        }
        job.append(
            &base[s..e],
            0.0,
            egui::TextFormat {
                font_id: font_id.clone(),
                color: token_color(*kind, is_light),
                ..Default::default()
            },
        );
    }
}

/// Shape the visible slice `[byte_lo, byte_hi)` of logical line `line`, colored
/// per the current language. Falls back to a single-color galley when there is
/// no language, and to per-slice tokenizing for very long lines.
#[allow(clippy::too_many_arguments)]
fn row_galley(
    ui: &mut Ui,
    text: &str,
    line_range: Range<usize>,
    byte_lo: usize,
    byte_hi: usize,
    font_id: &FontId,
    text_color: Color32,
    hl: &Highlight,
) -> Arc<egui::Galley> {
    let slice = text[byte_lo..byte_hi].to_owned();
    if hl.lang == Language::None {
        return ui.fonts_mut(|f| f.layout_no_wrap(slice, font_id.clone(), text_color));
    }

    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;

    if line_range.len() <= MAX_LINE_HIGHLIGHT {
        let line = &text[line_range.clone()];
        let spans = cached_line_spans(ui, hl.cache_id, line, hl.lang);
        let lo = byte_lo - line_range.start;
        let hi = byte_hi - line_range.start;
        append_spans(&mut job, line, &spans, lo, hi, font_id, hl.is_light);
    } else {
        // Giant line: tokenize just this slice (uncached).
        let spans = tokenize(&slice, hl.lang);
        append_spans(
            &mut job,
            &slice,
            &spans,
            0,
            slice.len(),
            font_id,
            hl.is_light,
        );
    }

    ui.fonts_mut(|f| f.layout_job(job))
}

/// A logical caret: a line and a character column within that line.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Caret {
    row: usize,
    col: usize,
}

impl Caret {
    /// `(row, col)`, for ordering two carets by document position.
    fn key(self) -> (usize, usize) {
        (self.row, self.col)
    }
}

/// Selection persisted in egui memory, in logical coordinates so it survives
/// scrolling the anchor out of view.
#[derive(Clone, Copy, Default)]
struct Selection {
    anchor: Caret,
    head: Caret,
    active: bool,
}

impl Selection {
    /// The selection's two ends in document order (start, end), regardless of
    /// which way it was dragged.
    fn ordered(self) -> (Caret, Caret) {
        if self.anchor.key() <= self.head.key() {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }

    /// Whether nothing is selected (inactive, or both ends coincide).
    fn is_empty(self) -> bool {
        !self.active || self.anchor == self.head
    }
}

/// Per logical line: byte range (newline excluded), character count, and whether
/// it is pure ASCII (so char index == byte index for O(1) slicing of huge lines).
#[derive(Clone)]
struct LineIndex {
    ranges: Vec<Range<usize>>,
    char_counts: Vec<usize>,
    ascii: Vec<bool>,
}

impl LineIndex {
    /// Number of logical lines.
    fn len(&self) -> usize {
        self.ranges.len()
    }

    /// Byte offset of the `char_idx`-th character of a line (clamped to the end).
    fn byte_of_char(&self, line: usize, char_idx: usize, text: &str) -> usize {
        let range = self.ranges[line].clone();
        let s = &text[range.clone()];
        if self.ascii[line] {
            range.start + char_idx.min(s.len())
        } else {
            range.start + s.char_indices().nth(char_idx).map_or(s.len(), |(b, _)| b)
        }
    }
}

/// Index every logical line's byte range, character count and ASCII-ness.
///
/// Recording ASCII-ness per line is what keeps column→byte conversion O(1) on
/// long ASCII lines instead of scanning `char_indices`.
fn build_line_index(text: &str) -> LineIndex {
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    let mut char_counts = Vec::new();
    let mut ascii = Vec::new();
    let mut start = 0;

    let mut push = |range: Range<usize>| {
        let line = &text[range.clone()];
        char_counts.push(line.chars().count());
        ascii.push(line.is_ascii());
        ranges.push(range);
    };

    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            let mut end = i;
            if end > start && bytes[end - 1] == b'\r' {
                end -= 1;
            }
            push(start..end);
            start = i + 1;
        }
    }
    push(start..text.len());

    LineIndex {
        ranges,
        char_counts,
        ascii,
    }
}

/// The line index for `text`, rebuilt only when the text changes.
///
/// Cached in egui memory keyed by widget id plus a hash of the text, so scrolling
/// and caret movement don't re-index the document.
fn cached_line_index(ui: &mut Ui, id: egui::Id, text: &str) -> Arc<LineIndex> {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let hash = hasher.finish();

    if let Some((cached_hash, index)) = ui.data(|d| d.get_temp::<(u64, Arc<LineIndex>)>(id))
        && cached_hash == hash
    {
        return index;
    }

    let index = Arc::new(build_line_index(text));
    ui.data_mut(|d| d.insert_temp(id, (hash, index.clone())));
    index
}

/// Cumulative visual-row offset before each logical line, for the current
/// `chars_per_row`. `visual_start[i]` is the first visual row of line `i`;
/// `visual_start[lines]` is the total number of visual rows.
/// Prefix sum of visual rows: `[0, rows(line0), rows(line0)+rows(line1), ...]`.
fn wrap_starts(index: &LineIndex, chars_per_row: usize) -> Vec<usize> {
    let mut visual_start = Vec::with_capacity(index.len() + 1);
    let mut acc = 0;
    visual_start.push(0);
    for &cc in &index.char_counts {
        acc += cc.div_ceil(chars_per_row).max(1);
        visual_start.push(acc);
    }
    visual_start
}

/// The wrapped (visual) rows for a logical line, memoized per (line, width).
fn cached_wrap(
    ui: &mut Ui,
    id: egui::Id,
    index: &LineIndex,
    text_hash: u64,
    chars_per_row: usize,
) -> Arc<Vec<usize>> {
    if let Some((h, cpr, starts)) = ui.data(|d| d.get_temp::<(u64, usize, Arc<Vec<usize>>)>(id))
        && h == text_hash
        && cpr == chars_per_row
    {
        return starts;
    }

    let starts = Arc::new(wrap_starts(index, chars_per_row));
    ui.data_mut(|d| d.insert_temp(id, (text_hash, chars_per_row, starts.clone())));
    starts
}

/// Locate the logical line owning visual row `vr` (binary search on the prefix
/// sum), returning `(line, sub_row)`.
fn locate(visual_start: &[usize], vr: usize) -> (usize, usize) {
    let line = visual_start.partition_point(|&s| s <= vr).saturating_sub(1);
    (line, vr - visual_start[line])
}

/// Slice a line by character columns rather than bytes.
fn char_slice(line: &str, start_col: usize, end_col: usize) -> &str {
    let byte_of = |col: usize| line.char_indices().nth(col).map_or(line.len(), |(b, _)| b);
    &line[byte_of(start_col)..byte_of(end_col)]
}

/// The selected text, joining across lines with `\n`.
///
/// # Returns
/// An empty string when the selection is empty.
fn selection_to_string(text: &str, index: &LineIndex, sel: Selection) -> String {
    let (a, b) = sel.ordered();
    let mut out = String::new();
    for row in a.row..=b.row {
        let Some(range) = index.ranges.get(row) else {
            break;
        };
        let line = &text[range.clone()];
        let start_col = if row == a.row { a.col } else { 0 };
        let end_col = if row == b.row {
            b.col
        } else {
            line.chars().count()
        };
        out.push_str(char_slice(line, start_col, end_col));
        if row != b.row {
            out.push('\n');
        }
    }
    out
}

/// Draw a virtualized, soft-wrapping, selectable, read-only text view.
pub fn draw_response_text(
    ui: &mut Ui,
    id_source: impl Hash,
    text: &str,
    lang: Language,
    theme: &FrapiTheme,
) {
    let font_id = FontId::new(
        12.0,
        FontFamily::Name(theme.style().font().jb_mono_regular().into()),
    );
    let text_color = theme.style().color().text().primary();
    let gutter_color = theme.style().color().text().muted();
    let selection_fill = theme
        .style()
        .color()
        .panel()
        .selection()
        .gamma_multiply(1.9);

    let base_id = ui.make_persistent_id(id_source);
    let idx_id = base_id.with("line-index");
    let wrap_id = base_id.with("wrap");
    let sel_id = base_id.with("selection");
    let hl = Highlight {
        lang,
        is_light: theme.is_light(),
        cache_id: base_id.with("highlight"),
    };

    let (row_height, char_w) = ui.fonts_mut(|f| {
        (
            f.row_height(&font_id),
            f.glyph_width(&font_id, '0').max(1.0),
        )
    });

    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let text_hash = hasher.finish();

    let index = cached_line_index(ui, idx_id, text);

    // Layout geometry: gutter for line numbers + soft-wrapped text column.
    let digits = index.len().to_string().len();
    let gutter_w = digits as f32 * char_w + 14.0;
    let text_pad = 6.0;
    let scrollbar_reserve = 14.0;

    let avail = ui.available_width();
    let content_w = (avail - scrollbar_reserve).max(gutter_w + text_pad + char_w);
    let text_x_off = gutter_w + text_pad;
    let chars_per_row = (((content_w - text_x_off) / char_w).floor() as usize).max(1);

    let visual_start = cached_wrap(ui, wrap_id, &index, text_hash, chars_per_row);
    let total_visual = *visual_start.last().unwrap_or(&1);

    let mut sel: Selection = ui.data(|d| d.get_temp(sel_id)).unwrap_or_default();

    ScrollArea::vertical()
        .id_salt(sel_id)
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let content_h = total_visual as f32 * row_height;
            let (rect, response) =
                ui.allocate_exact_size(vec2(content_w, content_h), Sense::click_and_drag());
            let origin = rect.min;
            let text_x = origin.x + text_x_off;

            // Screen position -> logical caret (arithmetic; monospace).
            let pos_to_caret = |p: Pos2| -> Caret {
                let vr = (((p.y - origin.y) / row_height).floor() as i64)
                    .clamp(0, total_visual as i64 - 1) as usize;
                let (line, sub) = locate(&visual_start, vr);
                let char_start = sub * chars_per_row;
                let local = (((p.x - text_x) / char_w).round() as i64).max(0) as usize;
                Caret {
                    row: line,
                    col: (char_start + local).min(index.char_counts[line]),
                }
            };

            // --- input ---
            let shift = ui.input(|i| i.modifiers.shift);
            if response.double_clicked() {
                if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                    let caret = pos_to_caret(p);
                    sel.anchor = Caret {
                        row: caret.row,
                        col: 0,
                    };
                    sel.head = Caret {
                        row: caret.row,
                        col: index.char_counts[caret.row],
                    };
                    sel.active = true;
                }
                response.request_focus();
            } else if response.drag_started() || response.clicked() {
                // For a drag, anchor at the actual press position: `drag_started`
                // only fires after egui's small movement threshold, by which time
                // `interact_pos` has already moved off the first character.
                let start = ui.input(|i| i.pointer.press_origin().or(i.pointer.interact_pos()));
                if let Some(p) = start {
                    let caret = pos_to_caret(p);
                    if shift && sel.active {
                        sel.head = caret;
                    } else {
                        sel.anchor = caret;
                        sel.head = caret;
                        sel.active = true;
                    }
                }
                response.request_focus();
            }
            if response.dragged() {
                if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                    sel.head = pos_to_caret(p);
                }
            }

            if response.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(Key::C)) {
                let copied = if sel.is_empty() {
                    text.to_owned()
                } else {
                    selection_to_string(text, &index, sel)
                };
                ui.ctx().copy_text(copied);
            }

            // right-click menu (read-only: no paste/cut), styled to match the
            // app's dropdown/popup look.
            Popup::context_menu(&response)
                .frame(crate::ui::dropdown::popup_frame(theme))
                .style(crate::ui::dropdown::dropdown_popup_style(theme))
                .show(|ui| {
                    if ui
                        .add_enabled(!sel.is_empty(), Button::new(t("text_menu.copy")))
                        .clicked()
                    {
                        ui.ctx().copy_text(selection_to_string(text, &index, sel));
                        ui.close();
                    }
                    if ui.button(t("text_menu.copy_all")).clicked() {
                        ui.ctx().copy_text(text.to_owned());
                        ui.close();
                    }
                    if ui.button(t("text_menu.select_all")).clicked() {
                        sel = select_all(&index);
                        ui.close();
                    }
                });

            // --- paint only the visible visual rows ---
            let first = ((viewport.min.y / row_height).floor() as i64).max(0) as usize;
            let last = (((viewport.max.y / row_height).ceil() as usize) + 1).min(total_visual);
            let painter = ui.painter().clone();
            let geom = ViewGeom {
                origin,
                text_x,
                gutter_w,
                row_height,
                char_w,
                chars_per_row,
            };
            paint_rows(
                ui,
                &painter,
                &geom,
                text,
                &index,
                &visual_start,
                sel,
                &font_id,
                text_color,
                gutter_color,
                selection_fill,
                first,
                last,
                &hl,
            );
        });

    ui.data_mut(|d| d.insert_temp(sel_id, sel));
}

/// Geometry shared by the read-only and editable views.
struct ViewGeom {
    origin: Pos2,
    text_x: f32,
    gutter_w: f32,
    row_height: f32,
    char_w: f32,
    chars_per_row: usize,
}

/// Paint visible visual rows `first..last`: selection highlight, line numbers,
/// and the text slice for each row.
#[allow(clippy::too_many_arguments)]
fn paint_rows(
    ui: &mut Ui,
    painter: &Painter,
    geom: &ViewGeom,
    text: &str,
    index: &LineIndex,
    visual_start: &[usize],
    sel: Selection,
    font_id: &FontId,
    text_color: Color32,
    gutter_color: Color32,
    selection_fill: Color32,
    first: usize,
    last: usize,
    hl: &Highlight,
) {
    let (sel_a, sel_b) = sel.ordered();
    let cpr = geom.chars_per_row;

    for vr in first..last {
        let (line, sub) = locate(visual_start, vr);
        let visual_rows = visual_start[line + 1] - visual_start[line];
        let is_last_sub = sub + 1 == visual_rows;

        let char_start = sub * cpr;
        let line_cols = index.char_counts[line];
        let row_char_end = if is_last_sub {
            line_cols
        } else {
            char_start + cpr
        };

        let y = geom.origin.y + vr as f32 * geom.row_height;

        // selection highlight for this visual row
        if !sel.is_empty() && line >= sel_a.row && line <= sel_b.row {
            let sel_lo = if line == sel_a.row { sel_a.col } else { 0 };
            let sel_hi = if line == sel_b.row {
                sel_b.col
            } else {
                line_cols
            };
            let s = sel_lo.clamp(char_start, row_char_end);
            let e = sel_hi.clamp(char_start, row_char_end);
            // A fully-selected line covers its trailing newline on its last row.
            let extend = line < sel_b.row && is_last_sub;
            if e > s || extend {
                let x0 = (s - char_start) as f32 * geom.char_w;
                let mut x1 = (e - char_start) as f32 * geom.char_w;
                if extend {
                    x1 += geom.char_w * 0.5;
                }
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(geom.text_x + x0, y),
                        pos2(geom.text_x + x1.max(x0), y + geom.row_height),
                    ),
                    0.0,
                    selection_fill,
                );
            }
        }

        // line number on the first visual row of each logical line
        if sub == 0 {
            let num = ui.fonts_mut(|f| {
                f.layout_no_wrap((line + 1).to_string(), font_id.clone(), gutter_color)
            });
            painter.galley(
                pos2(geom.origin.x + geom.gutter_w - num.size().x, y),
                num,
                gutter_color,
            );
        }

        // text slice for this visual row (syntax-colored when a language is set)
        let byte_s = index.byte_of_char(line, char_start, text);
        let byte_e = index.byte_of_char(line, row_char_end, text);
        if byte_e > byte_s {
            let galley = row_galley(
                ui,
                text,
                index.ranges[line].clone(),
                byte_s,
                byte_e,
                font_id,
                text_color,
                hl,
            );
            painter.galley(pos2(geom.text_x, y), galley, text_color);
        }
    }
}

/// A selection spanning the whole document.
fn select_all(index: &LineIndex) -> Selection {
    let last = index.len().saturating_sub(1);
    Selection {
        anchor: Caret { row: 0, col: 0 },
        head: Caret {
            row: last,
            col: index.char_counts[last],
        },
        active: true,
    }
}

/// An empty selection sitting at `caret`.
fn collapse(caret: Caret) -> Selection {
    Selection {
        anchor: caret,
        head: caret,
        active: true,
    }
}

/// Normalize line endings so the buffer only ever contains `\n`.
fn sanitize(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Caret position after `inserted` is typed at `from`.
fn advance_caret(from: Caret, inserted: &str) -> Caret {
    let mut rows = 0;
    let mut col_in_last = 0;
    for ch in inserted.chars() {
        if ch == '\n' {
            rows += 1;
            col_in_last = 0;
        } else {
            col_in_last += 1;
        }
    }
    if rows == 0 {
        Caret {
            row: from.row,
            col: from.col + col_in_last,
        }
    } else {
        Caret {
            row: from.row + rows,
            col: col_in_last,
        }
    }
}

/// Replace the character range `[a, b)` with `insert`, returning the new caret.
/// `a` must be `<= b` in document order.
fn replace_range_chars(
    text: &mut String,
    index: &LineIndex,
    a: Caret,
    b: Caret,
    insert: &str,
) -> Caret {
    let bs = index.byte_of_char(a.row, a.col, text);
    let be = index.byte_of_char(b.row, b.col, text);
    text.replace_range(bs..be, insert);
    advance_caret(a, insert)
}

/// Pull a selection back inside the document, for after an edit shortened it.
fn clamp_selection(sel: Selection, index: &LineIndex) -> Selection {
    let clamp = |c: Caret| {
        let row = c.row.min(index.len().saturating_sub(1));
        Caret {
            row,
            col: c.col.min(index.char_counts[row]),
        }
    };
    Selection {
        anchor: clamp(sel.anchor),
        head: clamp(sel.head),
        active: sel.active,
    }
}

/// Undo/redo history, kept in egui memory. Snapshots hold the full text plus the
/// selection *before* an edit. Consecutive single-character typing coalesces into
/// one undo step.
#[derive(Clone, Default)]
struct History {
    undo: Vec<(String, Selection)>,
    redo: Vec<(String, Selection)>,
    typing: bool,
    /// Hash of the text this history belongs to. If the buffer changes behind our
    /// back (entity switch, Format, Cancel), the history is stale and cleared.
    doc_hash: u64,
}

const MAX_UNDO: usize = 100;

/// Snapshot the current state before an edit. When `is_typing` and the previous
/// edit was also typing, coalesce (keep the earlier snapshot as the group start).
fn history_record(ui: &mut Ui, id: egui::Id, text: &str, before_sel: Selection, is_typing: bool) {
    ui.data_mut(|d| {
        let h = d.get_temp_mut_or_default::<History>(id);
        if !(is_typing && h.typing) {
            h.undo.push((text.to_owned(), before_sel));
            if h.undo.len() > MAX_UNDO {
                h.undo.remove(0);
            }
        }
        h.redo.clear();
        h.typing = is_typing;
    });
}

/// End the current typing run (called on caret moves) so the next character
/// starts a fresh undo step.
fn history_break_typing(ui: &mut Ui, id: egui::Id) {
    ui.data_mut(|d| d.get_temp_mut_or_default::<History>(id).typing = false);
}

/// Restore the previous snapshot, pushing the current one onto the redo stack.
///
/// # Returns
/// The selection to restore, or `None` when there is nothing to undo.
fn history_undo(ui: &mut Ui, id: egui::Id, text: &mut String, sel: Selection) -> Option<Selection> {
    ui.data_mut(|d| {
        let h = d.get_temp_mut_or_default::<History>(id);
        let (prev_text, prev_sel) = h.undo.pop()?;
        h.redo.push((text.clone(), sel));
        h.typing = false;
        *text = prev_text;
        Some(prev_sel)
    })
}

/// Re-apply an undone snapshot.
///
/// # Returns
/// The selection to restore, or `None` when there is nothing to redo.
fn history_redo(ui: &mut Ui, id: egui::Id, text: &mut String, sel: Selection) -> Option<Selection> {
    ui.data_mut(|d| {
        let h = d.get_temp_mut_or_default::<History>(id);
        let (next_text, next_sel) = h.redo.pop()?;
        h.undo.push((text.clone(), sel));
        h.typing = false;
        *text = next_text;
        Some(next_sel)
    })
}

#[derive(Clone, Copy)]
enum MenuAction {
    Copy,
    Cut,
    Paste,
    SelectAll,
}

/// Draw a virtualized, soft-wrapping, editable text view. Returns `true` if the
/// text was modified this frame.
pub fn draw_editable_text(
    ui: &mut Ui,
    id_source: impl Hash,
    text: &mut String,
    lang: Language,
    theme: &FrapiTheme,
) -> bool {
    let font_id = FontId::new(
        12.0,
        FontFamily::Name(theme.style().font().jb_mono_regular().into()),
    );
    let text_color = theme.style().color().text().primary();
    let gutter_color = theme.style().color().text().muted();
    let caret_color = theme.style().color().accents().blue();
    let selection_fill = theme
        .style()
        .color()
        .panel()
        .selection()
        .gamma_multiply(1.9);

    let base_id = ui.make_persistent_id(id_source);
    let idx_id = base_id.with("line-index");
    let wrap_id = base_id.with("wrap");
    let sel_id = base_id.with("selection");
    let hist_id = base_id.with("history");
    let hl = Highlight {
        lang,
        is_light: theme.is_light(),
        cache_id: base_id.with("highlight"),
    };

    let (row_height, char_w) = ui.fonts_mut(|f| {
        (
            f.row_height(&font_id),
            f.glyph_width(&font_id, '0').max(1.0),
        )
    });

    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let text_hash = hasher.finish();

    // Drop stale undo history if the buffer changed without us (entity switch,
    // Format, Cancel), so undo can never restore another document's content.
    ui.data_mut(|d| {
        let h = d.get_temp_mut_or_default::<History>(hist_id);
        if h.doc_hash != 0 && h.doc_hash != text_hash {
            h.undo.clear();
            h.redo.clear();
            h.typing = false;
        }
        h.doc_hash = text_hash;
    });

    let mut index = cached_line_index(ui, idx_id, text);

    let digits = index.len().to_string().len();
    let gutter_w = digits as f32 * char_w + 14.0;
    let text_pad = 6.0;
    let scrollbar_reserve = 14.0;

    let avail = ui.available_width();
    let content_w = (avail - scrollbar_reserve).max(gutter_w + text_pad + char_w);
    let text_x_off = gutter_w + text_pad;
    let chars_per_row = (((content_w - text_x_off) / char_w).floor() as usize).max(1);

    // Cached while idle; recomputed by `rebuild` only after an edit.
    let mut visual_start: Arc<Vec<usize>> =
        cached_wrap(ui, wrap_id, &index, text_hash, chars_per_row);

    let mut sel: Selection = ui.data(|d| d.get_temp(sel_id)).unwrap_or_default();
    if !sel.active {
        sel = collapse(Caret::default());
    }
    // Clamp a selection restored from memory: the text (or the widget's reused
    // id) may have changed, leaving caret coordinates past the document end.
    sel = clamp_selection(sel, &index);
    let mut changed = false;

    ScrollArea::vertical()
        .id_salt(sel_id)
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let content_h = (*visual_start.last().unwrap_or(&1)) as f32 * row_height;
            // Cover at least the whole viewport so clicks in the empty area below
            // the text still land on the widget (and collapse the selection).
            let alloc_h = content_h.max(viewport.height());
            let (rect, response) =
                ui.allocate_exact_size(vec2(content_w, alloc_h), Sense::click_and_drag());
            let origin = rect.min;
            let text_x = origin.x + text_x_off;

            let total_visual = |vs: &[usize]| *vs.last().unwrap_or(&1);

            let pos_to_caret = |p: Pos2, vs: &[usize], index: &LineIndex| -> Caret {
                let tv = total_visual(vs);
                let vr = (((p.y - origin.y) / row_height).floor() as i64).clamp(0, tv as i64 - 1)
                    as usize;
                let (line, sub) = locate(vs, vr);
                let char_start = sub * chars_per_row;
                // Clamp the click to the characters actually on this visual row —
                // otherwise clicking in the empty space of a wrapped row jumps the
                // caret to the end of the whole logical line.
                let row_chars = if sub + 1 == vs[line + 1] - vs[line] {
                    index.char_counts[line] - char_start
                } else {
                    chars_per_row
                };
                let local =
                    (((p.x - text_x) / char_w).round() as i64).clamp(0, row_chars as i64) as usize;
                Caret {
                    row: line,
                    col: char_start + local,
                }
            };

            // Rebuild the (owned) index + wrap from the current text after an edit.
            let rebuild = |text: &str| -> (Arc<LineIndex>, Arc<Vec<usize>>) {
                let idx = Arc::new(build_line_index(text));
                let vs = Arc::new(wrap_starts(&idx, chars_per_row));
                (idx, vs)
            };

            // --- mouse selection ---
            // Use a genuine pointer press, NOT `response.clicked()`: egui reports
            // a focused click-sense widget as "clicked" when Enter/Space is
            // pressed, which would teleport the caret to the mouse position on
            // every Enter.
            let shift = ui.input(|i| i.modifiers.shift);
            let pointer_pressed =
                ui.input(|i| i.pointer.primary_pressed()) && response.contains_pointer();
            if response.double_clicked() {
                if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                    let c = pos_to_caret(p, &visual_start, &index);
                    sel.anchor = Caret { row: c.row, col: 0 };
                    sel.head = Caret {
                        row: c.row,
                        col: index.char_counts[c.row],
                    };
                }
                response.request_focus();
            } else if pointer_pressed {
                let start = ui.input(|i| i.pointer.press_origin().or(i.pointer.interact_pos()));
                if let Some(p) = start {
                    let c = pos_to_caret(p, &visual_start, &index);
                    sel.head = c;
                    if !(shift && sel.active) {
                        sel.anchor = c;
                    }
                }
                history_break_typing(ui, hist_id);
                response.request_focus();
            }
            if response.dragged() {
                if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                    sel.head = pos_to_caret(p, &visual_start, &index);
                }
            }

            // --- context menu --- (styled to match the app's dropdown/popup look)
            let mut menu_action = None;
            Popup::context_menu(&response)
                .frame(crate::ui::dropdown::popup_frame(theme))
                .style(crate::ui::dropdown::dropdown_popup_style(theme))
                .show(|ui| {
                    if ui
                        .add_enabled(!sel.is_empty(), Button::new(t("text_menu.copy")))
                        .clicked()
                    {
                        menu_action = Some(MenuAction::Copy);
                        ui.close();
                    }
                    if ui
                        .add_enabled(!sel.is_empty(), Button::new(t("text_menu.cut")))
                        .clicked()
                    {
                        menu_action = Some(MenuAction::Cut);
                        ui.close();
                    }
                    if ui.button(t("text_menu.paste")).clicked() {
                        menu_action = Some(MenuAction::Paste);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(t("text_menu.select_all")).clicked() {
                        menu_action = Some(MenuAction::SelectAll);
                        ui.close();
                    }
                });

            let mut scroll_to_caret = false;

            // Capture the arrow keys so egui's focus navigation doesn't steal them
            // (and the focus) when the caret moves — otherwise the widget loses
            // focus on Up/Left and the caret vanishes.
            if response.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        response.id,
                        egui::EventFilter {
                            // Capture Tab so it indents instead of moving focus.
                            tab: true,
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            escape: false,
                        },
                    );
                });
            }

            // --- keyboard ---
            if response.has_focus() {
                let events = ui.input(|i| i.events.clone());
                for ev in events {
                    match ev {
                        Event::Text(t) if !t.is_empty() => {
                            // Drop control chars: newline comes from Key::Enter, so
                            // a platform that also delivers "\r" here must not
                            // insert a second line break.
                            let ins: String = t.chars().filter(|c| !c.is_control()).collect();
                            if !ins.is_empty() {
                                let is_typing = sel.is_empty() && ins.chars().count() == 1;
                                history_record(ui, hist_id, text, sel, is_typing);
                                let (a, b) = sel.ordered();
                                sel = collapse(replace_range_chars(text, &index, a, b, &ins));
                                (index, visual_start) = rebuild(text.as_str());
                                changed = true;
                                scroll_to_caret = true;
                            }
                        }
                        Event::Paste(t) => {
                            let ins = sanitize(&t);
                            history_record(ui, hist_id, text, sel, false);
                            let (a, b) = sel.ordered();
                            sel = collapse(replace_range_chars(text, &index, a, b, &ins));
                            (index, visual_start) = rebuild(text.as_str());
                            changed = true;
                            scroll_to_caret = true;
                        }
                        Event::Copy => {
                            if !sel.is_empty() {
                                ui.ctx().copy_text(selection_to_string(text, &index, sel));
                            }
                        }
                        Event::Cut => {
                            if !sel.is_empty() {
                                ui.ctx().copy_text(selection_to_string(text, &index, sel));
                                history_record(ui, hist_id, text, sel, false);
                                let (a, b) = sel.ordered();
                                sel = collapse(replace_range_chars(text, &index, a, b, ""));
                                (index, visual_start) = rebuild(text.as_str());
                                changed = true;
                                scroll_to_caret = true;
                            }
                        }
                        Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } => {
                            match key {
                                Key::Enter => {
                                    history_record(ui, hist_id, text, sel, false);
                                    let (a, b) = sel.ordered();
                                    sel = collapse(replace_range_chars(text, &index, a, b, "\n"));
                                    (index, visual_start) = rebuild(text.as_str());
                                    changed = true;
                                    scroll_to_caret = true;
                                }
                                Key::Tab => {
                                    // Insert a soft tab in-place (never navigates focus).
                                    history_record(ui, hist_id, text, sel, false);
                                    let (a, b) = sel.ordered();
                                    sel = collapse(replace_range_chars(text, &index, a, b, TAB));
                                    (index, visual_start) = rebuild(text.as_str());
                                    changed = true;
                                    scroll_to_caret = true;
                                }
                                Key::Backspace => {
                                    let range = if !sel.is_empty() {
                                        let (a, b) = sel.ordered();
                                        Some((a, b))
                                    } else {
                                        let c = sel.head;
                                        if c.col > 0 {
                                            Some((
                                                Caret {
                                                    row: c.row,
                                                    col: c.col - 1,
                                                },
                                                c,
                                            ))
                                        } else if c.row > 0 {
                                            Some((
                                                Caret {
                                                    row: c.row - 1,
                                                    col: index.char_counts[c.row - 1],
                                                },
                                                c,
                                            ))
                                        } else {
                                            None
                                        }
                                    };
                                    if let Some((a, b)) = range {
                                        history_record(ui, hist_id, text, sel, false);
                                        sel = collapse(replace_range_chars(text, &index, a, b, ""));
                                        (index, visual_start) = rebuild(text.as_str());
                                        changed = true;
                                        scroll_to_caret = true;
                                    }
                                }
                                Key::Delete => {
                                    let range = if !sel.is_empty() {
                                        let (a, b) = sel.ordered();
                                        Some((a, b))
                                    } else {
                                        let c = sel.head;
                                        if c.col < index.char_counts[c.row] {
                                            Some((
                                                c,
                                                Caret {
                                                    row: c.row,
                                                    col: c.col + 1,
                                                },
                                            ))
                                        } else if c.row + 1 < index.len() {
                                            Some((
                                                c,
                                                Caret {
                                                    row: c.row + 1,
                                                    col: 0,
                                                },
                                            ))
                                        } else {
                                            None
                                        }
                                    };
                                    if let Some((a, b)) = range {
                                        history_record(ui, hist_id, text, sel, false);
                                        sel = collapse(replace_range_chars(text, &index, a, b, ""));
                                        (index, visual_start) = rebuild(text.as_str());
                                        changed = true;
                                        scroll_to_caret = true;
                                    }
                                }
                                Key::Z if modifiers.command && !modifiers.shift => {
                                    if let Some(new_sel) = history_undo(ui, hist_id, text, sel) {
                                        (index, visual_start) = rebuild(text.as_str());
                                        sel = clamp_selection(new_sel, &index);
                                        changed = true;
                                        scroll_to_caret = true;
                                    }
                                }
                                Key::Y if modifiers.command => {
                                    if let Some(new_sel) = history_redo(ui, hist_id, text, sel) {
                                        (index, visual_start) = rebuild(text.as_str());
                                        sel = clamp_selection(new_sel, &index);
                                        changed = true;
                                        scroll_to_caret = true;
                                    }
                                }
                                Key::Z if modifiers.command && modifiers.shift => {
                                    if let Some(new_sel) = history_redo(ui, hist_id, text, sel) {
                                        (index, visual_start) = rebuild(text.as_str());
                                        sel = clamp_selection(new_sel, &index);
                                        changed = true;
                                        scroll_to_caret = true;
                                    }
                                }
                                Key::A if modifiers.command => {
                                    sel = select_all(&index);
                                }
                                Key::ArrowLeft => {
                                    let nc = if !modifiers.shift && !sel.is_empty() {
                                        sel.ordered().0
                                    } else {
                                        let c = sel.head;
                                        if c.col > 0 {
                                            Caret {
                                                row: c.row,
                                                col: c.col - 1,
                                            }
                                        } else if c.row > 0 {
                                            Caret {
                                                row: c.row - 1,
                                                col: index.char_counts[c.row - 1],
                                            }
                                        } else {
                                            c
                                        }
                                    };
                                    sel.head = nc;
                                    if !modifiers.shift {
                                        sel.anchor = nc;
                                    }
                                    scroll_to_caret = true;
                                    history_break_typing(ui, hist_id);
                                }
                                Key::ArrowRight => {
                                    let nc = if !modifiers.shift && !sel.is_empty() {
                                        sel.ordered().1
                                    } else {
                                        let c = sel.head;
                                        if c.col < index.char_counts[c.row] {
                                            Caret {
                                                row: c.row,
                                                col: c.col + 1,
                                            }
                                        } else if c.row + 1 < index.len() {
                                            Caret {
                                                row: c.row + 1,
                                                col: 0,
                                            }
                                        } else {
                                            c
                                        }
                                    };
                                    sel.head = nc;
                                    if !modifiers.shift {
                                        sel.anchor = nc;
                                    }
                                    scroll_to_caret = true;
                                    history_break_typing(ui, hist_id);
                                }
                                Key::ArrowUp | Key::ArrowDown => {
                                    let c = sel.head;
                                    let sub = c.col / chars_per_row;
                                    let cur_vr = visual_start[c.row] + sub;
                                    let tv = total_visual(&visual_start);
                                    let target = if key == Key::ArrowUp {
                                        cur_vr.saturating_sub(1)
                                    } else {
                                        (cur_vr + 1).min(tv.saturating_sub(1))
                                    };
                                    let (line, s2) = locate(&visual_start, target);
                                    let goal = c.col % chars_per_row;
                                    let nc = Caret {
                                        row: line,
                                        col: (s2 * chars_per_row + goal)
                                            .min(index.char_counts[line]),
                                    };
                                    sel.head = nc;
                                    if !modifiers.shift {
                                        sel.anchor = nc;
                                    }
                                    scroll_to_caret = true;
                                    history_break_typing(ui, hist_id);
                                }
                                Key::Home => {
                                    let c = sel.head;
                                    let sub = c.col / chars_per_row;
                                    let nc = Caret {
                                        row: c.row,
                                        col: sub * chars_per_row,
                                    };
                                    sel.head = nc;
                                    if !modifiers.shift {
                                        sel.anchor = nc;
                                    }
                                    scroll_to_caret = true;
                                    history_break_typing(ui, hist_id);
                                }
                                Key::End => {
                                    let c = sel.head;
                                    let sub = c.col / chars_per_row;
                                    let nc = Caret {
                                        row: c.row,
                                        col: index.char_counts[c.row]
                                            .min((sub + 1) * chars_per_row),
                                    };
                                    sel.head = nc;
                                    if !modifiers.shift {
                                        sel.anchor = nc;
                                    }
                                    scroll_to_caret = true;
                                    history_break_typing(ui, hist_id);
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }

            // --- apply context-menu action ---
            if let Some(action) = menu_action {
                match action {
                    MenuAction::Copy => {
                        if !sel.is_empty() {
                            ui.ctx().copy_text(selection_to_string(text, &index, sel));
                        }
                    }
                    MenuAction::Cut => {
                        if !sel.is_empty() {
                            ui.ctx().copy_text(selection_to_string(text, &index, sel));
                            history_record(ui, hist_id, text, sel, false);
                            let (a, b) = sel.ordered();
                            sel = collapse(replace_range_chars(text, &index, a, b, ""));
                            (index, visual_start) = rebuild(text.as_str());
                            changed = true;
                        }
                    }
                    MenuAction::Paste => {
                        if let Ok(mut cb) = arboard::Clipboard::new()
                            && let Ok(clip) = cb.get_text()
                        {
                            let ins = sanitize(&clip);
                            history_record(ui, hist_id, text, sel, false);
                            let (a, b) = sel.ordered();
                            sel = collapse(replace_range_chars(text, &index, a, b, &ins));
                            (index, visual_start) = rebuild(text.as_str());
                            changed = true;
                        }
                    }
                    MenuAction::SelectAll => sel = select_all(&index),
                }
            }

            // --- paint ---
            let tv = total_visual(&visual_start);
            let first = ((viewport.min.y / row_height).floor() as i64).max(0) as usize;
            let last = (((viewport.max.y / row_height).ceil() as usize) + 1).min(tv);
            let painter = ui.painter().clone();
            let geom = ViewGeom {
                origin,
                text_x,
                gutter_w,
                row_height,
                char_w,
                chars_per_row,
            };
            paint_rows(
                ui,
                &painter,
                &geom,
                text,
                &index,
                &visual_start,
                sel,
                &font_id,
                text_color,
                gutter_color,
                selection_fill,
                first,
                last,
                &hl,
            );

            // caret
            let c = sel.head;
            let line_vrows = visual_start[c.row + 1] - visual_start[c.row];
            let mut sub = c.col / chars_per_row;
            // At the very end of a line whose length is a multiple of the wrap
            // width, the caret belongs at the end of the last visual row, not the
            // (non-existent) start of the next one — otherwise it renders below
            // the text and seems to vanish.
            if sub >= line_vrows {
                sub = line_vrows - 1;
            }
            let local = c.col - sub * chars_per_row;
            let caret_vr = visual_start[c.row] + sub;
            let caret_y = origin.y + caret_vr as f32 * row_height;
            let caret_x = text_x + local as f32 * char_w;
            let caret_rect =
                Rect::from_min_max(pos2(caret_x, caret_y), pos2(caret_x, caret_y + row_height));
            if response.has_focus() {
                painter.vline(
                    caret_x,
                    caret_y..=caret_y + row_height,
                    Stroke::new(1.5, caret_color),
                );
            }
            if scroll_to_caret {
                ui.scroll_to_rect(caret_rect, None);
            }
        });

    ui.data_mut(|d| d.insert_temp(sel_id, sel));

    // Keep the history's document hash in sync with our own edits so the stale
    // check above only fires for genuine external changes.
    if changed {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let new_hash = hasher.finish();
        ui.data_mut(|d| d.get_temp_mut_or_default::<History>(hist_id).doc_hash = new_hash);
    }

    changed
}
