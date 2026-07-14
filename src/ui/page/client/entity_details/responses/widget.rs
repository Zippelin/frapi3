use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, Frame, Grid, InnerResponse, Label, Layout,
    Margin, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, collapsing_header::CollapsingState,
    vec2,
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
                build_response_headers_cell, build_response_headers_title, build_response_raw_line,
                build_response_request_title, build_response_request_value,
                build_response_selector_button, build_textedit_settings_body_multiline,
            },
            style::{
                setup_body_textedit, setup_response_body_selector, setup_response_raw_text_style,
            },
        },
        theme::FrapiTheme,
    },
};

pub(super) mod builder;
pub(super) mod style;

// Draw List of Responses
pub fn draw_responses(entity: &mut Entity, ui: &mut Ui, theme: &mut FrapiTheme) {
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

            draw_response_header(
                response,
                is_hovered,
                collapsing_state.is_open(),
                &mut child_ui,
                theme,
            );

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
fn draw_response_folded_data(
    response: &mut ResponseEntityData,
    ui: &mut Ui,
    theme: &mut FrapiTheme,
) {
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
    let available_width = ui.available_width();

    let base_headers = vec![
        ("Url:".to_string(), response.request().url.clone()),
        (
            "Method:".to_string(),
            response.request().method.to_string().to_uppercase(),
        ),
        (
            "Authentication:".to_string(),
            response.request().authentication.to_string(),
        ),
    ];

    let heights = cached_header_heights(ui, "request-base", &base_headers, available_width, theme);

    ui.add(build_response_request_title("Saved Request Data", theme));
    ui.add_space(10.);
    TableBuilder::new(ui)
        .column(Column::auto())
        .column(Column::remainder())
        .id_salt("response-request-base")
        .striped(true)
        .header(30., |mut ui| {
            let first_col = ui.col(|ui| {
                let mut corner_radius = CornerRadius::default();
                corner_radius.nw = 6;
                corner_radius.sw = 6;
                Frame::new()
                    .fill(theme.style().color().panel().surface())
                    .inner_margin(Margin::same(5))
                    .corner_radius(corner_radius)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(build_response_request_title("Base", theme));
                    });
            });
            let mut corner_radius = CornerRadius::default();
            corner_radius.ne = 6;
            corner_radius.se = 6;
            ui.col(|ui| {
                Frame::new()
                    .fill(theme.style().color().panel().surface())
                    .corner_radius(corner_radius)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_height(first_col.0.height());
                    });
            });
        })
        .body(|mut ui| {
            for ((key, value), height) in base_headers.iter().zip(heights) {
                ui.row(height, |mut ui| {
                    ui.col(|ui| {
                        ui.add(build_response_request_title(key, theme));
                    });

                    ui.col(|ui| {
                        ui.add(build_response_request_value(value, theme));
                    });
                });
            }
        });

    ui.add_space(10.);
    let headers_heights = cached_header_heights(
        ui,
        "request-headers",
        &response.request().headers,
        available_width,
        theme,
    );

    TableBuilder::new(ui)
        .column(Column::auto().at_most(available_width / 2.))
        .column(Column::remainder())
        .id_salt("response-request-headers")
        .striped(true)
        .header(30., |mut ui| {
            let first_col = ui.col(|ui| {
                let mut corner_radius = CornerRadius::default();
                corner_radius.nw = 6;
                corner_radius.sw = 6;
                Frame::new()
                    .fill(theme.style().color().panel().surface())
                    .inner_margin(Margin::same(5))
                    .corner_radius(corner_radius)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(build_response_request_title("Headers", theme));
                    });
            });
            let mut corner_radius = CornerRadius::default();
            corner_radius.ne = 6;
            corner_radius.se = 6;
            ui.col(|ui| {
                Frame::new()
                    .fill(theme.style().color().panel().surface())
                    .corner_radius(corner_radius)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_height(first_col.0.height());
                    });
            });
        })
        .body(|mut ui| {
            for ((key, value), height) in response.request().headers.iter().zip(headers_heights) {
                ui.row(height, |mut ui| {
                    ui.col(|ui| {
                        ui.add(build_response_request_title(key, theme));
                    });

                    ui.col(|ui| {
                        ui.add(build_response_request_value(value, theme));
                    });
                });
            }
        });

    ui.add_space(10.);

    Frame::new()
        .fill(theme.style().color().panel().surface())
        .inner_margin(Margin::same(5))
        .corner_radius(CornerRadius::same(6))
        .show(ui, |ui| {
            ui.set_width(available_width - 10.);
            ui.set_height(15.);

            ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                ui.add(build_response_request_title("Body", theme));
            });
        });

    setup_body_textedit(ui, theme);
    match &response.request().body {
        FinalizedRequestBody::Raw(raw) => ui.vertical(|ui| {
            ui.add_space(5.);
            ui.add_sized(
                vec2(ui.available_width(), 100.),
                build_textedit_settings_body_multiline(&mut raw.clone(), theme),
            );
        }),
        FinalizedRequestBody::Json(json) => ui.vertical(|ui| {
            ui.add_space(5.);
            ui.add_sized(
                vec2(ui.available_width(), 100.),
                build_textedit_settings_body_multiline(&mut json.clone(), theme),
            );
        }),
        FinalizedRequestBody::Xml(xml) => ui.vertical(|ui| {
            ui.add_space(5.);
            ui.add_sized(
                vec2(ui.available_width(), 100.),
                build_textedit_settings_body_multiline(&mut xml.clone(), theme),
            );
        }),
        FinalizedRequestBody::Html(html) => ui.vertical(|ui| {
            ui.add_space(5.);
            ui.add_sized(
                vec2(ui.available_width(), 100.),
                build_textedit_settings_body_multiline(&mut html.clone(), theme),
            );
        }),
        FinalizedRequestBody::FormData(items) => Grid::new("response-request-body-form-data")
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
            }),
    };
}

fn draw_response_raw_text(response: &ResponseEntityData, ui: &mut Ui, theme: &mut FrapiTheme) {
    setup_response_raw_text_style(ui, theme);

    let text_color = theme.style().color().text().primary();
    let font = theme.style().font().jb_mono_regular();
    // let mut layout = theme.style_mut().highlight_default_layout();

    ui.horizontal(|ui| {
        ui.add_space(ui.available_width() - 110.);
        if ui
            .add_sized(
                vec2(100., 20.),
                Button::new("copy all")
                    .corner_radius(CornerRadius::same(5))
                    .fill(theme.style().color().panel().overlay()),
            )
            .clicked()
        {
            ui.copy_text(response.text().clone());
        }
    });
    ui.add_space(5.);

    let available_width = ui.available_width();

    let text_style = egui::TextStyle::Body;
    let row_height = ui.text_style_height(&text_style);
    let total_rows = (response.text().lines().count()).max(1);

    Frame::new()
        .fill(theme.style().color().panel().overlay())
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::same(5))
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(ui.make_persistent_id(format!(
                    "response-raw-scroll-{}-{}",
                    response.start_time(),
                    response.end_time()
                )))
                .show_rows(ui, row_height, total_rows, |ui, row_range| {
                    ui.set_width(available_width);
                    for i in row_range {
                        let line = response.text().lines().nth(i).unwrap_or("");
                        ui.horizontal(|ui| {
                            if ui
                                .add_sized(
                                    vec2(20., 20.),
                                    Label::new(i.to_string())
                                        .selectable(false)
                                        .sense(Sense::click()),
                                )
                                .double_clicked()
                            {
                                ui.copy_text(line.to_string());
                            };

                            ui.add(build_response_raw_line(line, text_color, font));
                        });
                    }
                });
        });
}

// Draw table of response headers
fn draw_response_headers(response: &ResponseEntityData, ui: &mut Ui, theme: &FrapiTheme) {
    let available_width = ui.available_width();

    let row_heights =
        cached_header_heights(ui, "response-headers", response.headers(), available_width, theme);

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
                        ui.set_width((available_width / 2.) - 10.);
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

// Draw response header item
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
                        RichText::new(format!("  {}  ", response.code()))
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

/// Memoized wrapper around [`calculate_headers_rows_max_height`].
///
/// Row heights only depend on the headers content and the wrap width
/// (`available_width`), and a response is immutable once received — so we
/// recompute (laying out every cell) only when the width or the content
/// actually changes, instead of on every frame. The result is cached in
/// egui temp memory keyed by a per-table `salt` plus (width, content hash),
/// which keeps the table drawn at the correct height after a resize or when
/// the response at a reused index changes.
fn cached_header_heights(
    ui: &mut Ui,
    salt: &str,
    headers: &Vec<(String, String)>,
    available_width: f32,
    theme: &FrapiTheme,
) -> Vec<f32> {
    use std::hash::{DefaultHasher, Hash, Hasher};

    let id = ui.make_persistent_id(("header-heights", salt));

    let mut hasher = DefaultHasher::new();
    headers.hash(&mut hasher);
    let content_hash = hasher.finish();

    if let Some((cached_width, cached_hash, cached)) =
        ui.data(|d| d.get_temp::<(u32, u64, Vec<f32>)>(id))
        && cached_width == available_width.to_bits()
        && cached_hash == content_hash
    {
        return cached;
    }

    let heights = calculate_headers_rows_max_height(headers, &available_width, ui, theme);
    ui.data_mut(|d| d.insert_temp(id, (available_width.to_bits(), content_hash, heights.clone())));
    heights
}

// Calculate max height for headers row, so we can draw proper table cells
fn calculate_headers_rows_max_height(
    headers: &Vec<(String, String)>,
    available_width: &f32,
    ui: &mut Ui,
    theme: &FrapiTheme,
) -> Vec<f32> {
    let font_id = egui::FontId::new(
        11.0,
        FontFamily::Name(theme.style().font().jb_mono_regular().into()),
    );

    headers
        .iter()
        .map(|(key, value)| {
            let key_height = ui.fonts_mut(|f| {
                f.layout(
                    key.to_string(),
                    font_id.clone(),
                    Color32::WHITE,
                    available_width / 2.,
                )
                .rect
                .height()
            });

            let value_height = ui.fonts_mut(|f| {
                f.layout(
                    value.to_string(),
                    font_id.clone(),
                    Color32::WHITE,
                    available_width / 2.,
                )
                .rect
                .height()
            });

            key_height.max(value_height)
        })
        .collect()
}
