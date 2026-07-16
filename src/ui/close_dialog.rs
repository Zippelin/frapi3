use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin, Modal,
    RichText, Stroke, TextFormat, Ui, ViewportCommand, text::LayoutJob, vec2,
};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

/// Styled "unsaved changes" confirmation modal shown when closing the window.
/// Offers Save / Don't save / Cancel, matching the app's theme.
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
                if ui.add(button_primary(theme)).clicked() {
                    state.save_to_file();
                    state.confirm_close();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                ui.add_space(8.);
                if ui.add(button_ghost("Cancel", theme)).clicked() {
                    state.cancel_close_dialog();
                }
                ui.add_space(8.);
                if ui.add(button_danger(theme)).clicked() {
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

fn dialog_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(20))
}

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
        "Unsaved changes",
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

fn dialog_body(theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new("You have unsaved changes. Save them before exiting?")
            .color(theme.style().color().text().muted())
            .font(FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            )),
    )
    .selectable(false)
}

fn button_primary(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("Save")
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ))
            .color(Color32::WHITE),
    )
    .fill(theme.style().color().accents().blue())
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(88., 30.))
}

fn button_ghost<'a>(label: &str, theme: &'a FrapiTheme) -> Button<'a> {
    Button::new(
        RichText::new(label.to_owned())
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ))
            .color(theme.style().color().text().secondary()),
    )
    .fill(Color32::TRANSPARENT)
    .stroke(Stroke::new(1., theme.style().color().border().default()))
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(88., 30.))
}

fn button_danger(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("Don't save")
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ))
            .color(theme.style().color().accents().red()),
    )
    .fill(theme.style().color().accents().red_bg())
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(88., 30.))
}

/// Flatten egui's default hover/press animations so custom button fills read cleanly.
fn setup_buttons_style(ui: &mut Ui, theme: &FrapiTheme) {
    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.hovered.expansion = 0.;
    visuals.active.expansion = 0.;
    visuals.hovered.bg_stroke = Stroke::NONE;
    visuals.active.bg_stroke = Stroke::NONE;
    visuals.hovered.fg_stroke = Stroke::new(0., theme.style().color().text().primary());
    visuals.active.fg_stroke = Stroke::new(0., theme.style().color().text().primary());
}
