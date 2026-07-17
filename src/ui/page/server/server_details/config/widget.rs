//! Drawing for the server config header: name + port, bind toggle, enable /
//! disable, and (for WebSocket) the base address + connected-clients list.

use egui::{CornerRadius, FontFamily, Frame, Id, Margin, RichText, ScrollArea, Ui, vec2};

use crate::{
    i18n::t,
    state::{
        actions::FrapiAction,
        server::{
            entity::{BindMode, ServerEntity, ServerKind},
            list::ServerId,
        },
    },
    ui::theme::FrapiTheme,
};

use crate::ui::page::server::server_details::widget::builder::build_field_label;
use crate::ui::page::server::server_details::widget::copyable_path;
use crate::ui::page::server::server_details::widget::style::setup_inputs;

pub(crate) mod builder;

use builder::{build_bind_toggle, build_name_textedit, build_port_textedit, build_power_button};

/// The server's config header: name, port, bind toggle, the address, the
/// Enable/Disable button, and (for websockets) the connected-clients list.
pub(crate) fn draw_config_header(
    ui: &mut Ui,
    entity: &mut ServerEntity,
    id: ServerId,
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
            .add_sized(
                vec2(name_width, 32.),
                build_name_textedit(&mut data.name, theme),
            )
            .changed()
        {
            actions.push(FrapiAction::ServerChanged);
        }

        ui.add_space(8.);
        ui.add(build_field_label(&t("common.port"), theme));
        ui.add_space(6.);

        // Port text field backed by a temp buffer so partial input is allowed.
        let port_id = Id::new(("server-port", id));
        let mut buffer = ui
            .data(|d| d.get_temp::<String>(port_id))
            .unwrap_or_else(|| data.port.to_string());
        let resp = ui.add_sized(vec2(64., 32.), build_port_textedit(&mut buffer, theme));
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
        if ui.add(build_bind_toggle(data.bind, theme)).clicked() {
            data.bind = flip_bind(data.bind);
            actions.push(FrapiAction::ServerChanged);
        }

        ui.add_space(8.);

        if running {
            if ui
                .add(build_power_button(&t("server.disable"), false, theme))
                .clicked()
            {
                actions.push(FrapiAction::StopServer);
            }
        } else if ui
            .add(build_power_button(&t("server.enable"), true, theme))
            .clicked()
        {
            actions.push(FrapiAction::StartServer);
        }
    });

    // WebSocket: full base address under the bind toggle (double-click to copy).
    if kind == ServerKind::Websocket {
        ui.add_space(8.);
        let address = format!("{}://{}:{}", kind.scheme(), data.bind.host(), data.port);
        copyable_path(ui, &address, theme);
    }

    // Note while running: rule edits require a restart to take effect.
    if running {
        ui.add_space(8.);
        ui.add(
            egui::Label::new(
                RichText::new(t("server.restart_note"))
                    .color(theme.style().color().accents().orange())
                    .family(FontFamily::Name(
                        theme.style().font().dm_sans_regular().into(),
                    ))
                    .size(10.),
            )
            .selectable(false)
            .truncate(),
        );
    }

    // WebSocket: connected clients list fills the remaining fixed height.
    if kind == ServerKind::Websocket {
        ui.add_space(12.);
        ui.add(build_field_label(&t("server.connected_clients"), theme));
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
                                    RichText::new(t("server.no_clients"))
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

/// The other bind mode, for the localhost/public toggle.
fn flip_bind(bind: BindMode) -> BindMode {
    match bind {
        BindMode::Localhost => BindMode::Public,
        BindMode::Public => BindMode::Localhost,
    }
}
