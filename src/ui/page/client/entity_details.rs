use egui::{
    Align, Color32, FontFamily, FontId, FontSelection, Layout, Margin, Stroke, TextEdit, Ui, vec2,
};

use crate::{
    state::{FrapiState, actions::FrapiAction},
    ui::{
        page::client::entity_details::widget::{build_parents_chain, draw_breadcrumbs},
        theme::FrapiTheme,
    },
};
mod widget;

pub struct EntityDetails {}

impl EntityDetails {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let selected_entity_id = match state.data().client().selected_entity_key() {
            Some(val) => val.clone(),
            None => return,
        };

        let parents_chain = build_parents_chain(selected_entity_id, state);
        let mut actions: Vec<FrapiAction> = vec![];

        draw_breadcrumbs(parents_chain, ui, &mut actions, theme);

        state.push_actions(actions);

        let entity = match state
            .data_mut()
            .client_mut()
            .tree_mut()
            .get_node_mut(selected_entity_id)
        {
            Some(val) => val,
            None => return,
        };

        entity.kind.begin_edit();

        if entity.kind.is_request() {
            self.update_request_entity(ui, state, theme)
        }
    }

    fn update_request_entity(&self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let text_primary = theme.style().color().text().primary();
        let text_jb_mono_regular = theme.style().font().jb_mono_regular();
        let panel_overlay = theme.style().color().panel().overlay();

        let (_, entity) = match state
            .data_mut()
            .client_mut()
            .get_selected_entity_entity_mut()
        {
            Some(val) => val,
            None => return,
        };

        let request_entity = match entity.kind.request_draft_mut() {
            Some(val) => val,
            None => return,
        };

        ui.add_space(20.);
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::new(1., Color32::RED);
            ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::new(1., Color32::RED);
            ui.add_sized(
                vec2(ui.available_width(), 36.),
                TextEdit::singleline(&mut request_entity.name)
                    .margin(Margin::same(12))
                    .text_color(text_primary)
                    .font(FontSelection::FontId(FontId::new(
                        12.,
                        FontFamily::Name(text_jb_mono_regular.into()),
                    )))
                    .background_color(panel_overlay),
            );
        });
    }
}
