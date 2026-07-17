//! The server-details area: a config header on top and a Rules/Responses tab
//! panel below. `ServerDetails` owns the three panels and the tab bar, mirroring
//! the client's `EntityDetails`.

use egui::{Align, CentralPanel, FontFamily, Layout, Pos2, RichText, Stroke, Ui, vec2};

use crate::{
    i18n::t,
    state::{FrapiState, actions::FrapiAction, server::ServerTab},
    ui::theme::FrapiTheme,
};

mod config;
mod responses;
mod rules;
pub(crate) mod widget;

use config::ServerConfigPanel;
use responses::ServerResponsesPanel;
use rules::ServerRulesPanel;
use widget::builder::{build_section_frame, build_tab_button};
use widget::style::setup_tab_selector;

pub struct ServerDetails {
    config: ServerConfigPanel,
    rules: ServerRulesPanel,
    responses: ServerResponsesPanel,
}

impl Default for ServerDetails {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerDetails {
    pub fn new() -> Self {
        Self {
            config: ServerConfigPanel::new(),
            rules: ServerRulesPanel::new(),
            responses: ServerResponsesPanel::new(),
        }
    }

    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        if state.data().server().selected().is_none() {
            ui.centered_and_justified(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(t("server.select_prompt"))
                            .color(theme.style().color().text().muted())
                            .family(FontFamily::Name(
                                theme.style().font().dm_sans_regular().into(),
                            ))
                            .size(13.),
                    )
                    .selectable(false),
                );
            });
            return;
        };

        self.config.update(ui, state, theme);

        CentralPanel::default()
            .frame(build_section_frame(theme))
            .show_inside(ui, |ui| {
                self.draw_tabs(ui, state, theme);
            });
    }

    /// Tab bar (Rules / Responses) plus the selected tab's body.
    fn draw_tabs(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        let selected_tab = state.data().server().selected_tab();
        let mut actions: Vec<FrapiAction> = vec![];

        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            setup_tab_selector(ui, theme);

            let rules_resp = ui.add_sized(
                vec2(90., 34.),
                build_tab_button(&t("server.rules"), selected_tab == ServerTab::Rules, theme),
            );
            if rules_resp.clicked() {
                actions.push(FrapiAction::SwitchServerTab(ServerTab::Rules));
            }

            let responses_resp = ui.add_sized(
                vec2(90., 34.),
                build_tab_button(
                    &t("common.responses"),
                    selected_tab == ServerTab::Responses,
                    theme,
                ),
            );
            if responses_resp.clicked() {
                actions.push(FrapiAction::SwitchServerTab(ServerTab::Responses));
            }

            // Blue underline under the selected tab.
            let selected_rect = match selected_tab {
                ServerTab::Rules => rules_resp.rect,
                ServerTab::Responses => responses_resp.rect,
            };
            let y = selected_rect.max.y;
            ui.painter().line_segment(
                [
                    Pos2::new(selected_rect.min.x, y),
                    Pos2::new(selected_rect.max.x, y),
                ],
                Stroke::new(2., theme.style().color().accents().blue()),
            );
        });

        state.push_actions(actions);

        ui.add_space(12.);

        match selected_tab {
            ServerTab::Rules => self.rules.update(ui, state, theme),
            ServerTab::Responses => self.responses.update(ui, state, theme),
        }
    }
}
