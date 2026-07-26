//! Reading and writing `settings.json`, and reconciling imported files with the
//! current data.
//!
//! The on-disk shape ([`FrapiConfig`]) is deliberately separate from the runtime
//! model: only committed data is stored, and drafts, workers and runtime flags
//! are dropped. Entities carry stable ids so an import can match them.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
    i18n::SelectedLocale,
    state::{
        client::{
            Entity, EntityKind, FolderEntityData, NodeId, Tree, request::RequestEntityData,
            websocket::WebsocketEntityData,
        },
        env::EnvContainerData,
        server::entity::ServerData,
        theme::SelectedTheme,
    },
};

/// Root of the on-disk configuration file (`.frapi/settings.json`).
/// Holds the persisted window geometry, the client entity tree, and servers.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FrapiConfig {
    pub window: WindowConfig,
    /// Persisted client entity tree (requests / folders / websockets).
    pub clients: Vec<PersistedEntity>,
    pub servers: PersistedServers,
    /// Environment-variable containers (name + key/value pairs).
    pub env: Vec<EnvContainerData>,
    /// Selected UI theme, restored on the next launch.
    pub theme: SelectedTheme,
    /// Selected UI language, restored on the next launch.
    pub locale: SelectedLocale,
}

/// Persisted mock servers, split by kind (kind is implied by the list).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedServers {
    pub http: Vec<ServerData>,
    pub ws: Vec<ServerData>,
}

/// Last known window geometry, restored on the next launch.
/// Position is optional — unknown on the first run or on platforms that
/// don't report it (Android/Wayland).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub width: f32,
    pub height: f32,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1024.,
            height: 600.,
            x: None,
            y: None,
        }
    }
}

/// Serializable, nested mirror of the runtime `Tree`. Only committed
/// (`original`) data is stored — drafts and runtime state are dropped.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PersistedEntity {
    Folder {
        data: FolderEntityData,
        children: Vec<PersistedEntity>,
    },
    Request(RequestEntityData),
    Websocket(WebsocketEntityData),
}

impl PersistedEntity {
    /// The entity's stable unique id.
    pub fn id(&self) -> &str {
        match self {
            PersistedEntity::Folder { data, .. } => &data.id,
            PersistedEntity::Request(data) => &data.id,
            PersistedEntity::Websocket(data) => &data.id,
        }
    }

    fn set_id(&mut self, id: String) {
        match self {
            PersistedEntity::Folder { data, .. } => data.id = id,
            PersistedEntity::Request(data) => data.id = id,
            PersistedEntity::Websocket(data) => data.id = id,
        }
    }

    fn is_folder(&self) -> bool {
        matches!(self, PersistedEntity::Folder { .. })
    }

    /// True for a request/websocket (a leaf), false for a folder.
    pub fn is_leaf(&self) -> bool {
        !self.is_folder()
    }

    /// The entity's display name.
    pub fn name(&self) -> &str {
        match self {
            PersistedEntity::Folder { data, .. } => &data.name,
            PersistedEntity::Request(data) => &data.name,
            PersistedEntity::Websocket(data) => &data.name,
        }
    }

    /// Overwrite the entity's display name (used to add the "(copy)" marker).
    pub fn set_name(&mut self, name: String) {
        match self {
            PersistedEntity::Folder { data, .. } => data.name = name,
            PersistedEntity::Request(data) => data.name = name,
            PersistedEntity::Websocket(data) => data.name = name,
        }
    }
}

/// Snapshot one entity subtree (its committed data) for the copy/paste
/// clipboard. `None` when the id is stale.
pub fn snapshot_entity(tree: &Tree, id: NodeId) -> Option<PersistedEntity> {
    tree.get_node(id).map(|entity| persist_entity(tree, id, entity))
}

/// Give a copied subtree fresh ids, top to bottom, so a paste never collides
/// with the original on import/merge.
pub fn refresh_ids(entity: &mut PersistedEntity) {
    entity.set_id(crate::state::new_id());
    if let PersistedEntity::Folder { children, .. } = entity {
        for child in children {
            refresh_ids(child);
        }
    }
}

/// Instantiate a copied subtree under `parent` (appended), returning the new top
/// node id. Unlike [`insert_persisted`] the nodes are left in their default
/// (changed) state, since a paste isn't yet on disk.
pub fn instantiate_entity(tree: &mut Tree, parent: NodeId, entity: &PersistedEntity) -> NodeId {
    match entity {
        PersistedEntity::Folder { data, children } => {
            let node = Entity::folder(data.clone(), Some(parent));
            let id = tree.push_node(node, parent);
            for child in children {
                instantiate_entity(tree, id, child);
            }
            id
        }
        PersistedEntity::Request(data) => {
            tree.push_node(Entity::request(data.clone(), Some(parent)), parent)
        }
        PersistedEntity::Websocket(data) => {
            tree.push_node(Entity::websocket(data.clone(), Some(parent)), parent)
        }
    }
}

/// How an import is reconciled against the existing data. Matching is by `id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportStrategy {
    /// (a) Discard everything current and use the imported data as-is.
    Replace,
    /// (b) Overwrite existing entities whose id matches an imported one; add the
    /// rest. Folders are merged recursively (their duplicated children replaced).
    ReplaceDuplicates,
    /// (c) Never overwrite. Add imported entities; on an id clash give the
    /// incoming leaf a fresh id, but for two folders with the same id merge their
    /// contents into the existing folder.
    Merge,
}

/// Merge imported client entities into `current` (both the persisted, nested
/// representation) according to `strategy`.
pub fn merge_clients(
    current: &mut Vec<PersistedEntity>,
    imported: Vec<PersistedEntity>,
    strategy: ImportStrategy,
) {
    match strategy {
        ImportStrategy::Replace => *current = imported,
        ImportStrategy::ReplaceDuplicates => merge_replace_dup(current, imported),
        ImportStrategy::Merge => merge_no_replace(current, imported),
    }
}

/// Overwrite entries whose id already exists; append the rest.
fn merge_replace_dup(current: &mut Vec<PersistedEntity>, imported: Vec<PersistedEntity>) {
    for imp in imported {
        match current.iter().position(|e| e.id() == imp.id()) {
            Some(pos) if current[pos].is_folder() && imp.is_folder() => {
                if let (
                    PersistedEntity::Folder { data, children },
                    PersistedEntity::Folder {
                        data: imp_data,
                        children: imp_children,
                    },
                ) = (&mut current[pos], imp)
                {
                    *data = imp_data;
                    merge_replace_dup(children, imp_children);
                }
            }
            Some(pos) => current[pos] = imp,
            None => current.push(imp),
        }
    }
}

/// Append everything. On an id clash the incoming entry gets a fresh id so both
/// survive; clashing folders are merged rather than duplicated.
fn merge_no_replace(current: &mut Vec<PersistedEntity>, imported: Vec<PersistedEntity>) {
    for mut imp in imported {
        match current.iter().position(|e| e.id() == imp.id()) {
            Some(pos) if current[pos].is_folder() && imp.is_folder() => {
                if let (
                    PersistedEntity::Folder { children, .. },
                    PersistedEntity::Folder {
                        children: imp_children,
                        ..
                    },
                ) = (&mut current[pos], imp)
                {
                    merge_no_replace(children, imp_children);
                }
            }
            Some(_) => {
                // Leaf id clash: keep the existing one, add the incoming as new.
                imp.set_id(crate::state::new_id());
                current.push(imp);
            }
            None => current.push(imp),
        }
    }
}

/// Merge imported servers (of one kind) into `current` according to `strategy`.
pub fn merge_servers(
    current: &mut Vec<ServerData>,
    imported: Vec<ServerData>,
    strategy: ImportStrategy,
) {
    match strategy {
        ImportStrategy::Replace => *current = imported,
        ImportStrategy::ReplaceDuplicates => {
            for imp in imported {
                match current.iter().position(|s| s.id == imp.id) {
                    Some(pos) => current[pos] = imp,
                    None => current.push(imp),
                }
            }
        }
        ImportStrategy::Merge => {
            for mut imp in imported {
                if current.iter().any(|s| s.id == imp.id) {
                    imp.id = crate::state::new_id();
                }
                current.push(imp);
            }
        }
    }
}

/// On-disk shape of an exported client tree (`{ "clients": [...] }`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClientsExport {
    pub clients: Vec<PersistedEntity>,
}

/// On-disk shape of exported servers (`{ "servers": { "http": [...], "ws": [...] } }`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServersExport {
    pub servers: PersistedServers,
}

/// Snapshot the client tree into the persisted, nested representation.
pub fn persist_tree(tree: &Tree) -> Vec<PersistedEntity> {
    persist_children(tree, *tree.root())
}

/// Write the client tree to `path` as pretty JSON under a `clients` key.
pub fn export_clients(path: &std::path::Path, clients: &[PersistedEntity]) -> Result<(), String> {
    let export = ClientsExport {
        clients: clients.to_vec(),
    };
    let text = serde_json::to_string_pretty(&export).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// Read an exported client tree from `path`.
pub fn import_clients(path: &std::path::Path) -> Result<Vec<PersistedEntity>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let export: ClientsExport = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(export.clients)
}

/// Write servers to `path` as pretty JSON under a `servers` key.
pub fn export_servers(path: &std::path::Path, servers: &PersistedServers) -> Result<(), String> {
    let export = ServersExport {
        servers: servers.clone(),
    };
    let text = serde_json::to_string_pretty(&export).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// Read exported servers from `path`.
pub fn import_servers(path: &std::path::Path) -> Result<PersistedServers, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let export: ServersExport = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(export.servers)
}

impl FrapiConfig {
    /// Build a config snapshot from the current tree, window size, theme and
    /// locale. Servers and environment containers are filled in by the caller.
    pub fn from_tree(
        tree: &Tree,
        window: WindowConfig,
        theme: SelectedTheme,
        locale: SelectedLocale,
    ) -> Self {
        Self {
            window,
            clients: persist_children(tree, *tree.root()),
            servers: PersistedServers::default(),
            env: Vec::new(),
            theme,
            locale,
        }
    }

    /// Materialize a runtime `Tree` from the persisted representation.
    /// Every loaded entity is marked as unchanged (matches on-disk state).
    pub fn into_tree(&self) -> Tree {
        let mut tree = Tree::new();
        let root = *tree.root();
        for entity in &self.clients {
            insert_persisted(&mut tree, root, entity);
        }
        tree
    }
}

/// Persist `parent`'s children, depth-first, preserving order.
fn persist_children(tree: &Tree, parent: NodeId) -> Vec<PersistedEntity> {
    let mut out = vec![];
    if let Some(node) = tree.get_node(parent) {
        for child_id in node.children() {
            if let Some(child) = tree.get_node(*child_id) {
                out.push(persist_entity(tree, *child_id, child));
            }
        }
    }
    out
}

/// Persist one entity (recursing into a folder's children).
///
/// Stores the committed `original`, so unsaved drafts never reach disk.
fn persist_entity(tree: &Tree, id: NodeId, entity: &Entity) -> PersistedEntity {
    match &entity.kind {
        EntityKind::Folder(editable) => PersistedEntity::Folder {
            data: editable.original().clone(),
            children: persist_children(tree, id),
        },
        EntityKind::Request(editable) => PersistedEntity::Request(editable.original().clone()),
        EntityKind::Websocket(editable) => PersistedEntity::Websocket(editable.original().clone()),
    }
}

/// Rebuild one persisted entity (and its subtree) under `parent`, marking it
/// unchanged since it matches what is on disk.
fn insert_persisted(tree: &mut Tree, parent: NodeId, entity: &PersistedEntity) {
    match entity {
        PersistedEntity::Folder { data, children } => {
            let mut node = Entity::folder(data.clone(), Some(parent));
            node.as_unchanged();
            let id = tree.push_node(node, parent);
            for child in children {
                insert_persisted(tree, id, child);
            }
        }
        PersistedEntity::Request(data) => {
            let mut node = Entity::request(data.clone(), Some(parent));
            node.as_unchanged();
            tree.push_node(node, parent);
        }
        PersistedEntity::Websocket(data) => {
            let mut node = Entity::websocket(data.clone(), Some(parent));
            node.as_unchanged();
            tree.push_node(node, parent);
        }
    }
}

/// OS-specific base directory for application configuration.
/// Windows: `%LOCALAPPDATA%`, macOS: `~/Library/Application Support`,
/// Linux/other unix: `$XDG_CONFIG_HOME` or `~/.config`.
#[cfg(not(debug_assertions))]
fn base_config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local);
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(xdg);
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config");
        }
    }
    PathBuf::from(".")
}

/// Directory holding the FRapi config (`<base>/.frapi`).
///
/// In debug builds (i.e. running during development) the config lives in the
/// project root so it's easy to inspect and doesn't touch the OS config dir.
/// Release builds use the OS-specific config directory.
pub fn config_dir() -> PathBuf {
    #[cfg(debug_assertions)]
    {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".frapi")
    }
    #[cfg(not(debug_assertions))]
    {
        base_config_dir().join(".frapi")
    }
}

/// Full path of the settings file (`<base>/.frapi/settings.json`).
pub fn config_file() -> PathBuf {
    config_dir().join("settings.json")
}

/// Reveal `path` in the OS file manager (Finder / Explorer / the desktop's file
/// browser). Best-effort and non-blocking — the spawned process is not awaited;
/// any error is returned for the caller to log.
pub fn open_in_file_manager(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = "xdg-open";

    #[cfg(any(target_os = "windows", unix))]
    {
        std::process::Command::new(program)
            .arg(path)
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(any(target_os = "windows", unix)))]
    {
        let _ = path;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "opening a folder is not supported on this platform",
        ))
    }
}

/// Load the config from disk. If the file (or directory) does not exist,
/// a default config is created and written before being returned.
pub fn load() -> FrapiConfig {
    let path = config_file();
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => {
            let config = FrapiConfig::default();
            let _ = save(&config);
            config
        }
    }
}

/// Write the config to disk with pretty-printed JSON, creating the
/// `.frapi` directory if needed.
pub fn save(config: &FrapiConfig) -> std::io::Result<()> {
    std::fs::create_dir_all(config_dir())?;
    let text = serde_json::to_string_pretty(config)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    std::fs::write(config_file(), text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::client::{
        Entity, FolderEntityData, Tree, request::RequestEntityData, websocket::WebsocketEntityData,
    };

    #[test]
    fn tree_round_trips_through_config() {
        // Build: root -> [folder -> [request], websocket]
        let mut tree = Tree::new();
        let root = *tree.root();
        let folder = tree.push_node(
            Entity::folder(FolderEntityData::new("f", "desc"), Some(root)),
            root,
        );
        let mut req = RequestEntityData::default();
        req.name = "req1".into();
        req.url = "http://x".into();
        tree.push_node(Entity::request(req, Some(folder)), folder);
        let mut ws = WebsocketEntityData::default();
        ws.name = "ws1".into();
        tree.push_node(Entity::websocket(ws, Some(root)), root);

        // Serialize -> string -> deserialize -> rebuild tree.
        let config = FrapiConfig::from_tree(
            &tree,
            WindowConfig::default(),
            SelectedTheme::default(),
            SelectedLocale::default(),
        );
        let json = serde_json::to_string_pretty(&config).unwrap();
        let restored: FrapiConfig = serde_json::from_str(&json).unwrap();
        let rebuilt = restored.into_tree();

        // root + folder + request + websocket == 4 nodes; none dirty after load.
        assert_eq!(rebuilt.node_count(), 4);
        assert!(!rebuilt.any_changed());

        // Structure preserved: root has folder + websocket, folder has request.
        let root2 = *rebuilt.root();
        assert_eq!(rebuilt.get_node(root2).unwrap().children().len(), 2);
    }

    fn req(id: &str, name: &str) -> PersistedEntity {
        let mut data = RequestEntityData::default();
        data.id = id.into();
        data.name = name.into();
        PersistedEntity::Request(data)
    }

    fn folder(id: &str, name: &str, children: Vec<PersistedEntity>) -> PersistedEntity {
        let mut data = FolderEntityData::new(name, "");
        data.id = id.into();
        PersistedEntity::Folder { data, children }
    }

    fn req_name(entity: &PersistedEntity) -> &str {
        match entity {
            PersistedEntity::Request(d) => &d.name,
            _ => "?",
        }
    }

    #[test]
    fn merge_replace_swaps_everything() {
        let mut current = vec![req("a", "old-a")];
        let imported = vec![req("b", "new-b")];
        merge_clients(&mut current, imported, ImportStrategy::Replace);
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].id(), "b");
    }

    #[test]
    fn merge_replace_duplicates_upserts_by_id() {
        // "a" is a duplicate (replaced), "c" is new (added), "a" data updated.
        let mut current = vec![req("a", "old-a"), req("b", "keep-b")];
        let imported = vec![req("a", "new-a"), req("c", "add-c")];
        merge_clients(&mut current, imported, ImportStrategy::ReplaceDuplicates);
        assert_eq!(current.len(), 3);
        assert_eq!(req_name(&current[0]), "new-a"); // replaced in place
        assert_eq!(req_name(&current[1]), "keep-b"); // untouched
        assert_eq!(current[2].id(), "c"); // added
    }

    #[test]
    fn merge_keeps_both_leaves_and_reassigns_id() {
        let mut current = vec![req("a", "mine")];
        let imported = vec![req("a", "theirs")];
        merge_clients(&mut current, imported, ImportStrategy::Merge);
        assert_eq!(current.len(), 2);
        // Original untouched; the incoming clash got a fresh id.
        assert_eq!(current[0].id(), "a");
        assert_eq!(req_name(&current[0]), "mine");
        assert_ne!(current[1].id(), "a");
        assert_eq!(req_name(&current[1]), "theirs");
    }

    #[test]
    fn merge_folds_folder_contents() {
        // Same folder id on both sides: contents merge, folder is not duplicated.
        let mut current = vec![folder("f", "F", vec![req("x", "x")])];
        let imported = vec![folder("f", "F2", vec![req("y", "y")])];
        merge_clients(&mut current, imported, ImportStrategy::Merge);
        assert_eq!(current.len(), 1); // still one folder
        if let PersistedEntity::Folder { children, .. } = &current[0] {
            assert_eq!(children.len(), 2); // x + y
        } else {
            panic!("expected folder");
        }
    }

    #[test]
    fn merge_servers_strategies() {
        let a = ServerData::new("A", 8080);
        let mut a2 = a.clone();
        a2.name = "A-updated".into();
        let new = ServerData::new("B", 9090);

        // ReplaceDuplicates: same id overwritten, distinct added.
        let mut current = vec![a.clone()];
        merge_servers(
            &mut current,
            vec![a2.clone(), new.clone()],
            ImportStrategy::ReplaceDuplicates,
        );
        assert_eq!(current.len(), 2);
        assert_eq!(current[0].name, "A-updated");

        // Merge: clashing id gets a fresh one, both kept.
        let mut current = vec![a.clone()];
        merge_servers(&mut current, vec![a2.clone()], ImportStrategy::Merge);
        assert_eq!(current.len(), 2);
        assert_ne!(current[0].id, current[1].id);
    }
}
