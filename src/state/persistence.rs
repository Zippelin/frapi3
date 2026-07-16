use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::state::{
    client::{
        Entity, EntityKind, FolderEntityData, NodeId, Tree,
        request::RequestEntityData,
        websocket::WebsocketEntityData,
    },
    server::entity::ServerData,
};

/// Root of the on-disk configuration file (`.frapi/settings.json`).
/// Holds the persisted window geometry, the client entity tree, and servers.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FrapiConfig {
    pub window: WindowConfig,
    pub tree: Vec<PersistedEntity>,
    pub servers: PersistedServers,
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

impl FrapiConfig {
    /// Build a config snapshot from the current tree and window size. Servers
    /// are filled in by the caller.
    pub fn from_tree(tree: &Tree, window: WindowConfig) -> Self {
        Self {
            window,
            tree: persist_children(tree, *tree.root()),
            servers: PersistedServers::default(),
        }
    }

    /// Materialize a runtime `Tree` from the persisted representation.
    /// Every loaded entity is marked as unchanged (matches on-disk state).
    pub fn into_tree(&self) -> Tree {
        let mut tree = Tree::new();
        let root = *tree.root();
        for entity in &self.tree {
            insert_persisted(&mut tree, root, entity);
        }
        tree
    }
}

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

fn persist_entity(tree: &Tree, id: NodeId, entity: &Entity) -> PersistedEntity {
    match &entity.kind {
        EntityKind::Folder(editable) => PersistedEntity::Folder {
            data: editable.original().clone(),
            children: persist_children(tree, id),
        },
        EntityKind::Request(editable) => PersistedEntity::Request(editable.original().clone()),
        EntityKind::Websocket(editable) => {
            PersistedEntity::Websocket(editable.original().clone())
        }
    }
}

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
    use crate::state::client::{Entity, Tree, FolderEntityData, request::RequestEntityData, websocket::WebsocketEntityData};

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
        let config = FrapiConfig::from_tree(&tree, WindowConfig::default());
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
}
