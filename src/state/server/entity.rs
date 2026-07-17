//! A single mock server: its editable configuration plus the runtime state
//! (running flag, connected clients) that is deliberately not persisted.

use std::fmt::Display;

use serde::{Deserialize, Serialize};

use crate::state::{
    client::EditableEntity,
    server::{
        response::ResponseDataset,
        rule::{Condition, UrlGroup},
    },
};

/// Which of the two server kinds an entity belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ServerKind {
    Http,
    Websocket,
}

impl ServerKind {
    /// URL scheme used when displaying the server address.
    pub fn scheme(&self) -> &'static str {
        match self {
            ServerKind::Http => "http",
            ServerKind::Websocket => "ws",
        }
    }
}

/// Interface the server binds to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BindMode {
    /// Loopback only, `127.0.0.1`.
    #[default]
    Localhost,
    /// All interfaces, `0.0.0.0`.
    Public,
}

impl BindMode {
    /// The address to bind the listener to.
    pub fn host(&self) -> &'static str {
        match self {
            BindMode::Localhost => "127.0.0.1",
            BindMode::Public => "0.0.0.0",
        }
    }
}

impl Display for BindMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BindMode::Localhost => write!(f, "Localhost"),
            BindMode::Public => write!(f, "Public"),
        }
    }
}

/// User-editable configuration of a mock server.
///
/// HTTP servers use `url_groups` (each URL path carries its own conditions and
/// fallback). WebSocket servers can't route by URL, so they use a flat list of
/// body-only `ws_conditions` plus a single `ws_backup`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerData {
    /// Stable unique identifier, persisted; used to match on import/merge.
    pub id: String,
    /// Display name in the server list.
    pub name: String,
    /// Port to listen on.
    pub port: u16,
    /// Which interface to bind.
    pub bind: BindMode,
    /// HTTP routes, matched by method + uri.
    pub url_groups: Vec<UrlGroup>,
    /// Global HTTP fallback used when no URL route matches at all.
    pub http_backup: Condition,
    /// WebSocket body conditions, tried in order.
    pub ws_conditions: Vec<Condition>,
    /// WebSocket fallback used when no condition matches.
    pub ws_backup: Condition,
    /// The datasets rules can return, looked up by name.
    pub responses: Vec<ResponseDataset>,
}

impl ServerData {
    /// Create server config with a fresh id, bound to localhost and with no
    /// rules or responses yet.
    pub fn new(name: &str, port: u16) -> Self {
        Self {
            id: crate::state::new_id(),
            name: name.into(),
            port,
            bind: BindMode::Localhost,
            url_groups: Vec::new(),
            http_backup: Condition::backup(),
            ws_conditions: Vec::new(),
            ws_backup: Condition::backup(),
            responses: Vec::new(),
        }
    }
}

impl Default for ServerData {
    fn default() -> Self {
        Self::new("New server", 8080)
    }
}

/// A mock server: its editable data plus runtime state.
///
/// Runtime fields mirror what the worker reports and are never persisted — a
/// reloaded server always starts stopped with no clients. Unlike client
/// entities, a new server starts `is_changed: false`.
#[derive(Clone, Debug)]
pub struct ServerEntity {
    /// HTTP or WebSocket; fixed at creation.
    pub kind: ServerKind,
    data: EditableEntity<ServerData>,
    /// Has unsaved changes.
    is_changed: bool,
    /// Runtime: whether the worker is currently listening.
    running: bool,
    /// Runtime: connected websocket clients (address:port). Empty for HTTP.
    connected_clients: Vec<String>,
}

impl ServerEntity {
    /// Wrap `data` as a stopped, unmodified server of `kind`.
    pub fn new(kind: ServerKind, data: ServerData) -> Self {
        Self {
            kind,
            data: EditableEntity::new(data),
            is_changed: false,
            running: false,
            connected_clients: Vec::new(),
        }
    }

    /// Currently displayed data (draft while editing, otherwise the committed
    /// original).
    pub fn data(&self) -> &ServerData {
        self.data.current()
    }

    /// The underlying editable, for reaching the saved `original` (what gets
    /// persisted) rather than the draft.
    pub fn editable(&self) -> &EditableEntity<ServerData> {
        &self.data
    }

    /// The underlying editable, for mutating the draft.
    pub fn editable_mut(&mut self) -> &mut EditableEntity<ServerData> {
        &mut self.data
    }

    /// Start editing: clone the saved config into a draft if there isn't one.
    pub fn begin_edit(&mut self) {
        self.data.begin_edit();
    }

    /// Promote the draft to the saved config. Does not clear the changed flag —
    /// see [`as_unchanged`](Self::as_unchanged).
    pub fn commit(&mut self) {
        self.data.commit();
    }

    /// Discard the draft, reverting to the saved config.
    pub fn cancel(&mut self) {
        self.data.cancel();
    }

    /// Whether this server has unsaved changes.
    pub fn is_changed(&self) -> bool {
        self.is_changed
    }

    /// Mark as having unsaved changes.
    pub fn as_changed(&mut self) {
        self.is_changed = true;
    }

    /// Mark as saved.
    pub fn as_unchanged(&mut self) {
        self.is_changed = false;
    }

    /// Whether the worker is listening. Runtime only — never persisted.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Record whether the worker is listening. Called when a start/stop
    /// succeeds, not to request one.
    pub fn set_running(&mut self, running: bool) {
        self.running = running;
    }

    /// Connected websocket clients (`address:port`). Always empty for HTTP.
    pub fn connected_clients(&self) -> &Vec<String> {
        &self.connected_clients
    }

    /// Record a newly connected client.
    pub fn push_client(&mut self, addr: String) {
        self.connected_clients.push(addr);
    }

    /// Drop a disconnected client. No-op if `addr` isn't listed.
    pub fn remove_client(&mut self, addr: &str) {
        self.connected_clients.retain(|client| client != addr);
    }

    /// Forget every client (used when the server stops).
    pub fn clear_clients(&mut self) {
        self.connected_clients.clear();
    }

    /// Full display address, e.g. `http://127.0.0.1:8080`.
    pub fn address(&self) -> String {
        let data = self.data();
        format!(
            "{}://{}:{}",
            self.kind.scheme(),
            data.bind.host(),
            data.port
        )
    }

    /// Number of rules shown on the card: URL groups for HTTP, conditions for WS.
    pub fn rules_count(&self) -> usize {
        match self.kind {
            ServerKind::Http => self.data().url_groups.len(),
            ServerKind::Websocket => self.data().ws_conditions.len(),
        }
    }
}
