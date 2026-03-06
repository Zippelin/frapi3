use egui::{ScrollArea, Ui};

use crate::{
    state::FrapiState,
    ui::{page::client::entity_list::widget::update_entities_tree, theme::FrapiTheme},
};

mod widget;

pub struct EntityList {}

impl EntityList {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        ScrollArea::vertical().show(ui, |ui| {
            update_entities_tree(ui, state, theme);
        });
    }
}
