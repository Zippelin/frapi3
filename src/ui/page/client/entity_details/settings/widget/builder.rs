//! Widget builders for the entity settings panel (inputs, labels, toggles,
//! selector buttons).

use egui::{
    Align, Button, Checkbox, Color32, CornerRadius, FontFamily, FontId, FontSelection, Label,
    Margin, Pos2, Rect, RichText, Stroke, TextEdit, TextFormat, Ui, text::LayoutJob, vec2,
};

use crate::{
    i18n::t,
    state::{
        FrapiState,
        client::{Entity, NodeId},
    },
    ui::theme::FrapiTheme,
};

// Build parent chain for breadcrumb
/// The entity's ancestors, root-first, for the breadcrumb trail.
///
/// # Returns
/// `(id, entity)` from the outermost folder down to `entity_id` itself; empty if
/// the id is stale.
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

/// One breadcrumb segment: the entity's kind icon, then its name. Ancestors are
/// muted; the trailing crumb (the open entity) is brighter.
///
/// Deliberately does not override the stroke — that would break egui's
/// border/margin compensation and make the crumb jump on hover. The frame is
/// cleared in `setup_breadcrumbs` instead, which explains it in full.
///
/// # Arguments
/// * `icon` / `icon_color` - from [`breadcrumb_icon`](super::breadcrumb_icon),
///   which keeps the glyph and color in step with the entity list.
/// * `is_parent` - this crumb is an ancestor, not the open entity.
pub fn build_breadcrumb_item<'a>(
    label: String,
    icon: String,
    icon_color: Color32,
    is_parent: bool,
    theme: &FrapiTheme,
) -> Button<'a> {
    let text_color = if is_parent {
        theme.style().color().text().muted()
    } else {
        theme.style().color().text().secondary()
    };

    let mut job = LayoutJob::default();
    job.append(
        &icon,
        0.,
        TextFormat {
            color: icon_color,
            // Monospace, not a named family: only it carries the icon glyphs.
            font_id: FontId::new(11., FontFamily::Monospace),
            valign: Align::Center,
            ..Default::default()
        },
    );
    job.append(
        &label,
        5.,
        TextFormat {
            color: text_color,
            font_id: FontId::new(
                11.,
                FontFamily::Name(theme.style().font().jb_mono_regular().into()),
            ),
            valign: Align::Center,
            ..Default::default()
        },
    );

    Button::new(job)
        .fill(Color32::TRANSPARENT)
        // `Button::stroke` used to imply this; keep the padding it gave us.
        .frame(true)
}

/// Standard single-line input.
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

/// Single-line input with tighter padding, for dense rows.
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

/// Multi-line input.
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

/// Send/stop button: shows a stop icon (and muted fill) while the worker is
/// busy, a play icon otherwise.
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

/// A muted section heading.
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

/// A cell in the headers grid.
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

/// The "x" that removes a header row.
pub fn build_header_row_delete(theme: &'_ FrapiTheme) -> Button<'_> {
    let _ = theme;
    Button::new(RichText::new("x")).corner_radius(CornerRadius::ZERO)
}

/// The "Format" button that pretty-prints the current body.
pub fn build_formatter(theme: &'_ FrapiTheme) -> Button<'_> {
    let _ = theme;
    Button::new(RichText::new(t("common.format")).size(12.))
}

/// The "Send" button for a websocket message.
pub fn build_sender(theme: &'_ FrapiTheme) -> Button<'_> {
    Button::new(RichText::new(t("common.send")).size(12.))
        .fill(theme.style().color().panel().elevated())
}

/// The "+" that commits the draft header row.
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

/// The on/off checkbox bound to `state`.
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
            t("common.on"),
            theme.style().color().accents().blue_bg(),
            theme.style().color().accents().blue(),
        )
    } else {
        (
            t("common.off"),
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
