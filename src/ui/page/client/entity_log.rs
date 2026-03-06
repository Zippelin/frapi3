use egui::Ui;

use crate::{state::FrapiState, ui::theme::FrapiTheme};

pub struct EntityLog {}

impl EntityLog {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let _ = ui;
        let _ = state;
        let _ = theme;
    }
}
