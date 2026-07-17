//! One server list section: header with the "+" button, search box, on/off
//! filters, and the scrollable cards.

use egui::{
    Align, Button, Color32, CornerRadius, FontFamily, FontId, FontSelection, Frame, Layout, Margin,
    RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, vec2,
};

use crate::{
    i18n::{t, tf},
    state::{
        FrapiState,
        actions::FrapiAction,
        server::{entity::ServerEntity, entity::ServerKind, list::ServerId},
    },
    ui::theme::FrapiTheme,
};

/// Draw one server list section (HTTP or WebSocket): header + add button,
/// search box, on/off filters, and the scrollable list of server cards.
pub fn draw(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme, kind: ServerKind) {
    let title = match kind {
        ServerKind::Http => "HTTP",
        ServerKind::Websocket => "WEBSOCKET",
    };

    // Header row: title + add button.
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 20.),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(header_label(title, theme));
            ui.add_space(ui.available_width() - 22.);
            setup_add_button(ui, theme);
            if ui.add_sized(vec2(22., 22.), add_button(theme)).clicked() {
                state.push_actions(vec![FrapiAction::AddServer(kind)]);
            }
        },
    );
    ui.add_space(8.);

    // Search box.
    setup_search(ui, theme);
    ui.add_sized(
        vec2(ui.available_width(), 26.),
        search_textedit(
            &mut state.data_mut().server_mut().filter_mut(kind).search,
            theme,
        ),
    );
    ui.add_space(6.);

    // On/off filters.
    let (show_enabled, show_disabled) = {
        let filter = state.data().server().filter(kind);
        (filter.show_enabled, filter.show_disabled)
    };
    ui.horizontal(|ui| {
        if ui
            .add(filter_toggle(
                &t("server.enabled"),
                show_enabled,
                theme.style().color().accents().green(),
                theme,
            ))
            .clicked()
        {
            state.push_actions(vec![FrapiAction::ToggleServerFilterEnabled(kind)]);
        }
        ui.add_space(6.);
        if ui
            .add(filter_toggle(
                &t("server.disabled"),
                show_disabled,
                theme.style().color().accents().red(),
                theme,
            ))
            .clicked()
        {
            state.push_actions(vec![FrapiAction::ToggleServerFilterDisabled(kind)]);
        }
    });
    ui.add_space(8.);

    // Cards.
    let selected = state.data().server().selected();
    let ids: Vec<ServerId> = state
        .data()
        .server()
        .list(kind)
        .iter()
        .filter(|(_, entity)| state.data().server().filter(kind).accepts(entity))
        .map(|(id, _)| id)
        .collect();

    // Reserve space for the scrollbar so cards don't run underneath it.
    ui.spacing_mut().scroll.floating = false;
    ScrollArea::vertical()
        .id_salt(format!("server-list-{title}"))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for id in ids {
                let is_selected = selected == Some((kind, id));
                let Some(entity) = state.data().server().list(kind).get(id) else {
                    continue;
                };
                if draw_card(ui, entity, is_selected, theme).clicked() {
                    state.push_actions(vec![FrapiAction::SelectServer(kind, id)]);
                }
                ui.add_space(8.);
            }
        });
}

/// A single rounded server card. Returns the click response for selection.
fn draw_card(
    ui: &mut Ui,
    entity: &ServerEntity,
    is_selected: bool,
    theme: &FrapiTheme,
) -> egui::Response {
    let bg = if is_selected {
        theme.style().color().panel().overlay()
    } else {
        theme.style().color().panel().elevated()
    };
    let stroke = if is_selected {
        Stroke::new(1., theme.style().color().border().selection())
    } else {
        Stroke::NONE
    };

    // Card content width so the frame (content + 10px margins) leaves a small
    // gap on the right and never runs under the scrollbar.
    let inner_w = (ui.available_width() - 20. - 4.).max(0.);

    let inner = Frame::new()
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(inner_w);

            // Address + status dot.
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(entity.address())
                            .color(theme.style().color().text().secondary())
                            .family(FontFamily::Name(
                                theme.style().font().jb_mono_regular().into(),
                            ))
                            .size(11.),
                    )
                    .selectable(false)
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let color = if entity.is_running() {
                        theme.style().color().accents().green()
                    } else {
                        theme.style().color().accents().red()
                    };
                    ui.add(
                        egui::Label::new(
                            RichText::new(theme.icon().circle())
                                .color(color)
                                .font(FontId::new(10., FontFamily::Monospace)),
                        )
                        .selectable(false),
                    );
                });
            });

            ui.add_space(4.);

            // Name.
            ui.add(
                egui::Label::new(
                    RichText::new(entity.data().name.clone())
                        .color(theme.style().color().text().primary())
                        .family(FontFamily::Name(
                            theme.style().font().dm_sans_extrabold().into(),
                        ))
                        .size(13.),
                )
                .selectable(false)
                .truncate(),
            );

            ui.add_space(4.);

            // Counts: rules (+ clients for websocket).
            let mut summary = tf(
                "server.rules_count",
                &[("n", &entity.rules_count().to_string())],
            );
            if entity.kind == ServerKind::Websocket {
                let clients = tf(
                    "server.clients_count",
                    &[("n", &entity.connected_clients().len().to_string())],
                );
                summary = format!("{summary} · {clients}");
            }
            ui.add(
                egui::Label::new(
                    RichText::new(summary)
                        .color(theme.style().color().text().muted())
                        .family(FontFamily::Name(
                            theme.style().font().dm_sans_regular().into(),
                        ))
                        .size(11.),
                )
                .selectable(false),
            );
        });

    ui.interact(
        inner.response.rect,
        inner.response.id.with("card-click"),
        Sense::click(),
    )
}

/// The muted section heading ("HTTP" / "WEBSOCKET").
fn header_label(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .size(11.),
    )
    .selectable(false)
}

/// The "+" that creates a server of this section's kind.
fn add_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("+")
            .color(theme.style().color().accents().blue())
            .size(15.),
    )
    .corner_radius(CornerRadius::same(6))
}

/// The section's search box, bound to that list's filter.
fn search_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(5))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            10.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text(t("server.search_hint"))
}

/// Toggle chip for the on/off filter: a colored dot + label, filled when active.
fn filter_toggle<'a>(
    label: &'a str,
    active: bool,
    dot: Color32,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    let text_color = if active {
        theme.style().color().text().primary()
    } else {
        theme.style().color().text().muted()
    };
    let fill = if active {
        theme.style().color().panel().overlay()
    } else {
        Color32::TRANSPARENT
    };

    let mut job = egui::text::LayoutJob::default();
    job.append(
        "\u{25CF} ",
        0.,
        egui::TextFormat {
            color: if active {
                dot
            } else {
                theme.style().color().text().muted()
            },
            font_id: FontId::new(8., FontFamily::Monospace),
            valign: Align::Center,
            ..Default::default()
        },
    );
    job.append(
        label,
        0.,
        egui::TextFormat {
            color: text_color,
            font_id: FontId::new(
                11.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    Button::new(job)
        .fill(fill)
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(1., theme.style().color().border().default()))
}

/// Style the "+" button: transparent until hovered.
fn setup_add_button(ui: &mut Ui, theme: &FrapiTheme) {
    let hover_fill = theme.style().color().panel().overlay();
    let visuals = &mut ui.style_mut().visuals.widgets;
    visuals.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.inactive.bg_stroke = Stroke::NONE;
    visuals.hovered.weak_bg_fill = hover_fill;
    visuals.hovered.bg_stroke = Stroke::NONE;
    visuals.hovered.expansion = 0.;
    visuals.active.weak_bg_fill = hover_fill;
    visuals.active.expansion = 0.;
}

/// Style the search box to match the client list's.
fn setup_search(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}
