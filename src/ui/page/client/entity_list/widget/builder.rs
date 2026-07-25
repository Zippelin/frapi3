//! Widget builders for the request list (entity rows, fold/delete buttons,
//! search box).

use egui::{
    Button, Color32, CornerRadius, FontFamily, FontId, FontSelection, Label, Margin, RichText,
    Sense, TextEdit, text::LayoutJob,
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

/// The list's search box, bound to the entity filter.
pub fn build_search_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(5))
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            10.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text(crate::i18n::t("entity_list.search_hint"))
}

/// The muted "REQUESTS" heading above the list.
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
