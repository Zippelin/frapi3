//! The deferred-action vocabulary: what a widget can ask the app to do.
//!
//! See [`crate::state`] for the queue-then-apply flow these feed into, and
//! `FrapiState::process_actions` for where each variant is handled.

use chrono::Local;

use crate::{
    i18n::SelectedLocale,
    state::{
        client::{NodeId, SelectedRequestEntitySettings, SelectedRequestEntitySettingsBody},
        env::EnvId,
        server::{ServerTab, entity::ServerKind, list::ServerId},
    },
};

/// A deferred UI intent. Widgets push these while drawing; they are drained and
/// applied after the frame by `FrapiState::process_actions`, so mutation never
/// happens mid-draw. Variants are grouped by area (client tree, logs, servers).
#[derive(PartialEq, Clone, Debug)]
pub enum FrapiAction {
    /// Select the client entity with this id.
    Select(NodeId),
    /// Clear the current client selection.
    Unselect,
    /// Reparent/reorder a client entity within the tree.
    Move {
        id: NodeId,
        new_parent: NodeId,
        /// Insert before this sibling, or append to `new_parent` when `None`.
        before: Option<NodeId>,
    },
    /// Delete the client entity (and its subtree) with this id.
    Delete(NodeId),
    /// Save the currently open entity, if it has changes.
    SaveSelected,
    /// Commit and persist every client and server entity.
    SaveAll,
    /// Switch the active UI language.
    SetLocale(SelectedLocale),
    /// Discard the selected entity's uncommitted draft.
    CancelSelected,
    /// Discard all uncommitted drafts.
    CancelAll,
    /// Switch the request-details sub-tab (Auth/Headers/Body/Settings).
    SwitchRequestSettings(SelectedRequestEntitySettings),
    /// Switch the request body sub-format (JSON/XML/HTML/…).
    SwitchRequestSettingsBody(SelectedRequestEntitySettingsBody),
    /// Pretty-format the selected request body of the given kind.
    SelectedFormatBody(SelectedRequestEntitySettingsBody),
    /// Mark the selected entity as having unsaved changes.
    SelectedAsChanged,
    /// Remove the request header at this index.
    DeleteRequestHeader(usize),
    /// Append an empty request header row.
    AddRequestHeader,
    /// Append a message to the debug log.
    ThrowDebug((DebugLevel, DebugMessage)),
    /// Send the selected WebSocket entity's current message.
    SendSelectedWebsocketMessage,
    /// Start the selected client's worker (send request / open socket).
    StartSelectedClient,
    /// Stop the selected client's worker.
    StopSelectedClient,
    /// Create a new request under the current selection.
    AddClientRequest,
    /// Create a new folder under the current selection.
    AddClientFolder,
    /// Create a new WebSocket entity under the current selection.
    AddClientWebsocket,
    /// Remove the log entry at this index.
    RemoveLog(usize),
    /// Set the active log-level filter. Re-sending a present level removes it.
    FilterLogs(Vec<DebugLevel>),
    /// Clear the whole debug log.
    ClearLogs,
    /// Show/hide the right-hand log panel.
    ToggleRightPanel,
    /// Append an empty form-data body row to the selected request.
    AddRequestFormBodyRow,
    /// Remove the form-data body row at this index.
    DeleteRequestFormBodyRow(usize),
    /// Select the WebSocket message at this index for editing.
    SelectWSMessage(usize),
    /// Remove the WebSocket message at this index.
    DeleteWSMessage(usize),
    /// Append a new WebSocket message.
    AddWSMessage,

    // --- Servers ---
    /// Select the server of the given kind and id.
    SelectServer(ServerKind, ServerId),
    /// Create a new server of the given kind.
    AddServer(ServerKind),
    /// Toggle the "show enabled" list filter for this server kind.
    ToggleServerFilterEnabled(ServerKind),
    /// Toggle the "show disabled" list filter for this server kind.
    ToggleServerFilterDisabled(ServerKind),
    /// Switch the server-details tab (Rules/Responses).
    SwitchServerTab(ServerTab),
    /// The selected server's editable data changed.
    ServerChanged,
    /// Start the selected server's worker (bind + serve).
    StartServer,
    /// Stop the selected server's worker.
    StopServer,
    /// Append a URL route group (HTTP rules).
    AddUrlGroup,
    /// Remove the URL route group at this index.
    DeleteUrlGroup(usize),
    /// Append a condition to the URL group at this index.
    AddCondition(usize),
    /// Remove condition `(group, condition)` by index.
    DeleteCondition(usize, usize),
    /// Append a body condition (WebSocket rules).
    AddWsCondition,
    /// Remove the WebSocket body condition at this index.
    DeleteWsCondition(usize),
    /// Append a response dataset.
    AddResponseDataset,
    /// Remove the response dataset at this index.
    DeleteResponseDataset(usize),
    /// Select the response dataset at this index.
    SelectResponseDataset(usize),
    /// Append an empty header row to the selected response dataset.
    AddResponseHeader,
    /// Remove the response dataset header at this index.
    DeleteResponseHeader(usize),

    // --- Environment variables ---
    /// Select the environment container with this id.
    SelectEnvContainer(EnvId),
    /// Create a new environment container.
    AddEnvContainer,
    /// Delete the environment container with this id.
    DeleteEnvContainer(EnvId),
    /// The selected container's editable data changed (name or a value).
    EnvContainerChanged,
    /// Commit the selected container's pending "new variable" row (no-op if its
    /// key is blank or already used).
    AddEnvVar,
    /// Remove the selected container's variable at this index.
    DeleteEnvVar(usize),
    /// Flip the key/value table's ignore-case search toggle.
    ToggleEnvVarFilterCase,
}

/// Severity of a [`DebugMessage`]; also the set the log panel filters on.
#[derive(PartialEq, Clone, Debug, Eq, Hash)]
pub enum DebugLevel {
    Info,
    Success,
    Error,
    Warning,
}

/// One timestamped line in the debug log.
#[derive(PartialEq, Clone, Debug)]
pub struct DebugMessage {
    time: String,
    message: String,
}

impl DebugMessage {
    /// Create a message stamped with the current local time (millisecond
    /// precision).
    ///
    /// # Arguments
    /// * `msg` - the log text.
    pub fn new(msg: &str) -> Self {
        let time = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();
        // Trim the trailing microseconds to leave milliseconds.
        let time = time[0..time.len() - 6].to_string();
        Self {
            time,
            message: msg.to_string(),
        }
    }

    /// The formatted timestamp (`YYYY-MM-DD HH:MM:SS.mmm`).
    pub fn time(&self) -> &String {
        &self.time
    }

    /// The log text.
    pub fn message(&self) -> &String {
        &self.message
    }
}
