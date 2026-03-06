use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, InnerResponse, Layout, Pos2, Rect,
    Response, RichText, Sense, Stroke, TextFormat, Ui, UiBuilder,
    collapsing_header::CollapsingState, text::LayoutJob, vec2,
};

use crate::{
    state::{
        FrapiState,
        client::{EntityKind, NodeId, request_data_model::Method},
    },
    ui::theme::FrapiTheme,
};

pub fn update_entities_tree(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    let root_id = state.data().client().tree().root().clone();

    let children = state
        .data()
        .client()
        .tree()
        .get_node(root_id)
        .map(|root| root.children().to_vec())
        .unwrap_or_default();

    for entity_id in children {
        if let Some((selection_response, delete_button_response)) =
            entity_item(ui, entity_id.clone(), state, theme)
        {
            if selection_response.clicked() {
                state.action_select(entity_id.clone());
            }

            if let Some(delete_button_response) = delete_button_response {
                if delete_button_response.clicked() {
                    state.action_unselect();
                }
            }
        }
    }
}

fn entity_item(
    ui: &mut Ui,
    id: NodeId,
    state: &mut FrapiState,
    theme: &FrapiTheme,
) -> Option<(Response, Option<Response>)> {
    let entity = state.data().client().tree().get_node(id)?.clone();

    match &entity.kind {
        EntityKind::Request(editable_entity) => {
            let response = draw_entity_request(
                editable_entity.original().name.clone(),
                editable_entity.original().method.clone(),
                *state.data().client().selected_entity_key() == Some(id),
                theme,
                ui,
            );

            Some(response)
        }
        EntityKind::Folder(editable_entity) => {
            let mut collapsing_state =
                CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id(id), false);

            let (header_response, delete_button_response) = draw_entity_folder_header(
                &mut collapsing_state,
                editable_entity.original().name.clone(),
                *state.data().client().selected_entity_key() == Some(id),
                theme,
                ui,
            );

            if header_response.inner.clicked() {
                state.action_select(id.clone());
            };

            if let Some(delete_button_response) = delete_button_response {
                if delete_button_response.clicked() {
                    state.action_unselect();
                }
            }

            let collapsing_state_response =
                collapsing_state.show_body_indented(&header_response.response, ui, |ui| {
                    for child_id in entity.children() {
                        if let Some((selection_response, delete_button_response)) =
                            entity_item(ui, child_id.clone(), state, theme)
                        {
                            if selection_response.clicked() {
                                state.action_select(child_id.clone());
                            }

                            if let Some(delete_button_response) = delete_button_response {
                                if delete_button_response.clicked() {
                                    state.action_unselect();
                                }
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

    let header_button = entity_generic(job);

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
            fold_button(collapsing_state.is_open(), theme),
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
            delete_button(header.response.rect, ui, theme),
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

    let (method_color, method_bg) = match method {
        Method::Get => (
            theme.style().color().method().get(),
            theme.style().color().method().get().gamma_multiply(0.12),
        ),
        Method::Post => (
            theme.style().color().method().post(),
            theme.style().color().method().post().gamma_multiply(0.12),
        ),
        Method::Put => (
            theme.style().color().method().put(),
            theme.style().color().method().put().gamma_multiply(0.12),
        ),
        Method::Patch => (
            theme.style().color().method().patch(),
            theme.style().color().method().patch().gamma_multiply(0.12),
        ),
        Method::Delete => (
            theme.style().color().method().delete(),
            theme.style().color().method().delete().gamma_multiply(0.12),
        ),
    };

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

    let select_button = entity_generic(job);

    let (mut child_ui, is_hovered) = draw_entity_frame(ui, is_selected, theme);

    let selection_btn_width = if is_hovered {
        ui.available_width() - 33.
    } else {
        ui.available_width()
    };

    let selection_response = child_ui.add_sized(vec2(selection_btn_width, 30.), select_button);

    let delete_response = if is_hovered {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            delete_button(selection_response.rect, ui, theme),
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
        "WS",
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
        0.,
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

    let select_button = entity_generic(job);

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
            delete_button(selection_response.rect, ui, theme),
        ))
    } else {
        None
    };

    (selection_response, delete_response)
}

/// Generic button for entity
fn entity_generic<'a>(job: LayoutJob) -> Button<'a> {
    Button::new(job)
        .corner_radius(CornerRadius::same(6))
        .truncate()
        .right_text("")
}

/// Creating fold button for folders entity
fn fold_button<'a>(is_open: bool, theme: &'a FrapiTheme) -> Button<'a> {
    let name = if is_open {
        theme.icon().right_bottom_triangle()
    } else {
        theme.icon().right_triangle()
    };
    Button::new(RichText::new(name).monospace())
        .fill(Color32::TRANSPARENT)
        .right_text("")
}

/// Creating delete button for folders entity.
/// Ui need for calculation probable position of button before it created.
fn delete_button<'a>(parent_rect: Rect, ui: &mut Ui, theme: &'a FrapiTheme) -> Button<'a> {
    let delete_button_rect = Rect {
        min: Pos2::new(parent_rect.max.x + 10., parent_rect.min.y + 5.),
        max: Pos2::new(parent_rect.max.x + 30., parent_rect.max.y - 5.),
    };
    let is_hovered = ui.rect_contains_pointer(delete_button_rect);
    let (fill, color) = if is_hovered {
        (
            theme.style().color().accents().red_bg(),
            theme.style().color().accents().red(),
        )
    } else {
        (Color32::TRANSPARENT, theme.style().color().text().muted())
    };

    Button::new(
        RichText::new("x")
            .font(FontId::new(14., FontFamily::Proportional))
            .color(color),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(4))
}

fn setup_fold_buttons(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
}

fn setup_button_style(ui: &mut Ui) {
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;
}
