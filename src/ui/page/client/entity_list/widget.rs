use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, Frame, InnerResponse, Layout, Margin,
    Popup, Response, Sense, Stroke, TextFormat, Ui, UiBuilder, collapsing_header::CollapsingState,
    text::LayoutJob, vec2,
};

use crate::{
    state::{
        FrapiState,
        client::{EntityKind, NodeId, request::Method},
    },
    ui::{
        page::client::entity_list::widget::{
            builder::{
                build_add_menu_button, build_delete_button, build_entity_generic,
                build_fold_button, build_header_label, build_search_textedit,
            },
            style::{
                setup_button_style, setup_fold_buttons, setup_request_add_popup_style,
                setup_request_add_style, setup_textedit_search_style,
            },
        },
        theme::FrapiTheme,
    },
};

pub(super) mod builder;
pub(super) mod style;

pub fn draw_entities_tree(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    let root_id = *state.data().client().tree().root();

    let children = state
        .data()
        .client()
        .tree()
        .get_node(root_id)
        .map(|root| root.children().to_vec())
        .unwrap_or_default();

    // Fixed-height row so it doesn't stretch inside the scroll area; items are
    // centered vertically within it.
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 20.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(build_header_label("Requests".to_uppercase(), theme));
            ui.add_space(ui.available_width() - 20.);
            setup_request_add_style(ui, theme);
            draw_request_add(ui, state, theme);
        },
    );
    ui.add_space(10.);

    setup_textedit_search_style(ui, theme);
    ui.add_sized(
        vec2(ui.available_width(), 26.),
        build_search_textedit(state.entity_filter_mut(), theme),
    );

    ui.add_space(5.);

    for entity_id in children {
        if let Some((selection_response, delete_button_response)) =
            draw_entity_item(ui, entity_id, state, theme)
        {
            if selection_response.clicked() {
                state.action_select(entity_id);
            }

            if let Some(delete_button_response) = delete_button_response
                && delete_button_response.clicked() {
                    state.action_delete(entity_id);
                }
        }
    }
}

// Draw entity.
// During draw checking received data from worker.
// During draw apply filter.
fn draw_entity_item(
    ui: &mut Ui,
    id: NodeId,
    state: &mut FrapiState,
    theme: &FrapiTheme,
) -> Option<(Response, Option<Response>)> {
    let mut actions = vec![];
    let selected_key = *state.data().client().selected_entity_key();
    let filter = state.entity_filter().clone();

    let entity = state.data_mut().client_mut().tree_mut().get_node_mut(id)?;

    // Try receive responses from worker.
    if let Some(action) = entity.try_recv() {
        actions.push(action);
    };

    let entity = entity.clone();
    // Pushing early actions, since state already free.
    state.push_actions(actions);

    // Apply filter
    match &entity.kind {
        EntityKind::Request(editable_entity) => match editable_entity.draft() {
            Some(draft) => {
                if !(draft.url.contains(&filter)
                    || draft.url.contains(&filter)
                    || draft.url.contains(&filter))
                {
                    return None;
                }
            }
            None => {
                if !(editable_entity.original().url.contains(&filter)
                    || editable_entity.original().url.contains(&filter)
                    || editable_entity.original().url.contains(&filter))
                {
                    return None;
                }
            }
        },
        EntityKind::Websocket(editable_entity) => match editable_entity.draft() {
            Some(draft) => {
                if !(draft.url.contains(&filter)
                    || draft.url.contains(&filter)
                    || draft.url.contains(&filter))
                {
                    return None;
                }
            }
            None => {
                if !(editable_entity.original().url.contains(&filter)
                    || editable_entity.original().url.contains(&filter)
                    || editable_entity.original().url.contains(&filter))
                {
                    return None;
                }
            }
        },
        EntityKind::Folder(editable_entity) => match editable_entity.draft() {
            Some(draft) => {
                if !(draft.name.contains(&filter) || draft.description.contains(&filter)) {
                    return None;
                }
            }
            None => {
                if !(editable_entity.original().name.contains(&filter)
                    || editable_entity.original().description.contains(&filter))
                {
                    return None;
                }
            }
        },
    }

    match &entity.kind {
        EntityKind::Request(editable_entity) => {
            let response = draw_entity_request(
                editable_entity.original().name.clone(),
                editable_entity.original().method.clone(),
                selected_key == Some(id),
                theme,
                ui,
            );

            Some(response)
        }
        EntityKind::Folder(editable_entity) => {
            let mut collapsing_state = CollapsingState::load_with_default_open(
                ui.ctx(),
                crate::state::client::folder_collapsing_id(id),
                false,
            );

            let (header_response, delete_button_response) = draw_entity_folder_header(
                &mut collapsing_state,
                editable_entity.original().name.clone(),
                selected_key == Some(id),
                theme,
                ui,
            );

            if header_response.inner.clicked() {
                state.action_select(id);
            };

            if let Some(delete_button_response) = delete_button_response
                && delete_button_response.clicked() {
                    state.action_delete(id);
                }

            let collapsing_state_response =
                collapsing_state.show_body_indented(&header_response.response, ui, |ui| {
                    for child_id in entity.children() {
                        if let Some((selection_response, delete_button_response)) =
                            draw_entity_item(ui, *child_id, state, theme)
                        {
                            if selection_response.clicked() {
                                state.action_select(*child_id);
                            }

                            if let Some(delete_button_response) = delete_button_response
                                && delete_button_response.clicked() {
                                    state.action_delete(*child_id);
                                }
                        }
                    }
                })?;

            Some((collapsing_state_response.response, None))
        }
        EntityKind::Websocket(editable_entity) => {
            let response = draw_entity_websocket(
                editable_entity.original().name.clone(),
                *state.data().client().selected_entity_key() == Some(id),
                theme,
                ui,
            );

            Some(response)
        }
    }
}

/// Draw header of folder entity
fn draw_entity_folder_header(
    collapsing_state: &mut CollapsingState,
    label: String,
    is_selected: bool,
    theme: &FrapiTheme,
    ui: &mut Ui,
) -> (InnerResponse<Response>, Option<Response>) {
    let mut job = LayoutJob::default();

    job.append(
        &theme.icon().folder(),
        0.,
        TextFormat {
            color: theme.style().color().accents().blue(),
            font_id: FontId::new(13., FontFamily::Monospace),
            valign: Align::Center,
            ..Default::default()
        },
    );

    job.append(
        format!("  {label}").as_str(),
        0.,
        TextFormat {
            color: theme.style().color().text().primary(),
            font_id: FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    let header_button = build_entity_generic(job);

    let (mut child_ui, is_hovered) = draw_entity_frame(ui, is_selected, theme);

    let selection_btn_width = if is_hovered {
        ui.available_width() - 33.
    } else {
        ui.available_width()
    };

    let header = child_ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        setup_fold_buttons(ui);
        let toggle_button_response = ui.add_sized(
            vec2(5., 30.),
            build_fold_button(collapsing_state.is_open(), theme),
        );
        if toggle_button_response.clicked() {
            collapsing_state.toggle(ui);
        };

        ui.add_sized(
            vec2(
                selection_btn_width - toggle_button_response.rect.size().x,
                30.,
            ),
            header_button,
        )
    });

    let delete_response = if is_hovered {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            build_delete_button(header.response.rect, ui, theme),
        ))
    } else {
        None
    };

    (header, delete_response)
}

/// Draw request entity
fn draw_entity_request(
    label: String,
    method: Method,
    is_selected: bool,
    theme: &FrapiTheme,
    ui: &mut Ui,
) -> (Response, Option<Response>) {
    setup_button_style(ui);

    let mut job = LayoutJob::default();

    let (method_color, method_bg) = theme.style().color().method().by_method(&method);

    // Calculating method label string to be equal size across all strings.
    // Max word len "delete" = 6
    let left_offset = (6 - method.to_string().len()) / 2;
    let right_offset = 6 - method.to_string().len() - left_offset;
    let method_string_with_offset = format!(
        "{}{}{}",
        " ".repeat(left_offset),
        method.to_string().to_uppercase(),
        " ".repeat(right_offset)
    );

    job.append(
        method_string_with_offset.as_str(),
        5.,
        TextFormat {
            color: method_color,
            font_id: FontId::new(
                9.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            ),
            valign: Align::Center,
            background: method_bg,
            expand_bg: 3.,
            ..Default::default()
        },
    );

    job.append(
        label.as_str(),
        10.,
        TextFormat {
            color: theme.style().color().text().primary(),
            font_id: FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    let select_button = build_entity_generic(job);

    let (mut child_ui, is_hovered) = draw_entity_frame(ui, is_selected, theme);

    let selection_btn_width = if is_hovered {
        ui.available_width() - 36.
    } else {
        ui.available_width()
    };

    let selection_response = child_ui.add_sized(vec2(selection_btn_width, 30.), select_button);

    let delete_response = if is_hovered {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            build_delete_button(selection_response.rect, ui, theme),
        ))
    } else {
        None
    };

    (selection_response, delete_response)
}

/// Draw hover sensitive frame for button
fn draw_entity_frame(ui: &mut Ui, is_selected: bool, theme: &FrapiTheme) -> (Ui, bool) {
    let desired_size = vec2(ui.available_width(), 30.0);
    let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
    let is_hovered = ui.rect_contains_pointer(rect);

    let child_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );

    let bg_color = if is_selected {
        theme.style().color().panel().overlay()
    } else if is_hovered {
        theme.style().color().panel().overlay()
    } else {
        Color32::TRANSPARENT
    };

    let stroke = if is_selected {
        Stroke::new(1., theme.style().color().border().selection())
    } else {
        Stroke::NONE
    };

    ui.painter().rect_filled(rect, 6.0, bg_color);
    ui.painter()
        .rect_stroke(rect, 6.0, stroke, egui::StrokeKind::Middle);
    (child_ui, is_hovered)
}

fn draw_entity_websocket(
    label: String,
    is_selected: bool,
    theme: &FrapiTheme,
    ui: &mut Ui,
) -> (Response, Option<Response>) {
    setup_button_style(ui);

    let mut job = LayoutJob::default();

    job.append(
        " WS ",
        5.,
        TextFormat {
            color: theme.style().color().method().ws(),
            font_id: FontId::new(
                9.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            ),
            valign: Align::Center,
            background: theme.style().color().method().ws().gamma_multiply(0.12),
            expand_bg: 3.,
            ..Default::default()
        },
    );

    job.append(
        label.as_str(),
        10.,
        TextFormat {
            color: theme.style().color().text().primary().to_owned(),
            font_id: FontId::new(
                13.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    let select_button = build_entity_generic(job);

    let (mut child_ui, is_hovered) = draw_entity_frame(ui, is_selected, theme);

    let selection_btn_width = if is_hovered {
        ui.available_width() - 40.
    } else {
        ui.available_width()
    };

    let selection_response = child_ui.add_sized(vec2(selection_btn_width, 30.), select_button);

    let delete_response = if is_hovered {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            build_delete_button(selection_response.rect, ui, theme),
        ))
    } else {
        None
    };

    (selection_response, delete_response)
}

pub fn draw_request_add(ui: &mut Ui, state: &mut FrapiState, theme: &'_ FrapiTheme) {
    // Zero padding so the "+" is centered in the full 20x20 box (size unchanged).
    ui.style_mut().spacing.button_padding = vec2(0., 0.);
    let add_button_response = ui.add_sized(vec2(20., 20.), Button::new("+"));

    let popup_id = ui.make_persistent_id("add-entity");

    Popup::from_toggle_button_response(&add_button_response)
        .id(popup_id)
        .frame(
            Frame::default()
                .inner_margin(Margin::same(10))
                .fill(theme.style().color().panel().elevated())
                .stroke(Stroke::new(1., theme.style().color().border().default()))
                .corner_radius(CornerRadius::same(6)),
        )
        .show(|ui| {
            setup_request_add_popup_style(ui, theme);
            if ui
                .add_sized(
                    vec2(ui.available_width(), 20.),
                    build_add_menu_button("Request", theme),
                )
                .clicked()
            {
                state.action_add_client_request();
            };
            if ui
                .add_sized(
                    vec2(ui.available_width(), 20.),
                    build_add_menu_button("Websocket", theme),
                )
                .clicked()
            {
                state.action_add_client_websocket();
            };
            if ui
                .add_sized(
                    vec2(ui.available_width(), 20.),
                    build_add_menu_button("Folder", theme),
                )
                .clicked()
            {
                state.action_add_client_folder();
            };
        });
}
