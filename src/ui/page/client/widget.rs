use egui::{Color32, Frame, Margin, Ui, style::WidgetVisuals};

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

pub fn panel_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .inner_margin(Margin::same(10))
}

pub fn panel_center_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new().fill(theme.style().color().panel().elevated())
}

pub fn invisible_spacer(ui: &mut Ui) {
    {
        ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
            (0.5, Color32::TRANSPARENT).into();
        ui.separator();
    }
}
