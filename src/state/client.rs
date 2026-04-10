use egui::{Context, Ui};
use slotmap::{DefaultKey, SlotMap};

use crate::state::{
    actions::{DebugLevel, DebugMessage, FrapiAction},
    client::{
        request::{Authentication, Method, RequestBody, RequestEntityData},
        response::{FinalizedRequest, ResponseEntityData},
        websocket::{WebsocketEntityData, WebsocketMessage},
        worker::EntityWorker,
    },
};

pub mod request;
pub mod response;
pub mod websocket;
mod worker;

pub type NodeId = DefaultKey;

pub struct ClientState {
    tree: Tree,
    selected_entity_key: Option<NodeId>,
    selected_entity_settings: SelectedRequestEntitySettings,
    selected_entity_settings_body: SelectedRequestEntitySettingsBody,
    selected_entity_ws_message_idx: usize,
    right_panel_is_visible: bool,
}

impl ClientState {
    pub fn new() -> Self {
        // TODO: remove mock data Tree::mock_data()
        Self {
            tree: Tree::mock_data(),
            selected_entity_key: None,
            selected_entity_settings: SelectedRequestEntitySettings::Headers,
            selected_entity_settings_body: SelectedRequestEntitySettingsBody::Raw,
            right_panel_is_visible: false,
            selected_entity_ws_message_idx: 0,
        }
    }

    pub fn select_entity(&mut self, node_id: NodeId) {
        self.selected_entity_key = Some(node_id)
    }

    pub fn unselect_entity(&mut self) {
        self.selected_entity_key = None
    }

    pub fn selected_entity_key(&self) -> &Option<NodeId> {
        &self.selected_entity_key
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    pub fn tree_mut(&mut self) -> &mut Tree {
        &mut self.tree
    }

    pub fn get_selected_entity_mut(&mut self) -> Option<(NodeId, &mut Entity)> {
        let node_id: NodeId = self.selected_entity_key?;
        let node = self.tree_mut().get_node_mut(node_id)?;
        Some((node_id, node))
    }

    pub fn get_selected_entity(&self) -> Option<(NodeId, &Entity)> {
        let node_id: NodeId = self.selected_entity_key?;
        let node = self.tree().get_node(node_id)?;
        Some((node_id, node))
    }

    pub fn get_selected_entity_settings(&self) -> &SelectedRequestEntitySettings {
        &self.selected_entity_settings
    }

    pub fn get_selected_entity_ws_message_idx(&self) -> &usize {
        &self.selected_entity_ws_message_idx
    }

    pub fn select_entity_settings(&mut self, val: SelectedRequestEntitySettings) {
        self.selected_entity_settings = val
    }

    pub fn get_selected_entity_settings_body(&self) -> &SelectedRequestEntitySettingsBody {
        &self.selected_entity_settings_body
    }

    pub fn select_entity_settings_body(&mut self, val: SelectedRequestEntitySettingsBody) {
        self.selected_entity_settings_body = val
    }

    pub fn select_entity_ws_message_idx(&mut self, val: usize) {
        self.selected_entity_ws_message_idx = val
    }

    pub fn selected_is_request(&self) -> bool {
        match self.get_selected_entity() {
            Some((_, entity)) => entity.kind.is_request(),
            None => false,
        }
    }

    pub fn selected_is_websocket(&self) -> bool {
        match self.get_selected_entity() {
            Some((_, entity)) => entity.kind.is_websocket(),
            None => false,
        }
    }

    pub fn selected_is_folder(&self) -> bool {
        match self.get_selected_entity() {
            Some((_, entity)) => entity.kind.is_folder(),
            None => false,
        }
    }

    pub fn toggle_right_panel(&mut self) {
        self.right_panel_is_visible = !self.right_panel_is_visible;
    }

    pub fn right_panel_is_visible(&self) -> bool {
        self.right_panel_is_visible
    }
}

#[derive(Debug)]
pub struct Tree {
    nodes: SlotMap<NodeId, Entity>,
    root: NodeId,
}

impl Tree {
    pub fn new() -> Self {
        let mut nodes = SlotMap::new();
        let root = nodes.insert(Entity::folder(
            FolderEntityData::new("root".into(), "root".into()),
            None,
        ));
        Self { nodes, root }
    }

    pub fn root(&self) -> &NodeId {
        &self.root
    }

    pub fn nodes_mut(&mut self) -> &mut SlotMap<NodeId, Entity> {
        &mut self.nodes
    }

    pub fn nodes(&mut self) -> &SlotMap<NodeId, Entity> {
        &self.nodes
    }

    pub fn get_node_mut(&mut self, node_id: NodeId) -> Option<&mut Entity> {
        self.nodes.get_mut(node_id)
    }
    pub fn get_node(&self, node_id: NodeId) -> Option<&Entity> {
        self.nodes.get(node_id)
    }
    pub fn push_node(&mut self, node: Entity, parent_id: NodeId) -> NodeId {
        let new_node_id = self.nodes.insert(node);
        match self.get_node_mut(parent_id) {
            Some(parent_node) => {
                parent_node.children_mut().push(new_node_id);
            }
            None => {}
        }
        new_node_id
    }
    fn mock_data() -> Self {
        let mut tree = Self::new();

        let html = r#"<!DOCTYPE html>
<html>
<body>

<h1>My First Heading</h1>
<p>My first paragraph.</p>

</body>
</html>"#
            .to_string();

        let mut headers1 = vec![];
        headers1.push((true, "Token".into(), "iam_cool_token".into()));
        headers1.push((false, "X-SomeHeader".into(), "important data".into()));
        headers1.push((
            true,
            "X-SomeHeader--XX-data".into(),
            "important data here to".into(),
        ));
        headers1.push((true, "time".into(), "<Datetime>".into()));

        let data = RequestEntityData {
            name: "yandex".into(),
            url: "http://ya.ru".into(),
            method: Method::Get,
            authentication: Authentication::Bearer("token".into()),
            headers: headers1,
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                "".into(),
            ),
        };

        let req_01 = tree
            .nodes
            .insert(Entity::request(data, Some(tree.root.clone())));

        let mut headers2 = vec![];
        headers2.push((true, "method".into(), "iGet".into()));
        headers2.push((false, "browser".into(), "chrome".into()));
        headers2.push((true, "time".into(), "<Datetime>".into()));

        let data = RequestEntityData {
            name: "mail".into(),
            url: "mail.ru".into(),
            method: Method::Post,
            authentication: Authentication::Bearer("token".into()),
            headers: headers2,
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_02 = tree
            .nodes
            .insert(Entity::request(data, Some(tree.root.clone())));

        tree.nodes[tree.root].children.push(req_01);
        tree.nodes[tree.root].children.push(req_02);

        let folder_01 = tree.nodes.insert(Entity::folder(
            FolderEntityData::new("ai sites".into(), "ai sites we can use".into()),
            Some(tree.root.clone()),
        ));

        let mut headers3 = vec![];
        headers3.push((true, "method".into(), "Post".into()));
        headers3.push((true, "browser".into(), "firefox".into()));

        let data = RequestEntityData {
            name: "claude".into(),
            url: "claude.ai".into(),
            method: Method::Patch,
            authentication: Authentication::Bearer("token".into()),
            headers: headers3,
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_03 = tree
            .nodes
            .insert(Entity::request(data, Some(folder_01.clone())));

        let mut headers4 = vec![];
        headers4.push((true, "important header".into(), "data here".into()));

        let data = RequestEntityData {
            name: "open ai".into(),
            url: "openai.ai".into(),
            method: Method::Get,
            authentication: Authentication::Bearer("token".into()),
            headers: headers4,
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_04 = tree
            .nodes
            .insert(Entity::request(data, Some(folder_01.clone())));

        let data = RequestEntityData {
            name: "gpt5".into(),
            url: "chatpgpt.ai".into(),
            method: Method::Put,
            authentication: Authentication::Bearer("token".into()),
            headers: vec![],
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_05 = tree
            .nodes
            .insert(Entity::request(data, Some(folder_01.clone())));

        tree.nodes[tree.root].children.push(folder_01);
        tree.nodes[folder_01].children.push(req_03);
        tree.nodes[folder_01].children.push(req_04);
        tree.nodes[folder_01].children.push(req_05);

        let mut headers5 = vec![];
        headers5.push((
            true,
            "install data".into(),
            "CM autofill cmd support".into(),
        ));

        let data = RequestEntityData {
            name: "yaplakal".into(),
            url: "yaplakal.com".into(),
            method: Method::Get,
            authentication: Authentication::Bearer("token".into()),
            headers: headers5,
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_06 = tree
            .nodes
            .insert(Entity::request(data, Some(tree.root.clone())));

        tree.nodes[tree.root].children.push(req_06);

        let folder_02 = tree.nodes.insert(Entity::folder(
            FolderEntityData::new("programming".into(), "sites about programming".into()),
            Some(tree.root.clone()),
        ));

        let data = RequestEntityData {
            name: "github".into(),
            url: "github.com".into(),
            method: Method::Delete,
            authentication: Authentication::Bearer("token".into()),
            headers: vec![],
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_07 = tree
            .nodes
            .insert(Entity::request(data, Some(folder_02.clone())));

        let data = RequestEntityData {
            name: "stackoverflow".into(),
            url: "stackoverflow.com".into(),
            method: Method::Get,
            authentication: Authentication::Bearer("token".into()),
            headers: vec![],
            headers_new_line: ("".into(), "".into()),
            body: RequestBody::new(
                "some data".into(),
                "".into(),
                "tt".into(),
                vec![],
                html.clone(),
            ),
        };
        let req_08 = tree
            .nodes
            .insert(Entity::request(data, Some(folder_02.clone())));
        tree.nodes[tree.root].children.push(folder_02);

        tree.nodes[folder_02].children.push(req_07);
        tree.nodes[folder_02].children.push(req_08);

        let ws_data_01 = WebsocketEntityData {
            name: "Cool ws".into(),
            url: "ws://127.0.0.1:15577".into(),
            headers: vec![],
            headers_new_line: ("".into(), "".into()),
            messages: vec![
                WebsocketMessage::new("one".into(), "here come the Johny!".into()),
                WebsocketMessage::new("two".into(), "here come the Jaine!".into()),
            ],
        };
        let req_09 = tree
            .nodes
            .insert(Entity::websocket(ws_data_01, Some(tree.root.clone())));
        tree.nodes[tree.root.clone()].children.push(req_09);

        // println!("Tree: {:?}", tree);
        tree
    }
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub kind: EntityKind,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    is_changed: bool,
    worker: EntityWorker,
    pub responses: Vec<ResponseEntityData>,
}

impl Entity {
    pub fn request(data: RequestEntityData, parent: Option<NodeId>) -> Self {
        Self {
            kind: EntityKind::request(data),
            parent,
            children: vec![],
            is_changed: true,
            worker: EntityWorker::for_request(),
            responses: vec![],
        }
    }

    pub fn websocket(data: WebsocketEntityData, parent: Option<NodeId>) -> Self {
        Self {
            kind: EntityKind::websocket(data),
            parent,
            children: vec![],
            is_changed: true,
            worker: EntityWorker::for_websocket(),
            responses: vec![],
        }
    }

    pub fn folder(data: FolderEntityData, parent: Option<NodeId>) -> Self {
        Self {
            kind: EntityKind::folder(data),
            parent,
            children: vec![],
            is_changed: true,
            worker: EntityWorker::None,
            responses: vec![],
        }
    }

    pub fn children_mut(&mut self) -> &mut Vec<NodeId> {
        &mut self.children
    }

    pub fn children(&self) -> &Vec<NodeId> {
        &self.children
    }

    pub fn parent(&self) -> Option<&NodeId> {
        self.parent.as_ref()
    }

    pub fn is_changed(&self) -> bool {
        self.is_changed
    }

    pub fn as_changed(&mut self) {
        self.is_changed = true
    }

    pub fn as_unchanged(&mut self) {
        self.is_changed = false
    }

    pub fn is_busy(&self) -> bool {
        !self.worker.is_stopped()
    }

    pub fn start(&mut self) {
        self.worker.start();
    }

    pub fn send_as_raw(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Request(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    self.worker
                        .send_request(FinalizedRequest::from_body_raw(data.clone()), ctx)
                }
            }
            _ => {}
        }
    }

    /// Available only for Request data
    pub fn send_as_json(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Request(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    self.worker
                        .send_request(FinalizedRequest::from_body_json(data.clone()), ctx)
                }
            }
            _ => {}
        }
    }

    /// Available only for Request data
    pub fn send_as_xml(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Request(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    self.worker
                        .send_request(FinalizedRequest::from_body_xml(data.clone()), ctx)
                }
            }
            _ => {}
        }
    }

    /// Available only for Request data
    pub fn send_as_html(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Request(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    self.worker
                        .send_request(FinalizedRequest::from_body_raw(data.clone()), ctx)
                }
            }
            _ => {}
        }
    }

    /// Available only for Request data
    pub fn send_as_form_data(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Request(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    self.worker
                        .send_request(FinalizedRequest::from_body_form_data(data.clone()), ctx)
                }
            }
            _ => {}
        }
    }

    /// Available only for Websocket data
    /// Starting Websocket Thread and sending message with Empty body.
    /// Empty Body means - establish connection on 1st attempt.
    /// If we send further messages with empty body - it will be ignored.
    pub fn connect_websocket(&mut self, ctx: &Context) {
        println!("Connect");
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Websocket(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    let mut data = data.clone();
                    data.messages = vec![WebsocketMessage::default()];
                    println!("sending init msg");
                    self.worker
                        .send_websocket(FinalizedRequest::from_websocket(data, 0), ctx)
                }
            }
            _ => {}
        }
    }

    /// Available only for Websocket data
    pub fn send_as_websocket(&mut self, ctx: &Context, message_idx: usize) {
        if !self.is_busy() {
            self.start();
        }
        match &self.kind {
            EntityKind::Websocket(editable_entity) => {
                if let Some(data) = &editable_entity.draft {
                    self.worker.send_websocket(
                        FinalizedRequest::from_websocket(data.clone(), message_idx),
                        ctx,
                    )
                }
            }
            _ => {}
        }
    }

    pub fn stop(&mut self) {
        self.worker.stop();
    }

    pub fn try_recv(&mut self) -> Option<FrapiAction> {
        if self.kind.is_request() {
            match self.worker.recv() {
                Some(response) => {
                    let action = match response {
                        response::EntityResponse::Info(msg) => FrapiAction::ThrowDebug((
                            DebugLevel::Error,
                            DebugMessage::new(format!("<-{}", msg).as_str()),
                        )),
                        response::EntityResponse::Data(response_entity_data) => {
                            let code = response_entity_data.code().clone();
                            let url = response_entity_data.request().url.clone();
                            self.responses.push(response_entity_data);

                            if code >= 400 {
                                FrapiAction::ThrowDebug((
                                    DebugLevel::Error,
                                    DebugMessage::new(format!("<-({}) {}", code, url).as_str()),
                                ))
                            } else {
                                FrapiAction::ThrowDebug((
                                    DebugLevel::Success,
                                    DebugMessage::new(format!("<-({}) {}", code, url).as_str()),
                                ))
                            }
                        }
                    };
                    return Some(action);
                }
                None => {
                    return None;
                }
            }
        };

        if self.kind.is_websocket() {
            match self.worker.recv() {
                Some(response) => {
                    let action = match response {
                        response::EntityResponse::Info(msg) => FrapiAction::ThrowDebug((
                            DebugLevel::Success,
                            DebugMessage::new(format!("<-{}", msg).as_str()),
                        )),
                        response::EntityResponse::Data(response_entity_data) => {
                            let url = response_entity_data.request().url.clone();
                            self.responses.push(response_entity_data);

                            FrapiAction::ThrowDebug((
                                DebugLevel::Success,
                                DebugMessage::new(format!("<- {}", url).as_str()),
                            ))
                        }
                    };
                    return Some(action);
                }
                None => {
                    return None;
                }
            }
        };

        return None;
    }

    pub fn commit(&mut self) {
        self.kind.commit()
    }
}

#[derive(Clone, Debug)]
pub enum EntityKind {
    Request(EditableEntity<RequestEntityData>),
    Websocket(EditableEntity<WebsocketEntityData>),
    Folder(EditableEntity<FolderEntityData>),
}

impl EntityKind {
    pub fn request(data: RequestEntityData) -> Self {
        Self::Request(EditableEntity::new(data))
    }
    pub fn folder(data: FolderEntityData) -> Self {
        Self::Folder(EditableEntity::new(data))
    }

    pub fn websocket(data: WebsocketEntityData) -> Self {
        Self::Websocket(EditableEntity::new(data))
    }

    pub fn begin_edit(&mut self) {
        let _ = &mut match self {
            EntityKind::Request(editable_entity) => {
                editable_entity.begin_edit();
            }
            EntityKind::Websocket(editable_entity) => {
                editable_entity.begin_edit();
            }
            EntityKind::Folder(editable_entity) => {
                editable_entity.begin_edit();
            }
        };
    }

    pub fn is_request(&self) -> bool {
        match self {
            EntityKind::Request(_editable_entity) => true,
            _ => false,
        }
    }

    pub fn is_folder(&self) -> bool {
        match self {
            EntityKind::Folder(_editable_entity) => true,
            _ => false,
        }
    }

    pub fn is_websocket(&self) -> bool {
        match self {
            EntityKind::Websocket(_editable_entity) => true,
            _ => false,
        }
    }

    pub fn request_draft(&self) -> Option<&RequestEntityData> {
        match &self {
            EntityKind::Request(data) => data.draft.as_ref(),
            _ => None,
        }
    }

    pub fn request_draft_mut(&mut self) -> Option<&mut RequestEntityData> {
        match self {
            EntityKind::Request(data) => data.draft.as_mut(),
            _ => None,
        }
    }

    pub fn folder_draft(&self) -> Option<&FolderEntityData> {
        match &self {
            EntityKind::Folder(data) => data.draft.as_ref(),
            _ => None,
        }
    }

    pub fn folder_draft_mut(&mut self) -> Option<&mut FolderEntityData> {
        match self {
            EntityKind::Folder(data) => data.draft.as_mut(),
            _ => None,
        }
    }

    pub fn websocket_draft(&self) -> Option<&WebsocketEntityData> {
        match &self {
            EntityKind::Websocket(data) => data.draft.as_ref(),
            _ => None,
        }
    }

    pub fn websocket_draft_mut(&mut self) -> Option<&mut WebsocketEntityData> {
        match self {
            EntityKind::Websocket(data) => data.draft.as_mut(),
            _ => None,
        }
    }

    pub fn cancel(&mut self) {
        match self {
            EntityKind::Request(editable_entity) => editable_entity.cancel(),
            EntityKind::Websocket(editable_entity) => editable_entity.cancel(),
            EntityKind::Folder(editable_entity) => editable_entity.cancel(),
        }
    }

    pub fn commit(&mut self) {
        match self {
            EntityKind::Request(editable_entity) => editable_entity.commit(),
            EntityKind::Websocket(editable_entity) => editable_entity.commit(),
            EntityKind::Folder(editable_entity) => editable_entity.commit(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct EditableEntity<T: Clone> {
    original: T,
    draft: Option<T>,
}

impl<T: Clone> EditableEntity<T> {
    pub fn new(data: T) -> Self {
        Self {
            original: data,
            draft: None,
        }
    }

    pub fn begin_edit(&mut self) {
        if self.draft.is_none() {
            self.draft = Some(self.original.clone());
        }
    }

    pub fn original(&self) -> &T {
        &self.original
    }

    pub fn draft_mut(&mut self) -> Option<&mut T> {
        self.draft.as_mut()
    }

    pub fn draft(&self) -> Option<&T> {
        self.draft.as_ref()
    }

    pub fn current(&self) -> &T {
        self.draft.as_ref().unwrap_or(&self.original)
    }

    pub fn commit(&mut self) {
        if let Some(draft) = self.draft.take() {
            self.original = draft;
        }
    }

    pub fn cancel(&mut self) {
        self.draft = None;
    }

    pub fn is_editing(&self) -> bool {
        self.draft.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct FolderEntityData {
    pub name: String,
    pub description: String,
}

impl Default for FolderEntityData {
    fn default() -> Self {
        Self {
            name: "New folder".into(),
            description: Default::default(),
        }
    }
}

impl FolderEntityData {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }
}

/// Selected Entity partition to edit
#[derive(Clone, Debug, PartialEq)]
pub enum SelectedRequestEntitySettings {
    Authentication,
    Headers,
    Body,
    Settings,
}

/// Selected Entity partition to edit
#[derive(Clone, Debug, PartialEq)]
pub enum SelectedRequestEntitySettingsBody {
    Json,
    Xml,
    Raw,
    FormData,
    Html,
}
