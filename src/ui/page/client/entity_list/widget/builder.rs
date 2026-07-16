use egui::{
    Button, Color32, CornerRadius, FontFamily, FontId, FontSelection, Label, Margin, Pos2, Rect,
    RichText, Sense, TextEdit, Ui, text::LayoutJob,
};

use crate::ui::theme::FrapiTheme;

/// Generic button for entity. Senses drag too so the row can be a drag source
/// (click still selects; a press-and-move starts a drag).
pub fn build_entity_generic<'a>(job: LayoutJob) -> Button<'a> {
    Button::new(job)
        .corner_radius(CornerRadius::same(6))
        .truncate()
        .right_text("")
        .sense(Sense::click_and_drag())
}

/// Creating fold button for folders entity
pub fn build_fold_button<'a>(is_open: bool, theme: &'a FrapiTheme) -> Button<'a> {
    let name = if is_open {
        theme.icon().right_bottom_triangle()
    } else {
        theme.icon().right_triangle()
    };
    Button::new(RichText::new(name).monospace())
        .fill(Color32::TRANSPARENT)
        .right_text("")
}

/// Creating delete button for folders entity.
/// Ui need for calculation probable position of button before it created.
pub fn build_delete_button<'a>(
    parent_rect: Rect,
    ui: &mut Ui,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    let delete_button_rect = Rect {
        min: Pos2::new(parent_rect.max.x + 10., parent_rect.min.y + 5.),
        max: Pos2::new(parent_rect.max.x + 30., parent_rect.max.y - 5.),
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
            .font(FontId::new(14., FontFamily::Proportional))
            .color(color),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(4))
}

pub fn build_search_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(5))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            10.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text("Requests search...")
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

pub fn build_add_menu_button<'a>(text: &'a str, theme: &'a FrapiTheme) -> Button<'a> {
    Button::new(RichText::new(text).color(theme.style().color().text().primary()))
        .corner_radius(CornerRadius::same(5))
        .right_text("")
}
