//! Persisted data for a WebSocket entity: the endpoint, handshake headers, and
//! the named messages the user can send over the open socket.

use serde::{Deserialize, Serialize};

use crate::state::client::settings::WebsocketSettings;

/// A WebSocket entity's saved data. Held inside an
/// [`EditableEntity`](crate::state::client::EditableEntity), so drafts of this
/// are what the details panel edits.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WebsocketEntityData {
    /// Stable unique identifier, persisted; used to match on import/merge.
    pub id: String,
    /// Display name in the entity list.
    pub name: String,
    /// Endpoint to connect to (`ws://` / `wss://`).
    pub url: String,
    /// Handshake headers as `(enabled, key, value)`.
    pub headers: Vec<(bool, String, String)>,
    /// Reconnect/timeout behavior.
    pub settings: WebsocketSettings,
    /// Draft text of the not-yet-added header row. Not persisted.
    #[serde(skip)]
    pub headers_new_line: (String, String),
    /// The named messages available to send; always at least one.
    pub messages: Vec<WebsocketMessage>,
}

impl Default for WebsocketEntityData {
    fn default() -> Self {
        Self {
            id: crate::state::new_id(),
            name: "New Websocket".into(),
            url: Default::default(),
            headers: Default::default(),
            settings: Default::default(),
            headers_new_line: Default::default(),
            messages: vec![WebsocketMessage::default()],
        }
    }
}

/// One named, reusable message payload. An empty `data` is special-cased by the
/// worker to mean "connect only" — see
/// [`Entity::connect_websocket`](crate::state::client::Entity::connect_websocket).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WebsocketMessage {
    name: String,
    data: String,
}

impl WebsocketMessage {
    /// Create a message from a name and payload.
    pub fn new(name: String, data: String) -> Self {
        Self { name, data }
    }

    /// The message's display name.
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Mutable display name (bound to the name field).
    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    /// The payload sent over the socket.
    pub fn data(&self) -> &String {
        &self.data
    }

    /// Mutable payload (bound to the message editor).
    pub fn data_mut(&mut self) -> &mut String {
        &mut self.data
    }

    /// Replace the payload.
    pub fn set_data(&mut self, val: &str) {
        self.data = val.to_string()
    }

    /// Replace the display name.
    pub fn set_name(&mut self, val: &str) {
        self.name = val.to_string()
    }
}
