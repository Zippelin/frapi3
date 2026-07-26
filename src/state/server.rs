//! Mock-server state: two lists of servers (HTTP and WebSocket), the selection
//! and list filters, and the workers of whichever servers are running.
//!
//! Servers are addressed by `(kind, id)` throughout: each list has its own
//! slotmap, so an id alone is ambiguous.

use std::collections::HashMap;

use egui::Context;

use crate::state::server::{
    entity::{ServerData, ServerEntity, ServerKind},
    list::{ServerId, ServerList},
    worker::{ServerEvent, ServerWorker},
};

pub mod entity;
pub mod list;
pub mod response;
pub mod rule;
pub mod worker;

/// Which detail tab is shown for the selected server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ServerTab {
    #[default]
    Rules,
    Responses,
}

/// Search + on/off filtering applied to one server list.
#[derive(Clone, Debug)]
pub struct ListFilter {
    /// Case-insensitive needle matched against name and address.
    pub search: String,
    /// Show running servers.
    pub show_enabled: bool,
    /// Show stopped servers.
    pub show_disabled: bool,
}

impl Default for ListFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            show_enabled: true,
            show_disabled: true,
        }
    }
}

impl ListFilter {
    /// Whether an entity passes the current search + on/off filter.
    pub fn accepts(&self, entity: &ServerEntity) -> bool {
        let by_state = (entity.is_running() && self.show_enabled)
            || (!entity.is_running() && self.show_disabled);
        if !by_state {
            return false;
        }
        if self.search.is_empty() {
            return true;
        }
        let needle = self.search.to_lowercase();
        let data = entity.data();
        data.name.to_lowercase().contains(&needle)
            || entity.address().to_lowercase().contains(&needle)
    }
}

/// The Server page's state: both server lists, what's selected, the per-list
/// filters, and the live workers.
pub struct ServerState {
    http: ServerList,
    ws: ServerList,
    /// Currently open server, or `None`.
    selected: Option<(ServerKind, ServerId)>,
    http_filter: ListFilter,
    ws_filter: ListFilter,
    /// Active details tab for the selection.
    selected_tab: ServerTab,
    /// Index into the selected server's `responses`.
    selected_response_idx: usize,
    /// Running server workers, keyed by kind + id (ids can collide across the
    /// two slotmaps, so the kind is part of the key).
    workers: HashMap<(ServerKind, ServerId), ServerWorker>,
}

impl Default for ServerState {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerState {
    /// Create empty state: no servers, nothing selected or running.
    pub fn new() -> Self {
        Self {
            http: ServerList::new(),
            ws: ServerList::new(),
            selected: None,
            http_filter: ListFilter::default(),
            ws_filter: ListFilter::default(),
            selected_tab: ServerTab::default(),
            selected_response_idx: 0,
            workers: HashMap::new(),
        }
    }

    /// Build state from persisted (committed) server data. Loaded servers start
    /// stopped and unchanged.
    pub fn from_persisted(http: Vec<ServerData>, ws: Vec<ServerData>) -> Self {
        let mut state = Self::new();
        for data in http {
            state.http.add(ServerEntity::new(ServerKind::Http, data));
        }
        for data in ws {
            state.ws.add(ServerEntity::new(ServerKind::Websocket, data));
        }
        state
    }

    /// Committed (original) data for every server, in display order, ready to
    /// persist. Runtime state (running/clients/workers) is not included.
    pub fn export(&self) -> (Vec<ServerData>, Vec<ServerData>) {
        let http = self
            .http
            .iter()
            .map(|(_, entity)| entity.editable().original().clone())
            .collect();
        let ws = self
            .ws
            .iter()
            .map(|(_, entity)| entity.editable().original().clone())
            .collect();
        (http, ws)
    }

    /// True if a running server (either kind) already listens on `port`,
    /// ignoring `except` (the server being started).
    pub fn port_in_use(&self, port: u16, except: Option<(ServerKind, ServerId)>) -> bool {
        for kind in [ServerKind::Http, ServerKind::Websocket] {
            for (id, entity) in self.list(kind).iter() {
                if Some((kind, id)) != except && entity.is_running() && entity.data().port == port {
                    return true;
                }
            }
        }
        false
    }

    /// Start the given server's worker. Returns an error (for a warning) if the
    /// port is already taken by another running server.
    ///
    /// # Arguments
    /// * `env` - environment lookup; each route's `uri` has its
    ///   `{{CONTAINER.KEY}}` placeholders expanded before the config is frozen
    ///   into the worker.
    pub fn start_server(
        &mut self,
        kind: ServerKind,
        id: ServerId,
        ctx: &Context,
        env: &HashMap<String, String>,
    ) -> Result<(), String> {
        let port = self
            .list(kind)
            .get(id)
            .map(|entity| entity.data().port)
            .ok_or_else(|| "Server not found".to_string())?;

        if self.port_in_use(port, Some((kind, id))) {
            return Err(format!(
                "Port {port} is already in use by another running server"
            ));
        }

        let (mut config, host) = {
            let entity = self
                .list(kind)
                .get(id)
                .ok_or_else(|| "Server not found".to_string())?;
            (entity.data().clone(), entity.data().bind.host().to_string())
        };
        // Substitute environment placeholders in the route URIs (server-side,
        // this is the only field that takes them).
        for group in &mut config.url_groups {
            group.uri = crate::placeholder::substitute(&group.uri, env);
        }

        let worker = match kind {
            ServerKind::Http => ServerWorker::start_http(config, &host, port, ctx.clone()),
            ServerKind::Websocket => ServerWorker::start_ws(config, &host, port, ctx.clone()),
        };
        self.workers.insert((kind, id), worker);

        if let Some(entity) = self.list_mut(kind).get_mut(id) {
            entity.set_running(true);
            entity.clear_clients();
        }
        Ok(())
    }

    /// Stop the given server's worker (if running).
    pub fn stop_server(&mut self, kind: ServerKind, id: ServerId) {
        if let Some(worker) = self.workers.remove(&(kind, id)) {
            worker.stop();
        }
        if let Some(entity) = self.list_mut(kind).get_mut(id) {
            entity.set_running(false);
            entity.clear_clients();
        }
    }

    /// Forget a server's worker, dropping its handle. Call after the worker has
    /// stopped, or when deleting the server.
    pub fn remove_worker(&mut self, kind: ServerKind, id: ServerId) {
        self.workers.remove(&(kind, id));
    }

    /// Drain all pending worker events across every running server.
    pub fn drain_worker_events(&mut self) -> Vec<(ServerKind, ServerId, ServerEvent)> {
        let mut events = vec![];
        for ((kind, id), worker) in self.workers.iter_mut() {
            while let Some(event) = worker.try_recv() {
                events.push((*kind, *id, event));
            }
        }
        events
    }

    /// The HTTP server list.
    pub fn http(&self) -> &ServerList {
        &self.http
    }

    /// The WebSocket server list.
    pub fn ws(&self) -> &ServerList {
        &self.ws
    }

    /// The list for `kind`.
    pub fn list(&self, kind: ServerKind) -> &ServerList {
        match kind {
            ServerKind::Http => &self.http,
            ServerKind::Websocket => &self.ws,
        }
    }

    /// The list for `kind`, for mutation.
    pub fn list_mut(&mut self, kind: ServerKind) -> &mut ServerList {
        match kind {
            ServerKind::Http => &mut self.http,
            ServerKind::Websocket => &mut self.ws,
        }
    }

    /// The search/on-off filter for `kind`'s list.
    pub fn filter(&self, kind: ServerKind) -> &ListFilter {
        match kind {
            ServerKind::Http => &self.http_filter,
            ServerKind::Websocket => &self.ws_filter,
        }
    }

    /// The filter for `kind`'s list, for mutation (bound to the search box and
    /// the on/off toggles).
    pub fn filter_mut(&mut self, kind: ServerKind) -> &mut ListFilter {
        match kind {
            ServerKind::Http => &mut self.http_filter,
            ServerKind::Websocket => &mut self.ws_filter,
        }
    }

    /// The open server's `(kind, id)`, if any.
    pub fn selected(&self) -> Option<(ServerKind, ServerId)> {
        self.selected
    }

    /// Open the server `(kind, id)`.
    pub fn select(&mut self, kind: ServerKind, id: ServerId) {
        self.selected = Some((kind, id));
    }

    /// Clear the selection.
    pub fn unselect(&mut self) {
        self.selected = None;
    }

    /// Delete the server `(kind, id)`: stop its worker, drop it from the list,
    /// and clear the selection if it pointed at it.
    pub fn delete(&mut self, kind: ServerKind, id: ServerId) {
        self.stop_server(kind, id);
        self.list_mut(kind).remove(id);
        if self.selected == Some((kind, id)) {
            self.selected = None;
        }
    }

    /// The open server.
    ///
    /// # Returns
    /// `None` when nothing is selected or the id is stale (e.g. just deleted).
    pub fn get_selected(&self) -> Option<&ServerEntity> {
        let (kind, id) = self.selected?;
        self.list(kind).get(id)
    }

    /// The open server, for mutation.
    ///
    /// # Returns
    /// `None` when nothing is selected or the id is stale.
    pub fn get_selected_mut(&mut self) -> Option<&mut ServerEntity> {
        let (kind, id) = self.selected?;
        self.list_mut(kind).get_mut(id)
    }

    /// The active details tab.
    pub fn selected_tab(&self) -> ServerTab {
        self.selected_tab
    }

    /// Switch the active details tab.
    pub fn select_tab(&mut self, tab: ServerTab) {
        self.selected_tab = tab;
    }

    /// Index of the response dataset being edited.
    pub fn selected_response_idx(&self) -> usize {
        self.selected_response_idx
    }

    /// Select which response dataset is being edited. Not bounds-checked here;
    /// the drawing code clamps against the current list.
    pub fn select_response_idx(&mut self, idx: usize) {
        self.selected_response_idx = idx;
    }

    /// Add a new server of `kind`, select it, and return its id.
    pub fn add_server(&mut self, kind: ServerKind) -> ServerId {
        let data = ServerData::default();
        let mut entity = ServerEntity::new(kind, data);
        entity.as_changed();
        let id = self.list_mut(kind).add(entity);
        self.select(kind, id);
        id
    }

    /// Whether any server, of either kind, has unsaved changes.
    pub fn any_changed(&self) -> bool {
        self.http.any_changed() || self.ws.any_changed()
    }

    /// Commit every server's draft (both kinds) and clear their changed flags.
    pub fn commit_all(&mut self) {
        self.http.commit_all();
        self.ws.commit_all();
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_in_use_detects_running_servers() {
        let mut state = ServerState::new();
        let id = state.add_server(ServerKind::Http); // default port 8080
        state
            .list_mut(ServerKind::Http)
            .get_mut(id)
            .unwrap()
            .set_running(true);

        assert!(state.port_in_use(8080, None));
        assert!(!state.port_in_use(9999, None));
        // Excluding the very server that owns the port frees it.
        assert!(!state.port_in_use(8080, Some((ServerKind::Http, id))));
    }

    #[test]
    fn servers_survive_export_import() {
        let mut state = ServerState::new();
        let id = state.add_server(ServerKind::Http);
        {
            let entity = state.list_mut(ServerKind::Http).get_mut(id).unwrap();
            entity.begin_edit();
            let data = entity.editable_mut().draft_mut().unwrap();
            data.name = "Persisted".into();
            data.port = 9090;
            entity.commit();
        }
        state.add_server(ServerKind::Websocket);

        let (http, ws) = state.export();
        assert_eq!(http.len(), 1);
        assert_eq!(ws.len(), 1);
        assert_eq!(http[0].name, "Persisted");
        assert_eq!(http[0].port, 9090);

        let restored = ServerState::from_persisted(http, ws);
        assert_eq!(restored.http().ids().len(), 1);
        assert_eq!(restored.ws().ids().len(), 1);
        assert!(!restored.any_changed());
    }
}
