use egui::{
    Align, ComboBox, CornerRadius, CursorIcon, FontFamily, FontId, FontSelection, Frame, Grid,
    Layout, Margin, Pos2, Response, RichText, Separator, Shape, Stroke, TextEdit, Ui, vec2,
};
use egui::{Label, ScrollArea};

use crate::ui::page::client::entity_details::settings::widget::builder::build_bool_switch;
use crate::ui::page::client::entity_details::settings::widget::style::setup_bool_switch;
use crate::{
    state::{
        actions::FrapiAction,
        client::{
            Entity, EntityKind, NodeId, SelectedRequestEntitySettings,
            SelectedRequestEntitySettingsBody,
            request::{Authentication, Method, RequestEntityData},
        },
    },
    ui::{
        page::client::entity_details::settings::{
            build_textedit,
            widget::{
                builder::{
                    build_breadcrumb_item, build_formatter, build_header_label,
                    build_header_row_add, build_header_row_delete, build_header_textedit,
                    build_settings_selector_body_button, build_settings_selector_button,
                    build_textedit_settings_body_multiline,
                },
                style::{
                    setup_breadcrumbs_separator, setup_drop_down, setup_drop_down_popup,
                    setup_formatter, setup_headers_delete, setup_headers_textedit,
                    setup_name_text_edit, setup_settings_body_selector,
                    setup_settings_body_textedit, setup_settings_selector,
                },
            },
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

pub fn draw_entity_name(entity: &mut Entity, ui: &mut Ui, theme: &FrapiTheme) -> Response {
    let name = match &mut entity.kind {
        EntityKind::Request(editable_entity) => &mut editable_entity.draft_mut().unwrap().name,
        EntityKind::Websocket(editable_entity) => &mut editable_entity.draft_mut().unwrap().name,
        EntityKind::Folder(editable_entity) => &mut editable_entity.draft_mut().unwrap().name,
    };

    setup_name_text_edit(ui, theme);

    ui.add_sized(
        vec2(ui.available_width(), 36.),
        TextEdit::singleline(name)
            .margin(Margin::same(12))
            .text_color(theme.style().color().text().primary())
            .font(FontSelection::FontId(FontId::new(
                16.,
                FontFamily::Name(theme.style().font().syne_bold().into()),
            )))
            .background_color(theme.style().color().panel().elevated()),
    )
}

pub fn draw_method_combobox(entity: &mut RequestEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    setup_drop_down(ui, theme);

    let (text_color, _) = theme.style().color().method().by_method(&entity.method);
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
        .popup_style(setup_drop_down_popup(theme))
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut entity.method,
                Method::Get,
                RichText::new("Get".to_uppercase()).color(theme.style().color().method().get()),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Post,
                RichText::new("Post".to_uppercase()).color(theme.style().color().method().post()),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Put,
                RichText::new("Put".to_uppercase()).color(theme.style().color().method().put()),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Patch,
                RichText::new("Patch".to_uppercase()).color(theme.style().color().method().patch()),
            );
            ui.selectable_value(
                &mut entity.method,
                Method::Delete,
                RichText::new("Delete".to_uppercase())
                    .color(theme.style().color().method().delete()),
            );
        });
}

/// Draw Request Settings Tab Selector
pub fn draw_settings_selector(
    current_selected: &SelectedRequestEntitySettings,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> Option<SelectedRequestEntitySettings> {
    let mut click_result = None;

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        setup_settings_body_selector(ui, theme);

        let auth_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                "Authentication",
                *current_selected == SelectedRequestEntitySettings::Authentication,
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
                *current_selected == SelectedRequestEntitySettings::Headers,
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
                *current_selected == SelectedRequestEntitySettings::Body,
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
                *current_selected == SelectedRequestEntitySettings::Settings,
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

pub fn draw_authentication_settings(
    entity: &mut RequestEntityData,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label(
        "Authentication type".to_uppercase(),
        theme,
    ));

    ui.add_space(10.);

    ScrollArea::vertical().show(ui, |ui| {
        setup_drop_down(ui, theme);

        let old_authentication = entity.authentication.to_string();

        ComboBox::from_id_salt("request-settings-authentication-list")
            .selected_text(
                RichText::new(format!(
                    "{}",
                    entity.authentication.to_string().to_uppercase()
                ))
                .color(theme.style().color().text().primary())
                .size(12.)
                .family(FontFamily::Name(
                    theme.style().font().jb_mono_regular().into(),
                )),
            )
            .width(ui.available_width() / 2.)
            .popup_style(setup_drop_down_popup(theme))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut entity.authentication,
                    Authentication::none(),
                    RichText::new("None".to_uppercase()),
                );
                ui.selectable_value(
                    &mut entity.authentication,
                    Authentication::default_basic(),
                    RichText::new("Basic".to_uppercase()),
                );
                ui.selectable_value(
                    &mut entity.authentication,
                    Authentication::default_bearer(),
                    RichText::new("Bearer".to_uppercase()),
                );
            });

        // Register changes for Auth drop down change
        if old_authentication != entity.authentication.to_string()
            && !actions.contains(&FrapiAction::SelectedAsChanged)
        {
            actions.push(FrapiAction::SelectedAsChanged);
        }

        ui.add_space(10.);

        match &mut entity.authentication {
            Authentication::None => {}
            Authentication::Bearer(token) => draw_authentication_bearer(token, ui, theme, actions),
            Authentication::Basic { login, password } => {
                draw_authentication_basic(login, password, ui, theme, actions)
            }
        }
    });
}

pub fn draw_authentication_basic(
    login: &mut String,
    password: &mut String,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label("Basic Auth".into(), theme));

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        if ui
            .add_sized(
                vec2((ui.available_width() / 2.) - 10., 36.),
                build_textedit(login, theme, Some("Login")),
            )
            .changed()
            && !actions.contains(&FrapiAction::SelectedAsChanged)
        {
            actions.push(FrapiAction::SelectedAsChanged);
        };
        if ui
            .add_sized(
                vec2(ui.available_width(), 36.),
                build_textedit(password, theme, Some("Password")),
            )
            .changed()
            && !actions.contains(&FrapiAction::SelectedAsChanged)
        {
            actions.push(FrapiAction::SelectedAsChanged);
        }
    });
}

pub fn draw_authentication_bearer(
    token: &mut String,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label("Bearer Auth".into(), theme));

    if ui
        .add_sized(
            vec2(ui.available_width(), 36.),
            build_textedit(token, theme, Some("Token")),
        )
        .changed()
        && !actions.contains(&FrapiAction::SelectedAsChanged)
    {
        actions.push(FrapiAction::SelectedAsChanged);
    };
}

pub fn draw_header_settings(
    entity: &mut RequestEntityData,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let available_width = ui.available_width();
    ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
        ui.style_mut().spacing.item_spacing = vec2(0., 0.);
        let mut corner_radius = CornerRadius::default();
        corner_radius.ne = 6;
        corner_radius.nw = 6;
        corner_radius.se = 0;
        corner_radius.sw = 0;

        // Headers of table
        Frame::new()
            .fill(theme.style().color().panel().overlay())
            .inner_margin(Margin::same(1))
            .corner_radius(corner_radius)
            .show(ui, |ui| {
                Grid::new("request-entity-headers-labels")
                    .spacing(vec2(1., 1.))
                    .show(ui, |ui| {
                        let first_column_width = available_width / 2.;
                        let second_column_width = (available_width / 2.) - 36.;
                        setup_headers_textedit(ui, theme);

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(first_column_width, 26.),
                                    build_header_label("Header".into(), theme),
                                );
                            });

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_label("Key".into(), theme),
                                );
                            });

                        ui.end_row();
                    });
            });

        // Content of table
        ScrollArea::vertical().show(ui, |ui| {
            Frame::new()
                .fill(theme.style().color().panel().overlay())
                .inner_margin(Margin::same(1))
                .corner_radius(CornerRadius::ZERO)
                .show(ui, |ui| {
                    Grid::new("request-entity-headers-content")
                        .spacing(vec2(1., 1.))
                        .show(ui, |ui| {
                            let first_column_width = available_width / 2.;
                            let second_column_width = (available_width / 2.) - 76.;

                            for (i, (is_active, header_key, header_value)) in
                                &mut entity.headers.iter_mut().enumerate()
                            {
                                setup_bool_switch(ui, theme);
                                if ui
                                    .add_sized(vec2(10., 26.), build_bool_switch(is_active, theme))
                                    .changed()
                                {
                                    actions.push(FrapiAction::SelectedAsChanged);
                                };

                                setup_headers_textedit(ui, theme);
                                if ui
                                    .add_sized(
                                        vec2(first_column_width, 26.),
                                        build_header_textedit(header_key, theme),
                                    )
                                    .changed()
                                {
                                    actions.push(FrapiAction::SelectedAsChanged);
                                };
                                if ui
                                    .add_sized(
                                        vec2(second_column_width, 26.),
                                        build_header_textedit(header_value, theme),
                                    )
                                    .changed()
                                {
                                    actions.push(FrapiAction::SelectedAsChanged);
                                };

                                setup_headers_delete(ui, theme);
                                if ui
                                    .add_sized(vec2(26., 26.), build_header_row_delete(theme))
                                    .clicked()
                                {
                                    actions.push(FrapiAction::DeleteRequestHeader(i));
                                };
                                ui.end_row();
                            }

                            ui.allocate_space(vec2(10., 26.));
                            setup_headers_textedit(ui, theme);
                            ui.add_sized(
                                vec2(first_column_width, 26.),
                                build_header_textedit(&mut entity.headers_new_line.0, theme),
                            );
                            ui.add_sized(
                                vec2(second_column_width, 26.),
                                build_header_textedit(&mut entity.headers_new_line.1, theme),
                            );

                            if ui
                                .add_sized(vec2(26., 26.), build_header_row_add(theme))
                                .clicked()
                            {
                                actions.push(FrapiAction::AddRequestHeader);
                            };
                            ui.end_row();
                        });
                })
        });
    });
}

// TODO: resolve - if body size ot big application hangs.
pub fn draw_body_settings(
    entity: &mut RequestEntityData,
    selected_body_part: SelectedRequestEntitySettingsBody,
    ui: &mut Ui,
    theme: &mut FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label("Request body".to_uppercase(), theme));

    let mut corner = CornerRadius::default();
    corner.ne = 6;
    corner.nw = 6;

    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    Frame::new()
        .fill(theme.style().color().panel().base())
        .corner_radius(corner)
        .inner_margin(Margin::same(5))
        .show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
                setup_settings_selector(ui, theme);

                ui.add_space(5.);
                if ui
                    .add_sized(
                        vec2(70., 30.),
                        build_settings_selector_body_button(
                            "JSON",
                            selected_body_part == SelectedRequestEntitySettingsBody::Json,
                            theme,
                        ),
                    )
                    .clicked()
                {
                    actions.push(FrapiAction::SwitchRequestSettingsBody(
                        SelectedRequestEntitySettingsBody::Json,
                    ));
                };

                if ui
                    .add_sized(
                        vec2(70., 30.),
                        build_settings_selector_body_button(
                            "XML",
                            selected_body_part == SelectedRequestEntitySettingsBody::Xml,
                            theme,
                        ),
                    )
                    .clicked()
                {
                    actions.push(FrapiAction::SwitchRequestSettingsBody(
                        SelectedRequestEntitySettingsBody::Xml,
                    ));
                };

                if ui
                    .add_sized(
                        vec2(70., 30.),
                        build_settings_selector_body_button(
                            "HTML",
                            selected_body_part == SelectedRequestEntitySettingsBody::Html,
                            theme,
                        ),
                    )
                    .clicked()
                {
                    actions.push(FrapiAction::SwitchRequestSettingsBody(
                        SelectedRequestEntitySettingsBody::Html,
                    ));
                };

                if ui
                    .add_sized(
                        vec2(70., 30.),
                        build_settings_selector_body_button(
                            "Form Data",
                            selected_body_part == SelectedRequestEntitySettingsBody::FormData,
                            theme,
                        ),
                    )
                    .clicked()
                {
                    actions.push(FrapiAction::SwitchRequestSettingsBody(
                        SelectedRequestEntitySettingsBody::FormData,
                    ));
                };

                if ui
                    .add_sized(
                        vec2(70., 30.),
                        build_settings_selector_body_button(
                            "Raw",
                            selected_body_part == SelectedRequestEntitySettingsBody::Raw,
                            theme,
                        ),
                    )
                    .clicked()
                {
                    actions.push(FrapiAction::SwitchRequestSettingsBody(
                        SelectedRequestEntitySettingsBody::Raw,
                    ));
                };

                if selected_body_part == SelectedRequestEntitySettingsBody::Json
                    || selected_body_part == SelectedRequestEntitySettingsBody::Xml
                {
                    ui.add_space(ui.available_width() - 90.);

                    setup_formatter(ui, theme);
                    if ui
                        .add_sized(vec2(70., 30.), build_formatter(theme))
                        .clicked()
                    {
                        actions.push(FrapiAction::SelectedFormatBody(selected_body_part.clone()));
                    };
                }

                ui.add_space(ui.available_width());
            })
        });

    ScrollArea::vertical().show(ui, |ui| {
        let text_color = theme.style().color().accents().green().clone();
        let font_family = theme.style().font().jb_mono_regular().clone();
        let background_color = theme.style().color().panel().overlay().clone();

        match selected_body_part {
            SelectedRequestEntitySettingsBody::FormData => {
                draw_form_data_settings_body(
                    &mut entity.body.form_data,
                    &mut entity.body.form_data_new_value,
                    ui,
                    theme,
                    actions,
                );
            }
            SelectedRequestEntitySettingsBody::Json => {
                setup_settings_body_textedit(ui, theme);
                let mut layout = theme.style_mut().highlight_json_layout();
                if ui
                    .add_sized(
                        vec2(ui.available_width(), 300.),
                        build_textedit_settings_body_multiline(
                            &mut entity.body.json,
                            text_color,
                            font_family,
                            background_color,
                            Some(&mut layout),
                        ),
                    )
                    .changed()
                    && !actions.contains(&FrapiAction::SelectedAsChanged)
                {
                    actions.push(FrapiAction::SelectedAsChanged);
                };
            }
            SelectedRequestEntitySettingsBody::Xml => {
                setup_settings_body_textedit(ui, theme);
                let mut layout = theme.style_mut().highlight_xml_layout();
                if ui
                    .add_sized(
                        vec2(ui.available_width(), 300.),
                        build_textedit_settings_body_multiline(
                            &mut entity.body.xml,
                            text_color,
                            font_family,
                            background_color,
                            Some(&mut layout),
                        ),
                    )
                    .changed()
                    && !actions.contains(&FrapiAction::SelectedAsChanged)
                {
                    actions.push(FrapiAction::SelectedAsChanged);
                };
            }
            SelectedRequestEntitySettingsBody::Raw => {
                setup_settings_body_textedit(ui, theme);
                if ui
                    .add_sized(
                        vec2(ui.available_width(), 300.),
                        build_textedit_settings_body_multiline(
                            &mut entity.body.raw,
                            text_color,
                            font_family,
                            background_color,
                            None,
                        ),
                    )
                    .changed()
                    && !actions.contains(&FrapiAction::SelectedAsChanged)
                {
                    actions.push(FrapiAction::SelectedAsChanged);
                };
            }
            SelectedRequestEntitySettingsBody::Html => {
                setup_settings_body_textedit(ui, theme);
                let mut layout = theme.style_mut().highlight_html_layout();
                if ui
                    .add_sized(
                        vec2(ui.available_width(), 300.),
                        build_textedit_settings_body_multiline(
                            &mut entity.body.html,
                            text_color,
                            font_family,
                            background_color,
                            Some(&mut layout),
                        ),
                    )
                    .changed()
                    && !actions.contains(&FrapiAction::SelectedAsChanged)
                {
                    actions.push(FrapiAction::SelectedAsChanged);
                };
            }
        }
    });
}

pub fn draw_request_settings(
    entity: &mut RequestEntityData,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let _ = actions;
    let _ = theme;
    let _ = entity;
    ui.add(Label::new("Settings tab. To be developed"));
}

pub fn draw_form_data_settings_body(
    form_data: &mut Vec<(String, String)>,
    form_data_new_value: &mut (String, String),
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let available_width = ui.available_width();
    ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
        ui.style_mut().spacing.item_spacing = vec2(0., 0.);

        // Headers of table
        Frame::new()
            .fill(theme.style().color().panel().overlay())
            .inner_margin(Margin::same(1))
            .corner_radius(CornerRadius::ZERO)
            .show(ui, |ui| {
                Grid::new("request-entity-body-formdata-title")
                    .spacing(vec2(1., 1.))
                    .num_columns(3)
                    .show(ui, |ui| {
                        let first_column_width = available_width / 2.;
                        let second_column_width = (available_width / 2.) - 36.;
                        setup_headers_textedit(ui, theme);

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(first_column_width, 26.),
                                    build_header_label("Key".into(), theme),
                                );
                            });

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_label("Value".into(), theme),
                                );
                            });

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                            });
                        ui.end_row();
                    });
            });

        // Content of table
        ScrollArea::vertical().show(ui, |ui| {
            Frame::new()
                .fill(theme.style().color().panel().overlay())
                .inner_margin(Margin::same(1))
                .corner_radius(CornerRadius::ZERO)
                .show(ui, |ui| {
                    Grid::new("request-entity-body-formdata-content")
                        .spacing(vec2(1., 1.))
                        .show(ui, |ui| {
                            let first_column_width = available_width / 2.;
                            let second_column_width = (available_width / 2.) - 30.;
                            setup_headers_textedit(ui, theme);

                            for (i, (key, value)) in &mut form_data.iter_mut().enumerate() {
                                ui.add_sized(
                                    vec2(first_column_width, 26.),
                                    build_header_textedit(key, theme),
                                );
                                ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_textedit(value, theme),
                                );

                                setup_headers_delete(ui, theme);
                                if ui
                                    .add_sized(vec2(26., 26.), build_header_row_delete(theme))
                                    .clicked()
                                {
                                    actions.push(FrapiAction::DeleteRequestFormBodyRow(i));
                                };
                                ui.end_row();
                            }

                            if ui
                                .add_sized(
                                    vec2(first_column_width, 26.),
                                    build_header_textedit(&mut form_data_new_value.0, theme),
                                )
                                .changed()
                            {
                                actions.push(FrapiAction::AddRequestFormBodyRow);
                            };
                            if ui
                                .add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_textedit(&mut form_data_new_value.1, theme),
                                )
                                .changed()
                            {
                                actions.push(FrapiAction::AddRequestFormBodyRow);
                            };

                            ui.end_row();
                        });
                })
        });
    });
}
