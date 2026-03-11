use crate::state::client::{NodeId, SelectedRequestEntitySettings};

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
    SelectedAsChanged,
    DeleteRequestHeader(usize),
    AddRequestHeader,
}
