//! Drawing for the Environment page: the container list (left) and the
//! selected container's name + key/value table (center).

use egui::{
    Align, Color32, CornerRadius, FontFamily, FontId, Frame, Grid, Id, Layout, Margin, Response,
    ScrollArea, Sense, Stroke, StrokeKind, TextFormat, Ui, UiBuilder, text::LayoutJob, vec2,
};

use crate::{
    i18n::t,
    state::{
        FrapiState,
        actions::FrapiAction,
        env::{EnvContainerData, EnvId, sanitize_name},
    },
    ui::theme::FrapiTheme,
};

pub(crate) mod builder;
pub(crate) mod style;

use builder::{
    build_add_button, build_case_toggle_button, build_cell_textedit, build_column_label,
    build_container_item, build_empty_label, build_list_delete_button, build_name_textedit,
    build_row_delete_button, build_search_textedit, build_section_label,
};
use style::{
    setup_add_button, setup_inputs, setup_item_button, setup_name_input, setup_row_delete,
    setup_search_style,
};

/// Left panel: heading + add button, a search box, and the scrollable list of
/// containers with per-row select and delete.
pub(crate) fn draw_container_list(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    let mut actions: Vec<FrapiAction> = vec![];

    // Heading row: "ENVIRONMENTS" + a "+" add button on the right.
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 20.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(build_section_label(t("env.title").to_uppercase(), theme));
            ui.add_space(ui.available_width() - 24.);
            setup_add_button(ui, theme);
            if ui.add(build_add_button(theme)).clicked() {
                actions.push(FrapiAction::AddEnvContainer);
            }
        },
    );
    ui.add_space(10.);

    // Search box.
    setup_search_style(ui, theme);
    ui.add_sized(
        vec2(ui.available_width(), 26.),
        build_search_textedit(
            state.data_mut().env_mut().filter_mut(),
            &t("env.search_containers"),
            theme,
        ),
    );
    ui.add_space(8.);

    // Snapshot the visible rows (name + selection) before drawing.
    let needle = state.data().env().filter().to_lowercase();
    let selected = state.data().env().selected();
    let rows: Vec<(EnvId, String)> = state
        .data()
        .env()
        .iter()
        .filter(|(_, c)| needle.is_empty() || c.data().name.to_lowercase().contains(&needle))
        .map(|(id, c)| (id, c.data().name.clone()))
        .collect();

    // When the selection changed since last frame, scroll the newly selected row
    // into view (so a freshly added container isn't left off-screen).
    let prev_id = Id::new("env-list-prev-selected");
    let prev_selected = ui.data(|d| d.get_temp::<Option<EnvId>>(prev_id)).flatten();
    let selection_changed = selected != prev_selected;
    ui.data_mut(|d| d.insert_temp(prev_id, selected));

    ScrollArea::vertical()
        .id_salt("env-container-list")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.style_mut().spacing.item_spacing.y = 4.;
            for (id, name) in rows {
                let is_selected = selected == Some(id);
                let (select_resp, delete_resp) = draw_container_item(ui, &name, is_selected, theme);
                if select_resp.clicked() {
                    actions.push(FrapiAction::SelectEnvContainer(id));
                }
                if is_selected && selection_changed {
                    select_resp.scroll_to_me(Some(Align::Center));
                }
                if let Some(delete_resp) = delete_resp
                    && delete_resp.clicked()
                {
                    actions.push(FrapiAction::DeleteEnvContainer(id));
                }
            }
        });

    state.push_actions(actions);
}

/// One container row: hover/selection background, left-aligned truncated name,
/// and (on hover) a red delete button — mirrors the request list rows.
///
/// # Returns
/// `(select, delete)`; `delete` is `None` unless the row is hovered.
fn draw_container_item(
    ui: &mut Ui,
    name: &str,
    is_selected: bool,
    theme: &FrapiTheme,
) -> (Response, Option<Response>) {
    setup_item_button(ui);

    let label = if name.is_empty() {
        t("env.unnamed")
    } else {
        name.to_owned()
    };
    let mut job = LayoutJob::default();
    job.append(
        &label,
        8.,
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

    // Fixed-height row, hover/selection painted by hand (see the request list's
    // `draw_entity_frame`).
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::hover());
    let is_hovered = ui.rect_contains_pointer(rect);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );

    let bg = if is_selected || is_hovered {
        theme.style().color().panel().overlay()
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if is_selected {
        Stroke::new(1., theme.style().color().border().selection())
    } else {
        Stroke::NONE
    };
    ui.painter().rect_filled(rect, 6.0, bg);
    ui.painter()
        .rect_stroke(rect, 6.0, stroke, StrokeKind::Middle);

    let select_w = if is_hovered {
        (ui.available_width() - 36.).max(30.)
    } else {
        ui.available_width()
    };
    let select_resp = child.add_sized(vec2(select_w, 30.), build_container_item(job));

    let delete_resp = if is_hovered {
        Some(child.add_sized(
            vec2(20., 20.),
            build_list_delete_button(select_resp.rect, ui, theme),
        ))
    } else {
        None
    };

    (select_resp, delete_resp)
}

/// Center panel: the selected container's name and key/value table, or an
/// empty-state message when nothing is selected.
pub(crate) fn draw_editor(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    if state.data().env().get_selected().is_none() {
        draw_empty(ui, &t("env.empty_no_selection"), theme);
        return;
    }

    let mut actions: Vec<FrapiAction> = vec![];

    // --- Name field (edits the container draft) -----------------------------
    if let Some(container) = state.data_mut().env_mut().get_selected_mut() {
        container.begin_edit();
        if let Some(data) = container.editable_mut().draft_mut() {
            setup_name_input(ui, theme);
            let resp = ui.add_sized(
                vec2(ui.available_width(), 36.),
                build_name_textedit(&mut data.name, theme),
            );
            if resp.changed() {
                data.name = sanitize_name(&data.name);
                actions.push(FrapiAction::EnvContainerChanged);
            }
        }
    }
    ui.add_space(12.);

    // --- Table search + ignore-case toggle ----------------------------------
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        setup_search_style(ui, theme);
        let search_w = (ui.available_width() - 40.).max(80.);
        ui.add_sized(
            vec2(search_w, 26.),
            build_search_textedit(
                state.data_mut().env_mut().var_filter_mut(),
                &t("env.search_vars"),
                theme,
            ),
        );
        let active = state.data().env().var_filter_ignore_case();
        if ui.add(build_case_toggle_button(active, theme)).clicked() {
            state.push_actions(vec![FrapiAction::ToggleEnvVarFilterCase]);
        }
    });
    ui.add_space(10.);

    // --- Table (existing rows + trailing new-variable row) ------------------
    let needle = state.data().env().var_filter().to_string();
    let ignore_case = state.data().env().var_filter_ignore_case();
    if let Some(container) = state.data_mut().env_mut().get_selected_mut() {
        container.begin_edit();
        if let Some(data) = container.editable_mut().draft_mut() {
            draw_var_table(ui, data, &needle, ignore_case, theme, &mut actions);
        }
    }

    state.push_actions(actions);
}

/// The key/value table. Header labels sit above a scrollable content grid whose
/// last row is the "new variable" input — the same structure and framing as the
/// request headers table (elevated cells, 1px overlay gridlines).
fn draw_var_table(
    ui: &mut Ui,
    data: &mut EnvContainerData,
    needle: &str,
    ignore_case: bool,
    theme: &FrapiTheme,
    actions: &mut Vec<FrapiAction>,
) {
    let available_width = ui.available_width();
    let delete_w = 26.;
    let cell_w = ((available_width - delete_w - 6.) / 2.).max(70.);
    let overlay = theme.style().color().panel().overlay();

    ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
        ui.style_mut().spacing.item_spacing = vec2(0., 0.);

        // Header labels (rounded top).
        let mut corner = CornerRadius::ZERO;
        corner.nw = 6;
        corner.ne = 6;
        Frame::new()
            .fill(overlay)
            .inner_margin(Margin::same(1))
            .corner_radius(corner)
            .show(ui, |ui| {
                Grid::new("env-var-labels")
                    .spacing(vec2(1., 1.))
                    .show(ui, |ui| {
                        cell_label(ui, &t("env.key"), cell_w, theme);
                        cell_label(ui, &t("env.value"), cell_w, theme);
                        cell_label(ui, "", delete_w, theme);
                        ui.end_row();
                    });
            });

        // Scrollable content: existing rows then the new-variable row.
        ScrollArea::vertical()
            .id_salt("env-var-table")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::new()
                    .fill(overlay)
                    .inner_margin(Margin::same(1))
                    .show(ui, |ui| {
                        Grid::new("env-var-content")
                            .spacing(vec2(1., 1.))
                            .show(ui, |ui| {
                                setup_inputs(ui, theme);
                                let mut changed = false;
                                for i in 0..data.vars.len() {
                                    if !row_matches(
                                        &data.vars[i].0,
                                        &data.vars[i].1,
                                        needle,
                                        ignore_case,
                                    ) {
                                        continue;
                                    }
                                    if ui
                                        .add_sized(
                                            vec2(cell_w, 30.),
                                            build_cell_textedit(&mut data.vars[i].0, "", theme),
                                        )
                                        .changed()
                                    {
                                        data.vars[i].0 = sanitize_name(&data.vars[i].0);
                                        changed = true;
                                    }
                                    if ui
                                        .add_sized(
                                            vec2(cell_w, 30.),
                                            build_cell_textedit(&mut data.vars[i].1, "", theme),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    setup_row_delete(ui, theme);
                                    if ui
                                        .add_sized(
                                            vec2(delete_w, 30.),
                                            build_row_delete_button(theme),
                                        )
                                        .clicked()
                                    {
                                        actions.push(FrapiAction::DeleteEnvVar(i));
                                    }
                                    ui.end_row();
                                }
                                if changed {
                                    actions.push(FrapiAction::EnvContainerChanged);
                                }

                                // New-variable row: the last item in the list.
                                setup_inputs(ui, theme);
                                let new_key_resp = ui.add_sized(
                                    vec2(cell_w, 30.),
                                    build_cell_textedit(
                                        &mut data.new_var.0,
                                        &t("env.new_key"),
                                        theme,
                                    ),
                                );
                                if new_key_resp.changed() {
                                    data.new_var.0 = sanitize_name(&data.new_var.0);
                                }
                                let new_val_resp = ui.add_sized(
                                    vec2(cell_w, 30.),
                                    build_cell_textedit(
                                        &mut data.new_var.1,
                                        &t("env.new_value"),
                                        theme,
                                    ),
                                );
                                setup_add_button(ui, theme);
                                let add_clicked = ui
                                    .add_sized(vec2(delete_w, 30.), build_add_button(theme))
                                    .clicked();
                                // Enter in either field commits the row, like the
                                // "+" button (`AddEnvVar` no-ops on an empty/dup key).
                                let submitted =
                                    enter_pressed(&new_key_resp) || enter_pressed(&new_val_resp);
                                if add_clicked || submitted {
                                    actions.push(FrapiAction::AddEnvVar);
                                }
                                ui.end_row();
                            });
                    });
            });
    });
}

/// Whether the user pressed Enter to submit a single-line field (it loses focus
/// on the same frame the Enter key is registered).
fn enter_pressed(resp: &egui::Response) -> bool {
    resp.lost_focus() && resp.ctx.input(|i| i.key_pressed(egui::Key::Enter))
}

/// One header-label cell, on the overlay fill so it reads as part of the grid.
fn cell_label(ui: &mut Ui, text: &str, width: f32, theme: &FrapiTheme) {
    Frame::new()
        .fill(theme.style().color().panel().overlay())
        .show(ui, |ui| {
            ui.add_sized(vec2(width, 24.), build_column_label(text, theme));
        });
}

/// Whether a row passes the table search needle.
fn row_matches(key: &str, value: &str, needle: &str, ignore_case: bool) -> bool {
    if needle.is_empty() {
        return true;
    }
    if ignore_case {
        let n = needle.to_lowercase();
        key.to_lowercase().contains(&n) || value.to_lowercase().contains(&n)
    } else {
        key.contains(needle) || value.contains(needle)
    }
}

/// Center an empty-state message in the panel.
fn draw_empty(ui: &mut Ui, text: &str, theme: &FrapiTheme) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() / 2. - 20.).max(0.));
        ui.add(build_empty_label(text, theme));
    });
}
