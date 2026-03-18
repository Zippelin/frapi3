use std::f32;

use egui::{
    Align, Color32, CornerRadius, FontFamily, Frame, Grid, InnerResponse, Label, Layout, Margin,
    RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, collapsing_header::CollapsingState, vec2,
};
use egui_extras::{Column, TableBuilder};

use crate::{
    state::client::{
        Entity,
        response::{FinalizedRequestBody, ResponseEntityData, ResponseSection},
    },
    ui::{
        page::client::entity_details::responses::widget::{
            builder::{
                build_response_headers_cell, build_response_headers_title, build_response_raw_text,
                build_response_request_title, build_response_request_value,
                build_response_selector_button, build_textedit_settings_body_multiline,
            },
            style::{setup_response_body_selector, setup_response_raw_text_style},
        },
        theme::FrapiTheme,
    },
};

pub(super) mod builder;
pub(super) mod style;

// Draw List of Responses
pub fn draw_responses(entity: &mut Entity, ui: &mut Ui, theme: &FrapiTheme) {
    ScrollArea::vertical().show(ui, |ui| {
        for (i, response) in entity.responses.iter_mut().enumerate() {
            let mut collapsing_state = CollapsingState::load_with_default_open(
                ui.ctx(),
                ui.make_persistent_id(format!("response-{i}")),
                false,
            );

            // Calc Response Header future position
            let desired_size = vec2(ui.available_width(), 40.0);
            let (rect, _) = ui.allocate_exact_size(desired_size, Sense::all());
            let mut child_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );

            let is_hovered = ui.rect_contains_pointer(rect);
            let is_expanded = collapsing_state.is_open();

            draw_response_header(response, is_hovered, is_expanded, &mut child_ui, theme);

            if is_hovered && ui.input(|r| r.pointer.primary_clicked()) {
                collapsing_state.toggle(ui);
            }

            ui.style_mut().spacing.item_spacing = vec2(0., 0.);
            collapsing_state.show_body_unindented(ui, |ui| {
                ui.style_mut().spacing.item_spacing = vec2(0., 0.);

                let mut corner_radius = CornerRadius::default();
                corner_radius.se = 6;
                corner_radius.sw = 6;

                Frame::new()
                    .fill(theme.style().color().panel().elevated())
                    .corner_radius(corner_radius)
                    .stroke(Stroke::new(1., theme.style().color().border().subtle()))
                    .show(ui, |ui| {
                        ui.style_mut().spacing.item_spacing = vec2(0., 0.);
                        ui.set_width(ui.available_width());
                        ui.set_max_height(300.);

                        draw_response_folded_data(response, ui, theme);
                    });
            });

            ui.add_space(5.);
        }
    });
}

// Draw Response Unfolded Data
fn draw_response_folded_data(response: &mut ResponseEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    ui.add_space(10.);

    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        ui.add_space(10.);
        ui.style_mut().spacing.item_spacing = vec2(5., 0.);
        setup_response_body_selector(ui, theme);

        // Part of Response Section Selectors
        if ui
            .add_sized(
                vec2(80., 20.),
                build_response_selector_button(
                    "Response",
                    *response.section() == ResponseSection::Body,
                    theme,
                ),
            )
            .clicked()
        {
            response.set_section(ResponseSection::Body);
        };
        if ui
            .add_sized(
                vec2(80., 20.),
                build_response_selector_button(
                    "Headers",
                    *response.section() == ResponseSection::Headers,
                    theme,
                ),
            )
            .clicked()
        {
            response.set_section(ResponseSection::Headers);
        };
        if ui
            .add_sized(
                vec2(80., 20.),
                build_response_selector_button(
                    "Request",
                    *response.section() == ResponseSection::Request,
                    theme,
                ),
            )
            .clicked()
        {
            response.set_section(ResponseSection::Request);
        };
    });

    let available_width = ui.available_width();
    Frame::new().inner_margin(Margin::same(15)).show(ui, |ui| {
        ui.set_width(available_width - 50.);
        match response.section() {
            ResponseSection::Body => draw_response_raw_text(response, ui, theme),
            ResponseSection::Headers => draw_response_headers(response, ui, theme),
            ResponseSection::Request => draw_response_request(response, ui, theme),
        };
    });
}

fn draw_response_request(response: &ResponseEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    ui.add(build_response_request_title("Saved Request Data", theme));
    ui.add_space(10.);
    ScrollArea::vertical().show(ui, |ui| {
        Grid::new("response-request")
            .spacing(vec2(5., 1.))
            .striped(true)
            .num_columns(2)
            .show(ui, |ui| {
                // ui.set_width(available_width);

                ui.add(build_response_request_title("Url:", theme));
                // adding one time like this, so Grid will be stretched to full size
                ui.horizontal(|ui| {
                    ui.add(build_response_request_value(&response.request().url, theme));
                    ui.add_space(ui.available_width());
                });
                ui.end_row();

                ui.add(build_response_request_title("Method:", theme));
                ui.add(build_response_request_value(
                    &response.request().method.to_string().to_uppercase(),
                    theme,
                ));
                ui.end_row();

                ui.add(build_response_request_title("Authentication:", theme));
                ui.add(build_response_request_value(
                    &response.request().authentication.to_string(),
                    theme,
                ));
                ui.end_row();

                ui.add(build_response_request_title("Headers:", theme));

                Grid::new("response-request-headers")
                    .num_columns(2)
                    .striped(true)
                    .spacing(vec2(5., 5.))
                    .show(ui, |ui| {
                        for (header_key, header_value) in &response.request().headers {
                            ui.add(build_response_request_title(&header_key, theme));
                            ui.horizontal(|ui| {
                                ui.add(build_response_request_value(&header_value, theme));
                                ui.add_space(ui.available_width());
                            });
                            ui.end_row();
                        }
                    });
                ui.end_row();

                match &response.request().body {
                    FinalizedRequestBody::Raw(raw) => {
                        ui.add(build_response_request_title("Body(Raw):", theme));
                        ui.vertical(|ui| {
                            ui.add(build_response_request_title("RawData:", theme));
                            ui.add_space(5.);
                            ui.add_sized(
                                vec2(ui.available_width() - 10., 100.),
                                build_textedit_settings_body_multiline(&mut raw.clone(), theme),
                            );
                        })
                    }
                    FinalizedRequestBody::Json(json) => {
                        ui.add(build_response_request_title("Body(Json):", theme));
                        ui.vertical(|ui| {
                            ui.add(build_response_request_title("JsonData:", theme));
                            ui.add_space(5.);
                            ui.add_sized(
                                vec2(ui.available_width() - 10., 100.),
                                build_textedit_settings_body_multiline(&mut json.clone(), theme),
                            );
                        })
                    }
                    FinalizedRequestBody::Xml(xml) => {
                        ui.add(build_response_request_title("Body(Xml):", theme));
                        ui.vertical(|ui| {
                            ui.add(build_response_request_title("XmlData:", theme));
                            ui.add_space(5.);
                            ui.add_sized(
                                vec2(ui.available_width() - 10., 100.),
                                build_textedit_settings_body_multiline(&mut xml.clone(), theme),
                            );
                        })
                    }
                    FinalizedRequestBody::FormData(items) => {
                        ui.add(build_response_request_title("Body(FormData):", theme));
                        Grid::new("response-request-body-form-data")
                            .striped(true)
                            .spacing(vec2(5., 5.))
                            .num_columns(2)
                            .show(ui, |ui| {
                                for (key, value) in items {
                                    ui.add(build_response_request_title(key, theme));
                                    ui.horizontal(|ui| {
                                        ui.add(build_response_request_title(value, theme));
                                        ui.add_space(ui.available_width());
                                    });
                                    ui.end_row();
                                }
                            })
                    }
                };

                ui.end_row();
            });
    });
}

fn draw_response_raw_text(response: &ResponseEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    setup_response_raw_text_style(ui, theme);
    ui.add_sized(
        vec2(ui.available_width(), ui.available_height()),
        build_response_raw_text(&mut response.text().clone(), theme),
    );
}

fn draw_response_headers(response: &ResponseEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    let available_width = ui.available_width();

    // Calc heights for all rows.
    let font_id = egui::FontId::new(
        11.0,
        FontFamily::Name(theme.style().font().jb_mono_regular().into()),
    );
    let margin = 10.;

    // Считаем высоты СНАРУЖИ TableBuilder, пока ui доступен
    let row_heights: Vec<f32> = response
        .headers()
        .into_iter()
        .map(|(key, value)| {
            let key_height = ui.fonts(|f| {
                f.layout(
                    key.to_string(),
                    font_id.clone(),
                    Color32::WHITE,
                    available_width / 2.,
                )
                .rect
                .height()
            });

            let value_height = ui.fonts(|f| {
                f.layout(
                    value.to_string(),
                    font_id.clone(),
                    Color32::WHITE,
                    available_width / 2.,
                )
                .rect
                .height()
            });

            key_height.max(value_height) + margin
        })
        .collect();

    ui.set_width(available_width - 50.);
    TableBuilder::new(ui)
        .column(Column::exact(available_width / 2.))
        .column(Column::exact(available_width / 2.))
        .header(26., |mut ui| {
            ui.col(|ui| {
                let mut left_corner_radius = CornerRadius::default();
                left_corner_radius.nw = 6;
                Frame::new()
                    .fill(theme.style().color().panel().overlay())
                    .corner_radius(left_corner_radius)
                    .inner_margin(Margin::same(5))
                    .show(ui, |ui| {
                        ui.set_width(available_width / 2.);
                        ui.add(build_response_headers_title("Header", theme));
                    });
            });

            ui.col(|ui| {
                let mut right_corner_radius = CornerRadius::default();
                right_corner_radius.ne = 6;
                Frame::new()
                    .fill(theme.style().color().panel().overlay())
                    .inner_margin(Margin::same(5))
                    .corner_radius(right_corner_radius)
                    .show(ui, |ui| {
                        ui.set_width(available_width / 2.);
                        ui.add(build_response_headers_title("Key", theme));
                    });
            });
        })
        .body(|mut ui| {
            for ((header_key, header_value), row_height) in
                response.headers().iter().zip(row_heights)
            {
                ui.row(row_height + 10., |mut ui| {
                    ui.col(|ui| {
                        let mut margin = Margin::default();
                        margin.top = 1;
                        margin.left = 0;
                        margin.bottom = 1;
                        margin.right = 1;
                        Frame::new()
                            .fill(theme.style().color().panel().hover())
                            .inner_margin(Margin::symmetric(5, 5))
                            .outer_margin(margin)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_min_height(row_height);
                                ui.add(build_response_headers_cell(header_key, theme));
                            });
                    });
                    let mut margin = Margin::default();
                    margin.top = 1;
                    margin.left = 1;
                    margin.bottom = 1;
                    margin.right = 0;
                    ui.col(|ui| {
                        Frame::new()
                            .fill(theme.style().color().panel().hover())
                            .inner_margin(Margin::symmetric(5, 5))
                            .outer_margin(margin)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_min_height(row_height);
                                ui.add(build_response_headers_cell(header_value, theme));
                            });
                    });
                });
            }
        });
}

// Draw response header
pub fn draw_response_header(
    response: &ResponseEntityData,
    is_hovered: bool,
    is_expanded: bool,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> InnerResponse<()> {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
        ui.style_mut().spacing.item_spacing = vec2(0., 0.);
        let corner_radius = if is_expanded {
            ui.style_mut().spacing.item_spacing = vec2(0., 0.);
            let mut corner_radius = CornerRadius::default();
            corner_radius.ne = 6;
            corner_radius.nw = 6;
            corner_radius
        } else {
            CornerRadius::same(6)
        };
        Frame::new()
            .inner_margin(Margin::same(5))
            .fill(if is_hovered {
                theme.style().color().panel().hover()
            } else {
                theme.style().color().panel().elevated()
            })
            .corner_radius(corner_radius)
            .stroke(Stroke::new(1., theme.style().color().border().subtle()))
            .show(ui, |ui| {
                ui.style_mut().spacing.item_spacing = vec2(0., 0.);
                ui.add_sized(
                    vec2(200., 30.),
                    Label::new(
                        RichText::new(response.start_time())
                            .color(theme.style().color().text().muted())
                            .size(12.)
                            .family(FontFamily::Name(
                                theme.style().font().jb_mono_regular().into(),
                            )),
                    )
                    .selectable(false),
                );
                ui.add_space(10.);

                let (color, bg) = theme
                    .style()
                    .color()
                    .method()
                    .by_method(&response.request().method);

                ui.add_sized(
                    vec2(50., 30.),
                    Label::new(
                        RichText::new(format!(
                            "  {}  ",
                            response.request().method.to_string().to_uppercase()
                        ))
                        .size(10.)
                        .color(color)
                        .background_color(bg)
                        .family(FontFamily::Name(
                            theme.style().font().jb_mono_regular().into(),
                        )),
                    )
                    .selectable(false),
                );

                ui.add_space(10.);

                ui.add_sized(
                    vec2(50., 30.),
                    Label::new(
                        RichText::new(response.request().url.clone())
                            .size(11.)
                            .color(theme.style().color().text().secondary())
                            .family(FontFamily::Name(
                                theme.style().font().jb_mono_regular().into(),
                            )),
                    ),
                );

                ui.add_space(ui.available_width() - 200.);

                let (color, bg) = theme
                    .style()
                    .color()
                    .response_code()
                    .by_code(*response.code());

                ui.add_sized(
                    vec2(50., 30.),
                    Label::new(
                        RichText::new(format!("  {}  ", response.code().to_string()))
                            .size(10.)
                            .color(color)
                            .background_color(bg)
                            .family(FontFamily::Name(
                                theme.style().font().jb_mono_regular().into(),
                            )),
                    )
                    .selectable(false),
                );

                ui.add_space(10.);

                ui.add_sized(
                    vec2(50., 30.),
                    Label::new(
                        RichText::new(format!("{}ms", response.time_delta()))
                            .size(10.)
                            .color(theme.style().color().text().muted())
                            .family(FontFamily::Name(
                                theme.style().font().jb_mono_regular().into(),
                            )),
                    )
                    .selectable(false),
                );

                ui.add_space(ui.available_width());
            });
    })
}
