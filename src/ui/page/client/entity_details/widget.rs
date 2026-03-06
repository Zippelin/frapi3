use egui::{
    Button, Color32, CursorIcon, FontFamily, FontId, Pos2, RichText, Separator, Shape, Stroke, Ui,
    vec2,
};

use crate::{
    state::{
        FrapiState,
        actions::FrapiAction,
        client::{Entity, EntityKind, NodeId},
    },
    ui::theme::FrapiTheme,
};

// Build parent chain for breadcrumb
pub fn build_parents_chain(entity_id: NodeId, state: &FrapiState) -> Vec<(NodeId, Entity)> {
    let mut chain = vec![];
    let mut current_id = entity_id;

    loop {
        let node = match state.data().client().tree().get_node(current_id) {
            Some(n) => n,
            None => break,
        };

        let parent_id = match node.parent() {
            Some(id) => id,
            None => break, // дошли до root
        };

        chain.push((current_id, node.clone()));
        current_id = *parent_id;
    }

    chain.reverse();
    chain
}

fn get_breadcrumb_item<'a>(label: String, is_last: bool, theme: &FrapiTheme) -> Button<'a> {
    Button::new(
        RichText::new(label)
            .font(FontId::new(
                11.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            ))
            .color(if is_last {
                theme.style().color().text().muted()
            } else {
                theme.style().color().text().secondary()
            }),
    )
    .fill(Color32::TRANSPARENT)
    .stroke(Stroke::NONE)
}

pub fn setup_breadcrumbs_separator(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.item_spacing = vec2(0., 0.);
    ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
        (2., theme.style().color().border().subtle()).into()
}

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
            let breadcrumb = ui.add(get_breadcrumb_item(name.clone(), is_last, theme));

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
