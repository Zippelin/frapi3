use egui::{Color32, Frame, Margin, Ui};

use crate::state::theme::FrapiTheme;

pub fn panel_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .inner_margin(Margin::same(10))
}

pub fn panel_center_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .inner_margin(Margin::same(10))
}

pub fn invisible_spacer(ui: &mut Ui) {
    {
        ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
            (0.5, Color32::TRANSPARENT).into();
        ui.separator();
    }
}
