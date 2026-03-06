use egui::{Context, Ui};

use crate::state::FrapiState;

pub struct EntityDetails {}

impl EntityDetails {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState) {}
}
