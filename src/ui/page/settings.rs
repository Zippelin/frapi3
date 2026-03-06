use egui::{CentralPanel, Context};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

pub struct FrapiSettings {}

impl FrapiSettings {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ctx: &Context, state: &mut FrapiState, theme: &FrapiTheme) {
        let _ = state;
        let _ = theme;
        CentralPanel::default().show(ctx, |ui| {
            ui.label("text");
        });
    }
}
