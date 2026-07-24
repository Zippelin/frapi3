//! Drawing for the entity settings panel — the method/URL bar plus every
//! sub-tab (authentication, headers, body formats, connection settings) for both
//! requests and websockets.

use egui::ScrollArea;
use egui::{
    Align, Button, CentralPanel, Color32, ComboBox, CornerRadius, CursorIcon, FontFamily, FontId,
    FontSelection, Frame, Grid, Layout, Margin, Panel, Pos2, Rect, Response, RichText, Sense,
    Separator, Shape, Stroke, TextEdit, Ui, UiBuilder, vec2,
};

use crate::state::client::settings::HttpVersion;
use crate::state::client::websocket::WebsocketEntityData;
use crate::ui::page::client::entity_details::settings::widget::builder::{
    build_bool_switch, build_delete_button, build_sender, build_settings_label,
    build_settings_toggle_button, build_textedit_medium,
};
use crate::ui::page::client::entity_details::settings::widget::style::{
    setup_bool_switch, setup_message_item_button_style, setup_ws_add_button,
};
use crate::{
    i18n::t,
    state::{
        actions::FrapiAction,
        client::{
            Entity, EntityKind, NodeId, SelectedRequestEntitySettings,
            SelectedRequestEntitySettingsBody,
            request::{Authentication, Method, RequestEntityData},
        },
    },
    ui::{
        highlight,
        page::client::entity_details::responses::widget::text_view::draw_editable_text,
        page::client::entity_details::settings::{
            build_textedit,
            widget::{
                builder::{
                    build_breadcrumb_item, build_formatter, build_header_label,
                    build_header_row_add, build_header_row_delete, build_header_textedit,
                    build_settings_selector_body_button, build_settings_selector_button,
                    build_ws_add_button,
                },
                style::{
                    setup_breadcrumbs, setup_drop_down, setup_drop_down_popup, setup_formatter,
                    setup_headers_delete, setup_headers_textedit, setup_name_text_edit,
                    setup_settings_body_selector, setup_settings_selector,
                },
            },
        },
        placeholder_input,
        syntax::Language,
        theme::FrapiTheme,
    },
};

pub(super) mod builder;
pub(super) mod style;

// Draw all breadcrumbs with click events
/// The folder trail above the entity name; each segment selects that folder.
pub fn draw_breadcrumbs(
    parents_chain: Vec<(NodeId, Entity)>,
    ui: &mut Ui,
    actions: &mut Vec<FrapiAction>,
    theme: &FrapiTheme,
) {
    ui.horizontal(|ui| {
        setup_breadcrumbs(ui, theme);

        for i in 0..parents_chain.len() {
            let (id, entity) = &parents_chain[i];
            let name = match &entity.kind {
                EntityKind::Request(editable_entity) => &editable_entity.original().name,
                EntityKind::Websocket(editable_entity) => &editable_entity.original().name,
                EntityKind::Folder(editable_entity) => &editable_entity.original().name,
            };

            // Every crumb but the trailing one is an ancestor.
            let is_parent = i < parents_chain.len() - 1;
            let (icon, icon_color) = breadcrumb_icon(entity, theme);
            let breadcrumb = ui.add(build_breadcrumb_item(
                name.clone(),
                icon,
                icon_color,
                is_parent,
                theme,
            ));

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
            // Separator only between crumbs, not after the trailing one.
            if is_parent {
                ui.add_sized(vec2(1., 7.), Separator::default().vertical());
            }

            if breadcrumb.clicked() {
                actions.push(FrapiAction::Select(*id));
            }
        }
    });
}

/// The icon marking a crumb's entity kind, and its color.
///
/// Deliberately reuses the entity list's colors — blue folder, per-method
/// request, WS accent — so a crumb reads as the same thing as its row in the
/// list.
///
/// # Returns
/// `(glyph, color)`. The glyph only renders under `FontFamily::Monospace`; see
/// [`crate::state::icon`].
fn breadcrumb_icon(entity: &Entity, theme: &FrapiTheme) -> (String, Color32) {
    match &entity.kind {
        EntityKind::Folder(_) => (
            theme.icon().folder(),
            theme.style().color().accents().blue(),
        ),
        EntityKind::Request(editable_entity) => {
            let (color, _) = theme
                .style()
                .color()
                .method()
                .by_method(&editable_entity.original().method);
            (theme.icon().request(), color)
        }
        EntityKind::Websocket(_) => (
            theme.icon().websocket(),
            theme.style().color().method().ws(),
        ),
    }
}

/// The editable entity name.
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

/// The HTTP method dropdown, colored per method.
pub fn draw_method_combobox(entity: &mut RequestEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    setup_drop_down(ui, theme);

    let (text_color, _) = theme.style().color().method().by_method(&entity.method);
    ComboBox::from_id_salt("request-methods")
        .selected_text(
            RichText::new(entity.method.to_string().to_uppercase().to_string())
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

/// Draw Request Settings Tab Selector for Request
pub fn draw_request_settings_selector(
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
                &t("rs.authentication"),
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
                &t("common.headers"),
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
                &t("common.body"),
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
                &t("rs.settings"),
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

/// The Authentication tab: the scheme dropdown plus the fields it needs.
pub fn draw_authentication_settings(
    entity: &mut RequestEntityData,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label(t("rs.auth_type").to_uppercase(), theme));

    ui.add_space(10.);

    ScrollArea::vertical().show(ui, |ui| {
        setup_drop_down(ui, theme);

        let old_authentication = entity.authentication.to_string();

        ComboBox::from_id_salt("request-settings-authentication-list")
            .selected_text(
                RichText::new(entity.authentication.to_string().to_uppercase().to_string())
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

/// Basic auth fields (login + password).
pub fn draw_authentication_basic(
    login: &mut String,
    password: &mut String,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label("Basic Auth".into(), theme));

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        let mut login_lay = highlight::placeholder_layouter(theme, highlight::jb_mono(theme, 12.));
        let login_resp = ui.add_sized(
            vec2((ui.available_width() / 2.) - 10., 36.),
            build_textedit(login, theme, Some(&t("rs.login"))).layouter(&mut login_lay),
        );
        let login_edited = placeholder_input::autocomplete(ui, &login_resp, login, theme);
        glue_auth_field(ui, &login_resp, theme);
        if (login_resp.changed() || login_edited)
            && !actions.contains(&FrapiAction::SelectedAsChanged)
        {
            actions.push(FrapiAction::SelectedAsChanged);
        };
        let mut pass_lay = highlight::placeholder_layouter(theme, highlight::jb_mono(theme, 12.));
        let pass_resp = ui.add_sized(
            vec2(ui.available_width(), 36.),
            build_textedit(password, theme, Some(&t("rs.password"))).layouter(&mut pass_lay),
        );
        let pass_edited = placeholder_input::autocomplete(ui, &pass_resp, password, theme);
        glue_auth_field(ui, &pass_resp, theme);
        if (pass_resp.changed() || pass_edited)
            && !actions.contains(&FrapiAction::SelectedAsChanged)
        {
            actions.push(FrapiAction::SelectedAsChanged);
        }
    });
}

/// Glue an auth field's bottom to its completion popup (overlay fill, no border).
fn glue_auth_field(ui: &Ui, resp: &egui::Response, theme: &FrapiTheme) {
    placeholder_input::glue_field_bottom(
        ui,
        resp,
        theme.style().color().panel().overlay(),
        egui::Stroke::NONE,
        8.,
    );
}

/// Bearer auth field (token).
pub fn draw_authentication_bearer(
    token: &mut String,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add(build_header_label("Bearer Auth".into(), theme));

    let mut token_lay = highlight::placeholder_layouter(theme, highlight::jb_mono(theme, 12.));
    let token_resp = ui.add_sized(
        vec2(ui.available_width(), 36.),
        build_textedit(token, theme, Some(&t("rs.token"))).layouter(&mut token_lay),
    );
    let token_edited = placeholder_input::autocomplete(ui, &token_resp, token, theme);
    glue_auth_field(ui, &token_resp, theme);
    if (token_resp.changed() || token_edited) && !actions.contains(&FrapiAction::SelectedAsChanged)
    {
        actions.push(FrapiAction::SelectedAsChanged);
    };
}

/// The Headers tab for a request: the existing rows plus the draft row that
/// appends a new one.
pub fn draw_request_header_settings(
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
                                    build_header_label(t("common.header"), theme),
                                );
                            });

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_label(t("common.key"), theme),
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
                                let mut key_lay = highlight::placeholder_layouter(
                                    theme,
                                    highlight::jb_mono(theme, 12.),
                                );
                                let key_resp = ui.add_sized(
                                    vec2(first_column_width, 26.),
                                    build_header_textedit(header_key, theme).layouter(&mut key_lay),
                                );
                                let key_edited = placeholder_input::autocomplete(
                                    ui, &key_resp, header_key, theme,
                                );
                                if key_resp.changed() || key_edited {
                                    actions.push(FrapiAction::SelectedAsChanged);
                                };
                                let mut val_lay = highlight::placeholder_layouter(
                                    theme,
                                    highlight::jb_mono(theme, 12.),
                                );
                                let val_resp = ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_textedit(header_value, theme)
                                        .layouter(&mut val_lay),
                                );
                                let val_edited = placeholder_input::autocomplete(
                                    ui,
                                    &val_resp,
                                    header_value,
                                    theme,
                                );
                                if val_resp.changed() || val_edited {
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
                            let mut new_key_lay = highlight::placeholder_layouter(
                                theme,
                                highlight::jb_mono(theme, 12.),
                            );
                            let new_key_resp = ui.add_sized(
                                vec2(first_column_width, 26.),
                                build_header_textedit(&mut entity.headers_new_line.0, theme)
                                    .layouter(&mut new_key_lay),
                            );
                            placeholder_input::autocomplete(
                                ui,
                                &new_key_resp,
                                &mut entity.headers_new_line.0,
                                theme,
                            );
                            let mut new_val_lay = highlight::placeholder_layouter(
                                theme,
                                highlight::jb_mono(theme, 12.),
                            );
                            let new_val_resp = ui.add_sized(
                                vec2(second_column_width, 26.),
                                build_header_textedit(&mut entity.headers_new_line.1, theme)
                                    .layouter(&mut new_val_lay),
                            );
                            placeholder_input::autocomplete(
                                ui,
                                &new_val_resp,
                                &mut entity.headers_new_line.1,
                                theme,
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

/// The Headers tab for a websocket — the handshake headers.
pub fn draw_websocket_header_settings(
    entity: &mut WebsocketEntityData,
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
                                    build_header_label(t("common.header"), theme),
                                );
                            });

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_label(t("common.key"), theme),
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
                                let mut key_lay = highlight::placeholder_layouter(
                                    theme,
                                    highlight::jb_mono(theme, 12.),
                                );
                                let key_resp = ui.add_sized(
                                    vec2(first_column_width, 26.),
                                    build_header_textedit(header_key, theme).layouter(&mut key_lay),
                                );
                                let key_edited = placeholder_input::autocomplete(
                                    ui, &key_resp, header_key, theme,
                                );
                                if key_resp.changed() || key_edited {
                                    actions.push(FrapiAction::SelectedAsChanged);
                                };
                                let mut val_lay = highlight::placeholder_layouter(
                                    theme,
                                    highlight::jb_mono(theme, 12.),
                                );
                                let val_resp = ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_textedit(header_value, theme)
                                        .layouter(&mut val_lay),
                                );
                                let val_edited = placeholder_input::autocomplete(
                                    ui,
                                    &val_resp,
                                    header_value,
                                    theme,
                                );
                                if val_resp.changed() || val_edited {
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
                            let mut new_key_lay = highlight::placeholder_layouter(
                                theme,
                                highlight::jb_mono(theme, 12.),
                            );
                            let new_key_resp = ui.add_sized(
                                vec2(first_column_width, 26.),
                                build_header_textedit(&mut entity.headers_new_line.0, theme)
                                    .layouter(&mut new_key_lay),
                            );
                            placeholder_input::autocomplete(
                                ui,
                                &new_key_resp,
                                &mut entity.headers_new_line.0,
                                theme,
                            );
                            let mut new_val_lay = highlight::placeholder_layouter(
                                theme,
                                highlight::jb_mono(theme, 12.),
                            );
                            let new_val_resp = ui.add_sized(
                                vec2(second_column_width, 26.),
                                build_header_textedit(&mut entity.headers_new_line.1, theme)
                                    .layouter(&mut new_val_lay),
                            );
                            placeholder_input::autocomplete(
                                ui,
                                &new_val_resp,
                                &mut entity.headers_new_line.1,
                                theme,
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

/// The Body tab: the format selector (Raw/JSON/XML/HTML/Form), the editor for
/// the chosen format, and the Format button.
pub fn draw_body_settings(
    entity: &mut RequestEntityData,
    selected_body_part: SelectedRequestEntitySettingsBody,
    ui: &mut Ui,
    theme: &mut FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.add_space(12.);
    ui.add(build_header_label(
        t("rs.request_body").to_uppercase(),
        theme,
    ));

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
                    || selected_body_part == SelectedRequestEntitySettingsBody::Html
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

    // Gap between the body-type selector and the editor / form-data area.
    ui.add_space(10.);

    // FormData is a list of rows (fine under a normal ScrollArea); the text
    // bodies use the custom virtualized editor, which manages its own scroll and
    // must NOT be nested inside another ScrollArea (that would give it unbounded
    // height and defeat virtualization).
    match selected_body_part {
        SelectedRequestEntitySettingsBody::FormData => {
            ScrollArea::vertical().show(ui, |ui| {
                draw_form_data_settings_body(
                    &mut entity.body.form_data,
                    &mut entity.body.form_data_new_value,
                    ui,
                    theme,
                    actions,
                );
            });
        }
        SelectedRequestEntitySettingsBody::Json => {
            edit_request_body(
                ui,
                "req-body-json",
                &mut entity.body.json,
                Language::Json,
                theme,
                actions,
            );
        }
        SelectedRequestEntitySettingsBody::Xml => {
            edit_request_body(
                ui,
                "req-body-xml",
                &mut entity.body.xml,
                Language::Xml,
                theme,
                actions,
            );
        }
        SelectedRequestEntitySettingsBody::Raw => {
            edit_request_body(
                ui,
                "req-body-raw",
                &mut entity.body.raw,
                Language::None,
                theme,
                actions,
            );
        }
        SelectedRequestEntitySettingsBody::Html => {
            edit_request_body(
                ui,
                "req-body-html",
                &mut entity.body.html,
                Language::Html,
                theme,
                actions,
            );
        }
    }
}

/// Draw an editable request-body field and record a change action.
fn edit_request_body(
    ui: &mut Ui,
    id: &str,
    text: &mut String,
    lang: Language,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    if draw_editable_text(ui, id, text, lang, theme)
        && !actions.contains(&FrapiAction::SelectedAsChanged)
    {
        actions.push(FrapiAction::SelectedAsChanged);
    }
}

/// The Settings tab for a request: cookies, HTTP version, timeouts and retries.
pub fn draw_request_settings(
    entity: &mut RequestEntityData,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let settings = &mut entity.settings;
            draw_settings_toggle_row(
                &t("rs.use_cookies"),
                &mut settings.use_cookies,
                ui,
                theme,
                actions,
            );
            draw_settings_combo_row(
                &t("rs.http_version"),
                &mut settings.http_version,
                ui,
                theme,
                actions,
            );
            draw_settings_number_row(
                &t("rs.reconnect_attempts"),
                &mut settings.reconnect_attempts,
                0..=100,
                ui,
                theme,
                actions,
            );
            draw_settings_number_row(
                &t("rs.reconnect_timeout"),
                &mut settings.reconnect_timeout_ms,
                0..=600_000,
                ui,
                theme,
                actions,
            );
            draw_settings_number_row(
                &t("rs.request_timeout"),
                &mut settings.request_timeout_ms,
                0..=600_000,
                ui,
                theme,
                actions,
            );
        });
}

/// The Settings tab for a websocket: timeouts and reconnect behavior.
pub fn draw_websocket_settings(
    entity: &mut WebsocketEntityData,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let settings = &mut entity.settings;
            draw_settings_number_row(
                &t("rs.reconnect_attempts"),
                &mut settings.reconnect_attempts,
                0..=100,
                ui,
                theme,
                actions,
            );
            draw_settings_number_row(
                &t("rs.reconnect_timeout"),
                &mut settings.reconnect_timeout_ms,
                0..=600_000,
                ui,
                theme,
                actions,
            );
            draw_settings_number_row(
                &t("rs.request_timeout"),
                &mut settings.request_timeout_ms,
                0..=600_000,
                ui,
                theme,
                actions,
            );
        });
}

/// Mark the selected entity as changed (draft differs from original).
fn mark_settings_changed(actions: &mut Vec<FrapiAction>) {
    if !actions.contains(&FrapiAction::SelectedAsChanged) {
        actions.push(FrapiAction::SelectedAsChanged);
    }
}

/// Lay out one settings row: a plain label on the left, its widget aligned to
/// the right edge (values form their own right-aligned column).
fn settings_row(ui: &mut Ui, theme: &FrapiTheme, label: &str, widget: impl FnOnce(&mut Ui)) {
    // Leave roughly a third of the width empty on the right instead of docking
    // the value column against the edge.
    let right_gap = ui.available_width() / 3.;
    ui.horizontal(|ui| {
        ui.add_space(2.);
        ui.add(build_settings_label(label, theme));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(right_gap);
            widget(ui);
        });
    });
    ui.add_space(8.);
}

/// One label + numeric text-input row, styled like the auth-settings fields.
///
/// The `u32` value is edited through a string buffer kept in egui memory so the
/// field can be cleared/retyped; while unfocused the buffer resyncs to the
/// (clamped) value.
fn draw_settings_number_row(
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    settings_row(ui, theme, label, |ui| {
        let id = ui.make_persistent_id(("settings-number", label));
        let mut buffer: String = ui
            .data(|d| d.get_temp(id))
            .unwrap_or_else(|| value.to_string());

        let response = ui.add_sized(vec2(140., 34.), build_textedit(&mut buffer, theme, None));

        if response.changed()
            && let Ok(parsed) = buffer.trim().parse::<u32>()
        {
            let clamped = parsed.clamp(*range.start(), *range.end());
            if *value != clamped {
                *value = clamped;
                mark_settings_changed(actions);
            }
        }

        // While the field isn't being edited, mirror the (clamped) value.
        if !response.has_focus() {
            buffer = value.to_string();
        }
        ui.data_mut(|d| d.insert_temp(id, buffer));
    });
}

/// One label + toggle-button row.
fn draw_settings_toggle_row(
    label: &str,
    value: &mut bool,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    settings_row(ui, theme, label, |ui| {
        if ui
            .add(build_settings_toggle_button(*value, theme))
            .clicked()
        {
            *value = !*value;
            mark_settings_changed(actions);
        }
    });
}

/// One label + HTTP-version dropdown row.
fn draw_settings_combo_row(
    label: &str,
    value: &mut HttpVersion,
    ui: &mut Ui,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    settings_row(ui, theme, label, |ui| {
        if draw_http_version_combo(value, ui, theme) {
            mark_settings_changed(actions);
        }
    });
}

/// HTTP-version dropdown; returns `true` if the value changed.
fn draw_http_version_combo(value: &mut HttpVersion, ui: &mut Ui, theme: &FrapiTheme) -> bool {
    setup_drop_down(ui, theme);
    let before = value.to_string();
    ComboBox::from_id_salt("request-settings-http-version")
        .selected_text(
            RichText::new(value.to_string())
                .color(theme.style().color().text().primary())
                .size(12.)
                .family(FontFamily::Name(
                    theme.style().font().jb_mono_regular().into(),
                )),
        )
        .width(140.)
        .popup_style(setup_drop_down_popup(theme))
        .show_ui(ui, |ui| {
            for variant in [HttpVersion::Auto, HttpVersion::Http1, HttpVersion::Http2] {
                let label = RichText::new(variant.to_string());
                ui.selectable_value(value, variant, label);
            }
        });
    before != value.to_string()
}

/// The Form Data body editor: key/value rows plus the draft row.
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
                                    build_header_label(t("common.key"), theme),
                                );
                            });

                        Frame::new()
                            .fill(theme.style().color().panel().overlay())
                            .show(ui, |ui| {
                                ui.add_sized(
                                    vec2(second_column_width, 26.),
                                    build_header_label(t("common.value"), theme),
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

/// Draw Request Settings Tab Selector for Request
pub fn draw_websocket_settings_selector(
    current_selected: &SelectedRequestEntitySettings,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> Option<SelectedRequestEntitySettings> {
    let mut click_result = None;

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        setup_settings_body_selector(ui, theme);
        let body_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                &t("rs.message"),
                *current_selected == SelectedRequestEntitySettings::Body,
                theme,
            ),
        );
        if body_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Body);
        };
        let headers_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                &t("common.headers"),
                *current_selected == SelectedRequestEntitySettings::Headers,
                theme,
            ),
        );
        if headers_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Headers);
        };

        let settings_response = ui.add_sized(
            vec2(75., 36.),
            build_settings_selector_button(
                &t("rs.settings"),
                *current_selected == SelectedRequestEntitySettings::Settings,
                theme,
            ),
        );
        if settings_response.clicked() {
            click_result = Some(SelectedRequestEntitySettings::Settings);
        };

        // Draw underline
        let selected_rect = match current_selected {
            SelectedRequestEntitySettings::Authentication => Rect::ZERO,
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

/// The Message tab for a websocket: the message list and the editor for the
/// selected one.
pub fn draw_ws_body(
    entity: &mut WebsocketEntityData,
    selected_message: usize,
    is_connected: bool,
    ui: &mut Ui,
    theme: &mut FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    Panel::left("ws-message-panel")
        .show_separator_line(true)
        .max_size(ui.available_width() - 150.)
        .min_size(200.)
        .default_size(ui.available_width() - 150.)
        .frame(
            Frame::default()
                .inner_margin(Margin::same(6))
                .fill(Color32::TRANSPARENT)
                .corner_radius(CornerRadius::same(6)),
        )
        .show_inside(ui, |ui| {
            draw_ws_message(entity, selected_message, is_connected, ui, theme, actions);
        });
    CentralPanel::default()
        .frame(
            Frame::default()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin::same(6))
                .stroke(Stroke::new(1., theme.style().color().panel().overlay()))
                .corner_radius(CornerRadius::same(6)),
        )
        .show_inside(ui, |ui| {
            let mut corner = CornerRadius::default();
            corner.ne = 6;
            corner.nw = 6;

            Frame::new()
                .fill(theme.style().color().panel().base())
                .corner_radius(corner)
                .inner_margin(Margin::same(5))
                .show(ui, |ui| {
                    ui.set_height(30.);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.set_height(30.);
                        ui.add_sized(
                            vec2(50., 30.),
                            build_header_label(t("rs.variants").to_uppercase(), theme),
                        );

                        // Push the add button to the right edge of the row.
                        ui.add_space((ui.available_width() - 26.).max(0.));

                        setup_ws_add_button(ui, theme);
                        if ui
                            .add_sized(vec2(26., 26.), build_ws_add_button(theme))
                            .clicked()
                        {
                            actions.push(FrapiAction::AddWSMessage);
                        }
                    });
                });
            ScrollArea::vertical()
                .id_salt("ws-message-selector")
                .show(ui, |ui| {
                    for (i, message) in &mut entity.messages.iter().enumerate() {
                        let (select_response, delete_response) =
                            draw_message_item(ui, message.name(), selected_message == i, theme);

                        if select_response.clicked() {
                            actions.push(FrapiAction::SelectWSMessage(i));
                        }

                        if let Some(delete_response) = delete_response
                            && delete_response.clicked()
                        {
                            actions.push(FrapiAction::DeleteWSMessage(i));
                        }
                        ui.add_space(5.);
                    }
                })
        });
}

/// One row in the websocket message list; highlighted while selected.
fn draw_message_item(
    ui: &mut Ui,
    message: &String,
    is_selected: bool,
    theme: &FrapiTheme,
) -> (Response, Option<Response>) {
    setup_message_item_button_style(ui);
    let select_button = Button::new(
        RichText::new(message)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(10.),
    )
    .corner_radius(CornerRadius::ZERO)
    .truncate()
    .right_text("");

    let (mut child_ui, is_hovered) = draw_entity_frame(ui, is_selected, theme);

    let selection_btn_width = if is_hovered {
        ui.available_width() - 26.
    } else {
        ui.available_width()
    };

    let selection_response = child_ui.add_sized(vec2(selection_btn_width, 20.), select_button);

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
    let desired_size = vec2(ui.available_width(), 25.0);
    let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
    let is_hovered = ui.rect_contains_pointer(rect);

    let child_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );

    // Every item gets a fill distinct from the container background; selected
    // and hovered states are lifted further.
    let bg_color = if is_selected {
        theme.style().color().panel().overlay()
    } else if is_hovered {
        theme.style().color().panel().hover()
    } else {
        theme.style().color().panel().elevated()
    };

    let stroke = if is_selected {
        Stroke::new(1., theme.style().color().border().selection())
    } else {
        Stroke::NONE
    };

    ui.painter().rect_filled(rect, 4.0, bg_color);
    ui.painter()
        .rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Middle);
    (child_ui, is_hovered)
}

// Draw Message TextEdit area for Websocket Entity
/// The selected websocket message: its name, body editor and Send button.
fn draw_ws_message(
    entity: &mut WebsocketEntityData,
    selected_message: usize,
    is_connected: bool,
    ui: &mut Ui,
    theme: &mut FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let mut corner = CornerRadius::default();
    corner.ne = 6;
    corner.nw = 6;

    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    Frame::new()
        .fill(theme.style().color().panel().base())
        .corner_radius(corner)
        .inner_margin(Margin::same(5))
        .show(ui, |ui| {
            ui.set_height(30.);
            ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
                ui.set_height(30.);
                ui.add_sized(
                    vec2(50., 30.),
                    build_header_label(t("resp.message").to_uppercase(), theme),
                );
                let space = if is_connected { 170. } else { 90. };
                let left_space = ui.available_width() - space;

                ui.add_space(10.);

                if ui
                    .add_sized(
                        vec2(left_space, 30.),
                        build_textedit_medium(
                            entity.messages[selected_message].name_mut(),
                            theme,
                            Some(&t("rs.message_name")),
                        ),
                    )
                    .changed()
                {
                    actions.push(FrapiAction::SelectedAsChanged);
                };

                ui.add_space(10.);
                setup_formatter(ui, theme);

                if ui
                    .add_sized(vec2(70., 30.), build_formatter(theme))
                    .clicked()
                {
                    actions.push(FrapiAction::SelectedFormatBody(
                        SelectedRequestEntitySettingsBody::Json,
                    ));
                };

                if is_connected {
                    ui.add_space(10.);
                    if ui.add_sized(vec2(70., 30.), build_sender(theme)).clicked() {
                        actions.push(FrapiAction::SendSelectedWebsocketMessage);
                    };
                }

                ui.add_space(ui.available_width());
            });
        });

    // WebSocket message bodies default to JSON highlighting.
    if draw_editable_text(
        ui,
        format!("ws-message-body-{selected_message}"),
        entity.messages[selected_message].data_mut(),
        Language::Json,
        theme,
    ) && !actions.contains(&FrapiAction::SelectedAsChanged)
    {
        actions.push(FrapiAction::SelectedAsChanged);
    }
}
