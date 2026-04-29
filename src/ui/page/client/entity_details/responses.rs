use egui::{Align, CentralPanel, Color32, Frame, Layout, Margin, Ui, Vec2};

use crate::{
    state::FrapiState,
    ui::{
        page::client::entity_details::responses::widget::{
            builder::build_header_label, draw_responses,
        },
        theme::FrapiTheme,
    },
};

mod widget;

pub struct EntityDetailsResponses {}

// TODO: This is (is_resizing) temporary solution to prevent heavy calculations and rendering
// during resizing. We should find better way to handle this in the future.
impl EntityDetailsResponses {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &mut FrapiTheme) {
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
                        ui.set_width(ui.available_width());
                        ui.set_height(ui.available_height());

                        let data = state.data_mut().client_mut().get_selected_entity_mut();

                        match data {
                            Some((_, entity)) => {
                                draw_responses(entity, ui, theme);
                            }
                            None => {}
                        }
                    })
            });
    }
}
