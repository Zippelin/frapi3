//! The shared right-click menu for the app's lists — Copy / Paste / Duplicate /
//! Delete. Each list passes the actions to queue and whether its clipboard slot
//! is filled (which enables Paste). Styled with the app's dropdown look via a
//! themed [`Popup`] so it matches every other menu.

use egui::{Button, CornerRadius, Popup, Response, Stroke, StrokeKind};

use crate::{
    i18n::t,
    state::actions::FrapiAction,
    ui::{
        dropdown::{menu_popup_style, popup_frame},
        theme::FrapiTheme,
    },
};

/// Attach the copy/paste/duplicate/delete menu to a list row's `response`. The
/// menu actions are queued into `actions` on click; `can_paste` disables the
/// Paste entry when the clipboard doesn't hold a matching item.
///
/// Right-click does **not** select the row (that would open it in the details
/// panel); instead the row gets an outline while the menu is open — a purely
/// visual mark.
#[allow(clippy::too_many_arguments)]
pub fn item_menu(
    response: &Response,
    actions: &mut Vec<FrapiAction>,
    can_paste: bool,
    copy: FrapiAction,
    paste: FrapiAction,
    duplicate: FrapiAction,
    delete: FrapiAction,
    theme: &FrapiTheme,
) {
    let menu = Popup::context_menu(response)
        .frame(popup_frame(theme))
        .style(menu_popup_style(theme))
        .show(|ui| {
            style_menu(ui, theme);
            if ui.button(t("common.copy")).clicked() {
                actions.push(copy);
            }
            if ui
                .add_enabled(can_paste, Button::new(t("common.paste")))
                .clicked()
            {
                actions.push(paste);
            }
            if ui.button(t("common.duplicate")).clicked() {
                actions.push(duplicate);
            }
            ui.separator();
            if ui.button(t("common.delete")).clicked() {
                actions.push(delete);
            }
        });
    if menu.is_some() {
        highlight_row(response, theme);
    }
}

/// Outline `response`'s row while its context menu is open — a visual mark that
/// doesn't change the actual selection. Painted on the row's own layer, on top,
/// so it doesn't disturb the content.
pub fn highlight_row(response: &Response, theme: &FrapiTheme) {
    response.ctx.layer_painter(response.layer_id).rect_stroke(
        response.rect,
        CornerRadius::same(6),
        Stroke::new(1., theme.style().color().border().selection()),
        StrokeKind::Middle,
    );
}

/// Right-click menu for a list's empty area: a single Paste entry that drops the
/// clipboard item at the end of the list. `can_paste` disables it when the
/// clipboard is empty or holds a different kind of item.
pub fn paste_menu(
    response: &Response,
    actions: &mut Vec<FrapiAction>,
    can_paste: bool,
    paste: FrapiAction,
    theme: &FrapiTheme,
) {
    Popup::context_menu(response)
        .frame(popup_frame(theme))
        .style(menu_popup_style(theme))
        .show(|ui| {
            style_menu(ui, theme);
            if ui
                .add_enabled(can_paste, Button::new(t("common.paste")))
                .clicked()
            {
                actions.push(paste);
            }
        });
}

/// Fix the menu's width and text color (the popup style already sets the font,
/// panel fill and item hover). Shared by [`item_menu`] and the client tree's own
/// menu.
pub fn style_menu(ui: &mut egui::Ui, theme: &FrapiTheme) {
    ui.set_min_width(140.);
    ui.style_mut().visuals.override_text_color = Some(theme.style().color().text().secondary());
}
