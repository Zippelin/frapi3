//! Builders specific to the Rules panel.

use egui::{Button, Color32, CornerRadius, RichText};

use crate::ui::theme::FrapiTheme;

/// Collapse/expand triangle for a URL-group plate.
pub(crate) fn build_fold_button(expanded: bool, theme: &'_ FrapiTheme) -> Button<'_> {
    let icon = if expanded {
        theme.icon().right_bottom_triangle()
    } else {
        theme.icon().right_triangle()
    };
    Button::new(
        RichText::new(icon)
            .color(theme.style().color().text().secondary())
            .monospace()
            .size(11.),
    )
    .fill(Color32::TRANSPARENT)
    .corner_radius(CornerRadius::same(6))
}
