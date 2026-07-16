//! The Settings page — a centered card of options (currently Export / Import of
//! requests and servers) plus the import merge-strategy dialog.

use egui::{Align, CentralPanel, Frame, Layout, Ui, vec2};

use crate::{state::FrapiState, ui::theme::FrapiTheme};

mod import_dialog;
pub(crate) mod widget;

/// Width of the centered settings wrapper.
const WRAP_WIDTH: f32 = 620.;
/// Approximate card height, used only to offset it toward the vertical center.
const CARD_HEIGHT: f32 = 210.;

pub struct FrapiSettings {}

impl Default for FrapiSettings {
    fn default() -> Self {
        Self::new()
    }
}

impl FrapiSettings {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        CentralPanel::default()
            .frame(Frame::new().fill(theme.style().color().panel().base()))
            .show_inside(ui, |ui| {
                let wrap_w = WRAP_WIDTH.min(ui.available_width());
                let side = ((ui.available_width() - wrap_w) / 2.).max(0.);
                // Center the card both horizontally (side padding) and vertically
                // (top spacer against an estimated card height).
                let top = ((ui.available_height() - CARD_HEIGHT) / 2.).max(0.);

                ui.add_space(top);
                ui.horizontal(|ui| {
                    ui.add_space(side);
                    // Force a top-down layout so the card's labels/grid stack
                    // vertically (the surrounding `horizontal` is left-to-right).
                    ui.allocate_ui_with_layout(
                        vec2(wrap_w, ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            widget::draw_card(ui, state, theme);
                        },
                    );
                });
            });

        // Merge-strategy prompt, drawn on top when an import is pending.
        import_dialog::draw(ui, state, theme);
    }
}
