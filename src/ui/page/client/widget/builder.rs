use egui::{Button, FontFamily, RichText, Stroke};

use crate::ui::theme::FrapiTheme;

pub fn build_right_panel_toggle_button(is_selected: bool, theme: &'_ FrapiTheme) -> Button<'_> {
    if is_selected {
        Button::new(
            RichText::new("x")
                .family(FontFamily::Name(
                    theme.style().font().noto_sans_regular().into(),
                ))
                .size(12.),
        )
    } else {
        Button::new(
            RichText::new(theme.icon().logs())
                .color(theme.style().color().text().muted())
                .family(FontFamily::Name(
                    theme.style().font().noto_sans_regular().into(),
                ))
                .size(12.),
        )
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::NONE)
    }
}
