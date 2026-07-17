//! The request list: the tree of requests, folders and websockets on the left of
//! the Client page.

use egui::{ScrollArea, Ui};

use crate::{
    state::FrapiState,
    ui::{page::client::entity_list::widget::draw_entities_tree, theme::FrapiTheme},
};

mod widget;

pub struct EntityList {}

impl EntityList {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        // Fill the panel (don't shrink to content) so item width stays constant
        // and there's empty space below the list to use as a drop target.
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_entities_tree(ui, state, theme);
            });
    }
}
