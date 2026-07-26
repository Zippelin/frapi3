//! Application state and the action pipeline.
//!
//! [`FrapiState`] is the single owner of everything the UI reads and writes: the
//! client entity tree and mock servers (via [`PageData`]), the current
//! selection, theme/locale, debug log, window geometry and dirty flags.
//!
//! Mutation is deferred. Widgets never mutate state while drawing; they queue a
//! [`FrapiAction`] (via the `action_*` helpers), and
//! [`FrapiState::process_actions`] drains and applies them once per frame after
//! the draw pass. This keeps immediate-mode drawing free of borrow conflicts and
//! gives every change one place to persist and log from.

use std::collections::HashSet;

use egui::Context;
use serde_json::Value;

use crate::{
    i18n::SelectedLocale,
    state::{
        actions::{DebugLevel, DebugMessage, FrapiAction},
        client::{
            ClientState, Entity, FolderEntityData, NodeId, SelectedRequestEntitySettings,
            request::RequestEntityData,
            websocket::{WebsocketEntityData, WebsocketMessage},
        },
        persistence::{
            FrapiConfig, ImportStrategy, PersistedEntity, PersistedServers, WindowConfig,
        },
        server::ServerState,
        theme::SelectedTheme,
    },
    ui::page::FrapiPages,
};

/// Data parsed from an import file, awaiting the user's choice of merge strategy.
pub enum ImportTarget {
    Clients(Vec<PersistedEntity>),
    Servers(PersistedServers),
}

/// An item copied to the app-wide clipboard by a list's context menu, ready to
/// paste into its list. Paste is a no-op unless the variant matches the target
/// list (you can't paste a request into the server list).
pub enum Clipboard {
    /// A client request / folder / websocket subtree.
    ClientEntity(PersistedEntity),
    /// A mock server (its kind and committed data).
    Server(server::entity::ServerKind, server::entity::ServerData),
    /// A server response dataset.
    ResponseDataset(server::response::ResponseDataset),
    /// An environment-variable container.
    EnvContainer(env::EnvContainerData),
}

/// Build a "(copy)" name for a pasted/duplicated item: `"Name (copy)"`, then
/// `"Name (copy 2)"`, `"Name (copy 3)"`… skipping any that `taken` reports as
/// already present, so repeated copies keep incrementing.
fn copy_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let first = format!("{base} (copy)");
    if !taken(&first) {
        return first;
    }
    (2..)
        .map(|n| format!("{base} (copy {n})"))
        .find(|candidate| !taken(candidate))
        .unwrap_or(first)
}

/// Strip a trailing `" (copy)"` / `" (copy N)"` so duplicating a copy keeps
/// incrementing the same base (`"X (copy)"` → base `"X"`) rather than nesting.
fn base_name(name: &str) -> String {
    let trimmed = name.trim_end();
    if let Some(stripped) = trimmed.strip_suffix(" (copy)") {
        return stripped.to_string();
    }
    if let Some(open) = trimmed.rfind(" (copy ")
        && let Some(num) = trimmed[open + " (copy ".len()..].strip_suffix(')')
        && !num.is_empty()
        && num.chars().all(|c| c.is_ascii_digit())
    {
        return trimmed[..open].to_string();
    }
    trimmed.to_string()
}

/// The display name of a client entity (its current draft-or-saved name).
fn entity_name(entity: &Entity) -> String {
    match &entity.kind {
        client::EntityKind::Request(e) => e.current().name.clone(),
        client::EntityKind::Websocket(e) => e.current().name.clone(),
        client::EntityKind::Folder(e) => e.current().name.clone(),
    }
}

pub mod actions;
pub mod client;

/// Generate a fresh unique identifier for a persisted entity (request, folder,
/// websocket or server). Stored with the entity so import/merge can match by id.
pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Open a folder's collapse/expand state (kept in egui memory) so a freshly
/// added child inside it becomes visible.
fn expand_folder(ctx: &Context, folder_id: NodeId) {
    let id = client::folder_collapsing_id(folder_id);
    let mut state =
        egui::collapsing_header::CollapsingState::load_with_default_open(ctx, id, false);
    state.set_open(true);
    state.store(ctx);
}

pub mod color;
pub mod env;
pub mod format;
pub mod icon;
pub mod persistence;
pub mod postman;
pub mod server;
pub mod theme;

/// Root application state. Owns the domain data plus all UI-level state, and is
/// the only thing `process_actions` mutates. See the module docs for the
/// queue-then-apply action flow.
pub struct FrapiState {
    /// The visible top-level page.
    pub selected_page: FrapiPages,
    /// Active color theme; persisted.
    pub selected_theme: SelectedTheme,
    /// Active UI language; persisted, mirrored into the `i18n` registry.
    pub selected_locale: SelectedLocale,
    /// Client tree + mock servers.
    data: PageData,
    /// Actions queued this frame, drained by `process_actions`.
    actions: Vec<FrapiAction>,
    /// Debug log entries, oldest first.
    log: Vec<(DebugLevel, DebugMessage)>,
    /// Search text filtering the request list.
    entity_filter: String,
    /// Log levels currently shown in the log panel.
    log_filter: HashSet<DebugLevel>,
    /// Last known window size, persisted to disk on save/close.
    window: WindowConfig,
    /// Structural changes (add/delete/move) not yet written to disk.
    is_dirty: bool,
    /// The unsaved-changes confirmation dialog is currently shown.
    close_dialog_open: bool,
    /// The About dialog is currently shown.
    about_open: bool,
    /// User confirmed closing; let the next close request through.
    close_confirmed: bool,
    /// Parsed import awaiting a merge-strategy choice (drives the import dialog).
    import: Option<ImportTarget>,
    /// The app-wide copy/paste clipboard (one item, any list).
    clipboard: Option<Clipboard>,
}

impl Default for FrapiState {
    fn default() -> Self {
        Self::new()
    }
}

impl FrapiState {
    /// Create empty default state: Client page, dark theme, all log levels
    /// shown, nothing selected or dirty. See [`FrapiState::from_config`] to load
    /// from disk.
    pub fn new() -> Self {
        let mut log_filter = HashSet::new();
        log_filter.insert(DebugLevel::Info);
        log_filter.insert(DebugLevel::Success);
        log_filter.insert(DebugLevel::Error);
        log_filter.insert(DebugLevel::Warning);
        Self {
            selected_page: FrapiPages::Client,
            selected_theme: SelectedTheme::Dark,
            selected_locale: SelectedLocale::default(),
            data: PageData::new(),
            actions: vec![],
            log: vec![],
            entity_filter: "".into(),
            log_filter,
            window: WindowConfig::default(),
            is_dirty: false,
            close_dialog_open: false,
            about_open: false,
            close_confirmed: false,
            import: None,
            clipboard: None,
        }
    }

    /// Build initial state from an on-disk config: load the entity tree and
    /// restore the persisted window size. Freshly loaded data is not dirty.
    pub fn from_config(config: &FrapiConfig) -> Self {
        let mut state = Self::new();
        state
            .data_mut()
            .client_mut()
            .replace_tree(config.into_tree());
        *state.data_mut().server_mut() = server::ServerState::from_persisted(
            config.servers.http.clone(),
            config.servers.ws.clone(),
        );
        *state.data_mut().env_mut() = env::EnvState::from_persisted(config.env.clone());
        state.window = config.window.clone();
        state.selected_theme = config.theme;
        state.selected_locale = config.locale;
        state
    }

    /// Switch the active top-level page (Client/Server/Settings).
    pub fn select_page(&mut self, value: FrapiPages) {
        self.selected_page = value
    }

    /// Flip between the dark and light theme.
    pub fn toggle_theme(&mut self) {
        match &mut self.selected_theme {
            SelectedTheme::Dark => self.selected_theme = SelectedTheme::Light,
            SelectedTheme::Light => self.selected_theme = SelectedTheme::Dark,
        }
    }

    /// Mutable access to the per-page data (client + server state).
    pub fn data_mut(&mut self) -> &mut PageData {
        &mut self.data
    }

    /// Shared access to the per-page data (client + server state).
    pub fn data(&self) -> &PageData {
        &self.data
    }

    // The `action_*` helpers each queue one [`FrapiAction`] to be applied after
    // the frame by [`FrapiState::process_actions`]; see that enum for details.

    /// Queue a log message.
    pub fn action_throw_debug(&mut self, level: DebugLevel, msg: DebugMessage) {
        self.actions.push(FrapiAction::ThrowDebug((level, msg)));
    }

    /// Queue deletion of the entity `id`.
    pub fn action_delete(&mut self, id: NodeId) {
        self.actions.push(FrapiAction::Delete(id));
    }

    /// Queue selection of the entity `id`.
    pub fn action_select(&mut self, id: NodeId) {
        self.actions.push(FrapiAction::Select(id));
    }

    /// Queue clearing of the current selection.
    pub fn action_unselect(&mut self) {
        self.actions.push(FrapiAction::Unselect);
    }

    /// Queue a move of `id` under `new_parent`, before `before` (or appended).
    pub fn action_move(&mut self, id: NodeId, new_parent: NodeId, before: Option<NodeId>) {
        self.actions.push(FrapiAction::Move {
            id,
            new_parent,
            before,
        });
    }

    /// Queue saving of the currently open entity.
    pub fn action_save_selected(&mut self) {
        self.actions.push(FrapiAction::SaveSelected);
    }

    /// Queue saving of everything.
    pub fn action_save_all(&mut self) {
        self.actions.push(FrapiAction::SaveAll);
    }

    /// Queue a UI language switch.
    pub fn action_set_locale(&mut self, locale: SelectedLocale) {
        self.actions.push(FrapiAction::SetLocale(locale));
    }

    /// Queue discarding of the selected entity's draft.
    pub fn action_cancel_selected(&mut self) {
        self.actions.push(FrapiAction::CancelSelected);
    }

    /// Queue discarding of all drafts.
    pub fn action_cancel_all(&mut self) {
        self.actions.push(FrapiAction::CancelAll);
    }

    /// Queue marking the selected entity as changed.
    pub fn action_selected_as_changed(&mut self) {
        self.actions.push(FrapiAction::SelectedAsChanged);
    }

    /// Queue creating a request under the current selection.
    pub fn action_add_client_request(&mut self) {
        self.actions.push(FrapiAction::AddClientRequest);
    }

    /// Queue creating a folder under the current selection.
    pub fn action_add_client_folder(&mut self) {
        self.actions.push(FrapiAction::AddClientFolder);
    }

    /// Queue creating a WebSocket entity under the current selection.
    pub fn action_add_client_websocket(&mut self) {
        self.actions.push(FrapiAction::AddClientWebsocket);
    }

    /// Queue copying the client entity `id` (and its subtree) to the clipboard.
    pub fn action_copy_client_entity(&mut self, id: NodeId) {
        self.actions.push(FrapiAction::CopyClientEntity(id));
    }

    /// Queue duplicating the client entity `id` in place.
    pub fn action_duplicate_client_entity(&mut self, id: NodeId) {
        self.actions.push(FrapiAction::DuplicateClientEntity(id));
    }

    /// Queue pasting the clipboard's client entity next to `anchor`.
    pub fn action_paste_client_entity(&mut self, anchor: NodeId) {
        self.actions.push(FrapiAction::PasteClientEntity(anchor));
    }

    /// Whether the clipboard holds a client entity (so Paste is available).
    pub fn has_client_clipboard(&self) -> bool {
        matches!(self.clipboard, Some(Clipboard::ClientEntity(_)))
    }

    /// Whether the clipboard holds a server (so Paste is available).
    pub fn has_server_clipboard(&self) -> bool {
        matches!(self.clipboard, Some(Clipboard::Server(..)))
    }

    /// Whether the clipboard holds a response dataset (so Paste is available).
    pub fn has_dataset_clipboard(&self) -> bool {
        matches!(self.clipboard, Some(Clipboard::ResponseDataset(_)))
    }

    /// Whether the clipboard holds an environment container (so Paste is
    /// available).
    pub fn has_env_clipboard(&self) -> bool {
        matches!(self.clipboard, Some(Clipboard::EnvContainer(_)))
    }

    /// Queue removal of the log entry at `id`.
    pub fn action_remove_log(&mut self, id: usize) {
        self.actions.push(FrapiAction::RemoveLog(id));
    }

    /// Queue toggling the right-hand log panel.
    pub fn action_toggle_right_panel(&mut self) {
        self.actions.push(FrapiAction::ToggleRightPanel);
    }

    /// Queue switching the request-details sub-tab.
    pub fn action_switch_request_settings(&mut self, new_value: SelectedRequestEntitySettings) {
        self.actions
            .push(FrapiAction::SwitchRequestSettings(new_value));
    }

    /// Queue several actions at once (used when a widget emits a batch).
    pub fn push_actions(&mut self, actions: Vec<FrapiAction>) {
        self.actions.extend(actions);
    }

    /// Mark that data changed and is not yet written to disk.
    pub fn mark_dirty(&mut self) {
        self.is_dirty = true;
    }

    /// Drain running server workers' events each frame: update connected-client
    /// lists and write server activity to the log.
    pub fn poll_servers(&mut self) {
        let events = self.data_mut().server_mut().drain_worker_events();
        for (kind, id, event) in events {
            match event {
                server::worker::ServerEvent::Started => {}
                server::worker::ServerEvent::Error(msg) => {
                    if let Some(entity) = self.data_mut().server_mut().list_mut(kind).get_mut(id) {
                        entity.set_running(false);
                        entity.clear_clients();
                    }
                    self.data_mut().server_mut().remove_worker(kind, id);
                    self.log.push((
                        DebugLevel::Error,
                        DebugMessage::new(format!("Server error: {msg}").as_str()),
                    ));
                }
                server::worker::ServerEvent::Request { info, matched } => {
                    let name = matched.unwrap_or_else(|| "—".to_string());
                    self.log.push((
                        DebugLevel::Success,
                        DebugMessage::new(format!("{info} → {name}").as_str()),
                    ));
                }
                server::worker::ServerEvent::ClientConnected(addr) => {
                    if let Some(entity) = self.data_mut().server_mut().list_mut(kind).get_mut(id) {
                        entity.push_client(addr.clone());
                    }
                    self.log.push((
                        DebugLevel::Info,
                        DebugMessage::new(format!("Client connected: {addr}").as_str()),
                    ));
                }
                server::worker::ServerEvent::ClientDisconnected(addr) => {
                    if let Some(entity) = self.data_mut().server_mut().list_mut(kind).get_mut(id) {
                        entity.remove_client(&addr);
                    }
                    self.log.push((
                        DebugLevel::Info,
                        DebugMessage::new(format!("Client disconnected: {addr}").as_str()),
                    ));
                }
            }
        }
    }

    /// Apply an edit to the selected server's draft data, marking it changed.
    fn edit_selected_server(
        &mut self,
        edit: impl FnOnce(&mut crate::state::server::entity::ServerData),
    ) {
        if let Some(entity) = self.data_mut().server_mut().get_selected_mut() {
            entity.begin_edit();
            if let Some(data) = entity.editable_mut().draft_mut() {
                edit(data);
            }
            entity.as_changed();
        }
        self.mark_dirty();
    }

    /// Apply an edit to the currently selected server's currently selected
    /// response dataset (draft), marking the server changed.
    fn edit_selected_response(
        &mut self,
        edit: impl FnOnce(&mut crate::state::server::response::ResponseDataset),
    ) {
        let idx = self.data().server().selected_response_idx();
        if let Some(entity) = self.data_mut().server_mut().get_selected_mut() {
            entity.begin_edit();
            if let Some(data) = entity.editable_mut().draft_mut()
                && let Some(dataset) = data.responses.get_mut(idx)
            {
                edit(dataset);
            }
            entity.as_changed();
        }
        self.mark_dirty();
    }

    /// Apply an edit to the selected environment container's draft data, marking
    /// it changed. No-op when nothing is selected.
    fn edit_selected_env(&mut self, edit: impl FnOnce(&mut crate::state::env::EnvContainerData)) {
        if let Some(container) = self.data_mut().env_mut().get_selected_mut() {
            container.begin_edit();
            if let Some(data) = container.editable_mut().draft_mut() {
                edit(data);
            }
            container.as_changed();
        }
        self.mark_dirty();
    }

    /// Insert a (fresh-id) client subtree next to `anchor`: inside it when the
    /// anchor is a folder, else as the sibling right after it. A leaf's top name
    /// gets a "(copy)" marker; folders and their contents keep their names. The
    /// new item is selected and revealed.
    fn paste_client_subtree(
        &mut self,
        mut subtree: PersistedEntity,
        anchor: NodeId,
        into_folder: bool,
        ctx: &Context,
    ) {
        let root = *self.data().client().tree().root();
        let (parent, before) = {
            let tree = self.data().client().tree();
            match tree.get_node(anchor) {
                // Paste drops inside a right-clicked folder; Duplicate never does
                // (a duplicated folder becomes a sibling, not its own child).
                Some(node) if into_folder && node.kind.is_folder() => (anchor, None),
                Some(node) => {
                    let parent = node.parent().copied().unwrap_or(root);
                    let before = tree.get_node(parent).and_then(|parent_node| {
                        let children = parent_node.children();
                        children
                            .iter()
                            .position(|c| *c == anchor)
                            .and_then(|idx| children.get(idx + 1).copied())
                    });
                    (parent, before)
                }
                None => (root, None),
            }
        };

        // Only leaves get the copy marker (folders and their contents keep names).
        if subtree.is_leaf() {
            let siblings: Vec<String> = self
                .data()
                .client()
                .tree()
                .get_node(parent)
                .map(|node| {
                    node.children()
                        .iter()
                        .filter_map(|c| self.data().client().tree().get_node(*c))
                        .map(entity_name)
                        .collect()
                })
                .unwrap_or_default();
            let name = copy_name(&base_name(subtree.name()), |n| siblings.iter().any(|s| s == n));
            subtree.set_name(name);
        }

        let new_id = persistence::instantiate_entity(
            self.data_mut().client_mut().tree_mut(),
            parent,
            &subtree,
        );
        if before.is_some() {
            self.data_mut()
                .client_mut()
                .tree_mut()
                .move_node(new_id, parent, before);
        }
        if let Some(node) = self.data_mut().client_mut().tree_mut().get_node_mut(new_id) {
            node.as_changed();
        }
        self.data_mut().client_mut().select_entity(new_id);
        if parent != root {
            expand_folder(ctx, parent);
        }
        self.mark_dirty();
    }

    /// Insert a copied server into `kind`'s list — right after `anchor` when
    /// given, else appended — with a fresh id and a "(copy)" name. Selects it.
    fn paste_server(
        &mut self,
        kind: server::entity::ServerKind,
        mut data: server::entity::ServerData,
        anchor: Option<server::list::ServerId>,
    ) {
        data.id = new_id();
        let taken: Vec<String> = self
            .data()
            .server()
            .list(kind)
            .ids()
            .iter()
            .filter_map(|id| self.data().server().list(kind).get(*id))
            .map(|entity| entity.data().name.clone())
            .collect();
        data.name = copy_name(&base_name(&data.name), |n| taken.iter().any(|t| t == n));
        let mut entity = server::entity::ServerEntity::new(kind, data);
        entity.as_changed();
        let new = match anchor {
            Some(anchor) => self
                .data_mut()
                .server_mut()
                .list_mut(kind)
                .insert_after(entity, anchor),
            None => self.data_mut().server_mut().list_mut(kind).add(entity),
        };
        self.data_mut().server_mut().select(kind, new);
        self.mark_dirty();
    }

    /// Insert a copied response dataset into the selected server's list — after
    /// `after` when given, else appended — with a "(copy)" name. Selects it.
    fn paste_dataset(&mut self, mut dataset: server::response::ResponseDataset, after: Option<usize>) {
        let mut new_idx = None;
        if let Some(entity) = self.data_mut().server_mut().get_selected_mut() {
            entity.begin_edit();
            if let Some(data) = entity.editable_mut().draft_mut() {
                let taken: Vec<String> = data.responses.iter().map(|d| d.name.clone()).collect();
                dataset.name = copy_name(&base_name(&dataset.name), |n| taken.iter().any(|t| t == n));
                let pos = after
                    .map(|i| (i + 1).min(data.responses.len()))
                    .unwrap_or(data.responses.len());
                data.responses.insert(pos, dataset);
                new_idx = Some(pos);
            }
            entity.as_changed();
        }
        if let Some(idx) = new_idx {
            self.data_mut().server_mut().select_response_idx(idx);
        }
        self.mark_dirty();
    }

    /// Insert a copied environment container right after `anchor`, with a unique
    /// "(copy)" name. Selects it.
    fn paste_env_container(&mut self, mut data: env::EnvContainerData, anchor: env::EnvId) {
        let taken: Vec<String> = self
            .data()
            .env()
            .iter()
            .map(|(_, c)| c.data().name.clone())
            .collect();
        data.name = copy_name(&base_name(&data.name), |n| taken.iter().any(|t| t == n));
        let mut container = env::EnvContainer::new(data);
        container.as_changed();
        self.data_mut().env_mut().insert_after(container, anchor);
        self.mark_dirty();
    }

    /// True if there is anything (structural changes or uncommitted drafts)
    /// worth prompting the user about before closing.
    pub fn has_unsaved_changes(&self) -> bool {
        self.is_dirty
            || self.data().client().tree().any_changed()
            || self.data().server().any_changed()
            || self.data().env().any_changed()
    }

    /// Remember the current window geometry (updated every frame from the
    /// viewport). Position is only overwritten when the platform reports it.
    pub fn set_window_geometry(&mut self, width: f32, height: f32, pos: Option<(f32, f32)>) {
        self.window.width = width;
        self.window.height = height;
        if let Some((x, y)) = pos {
            self.window.x = Some(x);
            self.window.y = Some(y);
        }
    }

    /// Serialize the current tree, window, theme and servers to `settings.json`.
    /// On success clears the structural-dirty flag. Does not log.
    fn write_config(&mut self) -> std::io::Result<()> {
        let mut config = FrapiConfig::from_tree(
            self.data().client().tree(),
            self.window.clone(),
            self.selected_theme,
            self.selected_locale,
        );
        let (http, ws) = self.data().server().export();
        config.servers = PersistedServers { http, ws };
        config.env = self.data().env().export();
        persistence::save(&config)?;
        self.is_dirty = false;
        Ok(())
    }

    /// Commit every client, server and environment draft, then persist. This is
    /// what "save everything" means — the raw [`save_to_file`](Self::save_to_file)
    /// only writes already-committed state, so callers with open drafts (the
    /// Save-all action, the unsaved-changes dialog) must go through here or the
    /// edits are silently dropped.
    pub fn save_all(&mut self) {
        self.data_mut().client_mut().tree_mut().commit_all();
        self.data_mut().server_mut().commit_all();
        self.data_mut().env_mut().commit_all();
        self.save_to_file();
    }

    /// Persist the whole tree and window size to `settings.json` (logs result).
    pub fn save_to_file(&mut self) {
        match self.write_config() {
            Ok(_) => {
                self.log.push((
                    DebugLevel::Success,
                    DebugMessage::new("Saved to settings.json"),
                ));
            }
            Err(err) => {
                self.log.push((
                    DebugLevel::Error,
                    DebugMessage::new(format!("Save failed: {err}").as_str()),
                ));
            }
        }
    }

    // --- Export / import (Settings › Options) ---------------------------------

    /// Reveal the folder holding `settings.json` in the OS file manager.
    pub fn open_config_dir(&mut self) {
        let dir = persistence::config_dir();
        if let Err(err) = persistence::open_in_file_manager(&dir) {
            self.log.push((
                DebugLevel::Error,
                DebugMessage::new(format!("Could not open config folder: {err}").as_str()),
            ));
        }
    }

    /// Write the client tree to `path` as `{ "clients": [...] }`.
    pub fn export_clients_file(&mut self, path: std::path::PathBuf) {
        let clients = persistence::persist_tree(self.data().client().tree());
        match persistence::export_clients(&path, &clients) {
            Ok(_) => self.log.push((
                DebugLevel::Success,
                DebugMessage::new(format!("Requests exported to {}", path.display()).as_str()),
            )),
            Err(err) => self.log.push((
                DebugLevel::Error,
                DebugMessage::new(format!("Export failed: {err}").as_str()),
            )),
        }
    }

    /// Write the servers to `path` as `{ "servers": { http, ws } }`.
    pub fn export_servers_file(&mut self, path: std::path::PathBuf) {
        let (http, ws) = self.data().server().export();
        let servers = PersistedServers { http, ws };
        match persistence::export_servers(&path, &servers) {
            Ok(_) => self.log.push((
                DebugLevel::Success,
                DebugMessage::new(format!("Servers exported to {}", path.display()).as_str()),
            )),
            Err(err) => self.log.push((
                DebugLevel::Error,
                DebugMessage::new(format!("Export failed: {err}").as_str()),
            )),
        }
    }

    /// Parse a client-export file and open the merge-strategy dialog.
    pub fn begin_import_clients(&mut self, path: std::path::PathBuf) {
        match persistence::import_clients(&path) {
            Ok(clients) => self.import = Some(ImportTarget::Clients(clients)),
            Err(err) => self.log.push((
                DebugLevel::Error,
                DebugMessage::new(format!("Import failed: {err}").as_str()),
            )),
        }
    }

    /// Import a Postman collection into a **new** top-level folder named
    /// `Postman Import - <date>`, added straight to the tree. Unlike the
    /// app-native import there is no merge-strategy prompt: the imported items go
    /// into their own folder and never touch existing entities.
    pub fn import_postman_collection(&mut self, path: std::path::PathBuf) {
        let children = match postman::import_collection(&path) {
            Ok(children) => children,
            Err(err) => {
                self.log.push((
                    DebugLevel::Error,
                    DebugMessage::new(format!("Postman import failed: {err}").as_str()),
                ));
                return;
            }
        };

        let name = format!(
            "Postman Import - {}",
            chrono::Local::now().format("%Y-%m-%d")
        );
        let folder = PersistedEntity::Folder {
            data: FolderEntityData::new(&name, ""),
            children,
        };

        // Append the folder at the root and select it (its nodes are left
        // `changed`, so the import is picked up by the next save).
        let root = *self.data().client().tree().root();
        let new_id =
            persistence::instantiate_entity(self.data_mut().client_mut().tree_mut(), root, &folder);
        self.data_mut().client_mut().select_entity(new_id);
        self.mark_dirty();
        self.log.push((
            DebugLevel::Success,
            DebugMessage::new("Postman collection imported"),
        ));
    }

    /// Parse a server-export file and open the merge-strategy dialog.
    pub fn begin_import_servers(&mut self, path: std::path::PathBuf) {
        match persistence::import_servers(&path) {
            Ok(servers) => self.import = Some(ImportTarget::Servers(servers)),
            Err(err) => self.log.push((
                DebugLevel::Error,
                DebugMessage::new(format!("Import failed: {err}").as_str()),
            )),
        }
    }

    /// Whether an import is waiting for the user to pick a merge strategy.
    pub fn import_pending(&self) -> Option<&ImportTarget> {
        self.import.as_ref()
    }

    /// Discard the pending import without applying it.
    pub fn cancel_import(&mut self) {
        self.import = None;
    }

    /// Apply the pending import using `strategy`, then clear it.
    pub fn apply_import(&mut self, strategy: ImportStrategy) {
        let Some(target) = self.import.take() else {
            return;
        };
        match target {
            ImportTarget::Clients(imported) => {
                let mut current = persistence::persist_tree(self.data().client().tree());
                persistence::merge_clients(&mut current, imported, strategy);
                let mut config = FrapiConfig::default();
                config.clients = current;
                self.data_mut()
                    .client_mut()
                    .replace_tree(config.into_tree());
                self.log
                    .push((DebugLevel::Success, DebugMessage::new("Requests imported")));
            }
            ImportTarget::Servers(imported) => {
                let (mut http, mut ws) = self.data().server().export();
                persistence::merge_servers(&mut http, imported.http, strategy);
                persistence::merge_servers(&mut ws, imported.ws, strategy);
                *self.data_mut().server_mut() = ServerState::from_persisted(http, ws);
                self.log
                    .push((DebugLevel::Success, DebugMessage::new("Servers imported")));
            }
        }
        self.mark_dirty();
    }

    /// Persist only the window size, keeping the on-disk tree untouched.
    /// Used when the user closes with "Don't save".
    pub fn save_window_only(&mut self) {
        let mut config = persistence::load();
        config.window = self.window.clone();
        config.theme = self.selected_theme;
        let _ = persistence::save(&config);
    }

    /// Whether the unsaved-changes prompt is currently shown.
    pub fn is_close_dialog_open(&self) -> bool {
        self.close_dialog_open
    }

    /// Show the unsaved-changes prompt.
    pub fn open_close_dialog(&mut self) {
        self.close_dialog_open = true;
    }

    /// Dismiss the unsaved-changes prompt without closing.
    pub fn cancel_close_dialog(&mut self) {
        self.close_dialog_open = false;
    }

    /// Whether the About dialog is currently shown.
    pub fn is_about_open(&self) -> bool {
        self.about_open
    }

    /// Open the About dialog.
    pub fn open_about(&mut self) {
        self.about_open = true;
    }

    /// Dismiss the About dialog.
    pub fn close_about(&mut self) {
        self.about_open = false;
    }

    /// Whether the user already confirmed closing (so the next OS close request
    /// should pass through).
    pub fn is_close_confirmed(&self) -> bool {
        self.close_confirmed
    }

    /// User accepted closing: hide the dialog and allow the next close request.
    pub fn confirm_close(&mut self) {
        self.close_dialog_open = false;
        self.close_confirmed = true;
    }

    /// All log entries, oldest first.
    pub fn log(&self) -> &Vec<(DebugLevel, DebugMessage)> {
        &self.log
    }

    /// Remove every log entry.
    pub fn log_clear(&mut self) {
        self.log.clear();
    }

    /// The set of log levels currently shown.
    pub fn log_filter(&self) -> &HashSet<DebugLevel> {
        &self.log_filter
    }

    /// Whether `level` passes the active log filter (i.e. should be shown).
    pub fn log_if_filtered(&self, level: &DebugLevel) -> bool {
        self.log_filter.contains(level)
    }

    /// The current request-list search text.
    pub fn entity_filter(&self) -> &String {
        &self.entity_filter
    }

    /// Mutable access to the request-list search text (bound to the search box).
    pub fn entity_filter_mut(&mut self) -> &mut String {
        &mut self.entity_filter
    }

    /// Drain and apply every queued [`FrapiAction`] in order. Called once per
    /// frame after drawing, so all state mutation happens outside the draw pass.
    ///
    /// # Arguments
    /// * `ctx` - the egui context, needed by actions that touch UI memory
    ///   (e.g. auto-expanding a folder or starting a worker).
    pub fn process_actions(&mut self, ctx: &Context) {
        while !self.actions.is_empty() {
            let action = self.actions.remove(0);

            let selected_ws_message_idx =
                *self.data().client().get_selected_entity_ws_message_idx();

            match action {
                FrapiAction::Select(node_id) => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut().client_mut().select_entity(node_id);
                    }
                    FrapiPages::Server | FrapiPages::Settings | FrapiPages::Environment => {}
                },
                FrapiAction::Move {
                    id,
                    new_parent,
                    before,
                } => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut()
                            .client_mut()
                            .tree_mut()
                            .move_node(id, new_parent, before);
                        // Reveal the destination folder.
                        if new_parent != *self.data().client().tree().root() {
                            expand_folder(ctx, new_parent);
                        }
                        // Persist the new order right away; the move doesn't mark
                        // the item as changed, so this leaves no pending edit.
                        let _ = self.write_config();
                    }
                    FrapiPages::Server | FrapiPages::Settings | FrapiPages::Environment => {}
                },
                FrapiAction::Delete(node_id) => match self.selected_page {
                    FrapiPages::Client => {
                        let selected = *self.data().client().selected_entity_key();
                        self.data_mut().client_mut().tree_mut().remove_node(node_id);
                        // Clear the selection if the removed subtree contained it.
                        if let Some(selected_id) = selected
                            && self.data().client().tree().get_node(selected_id).is_none()
                        {
                            self.data_mut().client_mut().unselect_entity();
                        }
                        self.mark_dirty();
                    }
                    FrapiPages::Server | FrapiPages::Settings | FrapiPages::Environment => {}
                },
                FrapiAction::Unselect => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut().client_mut().unselect_entity();
                    }
                    FrapiPages::Server | FrapiPages::Settings | FrapiPages::Environment => {}
                },
                // Save only the currently open entity, and only if it has
                // changes. Other entities keep their uncommitted drafts (their
                // originals are written unchanged), so their "unsaved" dots stay.
                FrapiAction::SaveSelected => match self.selected_page {
                    FrapiPages::Client => {
                        if let Some((_, entity)) =
                            self.data_mut().client_mut().get_selected_entity_mut()
                            && entity.is_changed()
                        {
                            entity.commit();
                            entity.as_unchanged();
                            self.save_to_file();
                        }
                    }
                    FrapiPages::Server => {
                        if let Some(entity) = self.data_mut().server_mut().get_selected_mut()
                            && entity.is_changed()
                        {
                            entity.commit();
                            entity.as_unchanged();
                            self.save_to_file();
                        }
                    }
                    FrapiPages::Environment => {
                        if let Some(container) = self.data_mut().env_mut().get_selected_mut()
                            && container.is_changed()
                        {
                            container.commit();
                            container.as_unchanged();
                            self.save_to_file();
                        }
                    }
                    FrapiPages::Settings => {}
                },
                // Switch the UI language: update the global registry so the
                // next frame renders in the new language, and persist the choice.
                FrapiAction::SetLocale(locale) => {
                    self.selected_locale = locale;
                    crate::i18n::set_locale(locale);
                    self.save_to_file();
                }
                // Save everything: commit all client, server and environment
                // drafts, clear their changed flags, then persist.
                FrapiAction::SaveAll => {
                    self.save_all();
                }
                FrapiAction::CancelSelected => match self.selected_page {
                    FrapiPages::Client => {
                        self.data_mut().cancel_client_selected_changes();
                    }
                    FrapiPages::Server => {
                        self.data_mut().cancel_server_selected_changes();
                    }
                    FrapiPages::Environment => {
                        self.data_mut().cancel_env_selected_changes();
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
                        self.mark_dirty();
                    }
                    FrapiPages::Server | FrapiPages::Settings | FrapiPages::Environment => {}
                },
                FrapiAction::DeleteRequestHeader(id) => {
                    if let Some((_entity_key, entity)) =
                        self.data_mut().client_mut().get_selected_entity_mut()
                    {
                        match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                if let Some(request_entity) = editable_entity.draft_mut() {
                                    request_entity.headers.remove(id);
                                    entity.as_changed();
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                if let Some(request_entity) = editable_entity.draft_mut() {
                                    request_entity.headers.remove(id);
                                    entity.as_changed();
                                }
                            }
                            _ => {}
                        }
                    }
                }
                FrapiAction::AddRequestHeader => {
                    if let Some((_entity_key, entity)) =
                        self.data_mut().client_mut().get_selected_entity_mut()
                    {
                        match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                if let Some(request_entity) = editable_entity.draft_mut() {
                                    request_entity.headers.push((
                                        true,
                                        request_entity.headers_new_line.0.clone(),
                                        request_entity.headers_new_line.1.clone(),
                                    ));
                                    request_entity.headers_new_line.0.clear();
                                    request_entity.headers_new_line.1.clear();
                                    entity.as_changed();
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                if let Some(request_entity) = editable_entity.draft_mut() {
                                    request_entity.headers.push((
                                        true,
                                        request_entity.headers_new_line.0.clone(),
                                        request_entity.headers_new_line.1.clone(),
                                    ));
                                    request_entity.headers_new_line.0.clear();
                                    request_entity.headers_new_line.1.clear();
                                    entity.as_changed();
                                }
                            }
                            _ => {}
                        }
                    }
                }
                FrapiAction::SwitchRequestSettingsBody(selected_request_entity_settings_body) => {
                    self.data_mut()
                        .client_mut()
                        .select_entity_settings_body(selected_request_entity_settings_body);
                }
                FrapiAction::SelectedFormatBody(selected_request_entity_settings_body) => {
                    let selected = self.data_mut().client_mut().get_selected_entity_mut();
                    if let Some((_, entity)) = selected {
                        match &mut entity.kind {
                            client::EntityKind::Request(editable_entity) => {
                                match selected_request_entity_settings_body {
                                    client::SelectedRequestEntitySettingsBody::Json => {
                                        if let Some(entity) = editable_entity.draft_mut() {
                                            let formatted_string: Result<Value, serde_json::Error> =
                                                serde_json::from_str(&entity.body.json);

                                            match formatted_string {
                                                Ok(val) => {
                                                    entity.body.json =
                                                        match serde_json::to_string_pretty(&val) {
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
                                    }
                                    client::SelectedRequestEntitySettingsBody::Xml => {
                                        if let Some(entity) = editable_entity.draft_mut() {
                                            match format::format_xml(&entity.body.xml) {
                                                Ok(formatted) => entity.body.xml = formatted,
                                                Err(err) => {
                                                    self.action_throw_debug(
                                                        DebugLevel::Error,
                                                        DebugMessage::new(format!("Cant format request xml body. Error: {err}").as_str()),
                                                    );
                                                    return;
                                                }
                                            }
                                        }
                                    }
                                    client::SelectedRequestEntitySettingsBody::Raw => {}
                                    client::SelectedRequestEntitySettingsBody::FormData => {}
                                    client::SelectedRequestEntitySettingsBody::Html => {
                                        if let Some(entity) = editable_entity.draft_mut() {
                                            match format::format_html(&entity.body.html) {
                                                Ok(formatted) => entity.body.html = formatted,
                                                Err(err) => {
                                                    self.action_throw_debug(
                                                        DebugLevel::Error,
                                                        DebugMessage::new(format!("Cant format request html body. Error: {err}").as_str()),
                                                    );
                                                    return;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            client::EntityKind::Websocket(editable_entity) => {
                                match selected_request_entity_settings_body {
                                    client::SelectedRequestEntitySettingsBody::Json => {
                                        if let Some(entity) = editable_entity.draft_mut() {
                                            let formatted_string: Result<Value, serde_json::Error> =
                                                serde_json::from_str(
                                                    entity.messages[selected_ws_message_idx].data(),
                                                );

                                            match formatted_string {
                                                Ok(val) => {
                                                    *entity.messages[selected_ws_message_idx]
                                                        .data_mut() =
                                                        match serde_json::to_string_pretty(&val) {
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
                                    }
                                    client::SelectedRequestEntitySettingsBody::Xml => {
                                        // Not XML formatters for WS
                                        if editable_entity.draft_mut().is_some() {}
                                    }
                                    client::SelectedRequestEntitySettingsBody::Raw => {}
                                    client::SelectedRequestEntitySettingsBody::FormData => {}
                                    client::SelectedRequestEntitySettingsBody::Html => {}
                                }
                            }
                            client::EntityKind::Folder(_editable_entity) => {}
                        }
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
                    // Resolve the environment lookup before taking the mutable
                    // entity borrow (both live under `data`).
                    let env = self.data().env().lookup_map();

                    match self.selected_page {
                        FrapiPages::Client => {
                            if let Some((_, entity)) =
                                self.data_mut().client_mut().get_selected_entity_mut()
                            {
                                match &entity.kind {
                                    client::EntityKind::Request(_) => match selected_body {
                                        client::SelectedRequestEntitySettingsBody::Json => {
                                            entity.send_as_json(ctx, &env)
                                        }
                                        client::SelectedRequestEntitySettingsBody::Xml => {
                                            entity.send_as_xml(ctx, &env)
                                        }
                                        client::SelectedRequestEntitySettingsBody::Raw => {
                                            entity.send_as_raw(ctx, &env)
                                        }
                                        client::SelectedRequestEntitySettingsBody::FormData => {
                                            entity.send_as_form_data(ctx, &env)
                                        }
                                        client::SelectedRequestEntitySettingsBody::Html => {
                                            entity.send_as_xml(ctx, &env)
                                        }
                                    },
                                    client::EntityKind::Websocket(_) => {
                                        entity.connect_websocket(ctx, &env);
                                    }
                                    client::EntityKind::Folder(_) => {}
                                }
                            }
                        }
                        _ => {}
                    }
                }
                FrapiAction::StopSelectedClient => match self.selected_page {
                    FrapiPages::Client => {
                        if let Some((_, entity)) =
                            self.data_mut().client_mut().get_selected_entity_mut()
                        {
                            entity.stop()
                        }
                    }
                    _ => {}
                },
                FrapiAction::AddClientRequest => {
                    let parent_id = match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => *val,
                                    None => *self.data().client().tree().root(),
                                }
                            }
                        }
                        None => *self.data().client().tree().root(),
                    };
                    let new_entity = Entity::request(RequestEntityData::new(), Some(parent_id));

                    let new_node_id = self
                        .data_mut()
                        .client_mut()
                        .tree_mut()
                        .push_node(new_entity, parent_id);

                    self.data_mut().client_mut().select_entity(new_node_id);

                    // Expand the target folder so the new item is visible.
                    if parent_id != *self.data().client().tree().root() {
                        expand_folder(ctx, parent_id);
                    }
                }
                FrapiAction::AddClientFolder => {
                    let parent_id = match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => *val,
                                    None => *self.data().client().tree().root(),
                                }
                            }
                        }
                        None => *self.data().client().tree().root(),
                    };
                    let new_entity = Entity::folder(FolderEntityData::default(), Some(parent_id));

                    let new_node_id = self
                        .data_mut()
                        .client_mut()
                        .tree_mut()
                        .push_node(new_entity, parent_id);

                    self.data_mut().client_mut().select_entity(new_node_id);

                    // Expand the target folder so the new item is visible.
                    if parent_id != *self.data().client().tree().root() {
                        expand_folder(ctx, parent_id);
                    }
                }
                FrapiAction::AddClientWebsocket => {
                    let parent_id = match self.data_mut().client_mut().get_selected_entity() {
                        Some((selected_entity_id, selected_entity)) => {
                            if selected_entity.kind.is_folder() {
                                selected_entity_id
                            } else {
                                match selected_entity.parent() {
                                    Some(val) => *val,
                                    None => *self.data().client().tree().root(),
                                }
                            }
                        }
                        None => *self.data().client().tree().root(),
                    };
                    let new_entity =
                        Entity::websocket(WebsocketEntityData::default(), Some(parent_id));

                    let new_node_id = self
                        .data_mut()
                        .client_mut()
                        .tree_mut()
                        .push_node(new_entity, parent_id);

                    self.data_mut().client_mut().select_entity(new_node_id);

                    // Expand the target folder so the new item is visible.
                    if parent_id != *self.data().client().tree().root() {
                        expand_folder(ctx, parent_id);
                    }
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
                                self.log_filter.remove(requested_level);
                            } else {
                                self.log_filter.insert(requested_level.clone());
                            }
                        }
                    }
                }
                FrapiAction::ClearLogs => self.log_clear(),
                FrapiAction::ToggleRightPanel => match self.selected_page {
                    // Client and Server share the (global) log panel toggle.
                    FrapiPages::Client | FrapiPages::Server => {
                        self.data_mut().client_mut().toggle_right_panel()
                    }
                    FrapiPages::Settings | FrapiPages::Environment => {}
                },
                FrapiAction::AddRequestFormBodyRow => {
                    let mut selected = self.data_mut().client_mut().get_selected_entity_mut();

                    if let Some((_, entity)) = &mut selected {
                        if let client::EntityKind::Request(editable_entity) = &mut entity.kind
                            && let Some(editable) = &mut editable_entity.draft_mut()
                        {
                            editable.body.form_data.push((
                                editable.body.form_data_new_value.0.clone(),
                                editable.body.form_data_new_value.1.clone(),
                            ));
                            editable.body.form_data_new_value = ("".into(), "".into());
                        }
                    }
                    self.mark_dirty();
                }
                FrapiAction::DeleteRequestFormBodyRow(id) => {
                    let mut selected = self.data_mut().client_mut().get_selected_entity_mut();

                    if let Some((_, entity)) = &mut selected {
                        if let client::EntityKind::Request(editable_entity) = &mut entity.kind
                            && let Some(editable) = &mut editable_entity.draft_mut()
                        {
                            editable.body.form_data.remove(id);
                        }
                    }
                    self.mark_dirty();
                }
                FrapiAction::SelectWSMessage(idx) => {
                    self.data_mut()
                        .client_mut()
                        .select_entity_ws_message_idx(idx);
                }
                FrapiAction::AddWSMessage => {
                    let mut new_idx = 0;
                    if let Some((_, entity)) =
                        self.data_mut().client_mut().get_selected_entity_mut()
                        && let client::EntityKind::Websocket(editable_entity) = &mut entity.kind
                        && let Some(editable) = editable_entity.draft_mut()
                    {
                        editable
                            .messages
                            .push(WebsocketMessage::new("New message".into(), "".into()));
                        new_idx = editable.messages.len().saturating_sub(1);
                        entity.as_changed();
                    }
                    // Focus the freshly added message.
                    self.data_mut()
                        .client_mut()
                        .select_entity_ws_message_idx(new_idx);
                    self.mark_dirty();
                }
                FrapiAction::DeleteWSMessage(idx) => {
                    let mut selected = self.data_mut().client_mut().get_selected_entity_mut();

                    if let Some((_, entity)) = &mut selected {
                        if let client::EntityKind::Websocket(editable_entity) = &mut entity.kind
                            && let Some(editable) = &mut editable_entity.draft_mut()
                        {
                            editable.messages.remove(idx);

                            // Setting selected on deleted prev item
                            let new_selected =
                                (idx as i32 - 1).clamp(0, editable.messages.len() as i32);
                            self.data_mut()
                                .client_mut()
                                .select_entity_ws_message_idx(new_selected as usize);
                        }
                    }
                    self.mark_dirty();
                }
                FrapiAction::CopyClientEntity(id) => {
                    if let Some(snapshot) =
                        persistence::snapshot_entity(self.data().client().tree(), id)
                    {
                        self.clipboard = Some(Clipboard::ClientEntity(snapshot));
                    }
                }
                FrapiAction::DuplicateClientEntity(id) => {
                    if let Some(mut snapshot) =
                        persistence::snapshot_entity(self.data().client().tree(), id)
                    {
                        persistence::refresh_ids(&mut snapshot);
                        self.paste_client_subtree(snapshot, id, false, ctx);
                    }
                }
                FrapiAction::PasteClientEntity(anchor) => {
                    if let Some(Clipboard::ClientEntity(snapshot)) = &self.clipboard {
                        let mut snapshot = snapshot.clone();
                        persistence::refresh_ids(&mut snapshot);
                        self.paste_client_subtree(snapshot, anchor, true, ctx);
                    }
                }
                FrapiAction::SendSelectedWebsocketMessage => {
                    let selected_ws_message =
                        *self.data().client().get_selected_entity_ws_message_idx();
                    let env = self.data().env().lookup_map();

                    match self.selected_page {
                        FrapiPages::Client => {
                            if let Some((_, entity)) =
                                self.data_mut().client_mut().get_selected_entity_mut()
                            {
                                match &entity.kind {
                                    client::EntityKind::Request(_) => {}
                                    client::EntityKind::Websocket(_) => {
                                        entity.send_as_websocket(ctx, selected_ws_message, &env);
                                    }
                                    client::EntityKind::Folder(_) => {}
                                }
                            }
                        }
                        FrapiPages::Server | FrapiPages::Settings | FrapiPages::Environment => {}
                    }
                }
                FrapiAction::SelectServer(kind, id) => {
                    self.data_mut().server_mut().select(kind, id);
                }
                FrapiAction::AddServer(kind) => {
                    self.data_mut().server_mut().add_server(kind);
                    self.mark_dirty();
                }
                FrapiAction::CopyServer(kind, id) => {
                    if let Some(entity) = self.data().server().list(kind).get(id) {
                        self.clipboard = Some(Clipboard::Server(kind, entity.data().clone()));
                    }
                }
                FrapiAction::DuplicateServer(kind, id) => {
                    if let Some(data) =
                        self.data().server().list(kind).get(id).map(|e| e.data().clone())
                    {
                        self.paste_server(kind, data, Some(id));
                    }
                }
                FrapiAction::PasteServer(anchor_kind, anchor_id) => {
                    if let Some(Clipboard::Server(kind, data)) = &self.clipboard {
                        let (kind, data) = (*kind, data.clone());
                        // Insert after the anchor only when it's in the same list.
                        let anchor = (kind == anchor_kind).then_some(anchor_id);
                        self.paste_server(kind, data, anchor);
                    }
                }
                FrapiAction::DeleteServer(kind, id) => {
                    self.data_mut().server_mut().delete(kind, id);
                    self.mark_dirty();
                }
                FrapiAction::ToggleServerFilterEnabled(kind) => {
                    let filter = self.data_mut().server_mut().filter_mut(kind);
                    filter.show_enabled = !filter.show_enabled;
                }
                FrapiAction::ToggleServerFilterDisabled(kind) => {
                    let filter = self.data_mut().server_mut().filter_mut(kind);
                    filter.show_disabled = !filter.show_disabled;
                }
                FrapiAction::SwitchServerTab(tab) => {
                    self.data_mut().server_mut().select_tab(tab);
                }
                FrapiAction::ServerChanged => {
                    if let Some(entity) = self.data_mut().server_mut().get_selected_mut() {
                        entity.as_changed();
                    }
                    self.mark_dirty();
                }
                FrapiAction::StartServer => {
                    if let Some((kind, id)) = self.data().server().selected() {
                        let env = self.data().env().lookup_map();
                        match self
                            .data_mut()
                            .server_mut()
                            .start_server(kind, id, ctx, &env)
                        {
                            Ok(()) => {
                                let addr = self
                                    .data()
                                    .server()
                                    .list(kind)
                                    .get(id)
                                    .map(|entity| entity.address())
                                    .unwrap_or_default();
                                self.log.push((
                                    DebugLevel::Success,
                                    DebugMessage::new(format!("Server started: {addr}").as_str()),
                                ));
                            }
                            Err(msg) => {
                                self.log
                                    .push((DebugLevel::Warning, DebugMessage::new(msg.as_str())));
                            }
                        }
                    }
                }
                FrapiAction::StopServer => {
                    if let Some((kind, id)) = self.data().server().selected() {
                        self.data_mut().server_mut().stop_server(kind, id);
                        self.log
                            .push((DebugLevel::Info, DebugMessage::new("Server stopped")));
                    }
                }
                FrapiAction::AddUrlGroup => {
                    self.edit_selected_server(|data| {
                        data.url_groups.push(server::rule::UrlGroup::default());
                    });
                }
                FrapiAction::DeleteUrlGroup(idx) => {
                    self.edit_selected_server(|data| {
                        if idx < data.url_groups.len() {
                            data.url_groups.remove(idx);
                        }
                    });
                }
                FrapiAction::AddCondition(group) => {
                    self.edit_selected_server(|data| {
                        if let Some(url_group) = data.url_groups.get_mut(group) {
                            url_group
                                .conditions
                                .push(server::rule::Condition::default());
                        }
                    });
                }
                FrapiAction::DeleteCondition(group, cond) => {
                    self.edit_selected_server(|data| {
                        if let Some(url_group) = data.url_groups.get_mut(group)
                            && cond < url_group.conditions.len()
                        {
                            url_group.conditions.remove(cond);
                        }
                    });
                }
                FrapiAction::AddWsCondition => {
                    self.edit_selected_server(|data| {
                        data.ws_conditions.push(server::rule::Condition::body());
                    });
                }
                FrapiAction::DeleteWsCondition(idx) => {
                    self.edit_selected_server(|data| {
                        if idx < data.ws_conditions.len() {
                            data.ws_conditions.remove(idx);
                        }
                    });
                }
                FrapiAction::AddResponseDataset => {
                    let mut new_idx = 0;
                    if let Some(entity) = self.data_mut().server_mut().get_selected_mut() {
                        entity.begin_edit();
                        if let Some(data) = entity.editable_mut().draft_mut() {
                            data.responses
                                .push(server::response::ResponseDataset::default());
                            new_idx = data.responses.len().saturating_sub(1);
                        }
                        entity.as_changed();
                    }
                    self.data_mut().server_mut().select_response_idx(new_idx);
                    self.mark_dirty();
                }
                FrapiAction::CopyResponseDataset(idx) => {
                    if let Some(dataset) = self
                        .data()
                        .server()
                        .get_selected()
                        .and_then(|e| e.data().responses.get(idx))
                        .cloned()
                    {
                        self.clipboard = Some(Clipboard::ResponseDataset(dataset));
                    }
                }
                FrapiAction::DuplicateResponseDataset(idx) => {
                    if let Some(dataset) = self
                        .data()
                        .server()
                        .get_selected()
                        .and_then(|e| e.data().responses.get(idx))
                        .cloned()
                    {
                        self.paste_dataset(dataset, Some(idx));
                    }
                }
                FrapiAction::PasteResponseDataset(anchor) => {
                    if let Some(Clipboard::ResponseDataset(dataset)) = &self.clipboard {
                        let dataset = dataset.clone();
                        self.paste_dataset(dataset, Some(anchor));
                    }
                }
                FrapiAction::DeleteResponseDataset(idx) => {
                    let mut new_sel = self.data().server().selected_response_idx();
                    if let Some(entity) = self.data_mut().server_mut().get_selected_mut() {
                        entity.begin_edit();
                        if let Some(data) = entity.editable_mut().draft_mut()
                            && idx < data.responses.len()
                        {
                            data.responses.remove(idx);
                            new_sel = new_sel.min(data.responses.len().saturating_sub(1));
                        }
                        entity.as_changed();
                    }
                    self.data_mut().server_mut().select_response_idx(new_sel);
                    self.mark_dirty();
                }
                FrapiAction::SelectResponseDataset(idx) => {
                    self.data_mut().server_mut().select_response_idx(idx);
                }
                FrapiAction::AddResponseHeader => {
                    self.edit_selected_response(|dataset| {
                        dataset.headers.push((
                            true,
                            dataset.headers_new_line.0.clone(),
                            dataset.headers_new_line.1.clone(),
                        ));
                        dataset.headers_new_line = (String::new(), String::new());
                    });
                }
                FrapiAction::DeleteResponseHeader(idx) => {
                    self.edit_selected_response(|dataset| {
                        if idx < dataset.headers.len() {
                            dataset.headers.remove(idx);
                        }
                    });
                }
                FrapiAction::SelectEnvContainer(id) => {
                    self.data_mut().env_mut().select(id);
                }
                FrapiAction::AddEnvContainer => {
                    self.data_mut().env_mut().add_container();
                    self.mark_dirty();
                }
                FrapiAction::CopyEnvContainer(id) => {
                    if let Some(container) = self.data().env().get(id) {
                        self.clipboard = Some(Clipboard::EnvContainer(container.data().clone()));
                    }
                }
                FrapiAction::DuplicateEnvContainer(id) => {
                    if let Some(data) = self.data().env().get(id).map(|c| c.data().clone()) {
                        self.paste_env_container(data, id);
                    }
                }
                FrapiAction::PasteEnvContainer(anchor) => {
                    if let Some(Clipboard::EnvContainer(data)) = &self.clipboard {
                        let data = data.clone();
                        self.paste_env_container(data, anchor);
                    }
                }
                FrapiAction::DeleteEnvContainer(id) => {
                    self.data_mut().env_mut().remove(id);
                    self.mark_dirty();
                }
                FrapiAction::EnvContainerChanged => {
                    if let Some(container) = self.data_mut().env_mut().get_selected_mut() {
                        container.as_changed();
                    }
                    self.mark_dirty();
                }
                // Commit the "new variable" row, but only when its key is
                // non-empty and not already present (keys are unique per
                // container). The key is already uppercased on input.
                FrapiAction::AddEnvVar => {
                    self.edit_selected_env(|data| {
                        let key = data.new_var.0.clone();
                        if !key.is_empty() && !data.has_key(&key) {
                            let value = data.new_var.1.clone();
                            data.vars.push((key, value));
                            data.new_var = (String::new(), String::new());
                        }
                    });
                }
                FrapiAction::DeleteEnvVar(idx) => {
                    self.edit_selected_env(|data| {
                        if idx < data.vars.len() {
                            data.vars.remove(idx);
                        }
                    });
                }
                FrapiAction::ToggleEnvVarFilterCase => {
                    self.data_mut().env_mut().toggle_var_filter_ignore_case();
                }
            }
        }
    }
}

/// The domain data behind the pages: the client entity tree and the mock
/// servers. Held by [`FrapiState`], which owns everything else (selection,
/// queued actions, logs, window geometry).
pub struct PageData {
    client: ClientState,
    server: ServerState,
    env: env::EnvState,
}

impl Default for PageData {
    fn default() -> Self {
        Self::new()
    }
}

impl PageData {
    /// Create empty client, server and environment state.
    pub fn new() -> Self {
        Self {
            client: ClientState::new(),
            server: ServerState::new(),
            env: env::EnvState::new(),
        }
    }

    /// Mutable access to the client (requests/folders/websockets) state.
    pub fn client_mut(&mut self) -> &mut ClientState {
        &mut self.client
    }

    /// Mutable access to the mock-server state.
    pub fn server_mut(&mut self) -> &mut ServerState {
        &mut self.server
    }

    /// Shared access to the client (requests/folders/websockets) state.
    pub fn client(&self) -> &ClientState {
        &self.client
    }

    /// Shared access to the mock-server state.
    pub fn server(&self) -> &ServerState {
        &self.server
    }

    /// Mutable access to the environment-variable state.
    pub fn env_mut(&mut self) -> &mut env::EnvState {
        &mut self.env
    }

    /// Shared access to the environment-variable state.
    pub fn env(&self) -> &env::EnvState {
        &self.env
    }

    /// Drop the selected client entity's uncommitted draft, reverting it to the
    /// last saved data. No-op when nothing is selected.
    pub fn cancel_client_selected_changes(&mut self) {
        if let Some((_, entity)) = &mut self.client_mut().get_selected_entity_mut() {
            entity.kind.cancel();
            entity.as_unchanged();
        }
    }

    /// Drop the selected server's uncommitted draft, reverting it to the last
    /// saved data. No-op when nothing is selected.
    pub fn cancel_server_selected_changes(&mut self) {
        if let Some(entity) = self.server_mut().get_selected_mut() {
            entity.cancel();
            entity.as_unchanged();
        }
    }

    /// Drop the selected environment container's uncommitted draft, reverting it
    /// to the last saved data. No-op when nothing is selected.
    pub fn cancel_env_selected_changes(&mut self) {
        if let Some(container) = self.env_mut().get_selected_mut() {
            container.cancel();
            container.as_unchanged();
        }
    }
}
