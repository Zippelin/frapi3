use chrono::Local;

use crate::state::{
    client::{NodeId, SelectedRequestEntitySettings, SelectedRequestEntitySettingsBody},
    server::{ServerTab, entity::ServerKind, list::ServerId},
};

/// All available actions for be executed after UI redraw
#[derive(PartialEq, Clone, Debug)]
pub enum FrapiAction {
    Select(NodeId),
    Unselect,
    Move {
        id: NodeId,
        new_parent: NodeId,
        /// Insert before this sibling, or append to `new_parent` when `None`.
        before: Option<NodeId>,
    },
    Delete(NodeId),
    SaveSelected,
    SaveAll,
    CancelSelected,
    CancelAll,
    SwitchRequestSettings(SelectedRequestEntitySettings),
    SwitchRequestSettingsBody(SelectedRequestEntitySettingsBody),
    SelectedFormatBody(SelectedRequestEntitySettingsBody),
    SelectedAsChanged,
    DeleteRequestHeader(usize),
    AddRequestHeader,
    ThrowDebug((DebugLevel, DebugMessage)),
    SendSelectedWebsocketMessage,
    StartSelectedClient,
    StopSelectedClient,
    AddClientRequest,
    AddClientFolder,
    AddClientWebsocket,
    RemoveLog(usize),
    /// Toggle Filter. If Level already in filter and we send again - it will be removed.
    FilterLogs(Vec<DebugLevel>),
    ClearLogs,
    ToggleRightPanel,
    AddRequestFormBodyRow,
    DeleteRequestFormBodyRow(usize),
    SelectWSMessage(usize),
    DeleteWSMessage(usize),
    AddWSMessage,
    // --- Servers ---
    SelectServer(ServerKind, ServerId),
    AddServer(ServerKind),
    ToggleServerFilterEnabled(ServerKind),
    ToggleServerFilterDisabled(ServerKind),
    SwitchServerTab(ServerTab),
    /// Selected server's editable data changed.
    ServerChanged,
    StartServer,
    StopServer,
    // HTTP URL groups + conditions.
    AddUrlGroup,
    DeleteUrlGroup(usize),
    AddCondition(usize),
    DeleteCondition(usize, usize),
    // WebSocket body conditions.
    AddWsCondition,
    DeleteWsCondition(usize),
    // Response datasets.
    AddResponseDataset,
    DeleteResponseDataset(usize),
    SelectResponseDataset(usize),
    AddResponseHeader,
    DeleteResponseHeader(usize),
}

#[derive(PartialEq, Clone, Debug, Eq, Hash)]
pub enum DebugLevel {
    Info,
    Success,
    Error,
    Warning,
}

#[derive(PartialEq, Clone, Debug)]
pub struct DebugMessage {
    time: String,
    message: String,
}

impl DebugMessage {
    pub fn new(msg: &str) -> Self {
        let time = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();
        let time = time[0..time.len() - 6].to_string();
        Self {
            time,
            message: msg.to_string(),
        }
    }

    pub fn time(&self) -> &String {
        &self.time
    }
    pub fn message(&self) -> &String {
        &self.message
    }
}
