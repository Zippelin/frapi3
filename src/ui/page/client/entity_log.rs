use egui::{Context, Ui};

use crate::state::FrapiState;

pub struct EntityLog {}

impl EntityLog {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState) {}
}
