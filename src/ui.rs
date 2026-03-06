use egui::{CentralPanel, Context, Window, pos2, vec2};

use crate::{
    state::FrapiState,
    ui::{menu::PagesMenu, page::client::ClientPage, page::settings::FrapiSettings},
};

mod menu;
pub mod page;

pub struct FrapiUI {
    state: FrapiState,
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
        }
    }

    pub fn update(&mut self, ctx: &Context) {
        self.pages_menu.update(ctx, &mut self.state);
        match &self.state.selected_page {
            page::FrapiPages::Client => self.client_page.update(ctx, &mut self.state),
            page::FrapiPages::Server => todo!(),
            page::FrapiPages::Settings => self.settings_page.update(ctx, &mut self.state),
        }

        self.state.process_actions();
    }
}
