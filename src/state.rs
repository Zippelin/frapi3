use crate::{
    state::{
        actions::{DebugLevel, DebugMessage, FrapiAction},
        client::{
            ClientState, Entity, FolderEntityData, NodeId, SelectedRequestEntitySettings,
            request::RequestEntityData,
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
}

impl FrapiState {
    pub fn new() -> Self {
        Self {
            selected_page: FrapiPages::Client,
            selected_theme: SelectedTheme::Dark,
            data: PageData::new(),
            actions: vec![],
            log: vec![],
            entity_filter: "".into(),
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

    pub fn entity_filter(&self) -> &String {
        &self.entity_filter
    }
    pub fn entity_filter_mut(&mut self) -> &mut String {
        &mut self.entity_filter
    }

    pub fn log_clear_level(&mut self, level: DebugLevel) {
        self.log = self
            .log
            .iter()
            .filter(|(l, _)| *l == level)
            .map(|el| el.clone())
            .collect();
    }

    // Process all actions stored
    // TODO: add all cases for all pages
    pub fn process_actions(&mut self) {
        for i in 0..self.actions.len() {
            let action = self.actions.remove(i);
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
                                                // TODO: add parse. Add error aller action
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
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                match selected_request_entity_settings_body {
                                    client::SelectedRequestEntitySettingsBody::Json => {
                                        match editable_entity.draft_mut() {
                                            Some(entity) => {
                                                // TODO: add parse. Add error aller action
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
                FrapiAction::StartSelectedClient => match self.selected_page {
                    FrapiPages::Client => {
                        match self.data_mut().client_mut().get_selected_entity_mut() {
                            Some((_, entity)) => entity.send(),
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
                    match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            let new_entity = Entity::request(
                                RequestEntityData::default(),
                                Some(selected_entity_id.clone()),
                            );

                            let parent_id = if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => val.clone(),
                                    None => self.data().client().tree().root().clone(),
                                }
                            };

                            let new_node_id = self
                                .data_mut()
                                .client_mut()
                                .tree_mut()
                                .push_node(new_entity, parent_id);

                            self.data_mut().client_mut().select_entity(new_node_id);
                        }
                        None => {
                            let root_id = self.data().client().tree().root().clone();
                            let new_entity = Entity::request(
                                RequestEntityData::default(),
                                Some(root_id.clone()),
                            );

                            let new_node_id = self
                                .data_mut()
                                .client_mut()
                                .tree_mut()
                                .push_node(new_entity, root_id);

                            self.data_mut().client_mut().select_entity(new_node_id);
                        }
                    }
                }
                FrapiAction::AddClientFolder => {
                    match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            let new_entity = Entity::folder(
                                FolderEntityData::default(),
                                Some(selected_entity_id.clone()),
                            );

                            let parent_id = if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => val.clone(),
                                    None => self.data().client().tree().root().clone(),
                                }
                            };

                            let new_node_id = self
                                .data_mut()
                                .client_mut()
                                .tree_mut()
                                .push_node(new_entity, parent_id);

                            self.data_mut().client_mut().select_entity(new_node_id);
                        }
                        None => {
                            let root_id = self.data().client().tree().root().clone();
                            let new_entity =
                                Entity::folder(FolderEntityData::default(), Some(root_id.clone()));

                            let new_node_id = self
                                .data_mut()
                                .client_mut()
                                .tree_mut()
                                .push_node(new_entity, root_id);

                            self.data_mut().client_mut().select_entity(new_node_id);
                        }
                    }
                }
                FrapiAction::AddClientWebsocket => {
                    // TODO: add new websocket entity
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
