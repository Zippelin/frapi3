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
    pub name: String,
    pub port: u16,
    pub bind: BindMode,
    pub url_groups: Vec<UrlGroup>,
    /// Global HTTP fallback used when no URL route matches at all.
    pub http_backup: Condition,
    pub ws_conditions: Vec<Condition>,
    pub ws_backup: Condition,
    pub responses: Vec<ResponseDataset>,
}

impl ServerData {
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

/// A mock server: its editable data plus runtime state (running flag and,
/// for websockets, currently connected clients).
#[derive(Clone, Debug)]
pub struct ServerEntity {
    pub kind: ServerKind,
    data: EditableEntity<ServerData>,
    is_changed: bool,
    /// Runtime: is the server thread currently listening. (Stage 1 stub;
    /// replaced by a real worker in a later stage.)
    running: bool,
    /// Runtime: connected websocket clients (address:port). Empty for HTTP.
    connected_clients: Vec<String>,
}

impl ServerEntity {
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

    pub fn editable(&self) -> &EditableEntity<ServerData> {
        &self.data
    }

    pub fn editable_mut(&mut self) -> &mut EditableEntity<ServerData> {
        &mut self.data
    }

    pub fn begin_edit(&mut self) {
        self.data.begin_edit();
    }

    pub fn commit(&mut self) {
        self.data.commit();
    }

    pub fn cancel(&mut self) {
        self.data.cancel();
    }

    pub fn is_changed(&self) -> bool {
        self.is_changed
    }

    pub fn as_changed(&mut self) {
        self.is_changed = true;
    }

    pub fn as_unchanged(&mut self) {
        self.is_changed = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn set_running(&mut self, running: bool) {
        self.running = running;
    }

    pub fn connected_clients(&self) -> &Vec<String> {
        &self.connected_clients
    }

    pub fn push_client(&mut self, addr: String) {
        self.connected_clients.push(addr);
    }

    pub fn remove_client(&mut self, addr: &str) {
        self.connected_clients.retain(|client| client != addr);
    }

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
