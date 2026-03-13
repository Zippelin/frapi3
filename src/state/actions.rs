use crate::state::client::{
    NodeId, SelectedRequestEntitySettings, SelectedRequestEntitySettingsBody,
};

/// All available actions for be executed after UI redraw
#[derive(PartialEq, Clone, Debug)]
pub enum FrapiAction {
    Select(NodeId),
    Unselect,
    Move { id: NodeId, new_parent: NodeId },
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
    StartSelectedClient,
    StopSelectedClient,
    AddClientRequest,
    AddClientFolder,
    AddClientWebsocket,
}

#[derive(PartialEq, Clone, Debug)]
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
