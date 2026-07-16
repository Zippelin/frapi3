use egui::{
    Align, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin, Modal, RichText,
    Stroke, Ui,
};

use crate::{
    state::{ImportTarget, FrapiState, persistence::ImportStrategy},
    ui::{
        page::settings::widget::{builder::build_ghost_button, style::setup_buttons_style},
        theme::FrapiTheme,
    },
};

/// Prompt shown after an import file is parsed: pick how it reconciles with the
/// existing data (replace all / replace duplicates / merge).
pub fn draw(ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
    let Some(target) = state.import_pending() else {
        return;
    };
    let noun = match target {
        ImportTarget::Clients(_) => "requests",
        ImportTarget::Servers(_) => "servers",
    };
    let ctx = ui.ctx().clone();

    let response = Modal::new(Id::new("import-strategy-modal"))
        .backdrop_color(Color32::from_black_alpha(160))
        .frame(dialog_frame(theme))
        .show(&ctx, |ui| {
            ui.set_width(380.);
            setup_buttons_style(ui, theme);

            ui.add(title(&format!("Import {noun}"), theme));
            ui.add_space(4.);
            ui.add(hint("Choose how the imported data is applied.", theme));
            ui.add_space(16.);

            let mut chosen: Option<ImportStrategy> = None;
            if strategy_row(
                ui,
                theme,
                "Replace all",
                "Discard current data and use the imported file.",
            ) {
                chosen = Some(ImportStrategy::Replace);
            }
            ui.add_space(8.);
            if strategy_row(
                ui,
                theme,
                "Replace duplicates",
                "Overwrite entries with matching ids; add the rest.",
            ) {
                chosen = Some(ImportStrategy::ReplaceDuplicates);
            }
            ui.add_space(8.);
            if strategy_row(
                ui,
                theme,
                "Merge",
                "Add everything; on id clashes keep both (new id) and merge folders.",
            ) {
                chosen = Some(ImportStrategy::Merge);
            }

            ui.add_space(16.);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(build_ghost_button("Cancel", theme)).clicked() {
                    state.cancel_import();
                }
            });

            if let Some(strategy) = chosen {
                state.apply_import(strategy);
            }
        });

    if response.should_close() {
        state.cancel_import();
    }
}

/// One clickable strategy option: bold title + muted description on a framed row.
fn strategy_row(ui: &mut Ui, theme: &FrapiTheme, name: &str, desc: &str) -> bool {
    let frame = Frame::new()
        .fill(theme.style().color().panel().surface())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 10));

    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(name)
                        .color(theme.style().color().text().primary())
                        .font(FontId::new(
                            13.,
                            FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
                        )),
                )
                .selectable(false),
            );
            ui.add_space(2.);
            ui.add(
                egui::Label::new(
                    RichText::new(desc)
                        .color(theme.style().color().text().muted())
                        .font(FontId::new(
                            11.,
                            FontFamily::Name(theme.style().font().dm_sans_regular().into()),
                        )),
                )
                .selectable(false),
            );
        });
    });

    let resp = inner
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter().rect_stroke(
            resp.rect,
            CornerRadius::same(8),
            Stroke::new(1., theme.style().color().accents().blue()),
            egui::StrokeKind::Inside,
        );
    }
    resp.clicked()
}

fn dialog_frame(theme: &FrapiTheme) -> Frame {
    Frame::new()
        .fill(theme.style().color().panel().elevated())
        .stroke(Stroke::new(1., theme.style().color().border().default()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(20))
}

fn title(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().primary())
            .font(FontId::new(
                15.,
                FontFamily::Name(theme.style().font().dm_sans_extrabold().into()),
            )),
    )
    .selectable(false)
}

fn hint(text: &str, theme: &FrapiTheme) -> egui::Label {
    egui::Label::new(
        RichText::new(text)
            .color(theme.style().color().text().muted())
            .font(FontId::new(
                12.,
                FontFamily::Name(theme.style().font().dm_sans_regular().into()),
            )),
    )
    .selectable(false)
}
