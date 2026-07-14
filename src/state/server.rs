use crate::state::client::NodeId;

pub struct ServerState {
    selected_entity_key: Option<NodeId>,
}

impl Default for ServerState {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerState {
    pub fn new() -> Self {
        Self {
            selected_entity_key: None,
        }
    }

    pub fn get_selected_entity(&self) -> Option<(NodeId, ())> {
        None
    }
}
