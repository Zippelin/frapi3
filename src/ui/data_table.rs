//! The shared key/value table used across the app — request & WebSocket
//! headers, environment variables, server response headers, and (read-only) the
//! client's response headers.
//!
//! Every one of these is the same picture: muted column labels on a rounded
//! header strip, then a scrollable grid of cells separated by 1px gridlines (an
//! overlay-filled frame showing through a 1px grid spacing), optionally a left
//! "active" checkbox column, a trailing red delete "x" per row, and a final
//! "new row" with an add button. This module owns that scaffolding; callers keep
//! their own row loop and fill cells through [`TableBody`].
//!
//! [`DataTable::show`] lays out the frame and hands the body closure a
//! [`TableBody`] whose `active` / `cell` / `label` / `delete` / `add` methods
//! draw one grid cell each at the pre-computed column widths, then `end_row`.

use egui::{
    Align, Checkbox, CornerRadius, FontFamily, FontId, FontSelection, Frame, Grid, Label, Layout,
    Margin, RichText, ScrollArea, Stroke, TextEdit, Ui, vec2,
};

use crate::ui::page::client::widget::{for_interactive_states, setup_text_selection};
use crate::ui::{highlight, placeholder_input, theme::FrapiTheme};

/// Row height for every table cell.
const ROW_H: f32 = 30.;
/// Width of the left "active" checkbox column and the trailing delete/add column.
const EDGE_W: f32 = 26.;

/// A value column (the caller's data columns — typically Key and Value). The
/// `label` shows on the header strip.
pub struct Column {
    label: String,
}

impl Column {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

/// A configured table. Build it, then call [`show`](Self::show).
pub struct DataTable {
    id: egui::Id,
    columns: Vec<Column>,
    active_column: bool,
    editable: bool,
    add_row: bool,
}

impl DataTable {
    /// A table identified by `id_salt` (kept unique per call site so the inner
    /// scroll area / grid don't clash) with the given value columns.
    pub fn new(id_salt: impl std::hash::Hash, columns: Vec<Column>) -> Self {
        Self {
            id: egui::Id::new(id_salt),
            columns,
            active_column: false,
            editable: true,
            add_row: false,
        }
    }

    /// Show a left checkbox column toggling each row's "active" flag.
    pub fn active_column(mut self, on: bool) -> Self {
        self.active_column = on;
        self
    }

    /// Read-only mode: cells render as labels, no delete column, no add row.
    pub fn read_only(mut self, on: bool) -> Self {
        self.editable = !on;
        self
    }

    /// Append a trailing "new row" (its add button is drawn by the caller via
    /// [`TableBody::add`]).
    pub fn add_row(mut self, on: bool) -> Self {
        self.add_row = on;
        self
    }

    /// Column widths for the current available width. Value columns share the
    /// remaining space equally after the edge columns.
    fn metrics(&self, available: f32) -> Metrics {
        let active_w = if self.active_column { EDGE_W } else { 0. };
        let delete_w = if self.editable { EDGE_W } else { 0. };
        let n = self.columns.len().max(1) as f32;
        // A little slack absorbs the 1px gridline gaps and frame margins.
        let value_w = ((available - active_w - delete_w - 6.) / n).max(50.);
        Metrics {
            active_w,
            value_w,
            delete_w,
        }
    }

    /// Draw the table. `body` fills the content grid: one `TableBody::*` call per
    /// cell, `end_row` after each row (including the optional trailing add row).
    pub fn show(self, ui: &mut Ui, theme: &FrapiTheme, body: impl FnOnce(&mut TableBody)) {
        // Reserve the vertical scrollbar's width up front so the columns never
        // overflow past the panel's right edge when the list scrolls — the whole
        // table (scrollbar included) stays within the available width. Matches
        // the row width whether or not the bar is currently shown, so no reflow.
        ui.spacing_mut().scroll.floating = false;
        let scrollbar_w = ui.spacing().scroll.allocated_width();
        let available = ui.available_width() - scrollbar_w;
        let metrics = self.metrics(available);
        let overlay = theme.style().color().panel().overlay();

        // Non-justified so the header strip and content frames hug their fixed
        // column widths (leaving the reserved scrollbar gutter) instead of being
        // stretched to the full width.
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.style_mut().spacing.item_spacing = vec2(0., 0.);

            // Header strip: rounded top, muted column labels.
            let mut corner = CornerRadius::ZERO;
            corner.nw = 6;
            corner.ne = 6;
            Frame::new()
                .fill(overlay)
                .inner_margin(Margin::same(1))
                .corner_radius(corner)
                .show(ui, |ui| {
                    Grid::new(self.id.with("labels"))
                        .spacing(vec2(1., 1.))
                        .show(ui, |ui| {
                            if self.active_column {
                                header_label(ui, "", metrics.active_w, overlay, theme);
                            }
                            for column in &self.columns {
                                header_label(ui, &column.label, metrics.value_w, overlay, theme);
                            }
                            if self.editable {
                                header_label(ui, "", metrics.delete_w, overlay, theme);
                            }
                            ui.end_row();
                        });
                });

            // Scrollable content grid.
            ScrollArea::vertical()
                .id_salt(self.id.with("content"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Frame::new()
                        .fill(overlay)
                        .inner_margin(Margin::same(1))
                        .show(ui, |ui| {
                            Grid::new(self.id.with("grid"))
                                .spacing(vec2(1., 1.))
                                .show(ui, |ui| {
                                    let mut table_body = TableBody {
                                        ui,
                                        theme,
                                        metrics,
                                    };
                                    body(&mut table_body);
                                });
                        });
                });
        });
    }
}

/// Outcome of drawing an editable [`cell`](TableBody::cell).
pub struct CellOut {
    /// The text changed this frame (a typed edit or an accepted completion).
    pub changed: bool,
    /// `Enter` was pressed in the field this frame (used to submit a new row).
    pub entered: bool,
}

/// Pre-computed column widths shared by the header strip and the content grid.
#[derive(Clone, Copy)]
struct Metrics {
    active_w: f32,
    value_w: f32,
    delete_w: f32,
}

/// The content-grid cursor handed to the body closure. Each method draws one
/// cell at the configured width; call [`end_row`](Self::end_row) between rows.
pub struct TableBody<'u> {
    ui: &'u mut Ui,
    theme: &'u FrapiTheme,
    metrics: Metrics,
}

impl TableBody<'_> {
    /// The left "active" checkbox cell. Returns `true` when toggled.
    pub fn active(&mut self, state: &mut bool) -> bool {
        setup_switch(self.ui, self.theme);
        self.ui
            .add_sized(vec2(self.metrics.active_w, ROW_H), Checkbox::without_text(state))
            .changed()
    }

    /// An editable value cell. `placeholders` enables `{{CONTAINER.KEY}}`
    /// highlighting plus the completion popup.
    pub fn cell(&mut self, text: &mut String, hint: &str, placeholders: bool) -> CellOut {
        setup_cell(self.ui, self.theme);
        let size = vec2(self.metrics.value_w, ROW_H);
        let (resp, edited) = if placeholders {
            let mut layouter =
                highlight::placeholder_layouter(self.theme, highlight::jb_mono(self.theme, 12.));
            let resp = self
                .ui
                .add_sized(size, cell_textedit(text, hint, self.theme).layouter(&mut layouter));
            let edited = placeholder_input::autocomplete(self.ui, &resp, text, self.theme);
            (resp, edited)
        } else {
            (
                self.ui.add_sized(size, cell_textedit(text, hint, self.theme)),
                false,
            )
        };
        // A single-line field reports `Enter` as it loses focus on that frame.
        let entered = resp.lost_focus() && resp.ctx.input(|i| i.key_pressed(egui::Key::Enter));
        CellOut {
            changed: resp.changed() || edited,
            entered,
        }
    }

    /// An editable value cell with a click/type suggestion dropdown of
    /// `options` (e.g. common header names, or values for the row's header).
    ///
    /// Coexists with `{{…}}` completion: when `placeholders` is on and the caret
    /// sits inside a placeholder, that popup takes the field and the suggestion
    /// dropdown is suppressed for the frame, so the two never fight.
    pub fn suggest_cell(
        &mut self,
        text: &mut String,
        hint: &str,
        placeholders: bool,
        options: &[String],
    ) -> CellOut {
        setup_cell(self.ui, self.theme);
        let size = vec2(self.metrics.value_w, ROW_H);
        let (resp, edited) = if placeholders {
            let mut layouter =
                highlight::placeholder_layouter(self.theme, highlight::jb_mono(self.theme, 12.));
            let resp = self
                .ui
                .add_sized(size, cell_textedit(text, hint, self.theme).layouter(&mut layouter));
            let edited = placeholder_input::autocomplete(self.ui, &resp, text, self.theme);
            (resp, edited)
        } else {
            (
                self.ui.add_sized(size, cell_textedit(text, hint, self.theme)),
                false,
            )
        };

        // Header suggestions, unless the placeholder popup is taking the field.
        let mut picked = false;
        if !placeholder_input::popup_is_open(self.ui, resp.id)
            && !options.is_empty()
            && let Some(idx) = crate::ui::suggest::field_dropdown(
                self.ui,
                &resp,
                text,
                options,
                crate::ui::suggest::Width::Field,
                &crate::ui::suggest::ItemStyle::default(),
                false,
                self.theme,
            )
        {
            *text = options[idx].clone();
            picked = true;
        }

        let entered = resp.lost_focus() && resp.ctx.input(|i| i.key_pressed(egui::Key::Enter));
        CellOut {
            changed: resp.changed() || edited || picked,
            entered,
        }
    }

    /// A read-only value cell (used by the response-headers view).
    pub fn label(&mut self, text: &str) {
        Frame::new()
            .fill(self.theme.style().color().panel().elevated())
            .inner_margin(Margin::symmetric(7, 7))
            .show(self.ui, |ui| {
                ui.set_width(self.metrics.value_w);
                ui.set_min_height(ROW_H - 14.);
                ui.add(
                    Label::new(
                        RichText::new(text)
                            .color(self.theme.style().color().text().primary())
                            .family(FontFamily::Name(
                                self.theme.style().font().jb_mono_regular().into(),
                            ))
                            .size(12.),
                    )
                    .wrap(),
                );
            });
    }

    /// The trailing red "x" delete cell. Returns `true` when clicked.
    pub fn delete(&mut self) -> bool {
        setup_row_delete(self.ui, self.theme);
        self.ui
            .add_sized(vec2(self.metrics.delete_w, ROW_H), delete_button(self.theme))
            .clicked()
    }

    /// The blue "+" add cell on the new row. Returns `true` when clicked.
    pub fn add(&mut self) -> bool {
        setup_row_delete(self.ui, self.theme);
        self.ui
            .add_sized(vec2(self.metrics.delete_w, ROW_H), add_button(self.theme))
            .clicked()
    }

    /// Empty spacer where the active checkbox would be (the new row has none).
    pub fn active_spacer(&mut self) {
        if self.metrics.active_w > 0. {
            self.ui.allocate_space(vec2(self.metrics.active_w, ROW_H));
        }
    }

    /// Finish the current grid row.
    pub fn end_row(&mut self) {
        self.ui.end_row();
    }
}

/// One column-label cell on the header strip.
fn header_label(ui: &mut Ui, text: &str, width: f32, overlay: egui::Color32, theme: &FrapiTheme) {
    Frame::new().fill(overlay).show(ui, |ui| {
        ui.add_sized(
            vec2(width, 24.),
            Label::new(
                RichText::new(text)
                    .color(theme.style().color().text().muted())
                    .family(FontFamily::Name(
                        theme.style().font().dm_sans_extrabold().into(),
                    ))
                    .size(11.),
            )
            .selectable(false),
        );
    });
}

/// A grid cell text field (JB Mono 12, elevated fill so the 1px gaps read as
/// borders).
fn cell_textedit<'a>(text: &'a mut String, hint: &str, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(7))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().elevated())
        .hint_text(hint.to_owned())
}

/// A square delete "x" for a grid row.
fn delete_button(theme: &FrapiTheme) -> egui::Button<'_> {
    let _ = theme;
    egui::Button::new(RichText::new("x")).corner_radius(CornerRadius::ZERO)
}

/// A square blue "+" for the new row.
fn add_button(theme: &FrapiTheme) -> egui::Button<'_> {
    egui::Button::new(RichText::new("+").color(theme.style().color().accents().blue()))
        .corner_radius(CornerRadius::ZERO)
}

/// Square, borderless input styling with readable selection (grid cells).
fn setup_cell(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::ZERO;
        w.bg_stroke = Stroke::NONE;
    });
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.widgets.active.expansion = 0.;
    setup_text_selection(ui, theme);
}

/// Checkbox styling for the active column.
fn setup_switch(ui: &mut Ui, theme: &FrapiTheme) {
    let fg = Stroke::new(1., theme.style().color().text().primary());
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    for_interactive_states(ui, |w| {
        w.corner_radius = CornerRadius::same(3);
        w.fg_stroke = fg;
        w.bg_stroke = Stroke::NONE;
    });
}

/// Delete/add-button styling: elevated fill, red text on hover.
fn setup_row_delete(ui: &mut Ui, theme: &FrapiTheme) {
    let elevated = theme.style().color().panel().elevated();
    for_interactive_states(ui, |w| {
        w.bg_stroke = Stroke::NONE;
        w.corner_radius = CornerRadius::ZERO;
        w.expansion = 0.;
        w.weak_bg_fill = elevated;
    });
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().accents().red());
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().accents().red());
}
