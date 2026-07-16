use serde::{Deserialize, Serialize};

use crate::state::client::settings::WebsocketSettings;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WebsocketEntityData {
    /// Stable unique identifier, persisted; used to match on import/merge.
    pub id: String,
    pub name: String,
    pub url: String,
    pub headers: Vec<(bool, String, String)>,
    pub settings: WebsocketSettings,
    /// Temp field, not for saving
    #[serde(skip)]
    pub headers_new_line: (String, String),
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

#[derive(Clone, Debug)]
#[derive(Default, Serialize, Deserialize)]
pub struct WebsocketMessage {
    name: String,
    data: String,
}

impl WebsocketMessage {
    pub fn new(name: String, data: String) -> Self {
        Self { name, data }
    }

    pub fn name(&self) -> &String {
        &self.name
    }
    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn data(&self) -> &String {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut String {
        &mut self.data
    }
    pub fn set_data(&mut self, val: &str) {
        self.data = val.to_string()
    }
    pub fn set_name(&mut self, val: &str) {
        self.name = val.to_string()
    }
}

