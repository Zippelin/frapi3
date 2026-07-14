use egui::{CentralPanel, Ui};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

pub struct FrapiSettings {}

impl Default for FrapiSettings {
    fn default() -> Self {
        Self::new()
    }
}

impl FrapiSettings {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let _ = state;
        let _ = theme;
        CentralPanel::default().show_inside(ui, |ui| {
            ui.label("text");
        });
    }
}
