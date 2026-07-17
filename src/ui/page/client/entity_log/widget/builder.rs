//! Widget builders for the log panel (timestamps, messages, filter buttons).

use egui::{Button, Color32, FontFamily, Label, RichText, Stroke};

use crate::ui::theme::FrapiTheme;

/// A log entry's timestamp, in muted monospace.
pub fn build_log_time_title(text: &String, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .size(10.)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            )),
    )
    .selectable(false)
}

/// A log entry's message, tinted by its level.
pub fn build_log_error_message(text: &String, frame_color: Color32, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .size(11.)
            .color(frame_color)
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            )),
    )
}

/// A log level filter chip; tinted while its level is shown.
pub fn build_log_title_filter_button<'a>(
    text: &'a str,
    is_selected: bool,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    if is_selected {
        Button::new(
            RichText::new(text)
                .size(9.)
                .family(FontFamily::Name(
                    theme.style().font().jb_mono_regular().into(),
                ))
                .color(theme.style().color().text().primary()),
        )
        .fill(theme.style().color().panel().overlay())
        .stroke(Stroke::new(1., theme.style().color().border().strong()))
    } else {
        Button::new(RichText::new(text).size(9.).family(FontFamily::Name(
            theme.style().font().jb_mono_regular().into(),
        )))
    }
}
