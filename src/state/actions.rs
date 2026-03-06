use crate::state::client::NodeId;

/// All available actions for be executed after UI redraw
pub enum FrapiAction {
    Select(NodeId),
    Unselect,
    Move { id: NodeId, new_parent: NodeId },
    Delete(NodeId),
    SaveSelected,
    SaveAll,
    CancelSelected,
    CancelAll,
}
