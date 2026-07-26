//! Drawing for the Responses panel body: dataset names on the left, and an
//! editor (body + status + headers for HTTP, body only for WebSocket) on the
//! right, plus the editable header combo and status-code dropdown.

use egui::{
    Align, CentralPanel, ComboBox, FontFamily, FontId, Frame, Layout, Margin, Panel, RichText,
    ScrollArea, Sense, TextFormat, Ui, text::LayoutJob, vec2,
};

use crate::{
    i18n::t,
    state::{
        actions::FrapiAction,
        server::{
            entity::{ServerData, ServerKind},
            list::ServerId,
            response::ResponseDataset,
        },
    },
    ui::{
        common_headers,
        context_menu,
        data_table::{Column, DataTable},
        list_row,
        theme::FrapiTheme,
    },
};

use crate::ui::page::server::server_details::widget::builder::{
    build_dropdown_text, build_field_label, build_value_textedit,
};
use crate::ui::page::server::server_details::widget::rules_header;
use crate::ui::page::server::server_details::widget::style::{
    setup_dropdown, setup_dropdown_popup, setup_inputs,
};

pub(crate) mod builder;

use builder::{STATUS_CODES, build_body_multiline};

/// Dataset names on the left, the selected dataset's editor on the right.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_responses(
    ui: &mut Ui,
    data: &mut ServerData,
    id: ServerId,
    selected_idx: usize,
    kind: ServerKind,
    can_paste: bool,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let names: Vec<String> = data.responses.iter().map(|d| d.name.clone()).collect();

    Panel::left("response-names")
        // Small insets so the header add-button and name rows don't sit flush
        // against the section's left edge or the resize divider on the right.
        .frame(Frame::new().inner_margin(Margin {
            left: 6,
            right: 10,
            top: 0,
            bottom: 0,
        }))
        .resizable(true)
        .min_size(150.)
        .default_size(190.)
        .max_size(320.)
        .show_inside(ui, |ui| {
            draw_response_names(ui, &names, selected_idx, can_paste, theme, actions);
        });

    CentralPanel::default()
        .frame(Frame::new().inner_margin(Margin {
            left: 12,
            right: 0,
            top: 0,
            bottom: 0,
        }))
        .show_inside(ui, |ui| {
            if let Some(dataset) = data.responses.get_mut(selected_idx) {
                draw_response_editor(ui, dataset, id, kind, theme, actions);
            } else {
                ui.centered_and_justified(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(t("server.no_response_selected"))
                                .color(theme.style().color().text().muted())
                                .family(FontFamily::Name(
                                    theme.style().font().dm_sans_regular().into(),
                                ))
                                .size(12.),
                        )
                        .selectable(false),
                    );
                });
            }
        });
}

/// The dataset list on the left of the Responses tab.
fn draw_response_names(
    ui: &mut Ui,
    names: &[String],
    selected: usize,
    can_paste: bool,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    if rules_header(ui, &t("server.responses_header"), theme) {
        actions.push(FrapiAction::AddResponseDataset);
    }
    ui.add_space(8.);

    ui.spacing_mut().scroll.floating = false;
    ScrollArea::vertical()
        .id_salt("response-names")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (i, name) in names.iter().enumerate() {
                draw_response_name_item(ui, name, i == selected, i, can_paste, theme, actions);
                ui.add_space(4.);
            }

            // Right-click the empty area below the list to paste at the end.
            let empty = ui.allocate_response(ui.available_size(), Sense::click());
            context_menu::paste_menu(
                &empty,
                actions,
                can_paste,
                FrapiAction::PasteResponseDataset(names.len()),
                theme,
            );
        });
}

/// One dataset row; highlighted while selected, with an always-visible delete
/// button. Shares the request/env list chrome via [`list_row`].
fn draw_response_name_item(
    ui: &mut Ui,
    name: &str,
    selected: bool,
    i: usize,
    can_paste: bool,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let display = if name.trim().is_empty() {
        t("server.unnamed_response")
    } else {
        name.to_string()
    };
    let color = if selected {
        theme.style().color().text().primary()
    } else {
        theme.style().color().text().secondary()
    };
    let mut job = LayoutJob::default();
    job.append(
        &display,
        8.,
        TextFormat {
            color,
            font_id: FontId::new(
                11.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    let (select, delete) = list_row::row(ui, job, 28., selected, list_row::Delete::Always, theme);
    if select.clicked() {
        actions.push(FrapiAction::SelectResponseDataset(i));
    }
    context_menu::item_menu(
        &select,
        actions,
        can_paste,
        FrapiAction::CopyResponseDataset(i),
        FrapiAction::PasteResponseDataset(i),
        FrapiAction::DuplicateResponseDataset(i),
        FrapiAction::DeleteResponseDataset(i),
        theme,
    );
    if let Some(delete) = delete
        && delete.clicked()
    {
        actions.push(FrapiAction::DeleteResponseDataset(i));
    }
}

/// Editor for the selected dataset. HTTP: name + body + status on the left,
/// headers on the right. WebSocket: just name + body (no status/headers).
fn draw_response_editor(
    ui: &mut Ui,
    dataset: &mut ResponseDataset,
    id: ServerId,
    kind: ServerKind,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let full_h = ui.available_height();

    if kind == ServerKind::Websocket {
        // WebSocket messages carry no status code or headers — name + body only.
        // Square band coloured over the whole DATA column, header to bottom.
        Frame::new()
            .fill(theme.style().color().panel().surface())
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(ui.available_height());
                column_header(ui, &t("server.data"), theme);
                ui.add_space(6.);
                draw_response_data_head(ui, dataset, theme, actions);
                if ui
                    .add_sized(
                        vec2(ui.available_width(), ui.available_height()),
                        build_body_multiline(&mut dataset.body, theme),
                    )
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }
            });
        return;
    }

    let col_w = ((ui.available_width() - 14.) / 2.).max(120.);

    ui.horizontal_top(|ui| {
        // Left column: DATA — name, body, status on a distinct panel band that
        // is coloured over the whole column, from the header down to the bottom.
        ui.allocate_ui_with_layout(vec2(col_w, full_h), Layout::top_down(Align::Min), |ui| {
            Frame::new()
                .fill(theme.style().color().panel().surface())
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(ui.available_height());

                    column_header(ui, &t("server.data"), theme);
                    ui.add_space(6.);
                    draw_response_data_head(ui, dataset, theme, actions);

                    // Reserve room for the status block below the body.
                    let status_block_h = 62.;
                    let body_h = (ui.available_height() - status_block_h).max(60.);
                    if ui
                        .add_sized(
                            vec2(ui.available_width(), body_h),
                            build_body_multiline(&mut dataset.body, theme),
                        )
                        .changed()
                    {
                        actions.push(FrapiAction::ServerChanged);
                    }

                    ui.add_space(8.);
                    ui.add(build_field_label(&t("server.status"), theme));
                    ui.add_space(4.);
                    let status_w = ui.available_width();
                    status_combo(
                        ui,
                        &mut dataset.status,
                        ("resp-status", id),
                        status_w,
                        theme,
                        actions,
                    );
                });
        });

        ui.add_space(14.);

        // Right column: HEADERS. The top space matches the DATA band's inner
        // margin so the two column headers line up.
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), full_h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.add_space(10.);
                draw_response_headers(ui, dataset, id, theme, actions);
            },
        );
    });
}

/// Shared name field + BODY label at the top of the Data panel.
fn draw_response_data_head(
    ui: &mut Ui,
    dataset: &mut ResponseDataset,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    setup_inputs(ui, theme);
    if ui
        .add_sized(
            vec2(ui.available_width(), 30.),
            build_value_textedit(&mut dataset.name, &t("server.response_name"), theme),
        )
        .changed()
    {
        actions.push(FrapiAction::ServerChanged);
    }
    ui.add_space(8.);
    ui.add(build_field_label(&t("server.body"), theme));
    ui.add_space(4.);
}

/// The selected dataset's response headers: existing rows plus the draft row.
fn draw_response_headers(
    ui: &mut Ui,
    dataset: &mut ResponseDataset,
    _id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    column_header(ui, &t("server.headers"), theme);
    ui.add_space(6.);

    DataTable::new(
        "server-response-headers",
        vec![
            Column::new(t("common.header")),
            Column::new(t("common.key")),
        ],
    )
    .add_row(true)
    .show(ui, theme, |body| {
        for i in 0..dataset.headers.len() {
            // No `{{ }}` completion here (mock responses are literal), but the
            // same common-header key/value dropdowns as the request table.
            if body
                .suggest_cell(&mut dataset.headers[i].1, "", false, &common_headers::keys())
                .changed
            {
                actions.push(FrapiAction::ServerChanged);
            }
            let key = dataset.headers[i].1.clone();
            if body
                .suggest_cell(&mut dataset.headers[i].2, "", false, &common_headers::values(&key))
                .changed
            {
                actions.push(FrapiAction::ServerChanged);
            }
            if body.delete() {
                actions.push(FrapiAction::DeleteResponseHeader(i));
            }
            body.end_row();
        }

        // New-header row (temp fields, no change flag until added).
        body.suggest_cell(&mut dataset.headers_new_line.0, "", false, &common_headers::keys());
        let key = dataset.headers_new_line.0.clone();
        body.suggest_cell(&mut dataset.headers_new_line.1, "", false, &common_headers::values(&key));
        if body.add() {
            actions.push(FrapiAction::AddResponseHeader);
        }
        body.end_row();
    });
}

/// Fixed-height (26px) column header label, so the columns line up.
fn column_header(ui: &mut Ui, title: &str, theme: &FrapiTheme) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 26.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(build_field_label(title, theme));
        },
    );
}

/// Status-code dropdown (numeric code + short reason).
fn status_combo(
    ui: &mut Ui,
    status: &mut u16,
    salt: impl std::hash::Hash,
    width: f32,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    setup_dropdown(ui, theme);
    let before = *status;
    let current = STATUS_CODES
        .iter()
        .find(|(code, _)| code == status)
        .map(|(code, reason)| format!("{code} {reason}"))
        .unwrap_or_else(|| status.to_string());
    // `ComboBox::width` is effectively the total width (button padding cancels
    // out), so pass the full column width to match the body field above.
    ComboBox::from_id_salt(salt)
        .selected_text(build_dropdown_text(current, theme))
        .width(width.max(80.))
        .popup_style(setup_dropdown_popup(theme))
        .show_ui(ui, |ui| {
            for (code, reason) in STATUS_CODES {
                if ui
                    .selectable_label(
                        status == code,
                        RichText::new(format!("{code} {reason}"))
                            .family(FontFamily::Name(
                                theme.style().font().jb_mono_regular().into(),
                            ))
                            .size(11.),
                    )
                    .clicked()
                {
                    *status = *code;
                }
            }
        });
    if *status != before {
        actions.push(FrapiAction::ServerChanged);
    }
}
