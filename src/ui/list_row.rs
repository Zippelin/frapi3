//! Shared chrome for the app's entity lists — the request tree, the environment
//! containers, the server response datasets.
//!
//! Every list is a column of rows with the same skeleton: a painted
//! selection/hover frame, a left-aligned truncated label, and a red delete "x".
//! What differs is the *content* each list layers on top (method badges,
//! drag-and-drop, collapsible folders, change-dots), so this module owns only
//! the shared skeleton:
//!
//! - [`frame`] paints the row background and hands back a child ui to fill;
//! - [`content_button`] / [`delete_button`] build the two shared widgets;
//! - [`row`] ties them together for the simple lists (env, server responses).
//!
//! The specialized request list uses [`frame`] and [`delete_button`] directly
//! and builds its own richer content.

use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, Layout, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, text::LayoutJob, vec2,
};

use crate::ui::page::client::widget::for_interactive_states;
use crate::ui::theme::FrapiTheme;

/// When a row's delete button is shown.
#[derive(Clone, Copy)]
pub enum Delete {
    /// Only while the row is hovered (request tree, env containers).
    OnHover,
    /// Always (server response datasets).
    Always,
}

/// Paint a selection/hover row `frame` of `height` and return a child ui laid
/// out left-to-right inside it, whether the pointer is over the row, and the row
/// rect.
///
/// `hover_bg` gates the hover background — the request list disables it mid-drag
/// so a row doesn't light up under the dragged item. The row content is added to
/// the returned child ui by the caller.
pub fn frame(
    ui: &mut Ui,
    height: f32,
    selected: bool,
    hover_bg: bool,
    theme: &FrapiTheme,
) -> (Ui, bool, Rect) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let is_hovered = ui.rect_contains_pointer(rect);

    let child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );

    let bg = if selected || (is_hovered && hover_bg) {
        theme.style().color().panel().overlay()
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(1., theme.style().color().border().selection())
    } else {
        Stroke::NONE
    };
    ui.painter().rect_filled(rect, 6.0, bg);
    ui.painter().rect_stroke(rect, 6.0, stroke, StrokeKind::Middle);

    (child, is_hovered, rect)
}

/// Strip egui's default button chrome so a row's content and delete buttons sit
/// on the hand-painted [`frame`] background instead of drawing their own.
///
/// Also keeps the content from shifting on hover: egui offsets a button's text
/// by `button_padding - bg_stroke.width`, so a hover border of a different width
/// would nudge the label sideways. Zeroing the border on every state avoids it.
pub fn strip_button_chrome(ui: &mut Ui) {
    for_interactive_states(ui, |w| {
        w.bg_stroke = Stroke::NONE;
        w.weak_bg_fill = Color32::TRANSPARENT;
        w.expansion = 0.;
    });
}

/// A row-content button carrying a pre-built, left-aligned [`LayoutJob`]. It
/// truncates with an ellipsis rather than widening the row. `draggable` adds the
/// drag sense the request tree rows need; the others only click.
pub fn content_button<'a>(job: LayoutJob, draggable: bool) -> Button<'a> {
    let sense = if draggable {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    Button::new(job)
        .corner_radius(CornerRadius::same(6))
        .fill(Color32::TRANSPARENT)
        .truncate()
        // Left-aligns the label (an empty right atom pins it to the left).
        .right_text("")
        .sense(sense)
}

/// The row-trailing delete "x": transparent until hovered, then tinting red.
///
/// `anchor` is the rect the button sits to the right of (the content button's
/// rect); its own hover is detected from a rect offset past `anchor` so the tint
/// is correct on the same frame it appears.
pub fn delete_button<'a>(anchor: Rect, ui: &mut Ui, theme: &'a FrapiTheme) -> Button<'a> {
    let hit = Rect {
        min: Pos2::new(anchor.max.x + 10., anchor.min.y + 5.),
        max: Pos2::new(anchor.max.x + 30., anchor.max.y - 5.),
    };
    let (fill, color) = if ui.rect_contains_pointer(hit) {
        (
            theme.style().color().accents().red_bg(),
            theme.style().color().accents().red(),
        )
    } else {
        (Color32::TRANSPARENT, theme.style().color().text().muted())
    };

    Button::new(
        egui::RichText::new("x")
            .font(FontId::new(14., FontFamily::Proportional))
            .color(color),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(4))
}

/// A complete simple list row: [`frame`] + a left-aligned truncated `content`
/// button + a [`delete_button`].
///
/// # Returns
/// `(select, delete)`; `delete` is `None` when the policy is [`Delete::OnHover`]
/// and the row isn't hovered.
pub fn row(
    ui: &mut Ui,
    content: LayoutJob,
    height: f32,
    selected: bool,
    delete: Delete,
    theme: &FrapiTheme,
) -> (Response, Option<Response>) {
    strip_button_chrome(ui);
    let (mut child, is_hovered, _rect) = frame(ui, height, selected, true, theme);

    let show_delete = matches!(delete, Delete::Always) || is_hovered;
    let content_w = if show_delete {
        (ui.available_width() - 36.).max(30.)
    } else {
        ui.available_width()
    };
    let select = child.add_sized(vec2(content_w, height), content_button(content, false));

    let delete_resp = show_delete
        .then(|| child.add_sized(vec2(20., 20.), delete_button(select.rect, ui, theme)));

    (select, delete_resp)
}
