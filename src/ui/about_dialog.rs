//! The "About" modal: the app name, version and a short description, with a
//! single Close button. Opened from the menu-bar info button.
//!
//! Mirrors [`crate::ui::close_dialog`]'s structure (centered [`Modal`] with a
//! backdrop, a bordered panel, state-driven buttons) so it looks like the rest
//! of the app.

use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin, Modal,
    RichText, Stroke, Ui, vec2,
};

use crate::{i18n::t, state::FrapiState, ui::theme::FrapiTheme};

/// The project's public repository, shown as a link in the modal.
const REPO_URL: &str = "https://github.com/Zippelin/frapi3";

/// Draw the modal, if it is open.
pub fn draw(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    if !state.is_about_open() {
        return;
    }
    let ctx = ui.ctx().clone();

    let response = Modal::new(Id::new("about-modal"))
        .backdrop_color(Color32::from_black_alpha(160))
        .frame(dialog_frame(theme))
        .show(&ctx, |ui| {
            ui.set_width(340.);
            setup_buttons_style(ui, theme);

            ui.vertical_centered(|ui| {
                ui.add(title(theme));
                ui.add_space(4.);
                ui.add(version(theme));
                ui.add_space(14.);
                ui.add(description(theme));
                ui.add_space(12.);
                ui.add(license(theme));
                ui.add_space(6.);
                repo_link(ui, theme);
            });
            ui.add_space(20.);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if add_close(ui, theme).clicked() {
                    state.close_about();
                }
            });
        });

    // Clicking the backdrop or pressing Escape dismisses it.
    if response.should_close() {
        state.close_about();
    }
}

/// The modal's panel: elevated, bordered, rounded.
fn dialog_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(24))
}

/// The app name, large.
fn title(theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(env!("CARGO_PKG_NAME"))
            .color(theme.style().color().text().primary())
            .font(FontId::new(
                26.,
                FontFamily::Name(theme.style().font().syne_bold().into()),
            )),
    )
    .selectable(false)
}

/// The version line, muted.
fn version(theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
            .color(theme.style().color().text().muted())
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            )),
    )
    .selectable(false)
}

/// The short description, centered and wrapped.
fn description(theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(t("about.description"))
            .color(theme.style().color().text().secondary())
            .font(FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            )),
    )
    .selectable(false)
    .halign(Align::Center)
}

/// The license line, muted.
fn license(theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(t("about.license"))
            .color(theme.style().color().text().muted())
            .font(FontId::new(
                11.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            )),
    )
    .selectable(false)
}

/// The clickable repository link, opened in the system browser on click.
fn repo_link(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.hyperlink_color = theme.style().color().accents().blue();
    ui.hyperlink_to(
        RichText::new(REPO_URL.trim_start_matches("https://")).font(FontId::new(
            11.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )),
        REPO_URL,
    );
}

/// The Close button: solid blue, lighter on hover, darker on press.
fn add_close(ui: &mut Ui, theme: &FrapiTheme) -> egui::Response {
    let blue = theme.style().color().accents().blue();
    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.weak_bg_fill = blue;
    widgets.inactive.bg_fill = blue;
    widgets.hovered.weak_bg_fill = shade(blue, Color32::WHITE, 0.14);
    widgets.hovered.bg_fill = shade(blue, Color32::WHITE, 0.14);
    widgets.active.weak_bg_fill = shade(blue, Color32::BLACK, 0.16);
    widgets.active.bg_fill = shade(blue, Color32::BLACK, 0.16);

    ui.add(
        Button::new(
            RichText::new(t("common.close"))
                .font(FontId::new(
                    12.,
                    FontFamily::Name(theme.style().font().dm_sans_regular().into()),
                ))
                .color(Color32::WHITE),
        )
        .corner_radius(CornerRadius::same(6))
        .min_size(vec2(88., 30.)),
    )
}

/// Flatten egui's expansion/stroke animations so the custom fills read cleanly.
fn setup_buttons_style(ui: &mut Ui, theme: &FrapiTheme) {
    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.hovered.expansion = 0.;
    visuals.active.expansion = 0.;
    visuals.hovered.bg_stroke = Stroke::NONE;
    visuals.active.bg_stroke = Stroke::NONE;
    visuals.inactive.bg_stroke = Stroke::NONE;
    visuals.hovered.fg_stroke = Stroke::new(0., theme.style().color().text().primary());
    visuals.active.fg_stroke = Stroke::new(0., theme.style().color().text().primary());
}

/// Linearly blend `base` toward `toward` by `t` (0..=1), per channel.
fn shade(base: Color32, toward: Color32, t: f32) -> Color32 {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round().clamp(0., 255.) as u8;
    Color32::from_rgba_unmultiplied(
        mix(base.r(), toward.r()),
        mix(base.g(), toward.g()),
        mix(base.b(), toward.b()),
        mix(base.a(), toward.a()),
    )
}
