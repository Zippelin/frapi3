use egui::{Ui};

use crate::{
    state::{FrapiState, theme::SelectedTheme},
    ui::{
        menu::PagesMenu,
        page::{client::ClientPage, settings::FrapiSettings},
        theme::FrapiTheme,
    },
};

mod menu;
pub mod page;
pub mod theme;

pub struct FrapiUI {
    state: FrapiState,
    theme: FrapiTheme,
    pages_menu: PagesMenu,
    client_page: ClientPage,
    settings_page: FrapiSettings,
}

impl FrapiUI {
    pub fn new(state: FrapiState) -> Self {
        Self {
            state,
            pages_menu: PagesMenu::new(),
            client_page: ClientPage::new(),
            settings_page: FrapiSettings::new(),
            theme: FrapiTheme::dark(),
        }
    }

    pub fn update(&mut self, ui: &mut Ui) {
        self.setup_theme();

        self.pages_menu.update(ui, &mut self.state, &self.theme);

        match &self.state.selected_page {
            page::FrapiPages::Client => {
                self.client_page
                    .update(ui, &mut self.state, &mut self.theme)
            }
            page::FrapiPages::Server => {
                ui.centered_and_justified(|ui| {
                    ui.label("Server page — coming soon");
                });
            }
            page::FrapiPages::Settings => {
                self.settings_page.update(ui, &mut self.state, &self.theme)
            }
        }

        self.state.process_actions(ui);
    }

    fn setup_theme(&mut self) {
        match self.state.selected_theme {
            SelectedTheme::Dark => {
                if self.theme.is_light() {
                    self.theme = FrapiTheme::dark();
                }
            }
            SelectedTheme::Light => {
                if !self.theme.is_light() {
                    self.theme = FrapiTheme::light();
                }
            }
        };
    }
}
