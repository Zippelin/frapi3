use std::collections::HashSet;

use egui::Context;
use serde_json::Value;

use crate::{
    state::{
        actions::{DebugLevel, DebugMessage, FrapiAction},
        client::{
            ClientState, Entity, FolderEntityData, NodeId, SelectedRequestEntitySettings,
            request::RequestEntityData, websocket::WebsocketEntityData,
        },
        server::ServerState,
        theme::SelectedTheme,
    },
    ui::page::FrapiPages,
};

pub mod actions;
pub mod client;
pub mod color;
pub mod icon;
pub mod server;
pub mod theme;

pub struct FrapiState {
    pub selected_page: FrapiPages,
    pub selected_theme: SelectedTheme,
    data: PageData,
    actions: Vec<FrapiAction>,
    log: Vec<(DebugLevel, DebugMessage)>,
    entity_filter: String,
    log_filter: HashSet<DebugLevel>,
}

impl FrapiState {
    pub fn new() -> Self {
        let mut log_filter = HashSet::new();
        log_filter.insert(DebugLevel::Info);
        log_filter.insert(DebugLevel::Success);
        log_filter.insert(DebugLevel::Error);
        log_filter.insert(DebugLevel::Warning);
        Self {
            selected_page: FrapiPages::Client,
            selected_theme: SelectedTheme::Dark,
            data: PageData::new(),
            actions: vec![],
            log: vec![],
            entity_filter: "".into(),
            log_filter,
        }
    }

    pub fn select_page(&mut self, value: FrapiPages) {
        self.selected_page = value
    }

    pub fn toggle_theme(&mut self) {
        match &mut self.selected_theme {
            SelectedTheme::Dark => self.selected_theme = SelectedTheme::Light,
            SelectedTheme::Light => self.selected_theme = SelectedTheme::Dark,
        }
    }

    pub fn data_mut(&mut self) -> &mut PageData {
        &mut self.data
    }

    pub fn data(&self) -> &PageData {
        &self.data
    }

    pub fn action_throw_debug(&mut self, level: DebugLevel, msg: DebugMessage) {
        self.actions.push(FrapiAction::ThrowDebug((level, msg)));
    }

    pub fn action_delete(&mut self, id: NodeId) {
        self.actions.push(FrapiAction::Delete(id));
    }

    pub fn action_select(&mut self, id: NodeId) {
        self.actions.push(FrapiAction::Select(id));
    }
    pub fn action_unselect(&mut self) {
        self.actions.push(FrapiAction::Unselect);
    }

    pub fn action_move(&mut self, id: NodeId, new_parent: NodeId) {
        self.actions.push(FrapiAction::Move { id, new_parent });
    }

    pub fn action_save_selected(&mut self) {
        self.actions.push(FrapiAction::SaveSelected);
    }

    pub fn action_save_all(&mut self) {
        self.actions.push(FrapiAction::SaveAll);
    }

    pub fn action_cancel_selected(&mut self) {
        self.actions.push(FrapiAction::CancelSelected);
    }

    pub fn action_cancel_all(&mut self) {
        self.actions.push(FrapiAction::CancelAll);
    }

    pub fn action_selected_as_changed(&mut self) {
        self.actions.push(FrapiAction::SelectedAsChanged);
    }

    pub fn action_add_client_request(&mut self) {
        self.actions.push(FrapiAction::AddClientRequest);
    }

    pub fn action_add_client_folder(&mut self) {
        self.actions.push(FrapiAction::AddClientFolder);
    }

    pub fn action_add_client_websocket(&mut self) {
        self.actions.push(FrapiAction::AddClientWebsocket);
    }

    pub fn action_remove_log(&mut self, id: usize) {
        self.actions.push(FrapiAction::RemoveLog(id));
    }

    pub fn action_toggle_right_panel(&mut self) {
        self.actions.push(FrapiAction::ToggleRightPanel);
    }

    /// Switching panel for request settings
    pub fn action_switch_request_settings(&mut self, new_value: SelectedRequestEntitySettings) {
        self.actions
            .push(FrapiAction::SwitchRequestSettings(new_value));
    }

    pub fn push_actions(&mut self, actions: Vec<FrapiAction>) {
        self.actions.extend(actions);
    }

    pub fn log(&self) -> &Vec<(DebugLevel, DebugMessage)> {
        &self.log
    }

    pub fn log_clear(&mut self) {
        self.log.clear();
    }

    pub fn log_filter(&self) -> &HashSet<DebugLevel> {
        &self.log_filter
    }

    pub fn log_if_filtered(&self, level: &DebugLevel) -> bool {
        self.log_filter.contains(level)
    }

    pub fn entity_filter(&self) -> &String {
        &self.entity_filter
    }

    pub fn entity_filter_mut(&mut self) -> &mut String {
        &mut self.entity_filter
    }

    // Process all actions stored
    // TODO: add all cases for all pages
    pub fn process_actions(&mut self, ctx: &Context) {
        while self.actions.len() > 0 {
            let action = self.actions.remove(0);

            let selected_ws_message_idx = self
                .data()
                .client()
                .get_selected_entity_ws_message_idx()
                .clone();

            match action {
                FrapiAction::Select(node_id) => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut().client_mut().select_entity(node_id);
                    }
                    FrapiPages::Server => {}
                    FrapiPages::Settings => {}
                },
                FrapiAction::Move {
                    id: _,
                    new_parent: _,
                } => {}
                FrapiAction::Delete(_default_key) => {}
                FrapiAction::Unselect => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut().client_mut().unselect_entity();
                    }
                    FrapiPages::Server => {}
                    FrapiPages::Settings => {}
                },
                FrapiAction::SaveSelected => match self.selected_page {
                    FrapiPages::Client => {
                        match self.data_mut().client_mut().get_selected_entity_mut() {
                            Some((_, entity)) => {
                                entity.commit();
                                entity.as_unchanged();
                            }
                            None => {}
                        }
                    }
                    FrapiPages::Server => todo!(),
                    FrapiPages::Settings => {}
                },
                FrapiAction::SaveAll => {}
                FrapiAction::CancelSelected => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut().cancel_client_selected_changes();
                    }
                    FrapiPages::Server => {
                        self.data_mut().cancel_server_selected_changes();
                    }
                    FrapiPages::Settings => {}
                },
                FrapiAction::CancelAll => {}
                FrapiAction::SwitchRequestSettings(selected_request_entity_settings) => {
                    self.data_mut()
                        .client_mut()
                        .select_entity_settings(selected_request_entity_settings);
                }
                FrapiAction::SelectedAsChanged => match self.selected_page {
                    FrapiPages::Client => {
                        let result = self.data_mut().client_mut().get_selected_entity_mut();
                        if let Some((_, node)) = result {
                            node.as_changed();
                        }
                    }
                    FrapiPages::Server => {}
                    FrapiPages::Settings => {}
                },
                FrapiAction::DeleteRequestHeader(id) => {
                    match self.data_mut().client_mut().get_selected_entity_mut() {
                        Some((_entity_key, entity)) => match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                match editable_entity.draft_mut() {
                                    Some(request_entity) => {
                                        request_entity.headers.remove(id);
                                        entity.as_changed();
                                    }
                                    None => {}
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                match editable_entity.draft_mut() {
                                    Some(request_entity) => {
                                        request_entity.headers.remove(id);
                                        entity.as_changed();
                                    }
                                    None => {}
                                }
                            }
                            _ => {}
                        },
                        None => {}
                    }
                }
                FrapiAction::AddRequestHeader => {
                    match self.data_mut().client_mut().get_selected_entity_mut() {
                        Some((_entity_key, entity)) => match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                match editable_entity.draft_mut() {
                                    Some(request_entity) => {
                                        request_entity.headers.push((
                                            true,
                                            request_entity.headers_new_line.0.clone(),
                                            request_entity.headers_new_line.1.clone(),
                                        ));
                                        request_entity.headers_new_line.0.clear();
                                        request_entity.headers_new_line.1.clear();
                                        entity.as_changed();
                                    }
                                    None => {}
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                match editable_entity.draft_mut() {
                                    Some(request_entity) => {
                                        request_entity.headers.push((
                                            true,
                                            request_entity.headers_new_line.0.clone(),
                                            request_entity.headers_new_line.1.clone(),
                                        ));
                                        request_entity.headers_new_line.0.clear();
                                        request_entity.headers_new_line.1.clear();
                                        entity.as_changed();
                                    }
                                    None => {}
                                }
                            }
                            _ => {}
                        },
                        None => {}
                    }
                }
                FrapiAction::SwitchRequestSettingsBody(selected_request_entity_settings_body) => {
                    self.data_mut()
                        .client_mut()
                        .select_entity_settings_body(selected_request_entity_settings_body);
                }
                FrapiAction::SelectedFormatBody(selected_request_entity_settings_body) => {
                    let selected = self.data_mut().client_mut().get_selected_entity_mut();
                    match selected {
                        Some((_, entity)) => match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                match selected_request_entity_settings_body {
                                    client::SelectedRequestEntitySettingsBody::Json => {
                                        match editable_entity.draft_mut() {
                                            Some(entity) => {
                                                let formatted_string: Result<
                                                    Value,
                                                    serde_json::Error,
                                                > = serde_json::from_str(&entity.body.json);

                                                match formatted_string {
                                                    Ok(val) => {
                                                        entity.body.json =
                                                            match serde_json::to_string_pretty(&val)
                                                            {
                                                                Ok(val) => val,
                                                                Err(err) => {
                                                                    self.action_throw_debug(
                                                                        DebugLevel::Error,
                                                                        DebugMessage::new(format!( "Cant parse request json body. Error: {err}").as_str()),
                                                                    );
                                                                    return;
                                                                }
                                                            }
                                                    }
                                                    Err(err) => {
                                                        self.action_throw_debug(
                                                        DebugLevel::Error,
                                                        DebugMessage::new(
                                                           format!( "Cant parse request json body. Error: {err}").as_str(),
                                                        ),
                                                    );
                                                        return;
                                                    }
                                                }
                                            }
                                            None => {}
                                        }
                                    }
                                    client::SelectedRequestEntitySettingsBody::Xml => {
                                        match editable_entity.draft_mut() {
                                            Some(entity) => {
                                                // TODO: add parse. Add error aller action
                                            }
                                            None => {}
                                        }
                                    }
                                    client::SelectedRequestEntitySettingsBody::Raw => {}
                                    client::SelectedRequestEntitySettingsBody::FormData => {}
                                    client::SelectedRequestEntitySettingsBody::Html => {
                                        match editable_entity.draft_mut() {
                                            Some(entity) => {
                                                // TODO: add parse. Add error aller action
                                            }
                                            None => {}
                                        }
                                    }
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                match selected_request_entity_settings_body {
                                    client::SelectedRequestEntitySettingsBody::Json => {
                                        match editable_entity.draft_mut() {
                                            Some(entity) => {
                                                let formatted_string: Result<
                                                    Value,
                                                    serde_json::Error,
                                                > = serde_json::from_str(
                                                    &entity.messages[selected_ws_message_idx]
                                                        .data(),
                                                );

                                                match formatted_string {
                                                    Ok(val) => {
                                                        *entity.messages[selected_ws_message_idx]
                                                            .data_mut() =
                                                            match serde_json::to_string_pretty(&val)
                                                            {
                                                                Ok(val) => val,
                                                                Err(err) => {
                                                                    self.action_throw_debug(
                                                                        DebugLevel::Error,
                                                                        DebugMessage::new(format!( "Cant parse request json body. Error: {err}").as_str()),
                                                                    );
                                                                    return;
                                                                }
                                                            }
                                                    }
                                                    Err(err) => {
                                                        self.action_throw_debug(
                                                        DebugLevel::Error,
                                                        DebugMessage::new(
                                                           format!( "Cant parse request json body. Error: {err}").as_str(),
                                                        ),
                                                    );
                                                        return;
                                                    }
                                                }
                                            }
                                            None => {}
                                        }
                                    }
                                    client::SelectedRequestEntitySettingsBody::Xml => {
                                        // Not XML formatters for WS
                                        match editable_entity.draft_mut() {
                                            Some(_) => {}
                                            None => {}
                                        }
                                    }
                                    client::SelectedRequestEntitySettingsBody::Raw => {}
                                    client::SelectedRequestEntitySettingsBody::FormData => {}
                                    client::SelectedRequestEntitySettingsBody::Html => {}
                                }
                            }
                            client::EntityKind::Folder(editable_entity) => {}
                        },
                        None => {}
                    }
                }
                FrapiAction::ThrowDebug((debug_level, debug_message)) => {
                    self.log.push((debug_level, debug_message));
                }
                FrapiAction::StartSelectedClient => {
                    let selected_body = self
                        .data()
                        .client()
                        .get_selected_entity_settings_body()
                        .clone();

                    match self.selected_page {
                        FrapiPages::Client => {
                            match self.data_mut().client_mut().get_selected_entity_mut() {
                                Some((_, entity)) => match &entity.kind {
                                    client::EntityKind::Request(_) => match selected_body {
                                        client::SelectedRequestEntitySettingsBody::Json => {
                                            entity.send_as_json(ctx)
                                        }
                                        client::SelectedRequestEntitySettingsBody::Xml => {
                                            entity.send_as_xml(ctx)
                                        }
                                        client::SelectedRequestEntitySettingsBody::Raw => {
                                            entity.send_as_raw(ctx)
                                        }
                                        client::SelectedRequestEntitySettingsBody::FormData => {
                                            entity.send_as_form_data(ctx)
                                        }
                                        client::SelectedRequestEntitySettingsBody::Html => {
                                            entity.send_as_xml(ctx)
                                        }
                                    },
                                    client::EntityKind::Websocket(_) => {
                                        entity.connect_websocket(ctx);
                                    }
                                    client::EntityKind::Folder(_) => {}
                                },
                                None => {}
                            }
                        }
                        FrapiPages::Server => {}
                        FrapiPages::Settings => {}
                    }
                }
                FrapiAction::StopSelectedClient => match self.selected_page {
                    FrapiPages::Client => {
                        match self.data_mut().client_mut().get_selected_entity_mut() {
                            Some((_, entity)) => entity.stop(),
                            None => {}
                        }
                    }
                    // TODO: redo for real server case.
                    FrapiPages::Server => {
                        match self.data_mut().server_mut().get_selected_entity() {
                            Some((_, _)) => {}
                            None => {}
                        }
                    }
                    FrapiPages::Settings => {}
                },
                FrapiAction::AddClientRequest => {
                    let parent_id = match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => val.clone(),
                                    None => self.data().client().tree().root().clone(),
                                }
                            }
                        }
                        None => self.data().client().tree().root().clone(),
                    };
                    let new_entity =
                        Entity::request(RequestEntityData::default(), Some(parent_id.clone()));

                    let new_node_id = self
                        .data_mut()
                        .client_mut()
                        .tree_mut()
                        .push_node(new_entity, parent_id);

                    self.data_mut().client_mut().select_entity(new_node_id);
                }
                FrapiAction::AddClientFolder => {
                    let parent_id = match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => val.clone(),
                                    None => self.data().client().tree().root().clone(),
                                }
                            }
                        }
                        None => self.data().client().tree().root().clone(),
                    };
                    let new_entity =
                        Entity::folder(FolderEntityData::default(), Some(parent_id.clone()));

                    let new_node_id = self
                        .data_mut()
                        .client_mut()
                        .tree_mut()
                        .push_node(new_entity, parent_id);

                    self.data_mut().client_mut().select_entity(new_node_id);
                }
                FrapiAction::AddClientWebsocket => {
                    let parent_id = match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => val.clone(),
                                    None => self.data().client().tree().root().clone(),
                                }
                            }
                        }
                        None => self.data().client().tree().root().clone(),
                    };
                    let new_entity =
                        Entity::websocket(WebsocketEntityData::default(), Some(parent_id));

                    let new_node_id = self
                        .data_mut()
                        .client_mut()
                        .tree_mut()
                        .push_node(new_entity, parent_id);

                    self.data_mut().client_mut().select_entity(new_node_id);
                }
                FrapiAction::RemoveLog(id) => {
                    self.log.remove(id);
                }
                FrapiAction::FilterLogs(debug_levels) => {
                    if debug_levels.len() == 4 {
                        self.log_filter.extend(debug_levels);
                    } else {
                        for requested_level in &debug_levels {
                            if self.log_filter.contains(requested_level) {
                                self.log_filter.remove(&requested_level);
                            } else {
                                self.log_filter.insert(requested_level.clone());
                            }
                        }
                    }
                }
                FrapiAction::ClearLogs => self.log_clear(),
                FrapiAction::ToggleRightPanel => match self.selected_page {
                    FrapiPages::Client => self.data_mut().client_mut().toggle_right_panel(),
                    FrapiPages::Server => todo!(),
                    FrapiPages::Settings => {}
                },
                FrapiAction::AddRequestFormBodyRow => {
                    let mut selected = self.data_mut().client_mut().get_selected_entity_mut();

                    match &mut selected {
                        Some((_, entity)) => match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                match &mut editable_entity.draft_mut() {
                                    Some(editable) => {
                                        editable.body.form_data.push((
                                            editable.body.form_data_new_value.0.clone(),
                                            editable.body.form_data_new_value.1.clone(),
                                        ));
                                        editable.body.form_data_new_value = ("".into(), "".into());
                                    }
                                    None => {}
                                }
                            }
                            _ => {}
                        },
                        None => {}
                    }
                }
                FrapiAction::DeleteRequestFormBodyRow(id) => {
                    let mut selected = self.data_mut().client_mut().get_selected_entity_mut();

                    match &mut selected {
                        Some((_, entity)) => match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                match &mut editable_entity.draft_mut() {
                                    Some(editable) => {
                                        editable.body.form_data.remove(id);
                                    }
                                    None => {}
                                }
                            }
                            _ => {}
                        },
                        None => {}
                    }
                }
                FrapiAction::SelectWSMessage(idx) => {
                    self.data_mut()
                        .client_mut()
                        .select_entity_ws_message_idx(idx);
                }
                FrapiAction::DeleteWSMessage(idx) => {
                    let mut selected = self.data_mut().client_mut().get_selected_entity_mut();

                    match &mut selected {
                        Some((_, entity)) => match &mut entity.kind {
                            client::EntityKind::Websocket(editable_entity) => {
                                match &mut editable_entity.draft_mut() {
                                    Some(editable) => {
                                        editable.messages.remove(idx);

                                        // Setting selected on deleted prev item
                                        let new_selected = (idx as i32 - 1)
                                            .clamp(0, editable.messages.len() as i32);
                                        self.data_mut()
                                            .client_mut()
                                            .select_entity_ws_message_idx(new_selected as usize);
                                    }
                                    None => {}
                                }
                            }
                            _ => {}
                        },
                        None => {}
                    }
                }
                FrapiAction::SendSelectedWebsocketMessage => {
                    let selected_ws_message = self
                        .data()
                        .client()
                        .get_selected_entity_ws_message_idx()
                        .clone();

                    match self.selected_page {
                        FrapiPages::Client => {
                            match self.data_mut().client_mut().get_selected_entity_mut() {
                                Some((_, entity)) => match &entity.kind {
                                    client::EntityKind::Request(_) => {}
                                    client::EntityKind::Websocket(_) => {
                                        entity.send_as_websocket(ctx, selected_ws_message);
                                    }
                                    client::EntityKind::Folder(_) => {}
                                },
                                None => {}
                            }
                        }
                        FrapiPages::Server => {}
                        FrapiPages::Settings => {}
                    }
                }
            }
        }
    }
}

pub struct PageData {
    client: ClientState,
    server: ServerState,
}

impl PageData {
    pub fn new() -> Self {
        Self {
            client: ClientState::new(),
            server: ServerState::new(),
        }
    }

    pub fn client_mut(&mut self) -> &mut ClientState {
        &mut self.client
    }

    pub fn server_mut(&mut self) -> &mut ServerState {
        &mut self.server
    }

    pub fn client(&self) -> &ClientState {
        &self.client
    }

    pub fn server(&self) -> &ServerState {
        &self.server
    }

    pub fn cancel_client_selected_changes(&mut self) {
        match &mut self.client_mut().get_selected_entity_mut() {
            Some((_, entity)) => {
                entity.kind.cancel();
                entity.as_unchanged();
            }
            None => {}
        }
    }

    pub fn cancel_server_selected_changes(&mut self) {
        // TODO: add server cancel when Servers are ready
        //    match &mut self.client_mut().get_selected_entity_mut(){
        //     Some((_,entity)) => entity.kind.cancel(),
        //     None => {},
        //        }
    }
}
