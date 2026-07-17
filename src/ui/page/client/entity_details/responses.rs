//! The responses panel: every response the selected entity has received, newest
//! last, each expandable into body / headers / the request that produced it.

use egui::{Align, CentralPanel, Color32, Frame, Layout, Margin, Ui};

use crate::{
    i18n::t,
    state::FrapiState,
    ui::{
        page::client::entity_details::responses::widget::{
            builder::build_header_label, draw_responses,
        },
        theme::FrapiTheme,
    },
};

pub(crate) mod widget;

pub struct EntityDetailsResponses {}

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
                            ui.add(build_header_label(
                                t("common.responses").to_uppercase(),
                                theme,
                            ));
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

                        if let Some((_, entity)) = data {
                            draw_responses(entity, ui, theme);
                        }
                    })
            });
    }
}
