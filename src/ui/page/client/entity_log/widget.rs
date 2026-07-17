//! Drawing for the log panel: the header with its level filters and the
//! scrollable message list.

use std::collections::HashSet;

use egui::{
    Align, Button, Color32, FontFamily, Frame, InnerResponse, Label, Layout, Margin, Pos2,
    Response, RichText, Shape, Stroke, Ui, vec2,
};

use crate::{
    i18n::t,
    state::actions::{DebugLevel, DebugMessage, FrapiAction},
    ui::{
        page::client::{
            build_right_panel_toggle_button,
            entity_log::widget::{
                builder::{
                    build_log_error_message, build_log_time_title, build_log_title_filter_button,
                },
                style::{
                    setup_logs_title_clear_button, setup_logs_title_filter_buttons,
                    setup_toggle_panel_button,
                },
            },
        },
        theme::FrapiTheme,
    },
};

pub mod builder;
pub mod style;

/// The log panel header: title, level filter chips and the Clear button.
///
/// # Returns
/// The actions its controls queued this frame.
pub fn draw_logs_title(
    current_filter: &HashSet<DebugLevel>,
    right_panel_is_visible: bool,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.horizontal(|ui| {
        ui.add_space(ui.available_width() - 30.);

        setup_toggle_panel_button(ui, theme);
        if ui
            .add_sized(
                vec2(30., 20.),
                build_right_panel_toggle_button(right_panel_is_visible, theme),
            )
            .clicked()
        {
            actions.push(FrapiAction::ToggleRightPanel);
        };
    });

    ui.add_space(5.);
    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        ui.add(
            Label::new(
                RichText::new(t("log.title"))
                    .color(theme.style().color().text().muted())
                    .family(FontFamily::Name(
                        theme.style().font().jb_mono_regular().into(),
                    )),
            )
            .selectable(false),
        );

        ui.add_space(ui.available_width() - 50.);

        setup_logs_title_clear_button(ui, theme);
        if ui
            .add_sized(vec2(50., 20.), Button::new(t("common.clear")))
            .clicked()
        {
            actions.push(FrapiAction::ClearLogs);
        };
    });

    ui.add_space(10.);

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        setup_logs_title_filter_buttons(ui, theme);

        if ui
            .add_sized(
                vec2(25., 15.),
                build_log_title_filter_button(&t("common.all"), current_filter.len() == 4, theme),
            )
            .clicked()
        {
            actions.push(FrapiAction::FilterLogs(vec![
                DebugLevel::Info,
                DebugLevel::Warning,
                DebugLevel::Error,
                DebugLevel::Success,
            ]));
        };
        if ui
            .add_sized(
                vec2(20., 15.),
                build_log_title_filter_button(
                    &t("log.info"),
                    current_filter.contains(&DebugLevel::Info),
                    theme,
                ),
            )
            .clicked()
        {
            actions.push(FrapiAction::FilterLogs(vec![DebugLevel::Info]));
        };
        if ui
            .add_sized(
                vec2(20., 15.),
                build_log_title_filter_button(
                    &t("log.success"),
                    current_filter.contains(&DebugLevel::Success),
                    theme,
                ),
            )
            .clicked()
        {
            actions.push(FrapiAction::FilterLogs(vec![DebugLevel::Success]));
        };
        if ui
            .add_sized(
                vec2(20., 15.),
                build_log_title_filter_button(
                    &t("log.warning"),
                    current_filter.contains(&DebugLevel::Warning),
                    theme,
                ),
            )
            .clicked()
        {
            actions.push(FrapiAction::FilterLogs(vec![DebugLevel::Warning]));
        };
        if ui
            .add_sized(
                vec2(20., 15.),
                build_log_title_filter_button(
                    &t("log.error"),
                    current_filter.contains(&DebugLevel::Error),
                    theme,
                ),
            )
            .clicked()
        {
            actions.push(FrapiAction::FilterLogs(vec![DebugLevel::Error]));
        };
    });
}

/// Draw one error entry.
pub fn draw_error_frame(
    message: &DebugMessage,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> InnerResponse<Response> {
    draw_frame(message, ui, theme.style().color().accents().red(), theme)
}
/// Draw one warning entry.
pub fn draw_warning_frame(
    message: &DebugMessage,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> InnerResponse<Response> {
    draw_frame(message, ui, theme.style().color().accents().orange(), theme)
}
/// Draw one info entry.
pub fn draw_info_frame(
    message: &DebugMessage,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> InnerResponse<Response> {
    draw_frame(message, ui, theme.style().color().border().default(), theme)
}
/// Draw one success entry.
pub fn draw_success_frame(
    message: &DebugMessage,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> InnerResponse<Response> {
    draw_frame(message, ui, theme.style().color().accents().green(), theme)
}

/// Shared body of the per-level entry drawers: timestamp, message tinted by
/// `frame_color`, and a delete button on hover.
fn draw_frame(
    message: &DebugMessage,
    ui: &mut Ui,
    frame_color: Color32,
    theme: &FrapiTheme,
) -> InnerResponse<Response> {
    let frame_response = Frame::new().inner_margin(Margin::same(5)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_max_height(100.);

        let response = ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            ui.add(build_log_time_title(message.time(), theme));
            ui.add_space(ui.available_width() - 20.);
            setup_toggle_panel_button(ui, theme);
            ui.add_sized(
                vec2(20., 20.),
                Button::new(
                    RichText::new("x")
                        .size(10.)
                        .color(theme.style().color().text().primary()),
                ),
            )
        });
        ui.add(build_log_error_message(
            message.message(),
            frame_color,
            theme,
        ));

        response.inner
    });

    let frame_rect = frame_response.response.rect;

    let draw_rect = vec![
        Pos2::new(frame_rect.min.x + 2., frame_rect.min.y - 3.),
        Pos2::new(frame_rect.min.x, frame_rect.min.y),
        Pos2::new(frame_rect.min.x, frame_rect.max.y),
        Pos2::new(frame_rect.min.x + 2., frame_rect.max.y + 3.),
    ];

    let shape = Shape::line(draw_rect, Stroke::new(2., frame_color));

    ui.painter().add(shape);

    frame_response
}
