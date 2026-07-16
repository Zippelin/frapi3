use egui::{
    Align, Button, CentralPanel, Color32, ComboBox, CornerRadius, FontFamily, FontId, FontSelection,
    Frame, Id, Layout, Margin, Panel, Popup, PopupCloseBehavior, Pos2, RichText, ScrollArea, Sense,
    Shape, Stroke, TextEdit, Ui, scroll_area::ScrollBarVisibility, style::StyleModifier, vec2,
};

use crate::{
    state::{
        FrapiState,
        actions::FrapiAction,
        server::{
            ServerTab,
            entity::{BindMode, ServerData, ServerEntity, ServerKind},
            list::ServerId,
            response::ResponseDataset,
            rule::{Condition, ConditionKind, UrlGroup},
        },
    },
    ui::theme::FrapiTheme,
};

/// Fixed height of the top config section — identical for HTTP and WebSocket so
/// the tab panel below lines up between the two kinds.
const HEADER_HEIGHT: f32 = 190.;

/// Draw the right-hand details area for the selected server: a fixed-height
/// config header on top and the Rules/Responses tab panel below.
pub fn draw(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    let Some((kind, id)) = state.data().server().selected() else {
        ui.centered_and_justified(|ui| {
            ui.add(
                egui::Label::new(
                    RichText::new("Select a server")
                        .color(theme.style().color().text().muted())
                        .family(FontFamily::Name(
                            theme.style().font().dm_sans_regular().into(),
                        ))
                        .size(13.),
                )
                .selectable(false),
            );
        });
        return;
    };

    Panel::top("server-details-header")
        .frame(section_frame(theme))
        .resizable(false)
        .min_size(HEADER_HEIGHT)
        .max_size(HEADER_HEIGHT)
        .default_size(HEADER_HEIGHT)
        .show_inside(ui, |ui| {
            let mut actions = vec![];
            if let Some(entity) = state.data_mut().server_mut().list_mut(kind).get_mut(id) {
                entity.begin_edit();
                draw_config_header(ui, entity, id, kind, theme, &mut actions);
            }
            state.push_actions(actions);
        });

    CentralPanel::default()
        .frame(section_frame(theme))
        .show_inside(ui, |ui| {
            draw_tabs(ui, state, theme, kind);
        });
}

fn draw_config_header(
    ui: &mut Ui,
    entity: &mut ServerEntity,
    id: crate::state::server::list::ServerId,
    kind: ServerKind,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    // Read runtime state before taking the mutable draft borrow.
    let running = entity.is_running();
    let clients = entity.connected_clients().clone();
    let data = entity
        .editable_mut()
        .draft_mut()
        .expect("draft exists after begin_edit");

    // Row 1: name + port.
    ui.horizontal(|ui| {
        setup_inputs(ui, theme);
        let port_area = 110.;
        let name_width = (ui.available_width() - port_area - 8.).max(120.);

        if ui
            .add_sized(vec2(name_width, 32.), name_textedit(&mut data.name, theme))
            .changed()
        {
            actions.push(FrapiAction::ServerChanged);
        }

        ui.add_space(8.);
        ui.add(field_label("Port", theme));
        ui.add_space(6.);

        // Port text field backed by a temp buffer so partial input is allowed.
        let port_id = Id::new(("server-port", id));
        let mut buffer = ui
            .data(|d| d.get_temp::<String>(port_id))
            .unwrap_or_else(|| data.port.to_string());
        let resp = ui.add_sized(vec2(64., 32.), port_textedit(&mut buffer, theme));
        if resp.changed() {
            if let Ok(port) = buffer.trim().parse::<u16>() {
                if port != data.port {
                    data.port = port;
                    actions.push(FrapiAction::ServerChanged);
                }
            }
        }
        if !resp.has_focus() {
            buffer = data.port.to_string();
        }
        ui.data_mut(|d| d.insert_temp(port_id, buffer));
    });

    ui.add_space(10.);

    // Row 2: bind toggle + enable/disable.
    ui.horizontal(|ui| {
        if ui.add(bind_toggle(data.bind, theme)).clicked() {
            data.bind = flip_bind(data.bind);
            actions.push(FrapiAction::ServerChanged);
        }

        ui.add_space(8.);

        if running {
            if ui.add(power_button("Disable", false, theme)).clicked() {
                actions.push(FrapiAction::StopServer);
            }
        } else if ui.add(power_button("Enable", true, theme)).clicked() {
            actions.push(FrapiAction::StartServer);
        }
    });

    // WebSocket: connected clients list fills the remaining fixed height.
    if kind == ServerKind::Websocket {
        ui.add_space(12.);
        ui.add(field_label("Connected clients", theme));
        ui.add_space(4.);
        Frame::new()
            .fill(theme.style().color().panel().base())
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ScrollArea::vertical()
                    .id_salt("ws-connected-clients")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if clients.is_empty() {
                            ui.add(
                                egui::Label::new(
                                    RichText::new("No clients connected")
                                        .color(theme.style().color().text().muted())
                                        .family(FontFamily::Name(
                                            theme.style().font().dm_sans_regular().into(),
                                        ))
                                        .size(11.),
                                )
                                .selectable(false),
                            );
                        }
                        for client in &clients {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(client)
                                        .color(theme.style().color().text().secondary())
                                        .family(FontFamily::Name(
                                            theme.style().font().jb_mono_regular().into(),
                                        ))
                                        .size(11.),
                                )
                                .selectable(false),
                            );
                        }
                    });
            });
    }
}

/// Tab bar (Rules / Responses) plus the selected tab's body.
fn draw_tabs(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme, kind: ServerKind) {
    let selected_tab = state.data().server().selected_tab();
    let Some((_, id)) = state.data().server().selected() else {
        return;
    };
    let mut actions: Vec<FrapiAction> = vec![];

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        setup_tab_selector(ui, theme);

        let rules_resp = ui.add_sized(
            vec2(90., 34.),
            tab_button("Rules", selected_tab == ServerTab::Rules, theme),
        );
        if rules_resp.clicked() {
            actions.push(FrapiAction::SwitchServerTab(ServerTab::Rules));
        }

        let responses_resp = ui.add_sized(
            vec2(90., 34.),
            tab_button("Responses", selected_tab == ServerTab::Responses, theme),
        );
        if responses_resp.clicked() {
            actions.push(FrapiAction::SwitchServerTab(ServerTab::Responses));
        }

        // Blue underline under the selected tab.
        let selected_rect = match selected_tab {
            ServerTab::Rules => rules_resp.rect,
            ServerTab::Responses => responses_resp.rect,
        };
        let y = selected_rect.max.y;
        ui.painter().line_segment(
            [
                Pos2::new(selected_rect.min.x, y),
                Pos2::new(selected_rect.max.x, y),
            ],
            Stroke::new(2., theme.style().color().accents().blue()),
        );
    });

    ui.add_space(12.);

    match selected_tab {
        ServerTab::Rules => {
            if let Some(entity) = state.data_mut().server_mut().list_mut(kind).get_mut(id) {
                entity.begin_edit();
                if let Some(data) = entity.editable_mut().draft_mut() {
                    draw_rules(ui, data, id, kind, theme, &mut actions);
                }
            }
        }
        ServerTab::Responses => {
            let selected_idx = state.data().server().selected_response_idx();
            if let Some(entity) = state.data_mut().server_mut().list_mut(kind).get_mut(id) {
                entity.begin_edit();
                if let Some(data) = entity.editable_mut().draft_mut() {
                    draw_responses(ui, data, id, selected_idx, kind, theme, &mut actions);
                }
            }
        }
    }

    state.push_actions(actions);
}

/// The Rules tab body. HTTP servers route by URL groups; WebSocket servers use
/// a flat list of body conditions.
fn draw_rules(
    ui: &mut Ui,
    data: &mut ServerData,
    id: ServerId,
    kind: ServerKind,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    match kind {
        ServerKind::Http => draw_rules_http(ui, data, id, theme, actions),
        ServerKind::Websocket => draw_rules_ws(ui, data, id, theme, actions),
    }
}

/// HTTP: a list of URL-group plates, each with its own conditions + backup.
fn draw_rules_http(
    ui: &mut Ui,
    data: &mut ServerData,
    id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    if rules_header(ui, "URL ROUTES", theme) {
        actions.push(FrapiAction::AddUrlGroup);
    }
    ui.add_space(8.);

    let prefix = format!("http://{}:{}", data.bind.host(), data.port);
    let response_names: Vec<String> = data.responses.iter().map(|r| r.name.clone()).collect();

    ui.spacing_mut().scroll.floating = false;
    ScrollArea::vertical()
        .id_salt("server-url-groups")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for g in 0..data.url_groups.len() {
                draw_url_group(
                    ui,
                    &mut data.url_groups[g],
                    g,
                    &prefix,
                    &response_names,
                    id,
                    theme,
                    actions,
                );
                ui.add_space(12.);
            }
        });
}

/// WebSocket: flat body-only conditions plus a single backup.
fn draw_rules_ws(
    ui: &mut Ui,
    data: &mut ServerData,
    id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    if rules_header(ui, "BODY CONDITIONS", theme) {
        actions.push(FrapiAction::AddWsCondition);
    }
    ui.add_space(8.);

    let response_names: Vec<String> = data.responses.iter().map(|r| r.name.clone()).collect();

    ui.spacing_mut().scroll.floating = false;
    ScrollArea::vertical()
        .id_salt("server-ws-conditions")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for c in 0..data.ws_conditions.len() {
                draw_ws_condition(
                    ui,
                    &mut data.ws_conditions[c],
                    c,
                    &response_names,
                    id,
                    theme,
                    actions,
                );
                ui.add_space(8.);
            }
            draw_backup_condition(
                ui,
                &mut data.ws_backup,
                ("ws-backup", id),
                &response_names,
                theme,
                actions,
            );
        });
}

/// Header row with a title and a right-aligned add button. Returns `true` when
/// the add button is clicked.
fn rules_header(ui: &mut Ui, title: &str, theme: &FrapiTheme) -> bool {
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 26.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(field_label(title, theme));
            ui.add_space((ui.available_width() - 26.).max(0.));
            setup_add_button(ui, theme);
            clicked = ui.add_sized(vec2(26., 26.), add_button(theme)).clicked();
        },
    );
    clicked
}

/// One HTTP URL-group plate: the path, its conditions, and the backup.
fn draw_url_group(
    ui: &mut Ui,
    group: &mut UrlGroup,
    g: usize,
    prefix: &str,
    response_names: &[String],
    id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let inner_w = (ui.available_width() - 24. - 4.).max(0.);
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(inner_w);

            // Header row (always visible): fold toggle, uri, add-condition, delete.
            ui.horizontal(|ui| {
                setup_inputs(ui, theme);
                ui.spacing_mut().item_spacing.x = 0.;
                setup_add_button(ui, theme);

                if ui
                    .add_sized(vec2(22., 30.), fold_button(group.expanded, theme))
                    .clicked()
                {
                    group.expanded = !group.expanded;
                }
                ui.add_space(6.);

                let uri_w = (ui.available_width() - 22. - 28. - 6. - 28.).max(80.);
                if ui
                    .add_sized(vec2(uri_w, 30.), value_textedit(&mut group.uri, "/path", theme))
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }

                // Push the buttons to the right edge with a comfortable gap.
                ui.add_space((ui.available_width() - 22. - 6. - 28.).max(0.));

                if ui.add_sized(vec2(22., 30.), add_button(theme)).clicked() {
                    // Adding a condition expands the plate.
                    group.expanded = true;
                    actions.push(FrapiAction::AddCondition(g));
                }
                ui.add_space(6.);
                if ui.add_sized(vec2(28., 30.), delete_button(theme)).clicked() {
                    actions.push(FrapiAction::DeleteUrlGroup(g));
                }
            });

            if !group.expanded {
                return;
            }

            // Full address this route matches.
            ui.add_space(4.);
            ui.add(
                egui::Label::new(
                    RichText::new(format!("{prefix}{}", group.uri))
                        .color(theme.style().color().text().muted())
                        .family(FontFamily::Name(
                            theme.style().font().jb_mono_regular().into(),
                        ))
                        .size(10.),
                )
                .selectable(false)
                .truncate(),
            );

            ui.add_space(8.);
            for c in 0..group.conditions.len() {
                draw_condition_http(
                    ui,
                    &mut group.conditions[c],
                    g,
                    c,
                    response_names,
                    id,
                    theme,
                    actions,
                );
                ui.add_space(6.);
            }

            draw_backup_condition(
                ui,
                &mut group.backup,
                ("group-backup", id, g),
                response_names,
                theme,
                actions,
            );
        });
}

/// One HTTP condition: match kind (header/query/body) + fields + response.
fn draw_condition_http(
    ui: &mut Ui,
    cond: &mut Condition,
    g: usize,
    c: usize,
    response_names: &[String],
    id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let inner_w = (ui.available_width() - 16.).max(0.);
    Frame::new()
        .fill(theme.style().color().panel().base())
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(inner_w);

            // Row: kind dropdown + delete.
            ui.horizontal(|ui| {
                setup_inputs(ui, theme);
                condition_kind_combo(ui, &mut cond.match_kind, ("cond-kind", id, g, c), theme, actions);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    setup_add_button(ui, theme);
                    if ui.add_sized(vec2(28., 30.), delete_button(theme)).clicked() {
                        actions.push(FrapiAction::DeleteCondition(g, c));
                    }
                });
            });

            draw_condition_fields(ui, cond, theme, actions);

            ui.add_space(8.);
            response_row(
                ui,
                &mut cond.response_name,
                response_names,
                ("cond-resp", id, g, c),
                theme,
                actions,
            );
        });
}

/// One WebSocket condition: body substring + response. Always matches by body.
fn draw_ws_condition(
    ui: &mut Ui,
    cond: &mut Condition,
    c: usize,
    response_names: &[String],
    id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let inner_w = (ui.available_width() - 20. - 4.).max(0.);
    Frame::new()
        .fill(theme.style().color().panel().base())
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.horizontal(|ui| {
                setup_inputs(ui, theme);
                let body_w = (ui.available_width() - 28. - 8.).max(80.);
                if ui
                    .add_sized(
                        vec2(body_w, 30.),
                        value_textedit(&mut cond.body, "body contains…", theme),
                    )
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    setup_add_button(ui, theme);
                    if ui.add_sized(vec2(28., 30.), delete_button(theme)).clicked() {
                        actions.push(FrapiAction::DeleteWsCondition(c));
                    }
                });
            });

            ui.add_space(8.);
            response_row(
                ui,
                &mut cond.response_name,
                response_names,
                ("ws-cond-resp", id, c),
                theme,
                actions,
            );
        });
}

/// Conditional key/value or body fields for an HTTP condition.
fn draw_condition_fields(
    ui: &mut Ui,
    cond: &mut Condition,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    match cond.match_kind {
        ConditionKind::Header | ConditionKind::QueryString => {
            ui.add_space(8.);
            ui.horizontal(|ui| {
                setup_inputs(ui, theme);
                let half = (ui.available_width() - 8.) / 2.;
                if ui
                    .add_sized(vec2(half, 28.), value_textedit(&mut cond.key, "key", theme))
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }
                ui.add_space(8.);
                if ui
                    .add_sized(
                        vec2(ui.available_width(), 28.),
                        value_textedit(&mut cond.value, "value (contains)", theme),
                    )
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }
            });
        }
        ConditionKind::Body => {
            ui.add_space(8.);
            setup_inputs(ui, theme);
            if ui
                .add_sized(
                    vec2(ui.available_width(), 28.),
                    value_textedit(&mut cond.body, "body contains…", theme),
                )
                .changed()
            {
                actions.push(FrapiAction::ServerChanged);
            }
        }
    }
}

/// The non-deletable fallback condition — only a response selector.
fn draw_backup_condition(
    ui: &mut Ui,
    cond: &mut Condition,
    salt: impl std::hash::Hash,
    response_names: &[String],
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let inner_w = (ui.available_width() - 16.).max(0.);
    Frame::new()
        .fill(theme.style().color().panel().base())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.add(
                egui::Label::new(
                    RichText::new("Fallback (no match)")
                        .color(theme.style().color().accents().orange())
                        .family(FontFamily::Name(
                            theme.style().font().dm_sans_extrabold().into(),
                        ))
                        .size(11.),
                )
                .selectable(false),
            );
            ui.add_space(6.);
            response_row(ui, &mut cond.response_name, response_names, salt, theme, actions);
        });
}

/// A "Response: [dropdown]" row.
fn response_row(
    ui: &mut Ui,
    value: &mut Option<String>,
    names: &[String],
    salt: impl std::hash::Hash,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.horizontal(|ui| {
        ui.add(field_label("Response", theme));
        ui.add_space(8.);
        response_combo(ui, value, names, salt, theme, actions);
    });
}

/// The Responses tab body: dataset names on the left, editor on the right.
fn draw_responses(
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
        .frame(Frame::new())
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
                            RichText::new("No response selected")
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

fn draw_response_names(
    ui: &mut Ui,
    names: &[String],
    selected: usize,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    if rules_header(ui, "RESPONSES", theme) {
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

        let name_w = (ui.available_width() - 30.).max(40.);
        let display = if name.trim().is_empty() {
            "(unnamed)".to_string()
        } else {
            name.to_string()
        };
        let color = if selected {
            theme.style().color().text().primary()
        } else {
            theme.style().color().text().secondary()
        };
        let fill = if selected {
            theme.style().color().panel().overlay()
        } else {
            Color32::TRANSPARENT
        };
        let mut button = Button::new(
            RichText::new(display)
                .color(color)
                .family(FontFamily::Name(
                    theme.style().font().dm_sans_regular().into(),
                ))
                .size(11.),
        )
        .fill(fill)
        .corner_radius(CornerRadius::same(6))
        .truncate()
        // Left-aligns the label (same trick the client entity list uses).
        .right_text("");
        if selected {
            button = button.stroke(Stroke::new(1., theme.style().color().border().selection()));
        }
        if ui.add_sized(vec2(name_w, 28.), button).clicked() {
            actions.push(FrapiAction::SelectResponseDataset(i));
        }
        setup_add_button(ui, theme);
        if ui.add_sized(vec2(26., 28.), delete_button(theme)).clicked() {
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
        column_header(ui, "DATA", theme);
        ui.add_space(6.);
        Frame::new()
            .fill(theme.style().color().panel().base())
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(ui.available_height());
                draw_response_data_head(ui, dataset, theme, actions);
                if ui
                    .add_sized(
                        vec2(ui.available_width(), ui.available_height()),
                        body_multiline(&mut dataset.body, theme),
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
        // Left column: DATA — name, body, status on a dark contrast panel.
        ui.allocate_ui_with_layout(vec2(col_w, full_h), Layout::top_down(Align::Min), |ui| {
            column_header(ui, "DATA", theme);
            ui.add_space(6.);

            Frame::new()
                .fill(theme.style().color().panel().base())
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(ui.available_height());

                    draw_response_data_head(ui, dataset, theme, actions);

                    // Reserve room for the status block below the body.
                    let status_block_h = 62.;
                    let body_h = (ui.available_height() - status_block_h).max(60.);
                    if ui
                        .add_sized(
                            vec2(ui.available_width(), body_h),
                            body_multiline(&mut dataset.body, theme),
                        )
                        .changed()
                    {
                        actions.push(FrapiAction::ServerChanged);
                    }

                    ui.add_space(8.);
                    ui.add(field_label("STATUS", theme));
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

        // Right column: HEADERS.
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), full_h),
            Layout::top_down(Align::Min),
            |ui| {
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
            value_textedit(&mut dataset.name, "Response name", theme),
        )
        .changed()
    {
        actions.push(FrapiAction::ServerChanged);
    }
    ui.add_space(8.);
    ui.add(field_label("BODY", theme));
    ui.add_space(4.);
}

fn draw_response_headers(
    ui: &mut Ui,
    dataset: &mut ResponseDataset,
    _id: ServerId,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    column_header(ui, "HEADERS", theme);
    ui.add_space(6.);

    // Always reserve the scrollbar so the row width stays constant whether or
    // not the list overflows (no width jump when the scrollbar appears).
    ui.spacing_mut().scroll.floating = false;
    ScrollArea::vertical()
        .id_salt("response-headers")
        .auto_shrink([false, false])
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
        .show(ui, |ui| {
            // Fixed content width computed once, so rows don't reflow.
            let content_w = ui.available_width();
            let field_w = ((content_w - 26. - 12.) / 2.).max(60.);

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
                    if ui.add_sized(vec2(26., 26.), delete_button(theme)).clicked() {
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
                if ui.add_sized(vec2(26., 26.), add_button(theme)).clicked() {
                    actions.push(FrapiAction::AddResponseHeader);
                }
            });
        });
}

fn body_multiline<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::multiline(text)
        .margin(Margin::same(8))
        .code_editor()
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            11.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

/// Fixed-height (26px) column header label, so the three columns line up.
fn column_header(ui: &mut Ui, title: &str, theme: &FrapiTheme) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 26.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(field_label(title, theme));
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
                .add_sized(vec2(field_w, 26.), value_textedit(text, "", theme))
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
                    .frame(suggestion_popup_frame(theme))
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

fn suggestion_popup_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(6))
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
        .selected_text(dropdown_text(current, theme))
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

/// Common response-header names for the key dropdown.
const COMMON_HEADER_KEYS: &[&str] = &[
    "Content-Type",
    "Cache-Control",
    "Content-Length",
    "Content-Encoding",
    "Content-Disposition",
    "Set-Cookie",
    "Access-Control-Allow-Origin",
    "Access-Control-Allow-Methods",
    "Access-Control-Allow-Headers",
    "ETag",
    "Last-Modified",
    "Location",
    "Server",
    "Date",
    "Vary",
    "Connection",
    "Retry-After",
    "WWW-Authenticate",
    "X-Content-Type-Options",
    "X-Frame-Options",
];

/// Common values for a given response header (empty if none well-known).
fn common_header_values(key: &str) -> &'static [&'static str] {
    match key.to_ascii_lowercase().as_str() {
        "content-type" => &[
            "application/json",
            "text/html; charset=utf-8",
            "text/plain; charset=utf-8",
            "application/xml",
            "application/octet-stream",
            "text/css",
            "application/javascript",
            "multipart/form-data",
        ],
        "cache-control" => &[
            "no-cache",
            "no-store",
            "max-age=3600",
            "public, max-age=31536000",
            "private",
            "must-revalidate",
        ],
        "content-encoding" => &["gzip", "br", "deflate", "identity"],
        "connection" => &["keep-alive", "close"],
        "access-control-allow-origin" => &["*"],
        "access-control-allow-methods" => &["GET, POST, PUT, PATCH, DELETE, OPTIONS"],
        "access-control-allow-headers" => &["Content-Type, Authorization"],
        "vary" => &["Accept-Encoding", "Origin", "Accept"],
        "x-content-type-options" => &["nosniff"],
        "x-frame-options" => &["DENY", "SAMEORIGIN"],
        "content-disposition" => &["inline", "attachment"],
        "www-authenticate" => &["Bearer", "Basic"],
        _ => &[],
    }
}

/// Common HTTP status codes with their reason phrase.
const STATUS_CODES: &[(u16, &str)] = &[
    (200, "OK"),
    (201, "Created"),
    (202, "Accepted"),
    (204, "No Content"),
    (301, "Moved Permanently"),
    (302, "Found"),
    (303, "See Other"),
    (304, "Not Modified"),
    (307, "Temporary Redirect"),
    (308, "Permanent Redirect"),
    (400, "Bad Request"),
    (401, "Unauthorized"),
    (403, "Forbidden"),
    (404, "Not Found"),
    (405, "Method Not Allowed"),
    (406, "Not Acceptable"),
    (409, "Conflict"),
    (410, "Gone"),
    (415, "Unsupported Media Type"),
    (422, "Unprocessable Entity"),
    (429, "Too Many Requests"),
    (500, "Internal Server Error"),
    (501, "Not Implemented"),
    (502, "Bad Gateway"),
    (503, "Service Unavailable"),
    (504, "Gateway Timeout"),
];

fn condition_kind_combo(
    ui: &mut Ui,
    value: &mut ConditionKind,
    salt: impl std::hash::Hash,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    setup_dropdown(ui, theme);
    let before = value.clone();
    ComboBox::from_id_salt(salt)
        .selected_text(dropdown_text(value.to_string(), theme))
        .width(130.)
        .popup_style(setup_dropdown_popup(theme))
        .show_ui(ui, |ui| {
            for kind in [
                ConditionKind::Header,
                ConditionKind::QueryString,
                ConditionKind::Body,
            ] {
                let label = kind.to_string();
                ui.selectable_value(value, kind, label);
            }
        });
    if *value != before {
        actions.push(FrapiAction::ServerChanged);
    }
}

fn response_combo(
    ui: &mut Ui,
    value: &mut Option<String>,
    names: &[String],
    salt: impl std::hash::Hash,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    setup_dropdown(ui, theme);
    let before = value.clone();
    let current = value.clone().unwrap_or_else(|| "— none —".into());
    ComboBox::from_id_salt(salt)
        .selected_text(dropdown_text(current, theme))
        .width(180.)
        .popup_style(setup_dropdown_popup(theme))
        .show_ui(ui, |ui| {
            ui.selectable_value(value, None, "— none —");
            for name in names {
                ui.selectable_value(value, Some(name.clone()), name);
            }
        });
    if *value != before {
        actions.push(FrapiAction::ServerChanged);
    }
}

/// Styled selected-text for the ComboBox button.
fn dropdown_text(text: String, theme: &FrapiTheme) -> RichText {
    RichText::new(text)
        .color(theme.style().color().text().primary())
        .size(11.)
        .family(FontFamily::Name(
            theme.style().font().jb_mono_regular().into(),
        ))
}

fn value_textedit<'a>(text: &'a mut String, hint: &str, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(6))
        .vertical_align(Align::Center)
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            11.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text(hint.to_owned())
}

fn add_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("+")
            .color(theme.style().color().accents().blue())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .size(15.),
    )
    .corner_radius(CornerRadius::same(6))
}

fn delete_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("x")
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .corner_radius(CornerRadius::same(6))
}

/// Collapse/expand triangle for a URL-group plate.
fn fold_button(expanded: bool, theme: &'_ FrapiTheme) -> Button<'_> {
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

fn flip_bind(bind: BindMode) -> BindMode {
    match bind {
        BindMode::Localhost => BindMode::Public,
        BindMode::Public => BindMode::Localhost,
    }
}

fn section_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .inner_margin(Margin::same(14))
}

fn field_label(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .selectable(false)
}

fn name_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(8))
        .vertical_align(Align::Center)
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            13.,
            FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text("Server name")
}

fn port_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(8))
        .vertical_align(Align::Center)
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

/// Toggle-like button showing the current bind mode and host.
fn bind_toggle(bind: BindMode, theme: &'_ FrapiTheme) -> Button<'_> {
    let label = format!("{} · {}", bind, bind.host());
    Button::new(
        RichText::new(label)
            .color(theme.style().color().text().secondary())
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            ))
            .size(11.),
    )
    .fill(theme.style().color().panel().overlay())
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(150., 30.))
}

/// Enable (blue) / Disable (red) button.
fn power_button<'a>(label: &'a str, enable: bool, theme: &'a FrapiTheme) -> Button<'a> {
    let (fill, color) = if enable {
        (
            theme.style().color().accents().blue_bg(),
            theme.style().color().accents().blue(),
        )
    } else {
        (
            theme.style().color().accents().red_bg(),
            theme.style().color().accents().red(),
        )
    };
    Button::new(
        RichText::new(label)
            .color(color)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(90., 30.))
}

/// Transparent tab button — selection is shown by text color + the underline.
fn tab_button<'a>(label: &'a str, selected: bool, theme: &'a FrapiTheme) -> Button<'a> {
    Button::selectable(
        selected,
        RichText::new(label)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .fill(Color32::TRANSPARENT)
}

/// Style the ComboBox button (rounded, overlay fill, bordered) — mirrors the
/// client dropdown styling.
fn setup_dropdown(ui: &mut Ui, theme: &FrapiTheme) {
    let overlay = theme.style().color().panel().overlay();
    let border = theme.style().color().border().default();

    ui.style_mut().spacing.button_padding = vec2(6., 6.);
    // Match the 30px input fields so the combo aligns with them on the same row.
    ui.style_mut().spacing.interact_size.y = 30.;

    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.corner_radius = CornerRadius::same(6);
    widgets.inactive.weak_bg_fill = overlay;
    widgets.inactive.bg_stroke = Stroke::new(1., border);

    widgets.hovered.corner_radius = CornerRadius::same(6);
    widgets.hovered.weak_bg_fill = overlay;
    widgets.hovered.bg_stroke = Stroke::new(1., border);

    widgets.active.corner_radius = CornerRadius::same(6);
    widgets.active.weak_bg_fill = overlay;
    widgets.active.bg_fill = overlay;
    widgets.active.bg_stroke = Stroke::new(1., border);

    widgets.open.corner_radius = CornerRadius::same(6);
    widgets.open.weak_bg_fill = overlay;
    widgets.open.bg_stroke = Stroke::new(1., theme.style().color().accents().blue());
}

/// Style the ComboBox popup (font, background, hover) — mirrors the client.
fn setup_dropdown_popup(theme: &FrapiTheme) -> StyleModifier {
    let font_family = FontFamily::Name(theme.style().font().jb_mono_regular().into());
    let bg_color = theme.style().color().panel().overlay();
    let hover_color = theme.style().color().panel().elevated();
    StyleModifier::new(move |style| {
        style.override_font_id = Some(FontId::new(11., font_family.clone()));
        style.visuals.window_fill = bg_color;
        style.visuals.widgets.hovered.bg_fill = hover_color;
        style.visuals.widgets.hovered.weak_bg_fill = hover_color;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    })
}

fn setup_inputs(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

fn setup_add_button(ui: &mut Ui, theme: &FrapiTheme) {
    let hover_fill = theme.style().color().panel().overlay();
    // Zero padding so the glyph is centered in the forced-size box.
    ui.style_mut().spacing.button_padding = vec2(0., 0.);
    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.inactive.bg_stroke = Stroke::NONE;
    visuals.hovered.weak_bg_fill = hover_fill;
    visuals.hovered.bg_stroke = Stroke::NONE;
    visuals.hovered.expansion = 0.;
    visuals.active.weak_bg_fill = hover_fill;
    visuals.active.expansion = 0.;
}

/// Style for the transparent underline tabs (mirrors the request tab selector).
fn setup_tab_selector(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.active.fg_stroke =
        Stroke::new(1., theme.style().color().text().secondary());
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(1., theme.style().color().text().muted());
    ui.style_mut().visuals.selection.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}
