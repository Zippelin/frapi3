//! Drawing for the Rules panel body: HTTP URL-group plates (method + uri, each
//! with conditions and a fallback) or WebSocket body conditions, plus the
//! method / condition-kind / response dropdowns they use.

use egui::{
    Align, ComboBox, CornerRadius, FontFamily, Frame, Layout, Margin, RichText, ScrollArea, Stroke,
    Ui, vec2,
};

use crate::{
    i18n::t,
    state::{
        actions::FrapiAction,
        client::request::Method,
        server::{
            entity::{ServerData, ServerKind},
            list::ServerId,
            rule::{Condition, ConditionKind, UrlGroup},
        },
    },
    ui::{highlight, placeholder_input, theme::FrapiTheme},
};

use crate::ui::page::server::server_details::widget::builder::{
    build_add_button, build_delete_button, build_dropdown_text, build_field_label,
    build_value_textedit,
};
use crate::ui::page::server::server_details::widget::style::{
    setup_add_button, setup_dropdown, setup_dropdown_popup, setup_inputs,
};
use crate::ui::page::server::server_details::widget::{copyable_path, rules_header};

pub(crate) mod builder;

use builder::build_fold_button;

/// Dispatch to the HTTP or WebSocket rules body.
pub(crate) fn draw_rules(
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
    if rules_header(ui, &t("server.url_routes"), theme) {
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

            // Global fallback: used when no route (method + uri) matches at all.
            draw_backup_condition(
                ui,
                &mut data.http_backup,
                ("http-global-backup", id),
                &t("server.fallback_route"),
                &response_names,
                theme,
                actions,
            );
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
    if rules_header(ui, &t("server.body_conditions"), theme) {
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
                &t("server.fallback_condition"),
                &response_names,
                theme,
                actions,
            );
        });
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
                    .add_sized(vec2(22., 30.), build_fold_button(group.expanded, theme))
                    .clicked()
                {
                    group.expanded = !group.expanded;
                }
                ui.add_space(6.);

                // Method dropdown: requests are split by method + uri.
                method_combo(
                    ui,
                    &mut group.method,
                    ("group-method", id, g),
                    theme,
                    actions,
                );
                ui.add_space(6.);

                let uri_w = (ui.available_width() - 22. - 28. - 6. - 28.).max(80.);
                let mut uri_lay =
                    highlight::placeholder_layouter(theme, highlight::jb_mono(theme, 11.));
                let uri_resp = ui.add_sized(
                    vec2(uri_w, 30.),
                    build_value_textedit(&mut group.uri, "/path", theme).layouter(&mut uri_lay),
                );
                let uri_edited =
                    placeholder_input::autocomplete(ui, &uri_resp, &mut group.uri, theme);
                placeholder_input::glue_field_bottom(
                    ui,
                    &uri_resp,
                    theme.style().color().panel().overlay(),
                    egui::Stroke::NONE,
                    8.,
                );
                if uri_resp.changed() || uri_edited {
                    actions.push(FrapiAction::ServerChanged);
                }

                // Push the buttons to the right edge with a comfortable gap.
                ui.add_space((ui.available_width() - 22. - 6. - 28.).max(0.));

                if ui
                    .add_sized(vec2(22., 30.), build_add_button(theme))
                    .clicked()
                {
                    // Adding a condition expands the plate.
                    group.expanded = true;
                    actions.push(FrapiAction::AddCondition(g));
                }
                ui.add_space(6.);
                if ui
                    .add_sized(vec2(28., 30.), build_delete_button(theme))
                    .clicked()
                {
                    actions.push(FrapiAction::DeleteUrlGroup(g));
                }
            });

            if !group.expanded {
                return;
            }

            // Full address this route matches (double-click to copy).
            ui.add_space(4.);
            copyable_path(ui, &format!("{prefix}{}", group.uri), theme);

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
                &t("server.fallback_condition"),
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
                condition_kind_combo(
                    ui,
                    &mut cond.match_kind,
                    ("cond-kind", id, g, c),
                    theme,
                    actions,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    setup_add_button(ui, theme);
                    if ui
                        .add_sized(vec2(28., 30.), build_delete_button(theme))
                        .clicked()
                    {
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
                        build_value_textedit(&mut cond.body, "body contains…", theme),
                    )
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    setup_add_button(ui, theme);
                    if ui
                        .add_sized(vec2(28., 30.), build_delete_button(theme))
                        .clicked()
                    {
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
                    .add_sized(
                        vec2(half, 28.),
                        build_value_textedit(&mut cond.key, "key", theme),
                    )
                    .changed()
                {
                    actions.push(FrapiAction::ServerChanged);
                }
                ui.add_space(8.);
                if ui
                    .add_sized(
                        vec2(ui.available_width(), 28.),
                        build_value_textedit(&mut cond.value, "value (contains)", theme),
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
                    build_value_textedit(&mut cond.body, "body contains…", theme),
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
    title: &str,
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
                    RichText::new(title)
                        .color(theme.style().color().accents().orange())
                        .family(FontFamily::Name(
                            theme.style().font().dm_sans_extrabold().into(),
                        ))
                        .size(11.),
                )
                .selectable(false),
            );
            ui.add_space(6.);
            response_row(
                ui,
                &mut cond.response_name,
                response_names,
                salt,
                theme,
                actions,
            );
        });
}

/// A "Response: &lt;dropdown&gt;" row — the label plus the dataset selector.
fn response_row(
    ui: &mut Ui,
    value: &mut Option<String>,
    names: &[String],
    salt: impl std::hash::Hash,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.horizontal(|ui| {
        ui.add(build_field_label(&t("common.response"), theme));
        ui.add_space(8.);
        response_combo(ui, value, names, salt, theme, actions);
    });
}

/// HTTP-method dropdown, colored by method (matches the client method colors).
fn method_combo(
    ui: &mut Ui,
    method: &mut Method,
    salt: impl std::hash::Hash,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    setup_dropdown(ui, theme);
    let before = method.clone();
    let (color, _) = theme.style().color().method().by_method(method);
    ComboBox::from_id_salt(salt)
        .selected_text(
            RichText::new(method.to_string().to_uppercase())
                .color(color)
                .size(11.)
                .family(FontFamily::Name(
                    theme.style().font().jb_mono_regular().into(),
                )),
        )
        .width(62.)
        .popup_style(setup_dropdown_popup(theme))
        .show_ui(ui, |ui| {
            for variant in [
                Method::Get,
                Method::Post,
                Method::Put,
                Method::Patch,
                Method::Delete,
            ] {
                let (variant_color, _) = theme.style().color().method().by_method(&variant);
                let label = RichText::new(variant.to_string().to_uppercase())
                    .color(variant_color)
                    .family(FontFamily::Name(
                        theme.style().font().jb_mono_regular().into(),
                    ))
                    .size(11.);
                ui.selectable_value(method, variant, label);
            }
        });
    if *method != before {
        actions.push(FrapiAction::ServerChanged);
    }
}

/// The match-kind dropdown (Header / Query string / Body).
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
        .selected_text(build_dropdown_text(value.to_string(), theme))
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

/// The dataset dropdown; lists the server's datasets by name.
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
        .selected_text(build_dropdown_text(current, theme))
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
