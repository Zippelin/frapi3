//! Shared drawing helpers for the server-details area, plus the shared
//! `builder`/`style` submodules used by every panel.

use egui::{Align, FontFamily, Layout, Pos2, RichText, Sense, Stroke, Ui, vec2};

use crate::{i18n::t, ui::theme::FrapiTheme};

pub(crate) mod builder;
pub(crate) mod style;

use builder::{build_add_button, build_field_label};
use style::setup_add_button;

/// Header row with a title and a right-aligned add button. Returns `true` when
/// the add button is clicked. Shared by the Rules and Responses panels.
pub(crate) fn rules_header(ui: &mut Ui, title: &str, theme: &FrapiTheme) -> bool {
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 26.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(build_field_label(title, theme));
            ui.add_space((ui.available_width() - 26.).max(0.));
            setup_add_button(ui, theme);
            clicked = ui
                .add_sized(vec2(26., 26.), build_add_button(theme))
                .clicked();
        },
    );
    clicked
}

/// A muted path label that copies to the clipboard on double-click and shows a
/// dotted underline on hover.
pub(crate) fn copyable_path(ui: &mut Ui, text: &str, theme: &FrapiTheme) {
    let resp = ui.add(
        egui::Label::new(
            RichText::new(text)
                .color(theme.style().color().text().muted())
                .family(FontFamily::Name(
                    theme.style().font().jb_mono_regular().into(),
                ))
                .size(10.),
        )
        .selectable(false)
        .truncate()
        .sense(Sense::click()),
    );

    if resp.hovered() {
        let y = resp.rect.bottom() - 1.0;
        let color = theme.style().color().text().secondary();
        let mut x = resp.rect.left();
        while x < resp.rect.right() {
            let x2 = (x + 2.0).min(resp.rect.right());
            ui.painter()
                .line_segment([Pos2::new(x, y), Pos2::new(x2, y)], Stroke::new(1.0, color));
            x += 4.0;
        }
    }

    if resp.double_clicked() {
        ui.ctx().copy_text(text.to_string());
    }

    resp.on_hover_text(t("server.double_click_copy"));
}
