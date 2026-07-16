use egui::Context;
use serde::{Deserialize, Serialize};
use slotmap::{DefaultKey, SlotMap};

use crate::state::{
    actions::{DebugLevel, DebugMessage, FrapiAction},
    client::{
        request::RequestEntityData,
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

pub type NodeId = DefaultKey;

/// egui id of a folder's collapse/expand state. Shared by the entity-list widget
/// and the "expand on add" logic so both address the same `CollapsingState`.
pub fn folder_collapsing_id(id: NodeId) -> egui::Id {
    egui::Id::new(("entity-folder-collapsing", id))
}

pub struct ClientState {
    tree: Tree,
    selected_entity_key: Option<NodeId>,
    selected_entity_settings: SelectedRequestEntitySettings,
    selected_entity_settings_body: SelectedRequestEntitySettingsBody,
    selected_entity_ws_message_idx: usize,
    right_panel_is_visible: bool,
}

impl Default for ClientState {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientState {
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

    /// Replace the whole tree, e.g. with one loaded from disk on startup.
    pub fn replace_tree(&mut self, tree: Tree) {
        self.tree = tree;
        self.selected_entity_key = None;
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

impl Default for Tree {
    fn default() -> Self {
        Self::new()
    }
}

impl Tree {
    pub fn new() -> Self {
        let mut nodes = SlotMap::new();
        let root = nodes.insert(Entity::folder(
            FolderEntityData::new("root", "root"),
            None,
        ));
        // The root is a structural container, never "unsaved".
        if let Some(root_node) = nodes.get_mut(root) {
            root_node.as_unchanged();
        }
        Self { nodes, root }
    }

    pub fn root(&self) -> &NodeId {
        &self.root
    }

    /// True if any entity in the tree has uncommitted changes.
    pub fn any_changed(&self) -> bool {
        self.nodes.values().any(|entity| entity.is_changed())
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

    pub fn set_parent(&mut self, parent: NodeId) {
        self.parent = Some(parent);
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
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                self.worker
                    .send_request(FinalizedRequest::from_body_raw(data.clone()), ctx)
            }
    }

    /// Available only for Request data
    pub fn send_as_json(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                self.worker
                    .send_request(FinalizedRequest::from_body_json(data.clone()), ctx)
            }
    }

    /// Available only for Request data
    pub fn send_as_xml(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                self.worker
                    .send_request(FinalizedRequest::from_body_xml(data.clone()), ctx)
            }
    }

    /// Available only for Request data
    pub fn send_as_html(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                self.worker
                    .send_request(FinalizedRequest::from_body_raw(data.clone()), ctx)
            }
    }

    /// Available only for Request data
    pub fn send_as_form_data(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Request(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                self.worker
                    .send_request(FinalizedRequest::from_body_form_data(data.clone()), ctx)
            }
    }

    /// Available only for Websocket data
    /// Starting Websocket Thread and sending message with Empty body.
    /// Empty Body means - establish connection on 1st attempt.
    /// If we send further messages with empty body - it will be ignored.
    pub fn connect_websocket(&mut self, ctx: &Context) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Websocket(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                let mut data = data.clone();
                data.messages = vec![WebsocketMessage::default()];
                self.worker
                    .send_websocket(FinalizedRequest::from_websocket(data, 0), ctx)
            }
    }

    /// Available only for Websocket data
    pub fn send_as_websocket(&mut self, ctx: &Context, message_idx: usize) {
        if !self.is_busy() {
            self.start();
        }
        if let EntityKind::Websocket(editable_entity) = &self.kind
            && let Some(data) = &editable_entity.draft {
                self.worker.send_websocket(
                    FinalizedRequest::from_websocket(data.clone(), message_idx),
                    ctx,
                )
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
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            id: crate::state::new_id(),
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
        let req = tree.push_node(Entity::request(RequestEntityData::default(), Some(folder)), folder);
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
        let a = tree.push_node(Entity::request(RequestEntityData::default(), Some(root)), root);
        let b = tree.push_node(Entity::request(RequestEntityData::default(), Some(root)), root);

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
        let a = tree.push_node(Entity::request(RequestEntityData::default(), Some(root)), root);
        let b = tree.push_node(Entity::request(RequestEntityData::default(), Some(root)), root);
        let c = tree.push_node(Entity::request(RequestEntityData::default(), Some(root)), root);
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
        let req = tree.push_node(Entity::request(RequestEntityData::default(), Some(root)), root);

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
