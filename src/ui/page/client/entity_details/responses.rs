use egui::{Align, CentralPanel, Color32, Frame, Layout, Margin, Ui};

use crate::{
    state::FrapiState,
    ui::{
        page::client::entity_details::responses::widget::builder::build_header_label,
        theme::FrapiTheme,
    },
};

mod widget;

pub struct EntityDetailsResponses {}

impl EntityDetailsResponses {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        CentralPanel::default()
            .frame(Frame::new().fill(Color32::TRANSPARENT))
            .show_inside(ui, |ui| {
                // Header of responses
                Frame::new()
                    .fill(theme.style().color().panel().base())
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
                            ui.add(build_header_label("Responses".to_uppercase(), theme));
                            ui.add_space(ui.available_width());
                        })
                    });

                // List of responses
                Frame::new()
                    .fill(theme.style().color().panel().base())
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        let data = state.data().client().get_selected_entity();

                        match data {
                            Some((_, entity)) => {
                                for response in &entity.responses {
                                    ui.label(response.start_time.clone());
                                }
                            }
                            None => {}
                        }
                    })
            });
    }
}
