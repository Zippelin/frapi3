use egui::{
    Button, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, RichText, Separator,
    Shape, Stroke, Theme, Ui, style::StyleModifier, vec2,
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

// Setup style for URL textedit
pub fn setup_url_text_edit(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    ui.style_mut().visuals.selection.stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

// Setup style for combobox
pub fn setup_method_drop_down(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().spacing.button_padding = vec2(5., 13.);

    ui.style_mut().visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.inactive.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());

    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.hovered.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.active.bg_stroke =
        Stroke::new(1., theme.style().color().border().default());
    ui.style_mut().visuals.widgets.active.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.active.bg_fill = theme.style().color().panel().overlay();

    ui.style_mut().visuals.widgets.open.corner_radius = CornerRadius::same(8);
    ui.style_mut().visuals.widgets.open.weak_bg_fill = theme.style().color().panel().overlay();
    ui.style_mut().visuals.widgets.open.bg_stroke =
        Stroke::new(1., theme.style().color().accents().blue());
}

// Setup style for drop down menu
pub fn setup_method_drop_down_popup(theme: &FrapiTheme) -> StyleModifier {
    let font_family = FontFamily::Name(theme.style().font().jb_mono_regular().into());
    let bg_color = theme.style().color().panel().overlay();
    let hover_color = theme.style().color().panel().elevated();
    StyleModifier::new(move |style| {
        style.override_font_id = Some(FontId::new(11., font_family.clone()));
        style.visuals.window_fill = bg_color;
        style.visuals.widgets.hovered.bg_fill = hover_color;
        style.visuals.widgets.hovered.weak_bg_fill = hover_color;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    })
}

pub fn play_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new(theme.icon().play())
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            ))
            .color(theme.style().color().text().primary()),
    )
    .fill(theme.style().color().accents().blue())
}
