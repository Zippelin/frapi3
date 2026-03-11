use egui::{CentralPanel, Color32, Frame, Margin, Separator, TopBottomPanel, Ui};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

mod widget;

pub struct EntityDetailsResponses {}

impl EntityDetailsResponses {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin::same(10))
                    .fill(theme.style().color().panel().base()),
            )
            .show_inside(ui, |ui| {
                // ui.add(Separator::default().vertical());
            });
    }
}
