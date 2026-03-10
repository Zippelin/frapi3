use egui::{
    Align, ComboBox, CursorIcon, FontFamily, Layout, Pos2, RichText, Separator, Shape, Stroke, Ui,
    vec2,
};

use crate::{
    state::{
        actions::FrapiAction,
        client::{
            Entity, EntityKind, NodeId, SelectedRequestEntitySettings,
            request_data_model::{Method, RequestEntityData},
        },
    },
    ui::{
        page::client::{
            entity_details::widget::{
                builder::{build_breadcrumb_item, build_settings_selector_button},
                style::{
                    setup_breadcrumbs_separator, setup_method_drop_down,
                    setup_method_drop_down_popup, setup_settings_selector,
                },
            },
            widget::get_method_colors,
        },
        theme::FrapiTheme,
    },
};

pub(super) mod builder;
pub(super) mod style;

// Draw all breadcrumbs with click events
pub fn draw_breadcrumbs(
    parents_chain: Vec<(NodeId, Entity)>,
    ui: &mut Ui,
    actions: &mut Vec<FrapiAction>,
    theme: &FrapiTheme,
) {
    ui.horizontal(|ui| {
        setup_breadcrumbs_separator(ui, theme);

        for i in 0..parents_chain.len() {
            let (id, entity) = &parents_chain[i];
            let name = match &entity.kind {
                EntityKind::Request(editable_entity) => &editable_entity.original().name,
                EntityKind::Websocket(editable_entity) => &editable_entity.original().name,
                EntityKind::Folder(editable_entity) => &editable_entity.original().name,
            };

            let is_last = i < parents_chain.len() - 1;
            let breadcrumb = ui.add(build_breadcrumb_item(name.clone(), is_last, theme));

            if breadcrumb.hovered() {
                let rect = [
                    Pos2::new(breadcrumb.rect.min.x, breadcrumb.rect.max.y),
                    Pos2::new(breadcrumb.rect.max.x, breadcrumb.rect.max.y),
                ];

                let shape = Shape::dashed_line(
                    &rect,
                    Stroke::new(1., theme.style().color().text().muted()),
                    3.,
                    2.,
                );

                ui.painter().extend(shape);

                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if is_last {
                ui.add_sized(vec2(1., 7.), Separator::default().vertical());
            }

            if breadcrumb.clicked() {
                actions.push(FrapiAction::Select(*id));
            }
        }
    });
}

pub fn draw_method_combobox(entity: &mut RequestEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    setup_method_drop_down(ui, theme);

    let (text_color, _) = get_method_colors(&entity.method, theme);
    ComboBox::from_id_salt("request-methods")
        .selected_text(
            RichText::new(format!("{}", entity.method.to_string().to_uppercase()))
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
                &mut entity.method,
                Method::Get,
                RichText::new("Get".to_uppercase()).color(get_color),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Post,
                RichText::new("Post".to_uppercase()).color(post_color),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Put,
                RichText::new("Put".to_uppercase()).color(put_color),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Patch,
                RichText::new("Patch".to_uppercase()).color(patch_color),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Delete,
                RichText::new("Delete".to_uppercase()).color(delete_color),
            );
        });
}

/// Draw Request Settings Tab Selector
pub fn draw_settings_selector(
    current_selected: SelectedRequestEntitySettings,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> Option<SelectedRequestEntitySettings> {
    let mut click_result = None;

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        setup_settings_selector(ui, theme);

        let auth_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                "Authentication",
                current_selected == SelectedRequestEntitySettings::Authentication,
                theme,
            ),
        );
        if auth_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Authentication);
        };

        let headers_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                "Headers",
                current_selected == SelectedRequestEntitySettings::Headers,
                theme,
            ),
        );
        if headers_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Headers);
        };

        let body_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                "Body",
                current_selected == SelectedRequestEntitySettings::Body,
                theme,
            ),
        );
        if body_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Body);
        };
        let settings_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                "Settings",
                current_selected == SelectedRequestEntitySettings::Settings,
                theme,
            ),
        );
        if settings_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Settings);
        };

        // Draw underline
        let selected_rect = match current_selected {
            SelectedRequestEntitySettings::Authentication => auth_response.rect,
            SelectedRequestEntitySettings::Headers => headers_response.rect,
            SelectedRequestEntitySettings::Body => body_response.rect,
            SelectedRequestEntitySettings::Settings => settings_response.rect,
        };

        let line_from = Pos2::new(
            selected_rect.min.x,
            selected_rect.min.y + selected_rect.size().y,
        );
        let line_to: Pos2 = Pos2::new(
            selected_rect.max.x,
            selected_rect.min.y + selected_rect.size().y,
        );
        ui.painter().line_segment(
            [line_from, line_to],
            Stroke::new(2., theme.style().color().accents().blue()),
        );
    });

    click_result
}
