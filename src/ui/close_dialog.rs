//! The "unsaved changes" modal shown when closing the window with work in
//! progress.
//!
//! Buttons drive their fill through egui's interaction states rather than a
//! fixed `.fill()`, so they react to hover and press. All style tweaks happen on
//! the modal's own `ui`, so nothing outside the dialog is affected.

use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin, Modal,
    RichText, Stroke, TextFormat, Ui, ViewportCommand, text::LayoutJob, vec2,
};

use crate::{i18n::t, state::FrapiState, ui::theme::FrapiTheme};

/// Draw the modal, if it is open.
///
/// Each button both persists (or discards) and confirms the close before
/// re-issuing it, since the original close request was cancelled to show this
/// prompt. Dismissing via Escape or the backdrop counts as Cancel.
pub fn draw(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    if !state.is_close_dialog_open() {
        return;
    }
    let ctx = ui.ctx().clone();

    let response = Modal::new(Id::new("close-confirm-modal"))
        .backdrop_color(Color32::from_black_alpha(160))
        .frame(dialog_frame(theme))
        .show(&ctx, |ui| {
            ui.set_width(320.);
            setup_buttons_style(ui, theme);

            ui.add(dialog_title(theme));
            ui.add_space(10.);
            ui.add(dialog_body(theme));
            ui.add_space(18.);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if add_primary(ui, theme).clicked() {
                    // Commit open drafts before writing — `save_to_file` alone
                    // persists only already-committed state, so the very edits
                    // that triggered this prompt would be lost.
                    state.save_all();
                    state.confirm_close();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                ui.add_space(8.);
                if add_ghost(ui, &t("common.cancel"), theme).clicked() {
                    state.cancel_close_dialog();
                }
                ui.add_space(8.);
                if add_danger(ui, theme).clicked() {
                    // Discard data changes but keep the new window size.
                    state.save_window_only();
                    state.confirm_close();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            });
        });

    // Clicking the backdrop or pressing Escape dismisses the prompt.
    if response.should_close() {
        state.cancel_close_dialog();
    }
}

/// The modal's panel: elevated, bordered, rounded.
fn dialog_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(20))
}

/// Heading with the orange "unsaved" dot, matching the entity-list marker.
fn dialog_title(theme: &FrapiTheme) -> egui::Label {
    let mut job = LayoutJob::default();

    job.append(
        &theme.icon().circle(),
        0.,
        TextFormat {
            color: theme.style().color().accents().orange(),
            font_id: FontId::new(12., FontFamily::Monospace),
            valign: Align::Center,
            ..Default::default()
        },
    );

    job.append(
        &t("close.title"),
        8.,
        TextFormat {
            color: theme.style().color().text().primary(),
            font_id: FontId::new(
                15.,
                FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    egui::Label::new(job).selectable(false)
}

/// The explanatory line under the heading.
fn dialog_body(theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(t("close.body"))
            .color(theme.style().color().text().muted())
            .font(FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            )),
    )
    .selectable(false)
}

/// Shared label styling for the dialog's buttons.
fn button_label(text: &str, color: Color32, theme: &FrapiTheme) -> RichText {
    RichText::new(text.to_owned())
        .font(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().dm_sans_regular().into()),
        ))
        .color(color)
}

/// Add a button whose fill reacts to hover/press through egui's interaction
/// states. All style mutation is on the modal's own `ui`, so nothing outside
/// the dialog is affected. `stroke` is applied in every state (`NONE` = none).
fn add_state_button(
    ui: &mut Ui,
    label: RichText,
    inactive: Color32,
    hovered: Color32,
    active: Color32,
    stroke: Stroke,
) -> egui::Response {
    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.weak_bg_fill = inactive;
    widgets.inactive.bg_fill = inactive;
    widgets.inactive.bg_stroke = stroke;
    widgets.hovered.weak_bg_fill = hovered;
    widgets.hovered.bg_fill = hovered;
    widgets.hovered.bg_stroke = stroke;
    widgets.active.weak_bg_fill = active;
    widgets.active.bg_fill = active;
    widgets.active.bg_stroke = stroke;

    ui.add(
        Button::new(label)
            .corner_radius(CornerRadius::same(6))
            .min_size(vec2(88., 30.)),
    )
}

/// The Save button: solid blue, lighter on hover, darker on press.
fn add_primary(ui: &mut Ui, theme: &FrapiTheme) -> egui::Response {
    let blue = theme.style().color().accents().blue();
    add_state_button(
        ui,
        button_label(&t("common.save"), Color32::WHITE, theme),
        blue,
        shade(blue, Color32::WHITE, 0.14),
        shade(blue, Color32::BLACK, 0.16),
        Stroke::NONE,
    )
}

/// The Cancel button: bordered and transparent until hovered.
fn add_ghost(ui: &mut Ui, label: &str, theme: &FrapiTheme) -> egui::Response {
    let stroke = Stroke::new(1., theme.style().color().border().default());
    add_state_button(
        ui,
        button_label(label, theme.style().color().text().secondary(), theme),
        Color32::TRANSPARENT,
        theme.style().color().panel().overlay(),
        theme.style().color().panel().hover(),
        stroke,
    )
}

/// The "Don't save" button: tinted red background, redder as it's engaged.
fn add_danger(ui: &mut Ui, theme: &FrapiTheme) -> egui::Response {
    let red_bg = theme.style().color().accents().red_bg();
    let red = theme.style().color().accents().red();
    add_state_button(
        ui,
        button_label(&t("close.dont_save"), red, theme),
        red_bg,
        shade(red_bg, red, 0.32),
        shade(red_bg, red, 0.5),
        Stroke::NONE,
    )
}

/// Flatten egui's expansion/stroke animations so the custom per-state fills
/// read cleanly (fills themselves are set per button in `add_state_button`).
fn setup_buttons_style(ui: &mut Ui, theme: &FrapiTheme) {
    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.hovered.expansion = 0.;
    visuals.active.expansion = 0.;
    visuals.hovered.fg_stroke = Stroke::new(0., theme.style().color().text().primary());
    visuals.active.fg_stroke = Stroke::new(0., theme.style().color().text().primary());
}

/// Linearly blend `base` toward `toward` by `t` (0..=1), per channel.
fn shade(base: Color32, toward: Color32, t: f32) -> Color32 {
    let mix = |a: u8, b: u8| {
        (a as f32 + (b as f32 - a as f32) * t)
            .round()
            .clamp(0., 255.) as u8
    };
    Color32::from_rgba_unmultiplied(
        mix(base.r(), toward.r()),
        mix(base.g(), toward.g()),
        mix(base.b(), toward.b()),
        mix(base.a(), toward.a()),
    )
}
