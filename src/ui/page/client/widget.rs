use egui::{Color32, Frame, Margin, Ui};

use crate::{state::client::request_data_model::Method, ui::theme::FrapiTheme};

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

// Getting colors for Methods.
// Return (text_color, bg_color)
pub fn get_method_colors(method: &Method, theme: &FrapiTheme) -> (Color32, Color32) {
    match method {
        Method::Get => (
            theme.style().color().method().get(),
            theme.style().color().method().get().gamma_multiply(0.12),
        ),
        Method::Post => (
            theme.style().color().method().post(),
            theme.style().color().method().post().gamma_multiply(0.12),
        ),
        Method::Put => (
            theme.style().color().method().put(),
            theme.style().color().method().put().gamma_multiply(0.12),
        ),
        Method::Patch => (
            theme.style().color().method().patch(),
            theme.style().color().method().patch().gamma_multiply(0.12),
        ),
        Method::Delete => (
            theme.style().color().method().delete(),
            theme.style().color().method().delete().gamma_multiply(0.12),
        ),
    }
}
