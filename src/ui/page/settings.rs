use egui::{CentralPanel, Context};

use crate::state::FrapiState;

pub struct FrapiSettings {}

impl FrapiSettings {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ctx: &Context, state: &mut FrapiState) {
        CentralPanel::default().show(ctx, |ui| {
            ui.label("text");
        });
    }
}
