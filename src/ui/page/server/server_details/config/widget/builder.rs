//! Builders specific to the server config header: name/port inputs, the bind
//! toggle and the enable/disable power button.

use egui::{
    Align, Button, CornerRadius, FontFamily, FontId, FontSelection, Margin, RichText, TextEdit,
    vec2,
};

use crate::{i18n::t, state::server::entity::BindMode, ui::theme::FrapiTheme};

/// The server-name input.
pub(crate) fn build_name_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(8))
        .vertical_align(Align::Center)
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            13.,
            FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
        .hint_text(t("server.name"))
}

/// The port input; the caller keeps it numeric.
pub(crate) fn build_port_textedit<'a>(text: &'a mut String, theme: &'a FrapiTheme) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::same(8))
        .vertical_align(Align::Center)
        .text_color(theme.style().color().text().primary())
        .font(FontSelection::FontId(FontId::new(
            12.,
            FontFamily::Name(theme.style().font().jb_mono_regular().into()),
        )))
        .background_color(theme.style().color().panel().overlay())
}

/// Toggle-like button showing the current bind mode and host.
pub(crate) fn build_bind_toggle(bind: BindMode, theme: &'_ FrapiTheme) -> Button<'_> {
    let label = format!("{} · {}", bind, bind.host());
    Button::new(
        RichText::new(label)
            .color(theme.style().color().text().secondary())
            .family(FontFamily::Name(
                theme.style().font().jb_mono_regular().into(),
            ))
            .size(11.),
    )
    .fill(theme.style().color().panel().overlay())
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(150., 30.))
}

/// Enable (blue) / Disable (red) button.
pub(crate) fn build_power_button<'a>(
    label: &'a str,
    enable: bool,
    theme: &'a FrapiTheme,
) -> Button<'a> {
    let (fill, color) = if enable {
        (
            theme.style().color().accents().blue_bg(),
            theme.style().color().accents().blue(),
        )
    } else {
        (
            theme.style().color().accents().red_bg(),
            theme.style().color().accents().red(),
        )
    };
    Button::new(
        RichText::new(label)
            .color(color)
            .family(FontFamily::Name(
                theme.style().font().dm_sans_regular().into(),
            ))
            .size(12.),
    )
    .fill(fill)
    .corner_radius(CornerRadius::same(6))
    .min_size(vec2(90., 30.))
}
