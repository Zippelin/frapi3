//! Drawing for the Environment page: the container list (left) and the
//! selected container's name + key/value table (center).

use egui::{
    Align, FontFamily, FontId, Id, Layout, Response, ScrollArea, Sense, TextFormat, Ui,
    text::LayoutJob, vec2,
};

use crate::{
    i18n::t,
    state::{
        FrapiState,
        actions::FrapiAction,
        env::{EnvContainerData, EnvId, sanitize_name},
    },
    ui::{
        context_menu,
        data_table::{Column, DataTable},
        list_row,
        theme::FrapiTheme,
    },
};

pub(crate) mod builder;
pub(crate) mod style;

use builder::{
    build_add_button, build_case_toggle_button, build_empty_label, build_name_textedit,
    build_search_textedit, build_section_label,
};
use style::{setup_add_button, setup_name_input, setup_search_style};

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
    let can_paste = state.has_env_clipboard();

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
                context_menu::item_menu(
                    &select_resp,
                    &mut actions,
                    can_paste,
                    FrapiAction::CopyEnvContainer(id),
                    FrapiAction::PasteEnvContainer(id),
                    FrapiAction::DuplicateEnvContainer(id),
                    FrapiAction::DeleteEnvContainer(id),
                    theme,
                );
                if is_selected && selection_changed {
                    select_resp.scroll_to_me(Some(Align::Center));
                }
                if let Some(delete_resp) = delete_resp
                    && delete_resp.clicked()
                {
                    actions.push(FrapiAction::DeleteEnvContainer(id));
                }
            }

            // Right-click the empty area below the list to paste at the end.
            let empty = ui.allocate_response(ui.available_size(), Sense::click());
            context_menu::paste_menu(
                &empty,
                &mut actions,
                can_paste,
                FrapiAction::PasteEnvContainer(EnvId::default()),
                theme,
            );
        });

    state.push_actions(actions);
}

/// One container row: hover/selection background, left-aligned truncated name,
/// and (on hover) a red delete button. Shares the request/response list chrome
/// via [`list_row`].
///
/// # Returns
/// `(select, delete)`; `delete` is `None` unless the row is hovered.
fn draw_container_item(
    ui: &mut Ui,
    name: &str,
    is_selected: bool,
    theme: &FrapiTheme,
) -> (Response, Option<Response>) {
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

    list_row::row(ui, job, 30., is_selected, list_row::Delete::OnHover, theme)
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
    let mut changed = false;
    DataTable::new(
        "env-var-table",
        vec![Column::new(t("env.key")), Column::new(t("env.value"))],
    )
    .add_row(true)
    .show(ui, theme, |body| {
        for i in 0..data.vars.len() {
            if !row_matches(&data.vars[i].0, &data.vars[i].1, needle, ignore_case) {
                continue;
            }
            // Keys are sanitized (env placeholders reference them verbatim).
            if body.cell(&mut data.vars[i].0, "", false).changed {
                data.vars[i].0 = sanitize_name(&data.vars[i].0);
                changed = true;
            }
            if body.cell(&mut data.vars[i].1, "", false).changed {
                changed = true;
            }
            if body.delete() {
                actions.push(FrapiAction::DeleteEnvVar(i));
            }
            body.end_row();
        }

        // New-variable row: the last item in the list. Enter in either field
        // commits it, like the "+" (`AddEnvVar` no-ops on an empty/dup key).
        let key = body.cell(&mut data.new_var.0, &t("env.new_key"), false);
        if key.changed {
            data.new_var.0 = sanitize_name(&data.new_var.0);
        }
        let value = body.cell(&mut data.new_var.1, &t("env.new_value"), false);
        if body.add() || key.entered || value.entered {
            actions.push(FrapiAction::AddEnvVar);
        }
        body.end_row();
    });

    if changed {
        actions.push(FrapiAction::EnvContainerChanged);
    }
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
