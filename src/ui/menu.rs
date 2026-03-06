use egui::{Align, Context, Layout, Separator, TopBottomPanel, vec2};

use crate::{
    state::FrapiState,
    ui::{
        menu::widget::{
            logo, menu_button, menu_button_cancel_changes, menu_button_save_changes,
            panel_frame_surface, setup_buttons_style, setup_element_separator,
            setup_panel_separator, theme_button, unsaved_mark_title,
        },
        page::FrapiPages,
    },
};

mod widget;

pub struct PagesMenu {}

impl PagesMenu {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&mut self, ctx: &Context, state: &mut FrapiState) {
        setup_panel_separator(ctx, state.theme());
        TopBottomPanel::top("menu-bar")
            .frame(panel_frame_surface(state.theme()))
            .show(ctx, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    // Logo
                    ui.add(logo(state.theme()));

                    // Separator
                    setup_element_separator(ui, state.theme());
                    ui.add_sized(vec2(1., 17.), Separator::default().vertical());

                    setup_buttons_style(ui, state.theme());

                    // To Client - btn
                    if ui
                        .add(menu_button(
                            state.theme().icon().home(),
                            state.selected_page == FrapiPages::Client,
                            state.theme(),
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Client);
                    }

                    // To Server - btn
                    if ui
                        .add(menu_button(
                            state.theme().icon().diamond(),
                            state.selected_page == FrapiPages::Server,
                            state.theme(),
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Server);
                    }

                    ui.add_space(20.);

                    // Separator
                    setup_element_separator(ui, state.theme());
                    ui.add_sized(vec2(1., 17.), Separator::default().vertical());

                    // Unsaved mark - lbl
                    ui.add(unsaved_mark_title(state.theme()));

                    // Cancel changes - btn
                    if ui
                        .add_sized(vec2(70., 20.), menu_button_cancel_changes(state.theme()))
                        .clicked()
                    {
                        state.action_cancel_selected();
                    }

                    // Save changes - btn
                    if ui
                        .add_sized(vec2(90., 26.), menu_button_save_changes(state.theme()))
                        .clicked()
                    {
                        state.action_save_selected();
                    }

                    ui.add_space(ui.available_width() - 140.);

                    // Switch theme - btn
                    if ui
                        .add_sized(vec2(70., 25.), theme_button(state.theme()))
                        .clicked()
                    {
                        state.toggle_theme();
                    };

                    // Settings - btn
                    if ui
                        .add(menu_button(
                            state.theme().icon().gear(),
                            state.selected_page == FrapiPages::Settings,
                            state.theme(),
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Settings);
                    }
                })
            });
    }
}
