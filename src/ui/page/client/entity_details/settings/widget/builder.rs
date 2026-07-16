use std::sync::Arc;

use egui::{
    Align, Button, Checkbox, Color32, CornerRadius, FontFamily, FontId, FontSelection, Label,
    Margin, Pos2, Rect, RichText, Stroke, TextBuffer, TextEdit, Ui, vec2,
};

use crate::{
    state::{
        FrapiState,
        client::{Entity, NodeId},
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

pub fn build_breadcrumb_item<'a>(label: String, is_last: bool, theme: &FrapiTheme) -> Button<'a> {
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

pub fn build_textedit<'a>(
    text: &'a mut String,
    theme: &'a FrapiTheme,
    placeholder: Option<&str>,
) -> TextEdit<'a> {
    let mut textedit = TextEdit::singleline(text)
        .margin(Margin::same(12))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .vertical_align(Align::Center)
        .background_color(theme.style().color().panel().overlay());
    if let Some(placeholder) = placeholder {
        textedit = textedit.hint_text(placeholder);
    }

    textedit
}

pub fn build_textedit_medium<'a>(
    text: &'a mut String,
    theme: &'a FrapiTheme,
    placeholder: Option<&str>,
) -> TextEdit<'a> {
    let mut textedit = TextEdit::singleline(text)
        .text_color(theme.style().color().text().primary())
        .vertical_align(Align::Center)
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .margin(7)
        .background_color(theme.style().color().panel().overlay());
    if let Some(placeholder) = placeholder {
        textedit = textedit.hint_text(placeholder);
    }

    textedit
}

pub fn build_textedit_multiline<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::multiline(text)
        .margin(Margin::same(12))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

pub fn build_textedit_settings_body_multiline<'a>(
    text: &'a mut String,
    text_color: Color32,
    font_family: &str,
    background_color: Color32,
    layout: Option<&'a mut dyn FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley>>,
) -> TextEdit<'a> {
    let mut te = TextEdit::multiline(text)
        .margin(Margin::same(12))
        .text_color(text_color)
        .code_editor()
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(font_family.into()),
        )))
        // .code_editor()
        .background_color(background_color);
    if let Some(layout) = layout {
        te = te.layouter(layout);
    };
    te
}

pub fn build_play_button(theme: &'_ FrapiTheme, is_busy: bool) -> Button<'_> {
    let fill = if is_busy {
        theme.style().color().accents().blue_bg()
    } else {
        theme.style().color().accents().blue()
    };
    let icon = if is_busy {
        theme.icon().stop()
    } else {
        theme.icon().play()
    };
    Button::new(
        RichText::new(icon)
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            ))
            .color(theme.style().color().text().primary()),
    )
    .fill(fill)
}

/// Button for Request Settings Selector
pub fn build_settings_selector_button<'a>(
    name: &'a str,
    is_selected: bool,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    Button::selectable(
        is_selected,
        RichText::new(name)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .fill(Color32::TRANSPARENT)
}

/// Button for Request Settings Selector
pub fn build_settings_selector_body_button<'a>(
    name: &'a str,
    is_selected: bool,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    let mut button = Button::selectable(
        is_selected,
        RichText::new(name)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(10.),
    )
    .fill(Color32::TRANSPARENT)
    .corner_radius(CornerRadius::same(6));
    if is_selected {
        button = button
            .fill(theme.style().clone().color().accents().blue_bg())
            .stroke(Stroke::new(
                1.,
                theme.style().clone().color().accents().blue(),
            ));
    };
    button
}

pub fn build_header_label(text: String, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_extrabold().into(),
            ))
            .size(11.),
    )
    .selectable(false)
}

pub fn build_header_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(5))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().elevated())
}

pub fn build_header_row_delete(theme: &'_ FrapiTheme) -> Button<'_> {
    let _ = theme;
    Button::new(RichText::new("x")).corner_radius(CornerRadius::ZERO)
}

pub fn build_formatter(theme: &'_ FrapiTheme) -> Button<'_> {
    let _ = theme;
    Button::new(RichText::new("Format").size(12.))
}

pub fn build_sender(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(RichText::new("Send").size(12.)).fill(theme.style().color().panel().elevated())
}

pub fn build_header_row_add(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(RichText::new("+").color(theme.style().color().accents().blue()))
        .corner_radius(CornerRadius::ZERO)
}

/// Add ("+") button for the WS message variants header. No explicit fill so the
/// hover `weak_bg_fill` from `setup_ws_add_button` shows through.
pub fn build_ws_add_button(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(
        RichText::new("+")
            .color(theme.style().color().accents().blue())
            .size(15.),
    )
    .corner_radius(CornerRadius::same(6))
}

pub fn build_bool_switch<'a>(state: &'a mut bool, theme: &'a FrapiTheme) -> Checkbox<'a> {
    let _ = theme;
    Checkbox::without_text(state)
}

/// Creating delete button for folders entity.
/// Ui need for calculation probable position of button before it created.
pub fn build_delete_button<'a>(
    parent_rect: Rect,
    ui: &mut Ui,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    let delete_button_rect = Rect {
        min: Pos2::new(parent_rect.max.x, parent_rect.min.y + 5.),
        max: Pos2::new(parent_rect.max.x + 20., parent_rect.max.y - 5.),
    };
    let is_hovered = ui.rect_contains_pointer(delete_button_rect);
    let (fill, color) = if is_hovered {
        (
            theme.style().color().accents().red_bg(),
            theme.style().color().accents().red(),
        )
    } else {
        (Color32::TRANSPARENT, theme.style().color().text().muted())
    };

    Button::new(
        RichText::new("x")
            .font(FontId::new(10., FontFamily::Proportional))
            .color(color),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(4))
}

/// Plain (non-bold) muted label for a setting name — matches header-cell text.
pub fn build_settings_label(text: &str, theme: &FrapiTheme) -> Label {
    Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .selectable(false)
}

/// Toggle-like button that shows its on/off state (caller flips the value).
pub fn build_settings_toggle_button<'a>(value: bool, theme: &'a FrapiTheme) -> Button<'a> {
    let (label, fill, color) = if value {
        (
            "On",
            theme.style().color().accents().blue_bg(),
            theme.style().color().accents().blue(),
        )
    } else {
        (
            "Off",
            theme.style().color().panel().overlay(),
            theme.style().color().text().muted(),
        )
    };
    Button::new(
        RichText::new(label)
            .color(color)
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            ))
            .size(12.),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(64., 26.))
}
