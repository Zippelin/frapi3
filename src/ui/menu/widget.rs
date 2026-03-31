use egui::{
    Align, Button, Color32, Context, CornerRadius, FontFamily, FontId, Frame, Label, Margin,
    RichText, Stroke, TextFormat, Ui, text::LayoutJob, vec2,
};

use crate::ui::theme::FrapiTheme;

pub fn panel_frame_surface(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().surface())
        .inner_margin(Margin::same(10))
}

pub fn logo(theme: &FrapiTheme) -> Label {
    let mut job = LayoutJob::default();
    let font_family = FontFamily::Name(theme.style().font().syne_extrabold().into());

    job.append(
        &theme.icon().circle(),
        0.,
        TextFormat {
            color: theme.style().color().accents().blue(),
            font_id: FontId::new(17., FontFamily::Monospace),
            valign: Align::Center,
            ..Default::default()
        },
    );

    job.append(
        "  FRAPI",
        0.,
        TextFormat {
            color: theme.style().color().text().primary(),
            font_id: FontId::new(17., font_family.clone()),
            valign: Align::Center,
            ..Default::default()
        },
    );

    Label::new(job).selectable(false)
}

pub fn setup_panel_separator(ui: &mut Ui, theme: &FrapiTheme) {
    ui.global_style_mut(|style| {
        style.visuals.widgets.noninteractive.bg_stroke =
            (2., theme.style().color().border().subtle()).into()
    });
}

pub fn setup_element_separator(ui: &mut Ui, theme: &FrapiTheme) {
    ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
        (1., theme.style().color().border().default()).into();
}

pub fn menu_button(label: String, is_selected: bool, theme: &'_ FrapiTheme) -> Button<'_> {
    let mut text = RichText::new(label).font(FontId::new(
        12.,
        FontFamily::Name(theme.style().font().noto_sans_regular().into()),
    ));

    if is_selected {
        text = text.color(theme.style().color().accents().blue())
    }

    let mut button = Button::new(
        text, // .color(color),
    )
    .corner_radius(CornerRadius::same(3))
    .min_size(vec2(30., 30.));

    if is_selected {
        button = button.fill(theme.style().color().accents().blue_bg());
    }
    button
}

pub fn theme_button(theme: &'_ FrapiTheme) -> Button<'_> {
    let mut job = LayoutJob::default();

    let icon = if theme.is_light() {
        theme.icon().moon()
    } else {
        theme.icon().sun()
    };

    let text = if theme.is_light() { "dark" } else { "light" };

    job.append(
        &icon,
        0.,
        TextFormat {
            color: theme.style().color().text().secondary(),
            font_id: FontId::new(
                11.,
                FontFamily::Name(theme.style().font().noto_sans_regular().into()),
            ),
            ..Default::default()
        },
    );

    job.append(
        &text,
        5.,
        TextFormat {
            color: theme.style().color().text().secondary(),
            font_id: FontId::new(
                11.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    Button::new(job)
        .fill(Color32::TRANSPARENT)
        .corner_radius(CornerRadius::same(20))
        // .min_size(vec2(40., 25.))
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .fill(theme.style().color().panel().overlay())
}

pub fn menu_button_cancel_changes(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("Cancel").font(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().dm_sans_regular().into()),
        )), // .color(theme.style().color().text().secondary().clone()),
    )
    .stroke(Stroke::new(0.5, theme.style().color().text().secondary()))
    .corner_radius(CornerRadius::same(6))
}

pub fn menu_button_save_changes(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("Save")
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ))
            .color(Color32::WHITE),
    )
    .corner_radius(CornerRadius::same(6))
    .fill(theme.style().color().accents().blue())
}

pub fn unsaved_mark_title(theme: &'_ FrapiTheme) -> Label {
    let mut job = LayoutJob::default();

    job.append(
        &theme.icon().circle(),
        0.,
        TextFormat {
            color: theme.style().color().accents().orange(),
            font_id: FontId::new(11., FontFamily::Monospace),
            line_height: Some(15.),
            ..Default::default()
        },
    );

    job.append(
        "Unsaved changes",
        5.,
        TextFormat {
            color: theme.style().color().accents().orange(),
            font_id: FontId::new(
                11.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    Label::new(job).selectable(false)
}

pub fn setup_buttons_style(ui: &mut Ui, theme: &'_ FrapiTheme) {
    // Hovered bg stroke
    ui.style_mut().visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    // Button down stroke
    ui.style_mut().visuals.widgets.active.bg_stroke = Stroke::NONE;
    // Button down color
    ui.style_mut().visuals.widgets.active.weak_bg_fill = theme.style().color().panel().overlay();
    // Inactive color
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    // Hover expansion
    ui.style_mut().visuals.widgets.hovered.expansion = 0.;
    // Hover color
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = theme.style().color().panel().overlay();
    // Hover text color
    ui.style_mut().visuals.widgets.hovered.fg_stroke =
        Stroke::new(0., theme.style().color().text().primary());
    // Inactive text color
    ui.style_mut().visuals.widgets.inactive.fg_stroke =
        Stroke::new(0., theme.style().color().text().secondary());
}
