//! Drawing for the request list: the entity tree, its drag-and-drop, and the "+"
//! create menu.
//!
//! Drag-and-drop resolves centrally rather than per row. Each row records its
//! geometry into a `DropSlot` while drawing; afterwards `resolve_drop` picks a
//! single target from the pointer position, which avoids the overlapping hit
//! areas (and the flicker) that per-row hit-testing produced.

use egui::{
    Align, Button, CornerRadius, CursorIcon, DragAndDrop, FontFamily, FontId, Id, InnerResponse,
    LayerId, Layout, Order, Popup, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextFormat, Ui,
    collapsing_header::CollapsingState, pos2, text::LayoutJob, vec2,
};

use crate::{
    i18n::t,
    state::{
        FrapiState,
        client::{Entity, EntityKind, NodeId, request::Method},
    },
    ui::{
        list_row,
        page::client::entity_list::widget::{
            builder::{
                build_entity_generic, build_fold_button, build_header_label, build_search_textedit,
            },
            style::{
                setup_button_style, setup_fold_buttons, setup_request_add_style,
                setup_textedit_search_style,
            },
        },
        theme::FrapiTheme,
    },
};

pub(super) mod builder;
pub(super) mod style;

/// Draw the whole list: header, search box, the entity tree, and the
/// drag-and-drop overlays.
///
/// Runs in one pass per frame: rows are drawn (collecting their geometry), then
/// the drop target, spring-loading and drag preview are resolved from that
/// geometry — hence the ordering here.
pub fn draw_entities_tree(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    let root_id = *state.data().client().tree().root();

    // Rotate the drop-gap target: this frame opens the slot computed last frame
    // (immediate mode can't reserve a gap before an item it hasn't drawn yet).
    ui.ctx().data_mut(|d| {
        let last = d.get_temp::<DropGap>(drop_gap_cur_id()).unwrap_or_default();
        d.insert_temp(drop_gap_prev_id(), last);
        d.insert_temp(drop_gap_cur_id(), DropGap(None));
    });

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
            ui.add(build_header_label(
                t("common.requests").to_uppercase(),
                theme,
            ));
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

    // Collect every visible row's geometry, then resolve a single drop target.
    let mut slots: Vec<DropSlot> = vec![];
    for entity_id in children {
        if let Some((selection_response, delete_button_response)) =
            draw_entity_item(ui, entity_id, state, theme, &mut slots)
        {
            if selection_response.clicked() {
                state.action_select(entity_id);
            }

            if let Some(delete_button_response) = delete_button_response
                && delete_button_response.clicked()
            {
                state.action_delete(entity_id);
            }
        }
    }

    resolve_drop(ui, state, &slots, root_id, theme);

    // Spring-loaded folders: hovering a collapsed folder while dragging opens it.
    spring_load_folders(ui, &slots);

    // Floating preview of the dragged item, following the cursor.
    draw_drag_preview(ui, state, theme);

    // Right-click the empty area below the list to paste at the root.
    let empty = ui.allocate_response(ui.available_size(), Sense::click());
    Popup::context_menu(&empty)
        .frame(crate::ui::dropdown::popup_frame(theme))
        .style(crate::ui::dropdown::menu_popup_style(theme))
        .show(|ui| {
            crate::ui::context_menu::style_menu(ui, theme);
            let can_paste = state.has_client_clipboard();
            if ui
                .add_enabled(can_paste, Button::new(t("common.paste")))
                .clicked()
            {
                state.action_paste_client_entity(root_id);
            }
        });
}

/// One visible row's geometry, used to resolve the drop target after layout.
struct DropSlot {
    id: NodeId,
    rect: Rect,
    parent: Option<NodeId>,
    is_folder: bool,
}

/// Publish the row's id as the DnD payload while it is being dragged.
fn handle_drag_source(ui: &Ui, response: &Response, id: NodeId) {
    if response.dragged() {
        DragAndDrop::set_payload(ui.ctx(), id);
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
}

/// What to paint for the resolved drop target, carrying the row rect it is
/// drawn against.
enum DropIndicator {
    /// Outline a folder the item would go inside.
    Into(Rect),
    /// A line above this row.
    Before(Rect),
    /// A line below the last row; `None` when the list is empty.
    AfterLast(Option<Rect>),
}

/// Resolve a single drop target from the pointer and the collected row geometry,
/// draw one indicator, remember the reflow slot, and apply the move on release.
fn resolve_drop(
    ui: &Ui,
    state: &mut FrapiState,
    slots: &[DropSlot],
    root_id: NodeId,
    theme: &FrapiTheme,
) {
    let Some(dragged) = DragAndDrop::payload::<NodeId>(ui.ctx()) else {
        return;
    };
    let dragged = *dragged;
    let Some(pos) = ui.ctx().pointer_latest_pos() else {
        return;
    };
    // Ignore drops released outside the list.
    if !ui.clip_rect().contains(pos) {
        return;
    }

    // 1) Into a folder: pointer over the middle band of a folder row.
    let into = slots.iter().find(|s| {
        s.is_folder && s.rect.contains(pos) && {
            let rel = ((pos.y - s.rect.top()) / s.rect.height().max(1.)).clamp(0., 1.);
            (0.28..=0.72).contains(&rel)
        }
    });

    // 2) Otherwise an insertion gap: before the first row whose centre is below
    //    the pointer, else append to the end of the root list.
    let (new_parent, before, indicator) = if let Some(folder) = into {
        (folder.id, None, DropIndicator::Into(folder.rect))
    } else {
        match slots.iter().find(|s| s.rect.center().y > pos.y) {
            Some(s) => (
                s.parent.unwrap_or(root_id),
                Some(s.id),
                DropIndicator::Before(s.rect),
            ),
            None => (
                root_id,
                None,
                DropIndicator::AfterLast(slots.last().map(|s| s.rect)),
            ),
        }
    };

    // Reject cycles / self / no-ops.
    if dragged == new_parent
        || before == Some(dragged)
        || state
            .data()
            .client()
            .tree()
            .is_ancestor(dragged, new_parent)
    {
        return;
    }

    // Open a slot before `before` next frame (only meaningful for before-insert).
    ui.ctx()
        .data_mut(|d| d.insert_temp(drop_gap_cur_id(), DropGap(before)));

    // A single indicator.
    let stroke = Stroke::new(2., theme.style().color().accents().blue());
    let painter = ui.painter();
    match indicator {
        DropIndicator::Into(r) => {
            painter.rect_stroke(r, 6., stroke, StrokeKind::Inside);
        }
        DropIndicator::Before(r) => {
            painter.hline(r.x_range(), r.top() - 3., stroke);
        }
        DropIndicator::AfterLast(Some(r)) => {
            painter.hline(r.x_range(), r.bottom() + 3., stroke);
        }
        DropIndicator::AfterLast(None) => {}
    }

    if ui.input(|i| i.pointer.any_released()) {
        DragAndDrop::clear_payload(ui.ctx());
        state.action_move(dragged, new_parent, before);
    }
}

/// Spring-loaded folders: while dragging, hovering a collapsed folder for
/// [`SPRING_LOAD_DELAY`] seconds opens it so you can drop deeper.
const SPRING_LOAD_DELAY: f64 = 1.0;

/// Open a collapsed folder the pointer has hovered over long enough mid-drag.
///
/// The timer lives in egui memory keyed by folder, and resets when the pointer
/// moves to a different folder or off the list. Repaints are requested while
/// counting down, so the delay elapses even if the pointer never moves.
fn spring_load_folders(ui: &Ui, slots: &[DropSlot]) {
    let key = Id::new("entity-spring-load");
    if !DragAndDrop::has_payload_of_type::<NodeId>(ui.ctx()) {
        ui.ctx().data_mut(|d| d.remove::<(NodeId, f64)>(key));
        return;
    }
    let Some(pos) = ui.ctx().pointer_latest_pos() else {
        return;
    };

    // Collapsed folder currently under the pointer.
    let hovered = slots.iter().find(|s| {
        s.is_folder
            && s.rect.contains(pos)
            && CollapsingState::load(ui.ctx(), crate::state::client::folder_collapsing_id(s.id))
                .map(|c| !c.is_open())
                .unwrap_or(false)
    });

    let Some(folder) = hovered else {
        ui.ctx().data_mut(|d| d.remove::<(NodeId, f64)>(key));
        return;
    };

    let now = ui.ctx().input(|i| i.time);
    match ui.ctx().data(|d| d.get_temp::<(NodeId, f64)>(key)) {
        // Same folder held long enough — open it and reset.
        Some((prev, start)) if prev == folder.id && now - start >= SPRING_LOAD_DELAY => {
            let mut state = CollapsingState::load_with_default_open(
                ui.ctx(),
                crate::state::client::folder_collapsing_id(folder.id),
                false,
            );
            state.set_open(true);
            state.store(ui.ctx());
            ui.ctx().data_mut(|d| d.remove::<(NodeId, f64)>(key));
        }
        // Still counting down for the same folder.
        Some((prev, _)) if prev == folder.id => {
            ui.ctx().request_repaint();
        }
        // Newly hovered folder — start the timer.
        _ => {
            ui.ctx().data_mut(|d| d.insert_temp(key, (folder.id, now)));
            ui.ctx().request_repaint();
        }
    }
}

/// Height of the slot opened at the pending drop position.
const DROP_GAP_OPEN: f32 = 8.;

/// The item a dropped node would land before (opens a visual slot). Stored in
/// egui memory across frames.
#[derive(Clone, Copy, Default)]
struct DropGap(Option<NodeId>);

/// Memory key for the gap to open *this* frame (computed last frame).
fn drop_gap_prev_id() -> Id {
    Id::new("entity-drop-gap-prev")
}

/// Memory key for the gap being computed this frame, applied next frame.
///
/// The two keys exist because immediate mode can't reserve space before a row it
/// hasn't drawn yet: the target is resolved after layout, so the gap is carried
/// over and opened on the following frame.
fn drop_gap_cur_id() -> Id {
    Id::new("entity-drop-gap-cur")
}

/// The entity's display name, whatever its kind.
fn entity_name(entity: &Entity) -> String {
    match &entity.kind {
        EntityKind::Request(e) => e.current().name.clone(),
        EntityKind::Websocket(e) => e.current().name.clone(),
        EntityKind::Folder(e) => e.current().name.clone(),
    }
}

/// Paint a small label of the dragged item next to the cursor (the "drag image"
/// egui doesn't provide for a manually-set payload).
fn draw_drag_preview(ui: &Ui, state: &FrapiState, theme: &FrapiTheme) {
    let Some(dragged) = DragAndDrop::payload::<NodeId>(ui.ctx()) else {
        return;
    };
    let Some(pos) = ui.ctx().pointer_latest_pos() else {
        return;
    };
    let name = state
        .data()
        .client()
        .tree()
        .get_node(*dragged)
        .map(entity_name)
        .unwrap_or_default();
    if name.trim().is_empty() {
        return;
    }

    let painter = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Tooltip, Id::new("entity-drag-preview")));
    let color = theme.style().color().text().primary();
    let galley = painter.layout_no_wrap(
        name,
        FontId::new(
            13.,
            FontFamily::Name(theme.style().font().dm_sans_regular().into()),
        ),
        color,
    );
    let pad = vec2(10., 6.);
    let rect = Rect::from_min_size(pos + vec2(14., 6.), galley.size() + pad * 2.);
    painter.rect_filled(rect, 6., theme.style().color().panel().elevated());
    painter.rect_stroke(
        rect,
        6.,
        Stroke::new(1., theme.style().color().accents().blue()),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + pad, galley, color);
}

/// Attach the right-click context menu (copy / paste / duplicate / delete) to a
/// row's response. Paste is disabled unless a client entity is on the clipboard.
/// Styled like the app's other dropdowns.
fn entity_context_menu(response: &Response, id: NodeId, state: &mut FrapiState, theme: &FrapiTheme) {
    let menu = Popup::context_menu(response)
        .frame(crate::ui::dropdown::popup_frame(theme))
        .style(crate::ui::dropdown::menu_popup_style(theme))
        .show(|ui| {
            crate::ui::context_menu::style_menu(ui, theme);
            if ui.button(t("common.copy")).clicked() {
                state.action_copy_client_entity(id);
            }
            let can_paste = state.has_client_clipboard();
            if ui
                .add_enabled(can_paste, Button::new(t("common.paste")))
                .clicked()
            {
                state.action_paste_client_entity(id);
            }
            if ui.button(t("common.duplicate")).clicked() {
                state.action_duplicate_client_entity(id);
            }
            ui.separator();
            if ui.button(t("common.delete")).clicked() {
                state.action_delete(id);
            }
        });
    // Outline the row while its menu is open — a visual mark only, not a real
    // selection (which would open the entity in the details panel).
    if menu.is_some() {
        crate::ui::context_menu::highlight_row(response, theme);
    }
}

/// Draw one row (and, for an open folder, its children recursively).
///
/// Also pumps the entity's worker and applies the search filter, since both need
/// the tree node this already has in hand.
///
/// # Arguments
/// * `slots` - collects this row's geometry for the later drop resolution.
///
/// # Returns
/// `(selection, delete)` responses, or `None` when the row is filtered out —
/// in which case nothing was drawn and no slot was recorded.
fn draw_entity_item(
    ui: &mut Ui,
    id: NodeId,
    state: &mut FrapiState,
    theme: &FrapiTheme,
    slots: &mut Vec<DropSlot>,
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

    // Open a slot above this item when a drag would land right before it.
    let gap_before = ui
        .ctx()
        .data(|d| d.get_temp::<DropGap>(drop_gap_prev_id()))
        .unwrap_or_default()
        .0;
    if gap_before == Some(id) {
        ui.add_space(DROP_GAP_OPEN);
    }

    match &entity.kind {
        EntityKind::Request(editable_entity) => {
            let (select_response, delete_response, rect) = draw_entity_request(
                editable_entity.original().name.clone(),
                editable_entity.original().method.clone(),
                selected_key == Some(id),
                entity.is_changed(),
                theme,
                ui,
            );

            handle_drag_source(ui, &select_response, id);
            entity_context_menu(&select_response, id, state, theme);
            slots.push(DropSlot {
                id,
                rect,
                parent: entity.parent().copied(),
                is_folder: false,
            });

            Some((select_response, delete_response))
        }
        EntityKind::Folder(editable_entity) => {
            let mut collapsing_state = CollapsingState::load_with_default_open(
                ui.ctx(),
                crate::state::client::folder_collapsing_id(id),
                false,
            );

            let (header_response, delete_button_response, rect) = draw_entity_folder_header(
                &mut collapsing_state,
                editable_entity.original().name.clone(),
                selected_key == Some(id),
                entity.is_changed(),
                theme,
                ui,
            );

            handle_drag_source(ui, &header_response.inner, id);
            entity_context_menu(&header_response.inner, id, state, theme);
            slots.push(DropSlot {
                id,
                rect,
                parent: entity.parent().copied(),
                is_folder: true,
            });

            if header_response.inner.clicked() {
                state.action_select(id);
            };

            if let Some(delete_button_response) = delete_button_response
                && delete_button_response.clicked()
            {
                state.action_delete(id);
            }

            let collapsing_state_response =
                collapsing_state.show_body_indented(&header_response.response, ui, |ui| {
                    for child_id in entity.children() {
                        if let Some((selection_response, delete_button_response)) =
                            draw_entity_item(ui, *child_id, state, theme, slots)
                        {
                            if selection_response.clicked() {
                                state.action_select(*child_id);
                            }

                            if let Some(delete_button_response) = delete_button_response
                                && delete_button_response.clicked()
                            {
                                state.action_delete(*child_id);
                            }
                        }
                    }
                })?;

            Some((collapsing_state_response.response, None))
        }
        EntityKind::Websocket(editable_entity) => {
            let (select_response, delete_response, rect) = draw_entity_websocket(
                editable_entity.original().name.clone(),
                *state.data().client().selected_entity_key() == Some(id),
                entity.is_changed(),
                theme,
                ui,
            );

            handle_drag_source(ui, &select_response, id);
            entity_context_menu(&select_response, id, state, theme);
            slots.push(DropSlot {
                id,
                rect,
                parent: entity.parent().copied(),
                is_folder: false,
            });

            Some((select_response, delete_response))
        }
    }
}

/// Draw header of folder entity
fn draw_entity_folder_header(
    collapsing_state: &mut CollapsingState,
    label: String,
    is_selected: bool,
    is_changed: bool,
    theme: &FrapiTheme,
    ui: &mut Ui,
) -> (InnerResponse<Response>, Option<Response>, Rect) {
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

    // Folders keep their hover reaction during a drag (drop-into affordance).
    let (mut child_ui, is_hovered, row_rect) = draw_entity_frame(ui, is_selected, true, theme);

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

    // Unsaved-change dot at the top-right corner of the folder icon.
    if is_changed {
        let pad_x = ui.spacing().button_padding.x;
        let icon_galley = ui.painter().layout_no_wrap(
            theme.icon().folder(),
            FontId::new(13., FontFamily::Monospace),
            theme.style().color().accents().blue(),
        );
        let glyph_left = header.inner.rect.left() + pad_x;
        let icon_right = glyph_left + icon_galley.size().x;
        let icon_top = header.inner.rect.center().y - icon_galley.size().y / 2.0;
        draw_change_dot(ui, pos2(icon_right, icon_top), theme);
    }

    let delete_response = if is_hovered {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            list_row::delete_button(header.response.rect, ui, theme),
        ))
    } else {
        None
    };

    (header, delete_response, row_rect)
}

/// A small "burning" dot marking an entity that has unsaved changes.
fn draw_change_dot(ui: &Ui, center: Pos2, theme: &FrapiTheme) {
    let orange = theme.style().color().accents().orange();
    let painter = ui.painter();
    // Soft outer glow + solid core.
    painter.circle_filled(center, 5.0, orange.gamma_multiply(0.28));
    painter.circle_filled(center, 3.0, orange);
}

/// Draw request entity
fn draw_entity_request(
    label: String,
    method: Method,
    is_selected: bool,
    is_changed: bool,
    theme: &FrapiTheme,
    ui: &mut Ui,
) -> (Response, Option<Response>, Rect) {
    setup_button_style(ui);

    let mut job = LayoutJob::default();

    let (method_color, method_bg) = theme.style().color().method().by_method(&method);

    // Pad short verbs to a common width so the badges line up. Custom verbs can
    // be longer than the 6-char standard max ("delete"); those just aren't padded
    // (saturating_sub avoids underflow).
    let pad = 6usize.saturating_sub(method.to_string().len());
    let left_offset = pad / 2;
    let right_offset = pad - left_offset;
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

    // Requests don't react to hover while a drag is in progress.
    let dragging = DragAndDrop::has_payload_of_type::<NodeId>(ui.ctx());
    let (mut child_ui, is_hovered, row_rect) = draw_entity_frame(ui, is_selected, !dragging, theme);
    let show_extras = is_hovered && !dragging;

    let selection_btn_width = if show_extras {
        ui.available_width() - 36.
    } else {
        ui.available_width()
    };

    let selection_response = child_ui.add_sized(vec2(selection_btn_width, 30.), select_button);

    // Unsaved-change dot at the top-right corner of the method badge.
    if is_changed {
        let pad_x = ui.spacing().button_padding.x;
        let badge_galley = ui.painter().layout_no_wrap(
            method_string_with_offset.clone(),
            FontId::new(
                9.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            ),
            method_color,
        );
        // Badge glyphs start after the button padding and the 5px leading space;
        // the background is expanded 3px (expand_bg) on every side.
        let glyph_left = selection_response.rect.left() + pad_x + 5.0;
        let badge_right = glyph_left + badge_galley.size().x + 3.0;
        let badge_top = selection_response.rect.center().y - badge_galley.size().y / 2.0 - 3.0;
        draw_change_dot(ui, pos2(badge_right, badge_top), theme);
    }

    let delete_response = if show_extras {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            list_row::delete_button(selection_response.rect, ui, theme),
        ))
    } else {
        None
    };

    (selection_response, delete_response, row_rect)
}

/// Draw hover sensitive frame for button. `hover_bg` gates the hover background
/// (disabled for requests while a drag is in progress). Returns the child ui,
/// the hover flag, and the row rect (used for drop-target detection).
///
/// Thin wrapper over the shared [`list_row::frame`] at the request rows' 30px
/// height.
fn draw_entity_frame(
    ui: &mut Ui,
    is_selected: bool,
    hover_bg: bool,
    theme: &FrapiTheme,
) -> (Ui, bool, Rect) {
    list_row::frame(ui, 30.0, is_selected, hover_bg, theme)
}

/// Draw a websocket row: WS badge, name, and (on hover) the delete button.
///
/// # Returns
/// `(selection, delete, row_rect)`; `delete` is `None` unless hovered.
fn draw_entity_websocket(
    label: String,
    is_selected: bool,
    is_changed: bool,
    theme: &FrapiTheme,
    ui: &mut Ui,
) -> (Response, Option<Response>, Rect) {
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

    let dragging = DragAndDrop::has_payload_of_type::<NodeId>(ui.ctx());
    let (mut child_ui, is_hovered, row_rect) = draw_entity_frame(ui, is_selected, !dragging, theme);
    let show_extras = is_hovered && !dragging;

    let selection_btn_width = if show_extras {
        ui.available_width() - 40.
    } else {
        ui.available_width()
    };

    let selection_response = child_ui.add_sized(vec2(selection_btn_width, 30.), select_button);

    // Unsaved-change dot at the top-right corner of the WS badge.
    if is_changed {
        let pad_x = ui.spacing().button_padding.x;
        let badge_galley = ui.painter().layout_no_wrap(
            " WS ".to_string(),
            FontId::new(
                9.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            ),
            theme.style().color().method().ws(),
        );
        let glyph_left = selection_response.rect.left() + pad_x + 5.0;
        let badge_right = glyph_left + badge_galley.size().x + 3.0;
        let badge_top = selection_response.rect.center().y - badge_galley.size().y / 2.0 - 3.0;
        draw_change_dot(ui, pos2(badge_right, badge_top), theme);
    }

    let delete_response = if show_extras {
        Some(child_ui.add_sized(
            vec2(20., 20.),
            list_row::delete_button(selection_response.rect, ui, theme),
        ))
    } else {
        None
    };

    (selection_response, delete_response, row_rect)
}

/// The "+" button and its create menu (Request / Websocket / Folder).
///
/// New entities land under the current selection; a collapsed target folder is
/// expanded so the new child is visible.
pub fn draw_request_add(ui: &mut Ui, state: &mut FrapiState, theme: &'_ FrapiTheme) {
    // Zero padding so the "+" is centered in the full 20x20 box (size unchanged).
    ui.style_mut().spacing.button_padding = vec2(0., 0.);
    let add_button_response = ui.add_sized(vec2(20., 20.), Button::new("+"));

    let popup_id = ui.make_persistent_id("add-entity");

    // Same look as the text-editor / ComboBox dropdowns (elevated bordered
    // panel, overlay hover), with a slightly larger font for these word labels.
    Popup::from_toggle_button_response(&add_button_response)
        .id(popup_id)
        .frame(crate::ui::dropdown::popup_frame(theme))
        .style(crate::ui::dropdown::menu_popup_style(theme))
        .show(|ui| {
            ui.set_min_width(140.);
            // Full-width, left-aligned items (justified layout left-aligns the
            // button text).
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                if add_menu_item(ui, &t("common.request")).clicked() {
                    state.action_add_client_request();
                }
                if add_menu_item(ui, &t("entity_list.websocket")).clicked() {
                    state.action_add_client_websocket();
                }
                if add_menu_item(ui, &t("entity_list.folder")).clicked() {
                    state.action_add_client_folder();
                }
            });
        });
}

/// A menu item that inherits the ambient popup style (font, hover). Text is
/// left-aligned by the surrounding justified layout.
fn add_menu_item(ui: &mut Ui, label: &str) -> Response {
    ui.add(Button::new(label).corner_radius(CornerRadius::same(4)))
}
