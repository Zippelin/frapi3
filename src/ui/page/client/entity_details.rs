use egui::{
    Align, ComboBox, FontFamily, FontId, FontSelection, Layout, Margin, RichText, TextEdit, Ui,
    vec2,
};

use crate::{
    state::{FrapiState, actions::FrapiAction, client::request_data_model::Method},
    ui::{
        page::client::{
            entity_details::widget::{
                build_parents_chain, draw_breadcrumbs, play_button, setup_method_drop_down,
                setup_method_drop_down_popup, setup_url_text_edit,
            },
            widget::get_method_colors,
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
        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            setup_method_drop_down(ui, theme);

            let (text_color, _) = get_method_colors(&request_entity.method, theme);
            ComboBox::from_id_salt("request-methods")
                .selected_text(
                    RichText::new(format!(
                        "{}",
                        request_entity.method.to_string().to_uppercase()
                    ))
                    .color(text_color)
                    .size(12.)
                    .family(FontFamily::Name(
                        theme.style().font().jb_mono_regular().into(),
                    )),
                )
                .width(75.)
                .popup_style(setup_method_drop_down_popup(theme))
                .show_ui(ui, |ui| {
                    let (get_color, _) = get_method_colors(&Method::Get, theme);
                    let (post_color, _) = get_method_colors(&Method::Post, theme);
                    let (patch_color, _) = get_method_colors(&Method::Patch, theme);
                    let (put_color, _) = get_method_colors(&Method::Put, theme);
                    let (delete_color, _) = get_method_colors(&Method::Delete, theme);

                    ui.selectable_value(
                        &mut request_entity.method,
                        Method::Get,
                        RichText::new("Get".to_uppercase()).color(get_color),
                    );
                    ui.selectable_value(
                        &mut request_entity.method,
                        Method::Post,
                        RichText::new("Post".to_uppercase()).color(post_color),
                    );
                    ui.selectable_value(
                        &mut request_entity.method,
                        Method::Put,
                        RichText::new("Put".to_uppercase()).color(put_color),
                    );
                    ui.selectable_value(
                        &mut request_entity.method,
                        Method::Patch,
                        RichText::new("Patch".to_uppercase()).color(patch_color),
                    );
                    ui.selectable_value(
                        &mut request_entity.method,
                        Method::Delete,
                        RichText::new("Delete".to_uppercase()).color(delete_color),
                    );
                });

            setup_url_text_edit(ui, theme);

            ui.add_sized(
                vec2(ui.available_width() - 46., 36.),
                TextEdit::singleline(&mut request_entity.name)
                    .margin(Margin::same(12))
                    .text_color(text_primary)
                    .font(FontSelection::FontId(FontId::new(
                        12.,
                        FontFamily::Name(text_jb_mono_regular.into()),
                    )))
                    .background_color(panel_overlay),
            );

            ui.add_sized(vec2(46., 36.), play_button(theme))
        });
    }
}
