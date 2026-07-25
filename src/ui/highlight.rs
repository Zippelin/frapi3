//! In-field highlighting of `{{CONTAINER.KEY}}` placeholders.
//!
//! egui lets a [`TextEdit`](egui::TextEdit) supply its own layouter — a closure
//! that turns the buffer into a colored [`Galley`]. We use it to tint
//! placeholders as the user types: well-formed ones orange (they stand out from
//! the surrounding literal text), malformed ones red (a hint that the spelling
//! is wrong). Classification is [`crate::placeholder::scan`]'s job; this module
//! only maps the span kinds to theme colors and builds the galley.
//!
//! When a layouter is attached, egui ignores the field's own `.font()` and
//! `.text_color()`, so the caller passes the [`FontId`] the field would
//! otherwise use and plain text is painted in the primary text color to match.

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{FontId, Galley, TextBuffer, TextFormat, Ui};

use crate::placeholder::{PlaceholderKind, scan};
use crate::ui::theme::FrapiTheme;

/// Build a layouter that colors `{{CONTAINER.KEY}}` placeholders.
///
/// Attach at the call site so the returned closure outlives the widget within
/// one statement (egui borrows it `&mut`):
/// ```ignore
/// let mut lay = placeholder_layouter(theme, font_id);
/// ui.add(build_textedit(&mut text, theme, None).layouter(&mut lay));
/// ```
///
/// # Arguments
/// * `font_id` - the font the field would use without a layouter; every span is
///   laid out in it so the text looks unchanged apart from color.
pub fn placeholder_layouter(
    theme: &FrapiTheme,
    font_id: FontId,
) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<Galley> {
    let text_color = theme.style().color().text().primary();
    let valid_color = theme.style().color().accents().orange();
    let invalid_color = theme.style().color().accents().red();

    move |ui: &Ui, buffer: &dyn TextBuffer, _wrap_width: f32| {
        let text = buffer.as_str();
        let mut job = LayoutJob::default();
        // Never wrap: these fields are single-line, so overflow scrolls the text
        // horizontally instead of growing the field downward. (egui hands us the
        // finite available width, which would otherwise wrap.)
        job.wrap.max_width = f32::INFINITY;
        for (range, kind) in scan(text) {
            let color = match kind {
                PlaceholderKind::Text => text_color,
                PlaceholderKind::Valid => valid_color,
                PlaceholderKind::Invalid => invalid_color,
            };
            job.append(
                &text[range],
                0.0,
                TextFormat {
                    color,
                    font_id: font_id.clone(),
                    ..Default::default()
                },
            );
        }
        // An empty buffer yields no sections, so the galley would have no row
        // height and the caret would render tiny. Seed the font so the caret is
        // full height before the user types.
        if job.sections.is_empty() {
            job.append(
                "",
                0.0,
                TextFormat {
                    color: text_color,
                    font_id: font_id.clone(),
                    ..Default::default()
                },
            );
        }
        ui.fonts_mut(|f| f.layout_job(job))
    }
}

/// Convenience [`FontId`] for the JetBrains Mono family the input fields use, at
/// `size`. Keeps the highlighted glyphs identical to the un-highlighted ones.
pub fn jb_mono(theme: &FrapiTheme, size: f32) -> FontId {
    FontId::new(
        size,
        egui::FontFamily::Name(theme.style().font().jb_mono_regular().into()),
    )
}
