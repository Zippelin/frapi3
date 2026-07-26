//! An ordered list of mock servers of one kind (HTTP or WebSocket).

use slotmap::{DefaultKey, SlotMap};

use crate::state::server::entity::ServerEntity;

/// Stable key of a [`ServerEntity`] within one [`ServerList`]. Ids are only
/// unique per list, so callers pair them with a
/// [`ServerKind`](crate::state::server::entity::ServerKind).
pub type ServerId = DefaultKey;

/// An ordered collection of servers of one kind. Uses a slotmap for stable
/// selection keys and a parallel `order` vector for stable display order
/// (mirrors how the client tree pairs a slotmap with a children vector).
#[derive(Clone, Debug, Default)]
pub struct ServerList {
    servers: SlotMap<ServerId, ServerEntity>,
    order: Vec<ServerId>,
}

impl ServerList {
    /// Create an empty list.
    pub fn new() -> Self {
        Self {
            servers: SlotMap::new(),
            order: Vec::new(),
        }
    }

    /// Append a server to the end of the list.
    ///
    /// # Returns
    /// Its new id.
    pub fn add(&mut self, entity: ServerEntity) -> ServerId {
        let id = self.servers.insert(entity);
        self.order.push(id);
        id
    }

    /// Insert `entity` right after `anchor` in the display order (appended when
    /// the anchor is gone). Returns the new id.
    pub fn insert_after(&mut self, entity: ServerEntity, anchor: ServerId) -> ServerId {
        let id = self.servers.insert(entity);
        let pos = self
            .order
            .iter()
            .position(|existing| *existing == anchor)
            .map(|i| i + 1)
            .unwrap_or(self.order.len());
        self.order.insert(pos, id);
        id
    }

    /// Remove a server and drop it from the display order. No-op for a stale id.
    pub fn remove(&mut self, id: ServerId) {
        self.servers.remove(id);
        self.order.retain(|existing| *existing != id);
    }

    /// Look up a server. `None` if the id is stale.
    pub fn get(&self, id: ServerId) -> Option<&ServerEntity> {
        self.servers.get(id)
    }

    /// Look up a server for mutation. `None` if the id is stale.
    pub fn get_mut(&mut self, id: ServerId) -> Option<&mut ServerEntity> {
        self.servers.get_mut(id)
    }

    /// Ids in display order.
    pub fn ids(&self) -> &Vec<ServerId> {
        &self.order
    }

    /// Entities in display order, paired with their id.
    pub fn iter(&self) -> impl Iterator<Item = (ServerId, &ServerEntity)> {
        self.order
            .iter()
            .filter_map(|id| self.servers.get(*id).map(|entity| (*id, entity)))
    }

    /// Whether any server in this list has unsaved changes.
    pub fn any_changed(&self) -> bool {
        self.servers.values().any(|entity| entity.is_changed())
    }

    /// Commit every server's draft into its original and clear the changed flag.
    pub fn commit_all(&mut self) {
        for entity in self.servers.values_mut() {
            entity.commit();
            entity.as_unchanged();
        }
    }

    /// True if a running server already listens on `port` (optionally ignoring
    /// one id, e.g. the server being started).
    pub fn port_in_use(&self, port: u16, except: Option<ServerId>) -> bool {
        self.iter().any(|(id, entity)| {
            Some(id) != except && entity.is_running() && entity.data().port == port
        })
    }
}
