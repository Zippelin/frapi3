//! Client-side state: the tree of requests, folders and WebSocket entities, and
//! the selection/UI flags that go with it.
//!
//! The tree is a [`SlotMap`] of [`Entity`] nodes plus a root key, so node ids
//! ([`NodeId`]) stay stable across insertions and removals. Each entity holds its
//! data in an [`EditableEntity`], which keeps the last-saved `original` alongside
//! an optional in-progress `draft` — the basis for the save/cancel and
//! "unsaved changes" behavior across the app.

use std::collections::HashMap;

use egui::Context;
use serde::{Deserialize, Serialize};
use slotmap::{DefaultKey, SlotMap};

use crate::state::{
    actions::{DebugLevel, DebugMessage, FrapiAction},
    client::{
        request::{Method, RequestEntityData},
        response::{FinalizedRequest, ResponseEntityData},
        websocket::{WebsocketEntityData, WebsocketMessage},
        worker::EntityWorker,
    },
};

pub mod request;
pub mod response;
pub mod settings;
pub mod websocket;
mod worker;

/// Stable key of an [`Entity`] in the [`Tree`]'s slotmap.
pub type NodeId = DefaultKey;

/// egui id of a folder's collapse/expand state. Shared by the entity-list widget
/// and the "expand on add" logic so both address the same `CollapsingState`.
pub fn folder_collapsing_id(id: NodeId) -> egui::Id {
    egui::Id::new(("entity-folder-collapsing", id))
}

/// The Client page's state: the entity tree plus what is currently selected and
/// which sub-tabs/panels are open.
pub struct ClientState {
    tree: Tree,
    /// Currently open entity, or `None` when nothing is selected.
    selected_entity_key: Option<NodeId>,
    /// Active request-details tab (Auth/Headers/Body/Settings).
    selected_entity_settings: SelectedRequestEntitySettings,
    /// Active body sub-format (Raw/JSON/XML/HTML/Form).
    selected_entity_settings_body: SelectedRequestEntitySettingsBody,
    /// Index of the WebSocket message being edited.
    selected_entity_ws_message_idx: usize,
    /// Whether the right-hand log panel is shown.
    right_panel_is_visible: bool,
}

impl Default for ClientState {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientState {
    /// Create empty client state: an empty tree, nothing selected, Headers tab
    /// active and the log panel hidden.
    pub fn new() -> Self {
        Self {
            tree: Tree::new(),
            selected_entity_key: None,
            selected_entity_settings: SelectedRequestEntitySettings::Headers,
            selected_entity_settings_body: SelectedRequestEntitySettingsBody::Raw,
            right_panel_is_visible: false,
            selected_entity_ws_message_idx: 0,
        }
    }

    /// Make `node_id` the open entity.
    pub fn select_entity(&mut self, node_id: NodeId) {
        self.selected_entity_key = Some(node_id)
    }

    /// Clear the selection.
    pub fn unselect_entity(&mut self) {
        self.selected_entity_key = None
    }

    /// Key of the open entity, if any.
    pub fn selected_entity_key(&self) -> &Option<NodeId> {
        &self.selected_entity_key
    }

    /// Shared access to the entity tree.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// Mutable access to the entity tree.
    pub fn tree_mut(&mut self) -> &mut Tree {
        &mut self.tree
    }

    /// Replace the whole tree, e.g. with one loaded from disk on startup.
    pub fn replace_tree(&mut self, tree: Tree) {
        self.tree = tree;
        self.selected_entity_key = None;
    }

    /// The open entity and its key, for mutation.
    ///
    /// # Returns
    /// `None` when nothing is selected or the key no longer exists (e.g. the
    /// entity was just deleted).
    pub fn get_selected_entity_mut(&mut self) -> Option<(NodeId, &mut Entity)> {
        let node_id: NodeId = self.selected_entity_key?;
        let node = self.tree_mut().get_node_mut(node_id)?;
        Some((node_id, node))
    }

    /// The open entity and its key.
    ///
    /// # Returns
    /// `None` when nothing is selected or the key no longer exists.
    pub fn get_selected_entity(&self) -> Option<(NodeId, &Entity)> {
        let node_id: NodeId = self.selected_entity_key?;
        let node = self.tree().get_node(node_id)?;
        Some((node_id, node))
    }

    /// The active request-details tab.
    pub fn get_selected_entity_settings(&self) -> &SelectedRequestEntitySettings {
        &self.selected_entity_settings
    }

    /// Index of the WebSocket message being edited.
    pub fn get_selected_entity_ws_message_idx(&self) -> &usize {
        &self.selected_entity_ws_message_idx
    }

    /// Switch the active request-details tab.
    pub fn select_entity_settings(&mut self, val: SelectedRequestEntitySettings) {
        self.selected_entity_settings = val
    }

    /// The active request body sub-format.
    pub fn get_selected_entity_settings_body(&self) -> &SelectedRequestEntitySettingsBody {
        &self.selected_entity_settings_body
    }

    /// Switch the active request body sub-format.
    pub fn select_entity_settings_body(&mut self, val: SelectedRequestEntitySettingsBody) {
        self.selected_entity_settings_body = val
    }

    /// Select which WebSocket message is being edited.
    pub fn select_entity_ws_message_idx(&mut self, val: usize) {
        self.selected_entity_ws_message_idx = val
    }

    /// Whether the open entity is a request. `false` when nothing is selected.
    pub fn selected_is_request(&self) -> bool {
        match self.get_selected_entity() {
            Some((_, entity)) => entity.kind.is_request(),
            None => false,
        }
    }

    /// Whether the open entity is a WebSocket. `false` when nothing is selected.
    pub fn selected_is_websocket(&self) -> bool {
        match self.get_selected_entity() {
            Some((_, entity)) => entity.kind.is_websocket(),
            None => false,
        }
    }

    /// Whether the open entity is a folder. `false` when nothing is selected.
    pub fn selected_is_folder(&self) -> bool {
        match self.get_selected_entity() {
            Some((_, entity)) => entity.kind.is_folder(),
            None => false,
        }
    }

    /// Show/hide the right-hand log panel.
    pub fn toggle_right_panel(&mut self) {
        self.right_panel_is_visible = !self.right_panel_is_visible;
    }

    /// Whether the right-hand log panel is shown.
    pub fn right_panel_is_visible(&self) -> bool {
        self.right_panel_is_visible
    }
}

/// The entity hierarchy: a slotmap of nodes plus the key of an always-present
/// root folder. Parent/child links are stored on the [`Entity`] nodes
/// themselves, so ordering within a parent is explicit (`children`) and node
/// keys stay valid as items are added or removed.
#[derive(Debug)]
pub struct Tree {
    nodes: SlotMap<NodeId, Entity>,
    /// The invisible container every top-level entity hangs off.
    root: NodeId,
}

impl Default for Tree {
    fn default() -> Self {
        Self::new()
    }
}

impl Tree {
    /// Create a tree containing only the root folder.
    pub fn new() -> Self {
        let mut nodes = SlotMap::new();
        let root = nodes.insert(Entity::folder(FolderEntityData::new("root", "root"), None));
        // The root is a structural container, never "unsaved".
        if let Some(root_node) = nodes.get_mut(root) {
            root_node.as_unchanged();
        }
        Self { nodes, root }
    }

    /// Key of the root folder (never rendered; holds the top-level entities).
    pub fn root(&self) -> &NodeId {
        &self.root
    }

    /// True if any entity in the tree has uncommitted changes.
    pub fn any_changed(&self) -> bool {
        self.nodes.values().any(|entity| entity.is_changed())
    }

    /// Distinct custom-method labels used by any request in the tree, so the
    /// method dropdown can offer verbs already entered elsewhere.
    pub fn custom_method_labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = Vec::new();
        for entity in self.nodes.values() {
            if let EntityKind::Request(editable) = &entity.kind
                && let Method::Custom(label) = &editable.current().method
                && !label.is_empty()
                && !labels.contains(label)
            {
                labels.push(label.clone());
            }
        }
        labels
    }

    /// Commit every entity's draft into its original and clear the changed flag.
    /// Used by "save all".
    pub fn commit_all(&mut self) {
        for entity in self.nodes.values_mut() {
            entity.commit();
            entity.as_unchanged();
        }
    }

    /// Total number of nodes, including the root.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Mutable access to the raw node storage (unordered; use `children` for order).
    pub fn nodes_mut(&mut self) -> &mut SlotMap<NodeId, Entity> {
        &mut self.nodes
    }

    /// Shared access to the raw node storage (unordered; use `children` for order).
    pub fn nodes(&mut self) -> &SlotMap<NodeId, Entity> {
        &self.nodes
    }

    /// Look up a node for mutation. `None` if the key is stale.
    pub fn get_node_mut(&mut self, node_id: NodeId) -> Option<&mut Entity> {
        self.nodes.get_mut(node_id)
    }

    /// Look up a node. `None` if the key is stale.
    pub fn get_node(&self, node_id: NodeId) -> Option<&Entity> {
        self.nodes.get(node_id)
    }
    /// Insert `node` and append it to `parent_id`'s children.
    ///
    /// # Returns
    /// The new node's key. If `parent_id` is stale the node is still inserted
    /// but left unparented (and so unreachable from the root).
    pub fn push_node(&mut self, node: Entity, parent_id: NodeId) -> NodeId {
        let new_node_id = self.nodes.insert(node);
        if let Some(parent_node) = self.get_node_mut(parent_id) {
            parent_node.children_mut().push(new_node_id);
        }
        new_node_id
    }

    /// True if `ancestor` is on the parent chain of `node`.
    pub fn is_ancestor(&self, ancestor: NodeId, node: NodeId) -> bool {
        let mut cur = node;
        while let Some(parent) = self.nodes.get(cur).and_then(|n| n.parent().copied()) {
            if parent == ancestor {
                return true;
            }
            cur = parent;
        }
        false
    }

    /// Move `id` under `new_parent`, inserting it before sibling `before` (or
    /// appending when `before` is `None`). No-op for illegal moves (the root, a
    /// node into itself, or a node into its own subtree). Does not touch the
    /// node's changed flag — reordering is structural, not a content edit.
    pub fn move_node(&mut self, id: NodeId, new_parent: NodeId, before: Option<NodeId>) {
        if id == self.root
            || id == new_parent
            || self.nodes.get(id).is_none()
            || self.nodes.get(new_parent).is_none()
            || self.is_ancestor(id, new_parent)
        {
            return;
        }

        // Detach from the current parent.
        let old_parent = self.nodes.get(id).and_then(|n| n.parent().copied());
        if let Some(op) = old_parent
            && let Some(parent_node) = self.nodes.get_mut(op)
        {
            parent_node.children_mut().retain(|child| *child != id);
        }

        // Reparent and insert. Position is resolved *after* detaching so a
        // same-parent reorder lands at the right index.
        if let Some(node) = self.nodes.get_mut(id) {
            node.set_parent(new_parent);
        }
        if let Some(parent_node) = self.nodes.get_mut(new_parent) {
            let pos = match before {
                Some(b) if b != id => parent_node
                    .children()
                    .iter()
                    .position(|child| *child == b)
                    .unwrap_or(parent_node.children().len()),
                _ => parent_node.children().len(),
            };
            parent_node.children_mut().insert(pos, id);
        }
    }

    /// Remove `id` and its whole subtree, detaching it from its parent's child
    /// list. The root is never removed.
    pub fn remove_node(&mut self, id: NodeId) {
        if id == self.root {
            return;
        }

        // Detach from the parent so it stops being drawn.
        let parent = self.nodes.get(id).and_then(|node| node.parent().copied());
        if let Some(parent_id) = parent
            && let Some(parent_node) = self.nodes.get_mut(parent_id)
        {
            parent_node.children_mut().retain(|child| *child != id);
        }

        // Drop the node and every descendant from the slotmap.
        let mut stack = vec![id];
        while let Some(node_id) = stack.pop() {
            if let Some(node) = self.nodes.remove(node_id) {
                stack.extend(node.children().iter().copied());
            }
        }
    }
}

/// One node of the client [`Tree`]: a request, WebSocket or folder, plus its
/// place in the hierarchy and its runtime state.
///
/// New entities start with `is_changed: true` — they exist only in memory until
/// saved, which is what drives the "unsaved" dot in the entity list.
#[derive(Clone, Debug)]
pub struct Entity {
    /// The entity's kind and its editable data.
    pub kind: EntityKind,
    /// Parent node; `None` only for the root.
    parent: Option<NodeId>,
    /// Child nodes, in display order.
    children: Vec<NodeId>,
    /// Has unsaved changes (a draft, or never saved at all).
    is_changed: bool,
    /// Background worker that runs the request / holds the socket.
    worker: EntityWorker,
    /// Responses received so far, newest last.
    pub responses: Vec<ResponseEntityData>,
}

impl Entity {
    /// Create a request node under `parent`, marked as unsaved.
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

    /// Create a WebSocket node under `parent`, marked as unsaved.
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

    /// Create a folder node under `parent`, marked as unsaved. Folders have no
    /// worker.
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

    /// Mutable child list, in display order (used by move/insert).
    pub fn children_mut(&mut self) -> &mut Vec<NodeId> {
        &mut self.children
    }

    /// Child keys, in display order.
    pub fn children(&self) -> &Vec<NodeId> {
        &self.children
    }

    /// Parent key; `None` only for the root.
    pub fn parent(&self) -> Option<&NodeId> {
        self.parent.as_ref()
    }

    /// Re-point this node at a new parent. The caller keeps both parents' child
    /// lists in sync (see [`Tree::move_node`]).
    pub fn set_parent(&mut self, parent: NodeId) {
        self.parent = Some(parent);
    }

    /// Whether this entity has unsaved changes.
    pub fn is_changed(&self) -> bool {
        self.is_changed
    }

    /// Mark as having unsaved changes (shows the dot in the entity list).
    pub fn as_changed(&mut self) {
        self.is_changed = true
    }

    /// Mark as saved (clears the dot).
    pub fn as_unchanged(&mut self) {
        self.is_changed = false
    }

    /// Whether the worker is running (request in flight / socket open).
    pub fn is_busy(&self) -> bool {
        !self.worker.is_stopped()
    }

    /// Spin up the worker so it can accept sends.
    pub fn start(&mut self) {
        self.worker.start();
    }

    /// Send the current draft with its body as-is. Requests only; no-op for
    /// other kinds or when there is no draft.
    ///
    /// # Arguments
    /// * `env` - environment lookup, applied to the URL/headers/auth before send.
    pub fn send_as_raw(&mut self, ctx: &Context, env: &HashMap<String, String>) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut request = FinalizedRequest::from_body_raw(data.clone());
            request.resolve_placeholders(env);
            request.apply_default_scheme("https");
            self.worker.send_request(request, ctx)
        }
    }

    /// Send the current draft with a JSON body (sets the JSON content type).
    /// Requests only; no-op for other kinds or when there is no draft.
    ///
    /// # Arguments
    /// * `env` - environment lookup, applied to the URL/headers/auth before send.
    pub fn send_as_json(&mut self, ctx: &Context, env: &HashMap<String, String>) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut request = FinalizedRequest::from_body_json(data.clone());
            request.resolve_placeholders(env);
            request.apply_default_scheme("https");
            self.worker.send_request(request, ctx)
        }
    }

    /// Send the current draft with an XML body. Requests only; no-op for other
    /// kinds or when there is no draft.
    ///
    /// # Arguments
    /// * `env` - environment lookup, applied to the URL/headers/auth before send.
    pub fn send_as_xml(&mut self, ctx: &Context, env: &HashMap<String, String>) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut request = FinalizedRequest::from_body_xml(data.clone());
            request.resolve_placeholders(env);
            request.apply_default_scheme("https");
            self.worker.send_request(request, ctx)
        }
    }

    /// Send the current draft with an HTML body. Requests only; no-op for other
    /// kinds or when there is no draft.
    ///
    /// # Arguments
    /// * `env` - environment lookup, applied to the URL/headers/auth before send.
    pub fn send_as_html(&mut self, ctx: &Context, env: &HashMap<String, String>) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut request = FinalizedRequest::from_body_html(data.clone());
            request.resolve_placeholders(env);
            request.apply_default_scheme("https");
            self.worker.send_request(request, ctx)
        }
    }

    /// Send the current draft as multipart form data. Requests only; no-op for
    /// other kinds or when there is no draft.
    ///
    /// # Arguments
    /// * `env` - environment lookup, applied to the URL/headers/auth before send.
    pub fn send_as_form_data(&mut self, ctx: &Context, env: &HashMap<String, String>) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut request = FinalizedRequest::from_body_form_data(data.clone());
            request.resolve_placeholders(env);
            request.apply_default_scheme("https");
            self.worker.send_request(request, ctx)
        }
    }

    /// Open the socket without sending anything: starts the worker and hands it
    /// a single empty message, which it treats as "connect only". Later empty
    /// messages are ignored, so this is safe to call once per connect.
    ///
    /// WebSocket entities only; no-op for other kinds or when there is no draft.
    pub fn connect_websocket(&mut self, ctx: &Context, env: &HashMap<String, String>) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Websocket(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut data = data.clone();
            data.messages = vec![WebsocketMessage::default()];
            let mut request = FinalizedRequest::from_websocket(data, 0);
            request.resolve_placeholders(env);
            request.apply_default_scheme("wss");
            self.worker.send_websocket(request, ctx)
        }
    }

    /// Send the draft's message at `message_idx` over the socket, connecting
    /// first if needed. WebSocket entities only; no-op for other kinds or when
    /// there is no draft.
    ///
    /// # Arguments
    /// * `env` - environment lookup, applied to the URL/headers before connect.
    pub fn send_as_websocket(
        &mut self,
        ctx: &Context,
        message_idx: usize,
        env: &HashMap<String, String>,
    ) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Websocket(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft
        {
            let mut request = FinalizedRequest::from_websocket(data.clone(), message_idx);
            request.resolve_placeholders(env);
            request.apply_default_scheme("wss");
            self.worker.send_websocket(request, ctx)
        }
    }

    /// Stop the worker (cancels an in-flight request / closes the socket).
    pub fn stop(&mut self) {
        self.worker.stop();
    }

    /// Poll the worker for one pending message, appending any response to
    /// [`Entity::responses`]. Non-blocking; called once per entity per frame.
    ///
    /// # Returns
    /// A log action describing what arrived (success, error code, or socket
    /// info), or `None` when the worker had nothing to report.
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
                            let code = *response_entity_data.code();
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

        None
    }

    /// Promote this entity's draft to its saved data. Does not clear the changed
    /// flag — see [`Entity::as_unchanged`].
    pub fn commit(&mut self) {
        self.kind.commit()
    }
}

/// What an [`Entity`] is, together with its editable data. The variants carry
/// the same [`EditableEntity`] machinery over different payload types.
#[derive(Clone, Debug)]
pub enum EntityKind {
    Request(EditableEntity<RequestEntityData>),
    Websocket(EditableEntity<WebsocketEntityData>),
    Folder(EditableEntity<FolderEntityData>),
}

impl EntityKind {
    /// Wrap request data as an editable entity kind.
    pub fn request(data: RequestEntityData) -> Self {
        Self::Request(EditableEntity::new(data))
    }

    /// Wrap folder data as an editable entity kind.
    pub fn folder(data: FolderEntityData) -> Self {
        Self::Folder(EditableEntity::new(data))
    }

    /// Wrap WebSocket data as an editable entity kind.
    pub fn websocket(data: WebsocketEntityData) -> Self {
        Self::Websocket(EditableEntity::new(data))
    }

    /// Start editing: clone the saved data into a draft if there isn't one yet.
    /// Idempotent.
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

    /// Whether this is a request.
    pub fn is_request(&self) -> bool {
        match self {
            EntityKind::Request(_editable_entity) => true,
            _ => false,
        }
    }

    /// Whether this is a folder.
    pub fn is_folder(&self) -> bool {
        match self {
            EntityKind::Folder(_editable_entity) => true,
            _ => false,
        }
    }

    /// Whether this is a WebSocket entity.
    pub fn is_websocket(&self) -> bool {
        match self {
            EntityKind::Websocket(_editable_entity) => true,
            _ => false,
        }
    }

    // The `*_draft` accessors return the in-progress edit for one kind, and
    // `None` both for the wrong kind and when editing hasn't started
    // (`begin_edit` was never called).

    /// The request draft, if this is a request currently being edited.
    pub fn request_draft(&self) -> Option<&RequestEntityData> {
        match &self {
            EntityKind::Request(data) => data.draft.as_ref(),
            _ => None,
        }
    }

    /// The request draft for mutation, if this is a request being edited.
    pub fn request_draft_mut(&mut self) -> Option<&mut RequestEntityData> {
        match self {
            EntityKind::Request(data) => data.draft.as_mut(),
            _ => None,
        }
    }

    /// The folder draft, if this is a folder currently being edited.
    pub fn folder_draft(&self) -> Option<&FolderEntityData> {
        match &self {
            EntityKind::Folder(data) => data.draft.as_ref(),
            _ => None,
        }
    }

    /// The folder draft for mutation, if this is a folder being edited.
    pub fn folder_draft_mut(&mut self) -> Option<&mut FolderEntityData> {
        match self {
            EntityKind::Folder(data) => data.draft.as_mut(),
            _ => None,
        }
    }

    /// The WebSocket draft, if this is a WebSocket entity being edited.
    pub fn websocket_draft(&self) -> Option<&WebsocketEntityData> {
        match &self {
            EntityKind::Websocket(data) => data.draft.as_ref(),
            _ => None,
        }
    }

    /// The WebSocket draft for mutation, if this is a WebSocket being edited.
    pub fn websocket_draft_mut(&mut self) -> Option<&mut WebsocketEntityData> {
        match self {
            EntityKind::Websocket(data) => data.draft.as_mut(),
            _ => None,
        }
    }

    /// Throw away the draft, reverting to the saved data.
    pub fn cancel(&mut self) {
        match self {
            EntityKind::Request(editable_entity) => editable_entity.cancel(),
            EntityKind::Websocket(editable_entity) => editable_entity.cancel(),
            EntityKind::Folder(editable_entity) => editable_entity.cancel(),
        }
    }

    /// Promote the draft to the saved data.
    pub fn commit(&mut self) {
        match self {
            EntityKind::Request(editable_entity) => editable_entity.commit(),
            EntityKind::Websocket(editable_entity) => editable_entity.commit(),
            EntityKind::Folder(editable_entity) => editable_entity.commit(),
        }
    }
}

/// Saved data plus an optional in-progress edit.
///
/// `original` is what was last saved (and what gets persisted); `draft` holds
/// unsaved edits. Widgets read [`current`](Self::current) (draft if present,
/// else original) and write through [`draft_mut`](Self::draft_mut) after
/// [`begin_edit`](Self::begin_edit). Saving [`commit`](Self::commit)s the draft;
/// cancelling [`cancel`](Self::cancel)s it.
#[derive(Clone, Debug)]
pub struct EditableEntity<T: Clone> {
    original: T,
    draft: Option<T>,
}

impl<T: Clone> EditableEntity<T> {
    /// Wrap `data` as saved, with no draft.
    pub fn new(data: T) -> Self {
        Self {
            original: data,
            draft: None,
        }
    }

    /// Begin editing by cloning the saved data into a draft. Idempotent: an
    /// existing draft is left untouched.
    pub fn begin_edit(&mut self) {
        if self.draft.is_none() {
            self.draft = Some(self.original.clone());
        }
    }

    /// The last-saved data. This is what gets persisted, so unsaved edits never
    /// reach disk.
    pub fn original(&self) -> &T {
        &self.original
    }

    /// The draft for mutation. `None` until [`begin_edit`](Self::begin_edit).
    pub fn draft_mut(&mut self) -> Option<&mut T> {
        self.draft.as_mut()
    }

    /// The draft. `None` until [`begin_edit`](Self::begin_edit).
    pub fn draft(&self) -> Option<&T> {
        self.draft.as_ref()
    }

    /// What the UI should display: the draft when editing, else the saved data.
    pub fn current(&self) -> &T {
        self.draft.as_ref().unwrap_or(&self.original)
    }

    /// Promote the draft to saved data. No-op when there is no draft.
    pub fn commit(&mut self) {
        if let Some(draft) = self.draft.take() {
            self.original = draft;
        }
    }

    /// Discard the draft, reverting to the saved data.
    pub fn cancel(&mut self) {
        self.draft = None;
    }

    /// Whether a draft exists (i.e. editing has started).
    pub fn is_editing(&self) -> bool {
        self.draft.is_some()
    }
}

/// Persisted data for a folder entity.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderEntityData {
    /// Stable unique identifier, persisted; used to match on import/merge.
    pub id: String,
    pub name: String,
    pub description: String,
}

impl Default for FolderEntityData {
    fn default() -> Self {
        Self {
            id: crate::state::new_id(),
            name: "New folder".into(),
            description: Default::default(),
        }
    }
}

impl FolderEntityData {
    /// Create folder data with a freshly generated id.
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            id: crate::state::new_id(),
            name: name.into(),
            description: description.into(),
        }
    }
}

/// Which tab of the request-details panel is open.
#[derive(Clone, Debug, PartialEq)]
pub enum SelectedRequestEntitySettings {
    Authentication,
    Headers,
    Body,
    Settings,
}

/// Which body format the request-details Body tab is editing. Also selects how
/// the body is serialized when sending (see the `Entity::send_as_*` methods).
#[derive(Clone, Debug, PartialEq)]
pub enum SelectedRequestEntitySettingsBody {
    Json,
    Xml,
    Raw,
    FormData,
    Html,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::client::request::RequestEntityData;

    #[test]
    fn remove_node_drops_whole_subtree() {
        let mut tree = Tree::new();
        let root = *tree.root();
        let folder = tree.push_node(
            Entity::folder(FolderEntityData::new("f", ""), Some(root)),
            root,
        );
        let req = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(folder)),
            folder,
        );
        assert_eq!(tree.node_count(), 3); // root + folder + request

        // Deleting the folder removes its child request as well.
        tree.remove_node(folder);
        assert_eq!(tree.node_count(), 1); // only root remains
        assert!(tree.get_node(folder).is_none());
        assert!(tree.get_node(req).is_none());
        assert_eq!(tree.get_node(root).unwrap().children().len(), 0);
    }

    #[test]
    fn remove_node_leaves_siblings_and_ignores_root() {
        let mut tree = Tree::new();
        let root = *tree.root();
        let a = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(root)),
            root,
        );
        let b = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(root)),
            root,
        );

        tree.remove_node(a);
        assert!(tree.get_node(a).is_none());
        assert!(tree.get_node(b).is_some());
        assert_eq!(tree.get_node(root).unwrap().children(), &vec![b]);

        // The root itself can never be removed.
        tree.remove_node(root);
        assert!(tree.get_node(root).is_some());
    }

    fn root_children(tree: &Tree) -> Vec<NodeId> {
        tree.get_node(*tree.root()).unwrap().children().clone()
    }

    #[test]
    fn move_node_reorders_within_parent() {
        let mut tree = Tree::new();
        let root = *tree.root();
        let a = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(root)),
            root,
        );
        let b = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(root)),
            root,
        );
        let c = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(root)),
            root,
        );
        assert_eq!(root_children(&tree), vec![a, b, c]);

        // Move `c` before `a` (to the very top).
        tree.move_node(c, root, Some(a));
        assert_eq!(root_children(&tree), vec![c, a, b]);

        // Move `c` to the end (append).
        tree.move_node(c, root, None);
        assert_eq!(root_children(&tree), vec![a, b, c]);
    }

    #[test]
    fn move_node_across_parents_and_blocks_cycles() {
        let mut tree = Tree::new();
        let root = *tree.root();
        let folder = tree.push_node(
            Entity::folder(FolderEntityData::new("f", ""), Some(root)),
            root,
        );
        let req = tree.push_node(
            Entity::request(RequestEntityData::default(), Some(root)),
            root,
        );

        // Move the request into the folder.
        tree.move_node(req, folder, None);
        assert_eq!(root_children(&tree), vec![folder]);
        assert_eq!(tree.get_node(folder).unwrap().children(), &vec![req]);
        assert_eq!(tree.get_node(req).unwrap().parent(), Some(&folder));

        // Moving the folder into its own child is rejected (would cycle).
        tree.move_node(folder, req, None);
        assert_eq!(tree.get_node(folder).unwrap().parent(), Some(&root));
    }
}
