use egui::{Align, FontFamily, FontId, FontSelection, Layout, Margin, TextEdit, Ui, vec2};

use crate::{
    state::{
        FrapiState,
        actions::FrapiAction,
        client::{Entity, EntityKind},
    },
    ui::{
        page::client::entity_details::widget::{
            builder::{build_parents_chain, build_play_button},
            draw_breadcrumbs, draw_method_combobox, draw_settings_selector,
            style::{setup_name_text_edit, setup_url_text_edit},
        },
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

        self.update_entity_name(ui, entity, theme);

        if entity.kind.is_request() {
            self.update_request_entity(ui, state, theme)
        }
    }

    fn update_request_entity(&self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let text_primary = theme.style().color().text().primary();
        let text_jb_mono_regular = theme.style().font().jb_mono_regular();
        let panel_overlay = theme.style().color().panel().overlay();

        let currently_selected_settings =
            state.data().client().get_selected_entity_settings().clone();

        let (_, entity) = match state.data_mut().client_mut().get_selected_entity_mut() {
            Some(val) => val,
            None => return,
        };

        let request_entity = match entity.kind.request_draft_mut() {
            Some(val) => val,
            None => return,
        };

        ui.add_space(20.);
        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            draw_method_combobox(request_entity, ui, theme);

            setup_url_text_edit(ui, theme);

            ui.add_sized(
                vec2(ui.available_width() - 46., 36.),
                TextEdit::singleline(&mut request_entity.url)
                    .margin(Margin::same(12))
                    .text_color(text_primary)
                    .font(FontSelection::FontId(FontId::new(
                        12.,
                        FontFamily::Name(text_jb_mono_regular.into()),
                    )))
                    .background_color(panel_overlay),
            );

            ui.add_sized(vec2(46., 36.), build_play_button(theme))
        });

        ui.add_space(10.);
        if let Some(new_entity_settings) =
            draw_settings_selector(currently_selected_settings, ui, theme)
        {
            state.action_switch_request_settings(new_entity_settings);
        }
    }

    fn update_entity_name(&self, ui: &mut Ui, entity: &mut Entity, theme: &FrapiTheme) {
        let name = match &mut entity.kind {
            EntityKind::Request(editable_entity) => &mut editable_entity.draft_mut().unwrap().name,
            EntityKind::Websocket(editable_entity) => {
                &mut editable_entity.draft_mut().unwrap().name
            }
            EntityKind::Folder(editable_entity) => &mut editable_entity.draft_mut().unwrap().name,
        };

        setup_name_text_edit(ui, theme);

        ui.add_sized(
            vec2(ui.available_width(), 36.),
            TextEdit::singleline(name)
                .margin(Margin::same(12))
                .text_color(theme.style().color().text().primary())
                .font(FontSelection::FontId(FontId::new(
                    18.,
                    FontFamily::Name(theme.style().font().syne_bold().into()),
                )))
                .background_color(theme.style().color().panel().elevated()),
        );
    }
}
