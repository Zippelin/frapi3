//! Widgets shared across the Client page's panels.

use egui::{Color32, Frame, Margin, Stroke, Ui, style::WidgetVisuals};

use crate::ui::theme::FrapiTheme;

pub mod builder;
pub mod style;

/// Apply the same tweak to the three interactive widget states
/// (inactive / hovered / active). Collapses the repeated per-state
/// `ui.style_mut().visuals.widgets.<state>.field = ...` boilerplate.
pub fn for_interactive_states(ui: &mut Ui, mut f: impl FnMut(&mut WidgetVisuals)) {
    let widgets = &mut ui.style_mut().visuals.widgets;
    f(&mut widgets.inactive);
    f(&mut widgets.hovered);
    f(&mut widgets.active);
}

/// Standard text-selection styling for text inputs: a contrasting fill plus a
/// readable selected-text color.
///
/// egui recolors selected glyphs to `selection.stroke.color`, so leaving that
/// transparent (`Stroke::NONE`) makes selected text invisible — only the fill
/// shows. Setting both gives a clearly readable selection everywhere.
pub fn setup_text_selection(ui: &mut Ui, theme: &FrapiTheme) {
    // Lighten the dedicated selection navy so the highlight reads clearly.
    ui.style_mut().visuals.selection.bg_fill = theme
        .style()
        .color()
        .panel()
        .selection()
        .gamma_multiply(1.9);
    // egui uses `selection.stroke.color` for the selected-text color but the full
    // `selection.stroke` (width included) for a focused TextEdit's frame border.
    // Width 0 keeps the readable selected-text color without drawing a border on
    // focus.
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(0.0, theme.style().color().text().primary());
}

/// Frame for the Client page's side panels.
pub fn panel_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .inner_margin(Margin::same(10))
}

/// Frame for the Client page's center panel.
pub fn panel_center_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new().fill(theme.style().color().panel().elevated())
}

/// Allocate a hairline of empty space, keeping a panel's layout stable when it
/// would otherwise collapse to nothing.
pub fn invisible_spacer(ui: &mut Ui) {
    {
        ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
            (0.5, Color32::TRANSPARENT).into();
        ui.separator();
    }
}
