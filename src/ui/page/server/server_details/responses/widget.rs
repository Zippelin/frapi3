//! Drawing for the Responses panel body: dataset names on the left, and an
//! editor (body + status + headers for HTTP, body only for WebSocket) on the
//! right, plus the editable header combo and status-code dropdown.

use egui::{
    Align, Button, CentralPanel, Color32, ComboBox, CornerRadius, FontFamily, Frame, Layout,
    Margin, Panel, Popup, PopupCloseBehavior, Pos2, RichText, ScrollArea, Sense, Shape, Stroke, Ui,
    vec2,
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
    ui::theme::FrapiTheme,
};

use crate::ui::page::server::server_details::widget::builder::{
    build_add_button, build_delete_button, build_dropdown_text, build_field_label,
    build_suggestion_popup_frame, build_value_textedit,
};
use crate::ui::page::server::server_details::widget::rules_header;
use crate::ui::page::server::server_details::widget::style::{
    setup_add_button, setup_dropdown, setup_dropdown_popup, setup_inputs,
};

pub(crate) mod builder;

use builder::{COMMON_HEADER_KEYS, STATUS_CODES, build_body_multiline, common_header_values};

/// Dataset names on the left, the selected dataset's editor on the right.
pub(crate) fn draw_responses(
    ui: &mut Ui,
    data: &mut ServerData,
    id: ServerId,
    selected_idx: usize,
    kind: ServerKind,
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
            draw_response_names(ui, &names, selected_idx, theme, actions);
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
                draw_response_name_item(ui, name, i == selected, i, theme, actions);
                ui.add_space(4.);
            }
        });
}

/// One dataset row; highlighted while selected, with a delete button on hover.
fn draw_response_name_item(
    ui: &mut Ui,
    name: &str,
    selected: bool,
    i: usize,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        // Left inset so the left-aligned name isn't flush to the edge.
        ui.style_mut().spacing.button_padding = vec2(8., 0.);
        // Keep the text position fixed across states. egui offsets a button's
        // content by `button_padding - bg_stroke.width`, so a hover border of a
        // different width would shift the left-aligned name; zero the border on
        // every state and show hover feedback with a fill instead.
        {
            let w = &mut ui.style_mut().visuals.widgets;
            w.inactive.bg_stroke = Stroke::NONE;
            w.hovered.bg_stroke = Stroke::NONE;
            w.active.bg_stroke = Stroke::NONE;
            w.hovered.expansion = 0.;
            w.active.expansion = 0.;
            w.inactive.weak_bg_fill = Color32::TRANSPARENT;
            w.hovered.weak_bg_fill = theme.style().color().panel().hover();
            w.active.weak_bg_fill = theme.style().color().panel().hover();
        }

        let name_w = (ui.available_width() - 30.).max(40.);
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
        let mut button = Button::new(
            RichText::new(display)
                .color(color)
                .family(FontFamily::Name(
                    theme.style().font().dm_sans_regular().into(),
                ))
                .size(11.),
        )
        .corner_radius(CornerRadius::same(6))
        .truncate()
        // Left-aligns the label (same trick the client entity list uses).
        .right_text("");
        if selected {
            // Selected: fixed highlight fill + selection border (its stroke is
            // the drawn frame, not `bg_stroke`, so it doesn't shift the text).
            button = button
                .fill(theme.style().color().panel().overlay())
                .stroke(Stroke::new(1., theme.style().color().border().selection()));
        }
        if ui.add_sized(vec2(name_w, 28.), button).clicked() {
            actions.push(FrapiAction::SelectResponseDataset(i));
        }
        setup_add_button(ui, theme);
        if ui
            .add_sized(vec2(26., 28.), build_delete_button(theme))
            .clicked()
        {
            actions.push(FrapiAction::DeleteResponseDataset(i));
        }
    });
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

    // Reserve the scrollbar's width in the row layout up front, so rows keep a
    // constant width whether or not the list overflows — no reflow/jump when the
    // bar appears — while the bar itself only shows when actually needed.
    ui.spacing_mut().scroll.floating = false;
    let scrollbar_w = ui.spacing().scroll.allocated_width();
    let content_w = (ui.available_width() - scrollbar_w).max(60.);
    let field_w = ((content_w - 26. - 12.) / 2.).max(60.);

    ScrollArea::vertical()
        .id_salt("response-headers")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for i in 0..dataset.headers.len() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    if editable_combo(
                        ui,
                        &mut dataset.headers[i].1,
                        COMMON_HEADER_KEYS,
                        ("hkey", i),
                        field_w,
                        theme,
                    ) {
                        actions.push(FrapiAction::ServerChanged);
                    }

                    let key = dataset.headers[i].1.clone();
                    if editable_combo(
                        ui,
                        &mut dataset.headers[i].2,
                        common_header_values(&key),
                        ("hval", i),
                        field_w,
                        theme,
                    ) {
                        actions.push(FrapiAction::ServerChanged);
                    }

                    setup_add_button(ui, theme);
                    if ui
                        .add_sized(vec2(26., 26.), build_delete_button(theme))
                        .clicked()
                    {
                        actions.push(FrapiAction::DeleteResponseHeader(i));
                    }
                });
                ui.add_space(4.);
            }

            // New-header row (temp fields, no change flag until added).
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                editable_combo(
                    ui,
                    &mut dataset.headers_new_line.0,
                    COMMON_HEADER_KEYS,
                    ("hkey-new",),
                    field_w,
                    theme,
                );
                let key = dataset.headers_new_line.0.clone();
                editable_combo(
                    ui,
                    &mut dataset.headers_new_line.1,
                    common_header_values(&key),
                    ("hval-new",),
                    field_w,
                    theme,
                );
                setup_add_button(ui, theme);
                if ui
                    .add_sized(vec2(26., 26.), build_add_button(theme))
                    .clicked()
                {
                    actions.push(FrapiAction::AddResponseHeader);
                }
            });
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

/// A text field with a dropdown of common suggestions; both editable and
/// pick-able. Returns `true` if the text changed. `width` is the whole cell.
fn editable_combo(
    ui: &mut Ui,
    text: &mut String,
    suggestions: &[&str],
    salt: impl std::hash::Hash,
    width: f32,
    theme: &FrapiTheme,
) -> bool {
    let mut changed = false;
    ui.allocate_ui_with_layout(
        vec2(width, 26.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            setup_inputs(ui, theme);
            let field_w = (width - 22. - 6.).max(24.);
            if ui
                .add_sized(vec2(field_w, 26.), build_value_textedit(text, "", theme))
                .changed()
            {
                changed = true;
            }

            ui.add_space(6.);
            // Painted dropdown triangle — font-independent so it always shows.
            let (arrow_rect, arrow) = ui.allocate_exact_size(vec2(22., 26.), Sense::click());
            let arrow_bg = if arrow.hovered() {
                theme.style().color().panel().overlay()
            } else {
                Color32::TRANSPARENT
            };
            ui.painter()
                .rect_filled(arrow_rect, CornerRadius::same(6), arrow_bg);
            let c = arrow_rect.center();
            ui.painter().add(Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - 4., c.y - 2.5),
                    Pos2::new(c.x + 4., c.y - 2.5),
                    Pos2::new(c.x, c.y + 3.),
                ],
                theme.style().color().text().muted(),
                Stroke::NONE,
            ));

            if !suggestions.is_empty() {
                Popup::from_toggle_button_response(&arrow)
                    .id(ui.make_persistent_id(salt))
                    .close_behavior(PopupCloseBehavior::CloseOnClick)
                    .frame(build_suggestion_popup_frame(theme))
                    .width(field_w.max(150.))
                    .show(|ui| {
                        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                            for suggestion in suggestions {
                                if ui
                                    .selectable_label(
                                        false,
                                        RichText::new(*suggestion)
                                            .color(theme.style().color().text().secondary())
                                            .family(FontFamily::Name(
                                                theme.style().font().jb_mono_regular().into(),
                                            ))
                                            .size(11.),
                                    )
                                    .clicked()
                                {
                                    *text = (*suggestion).to_string();
                                    changed = true;
                                }
                            }
                        });
                    });
            }
        },
    );
    changed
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
