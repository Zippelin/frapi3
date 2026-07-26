//! The top menu bar: logo, page switcher, the unsaved-changes controls for the
//! open entity, and the theme toggle.

use egui::{Align, Layout, Panel, Separator, Ui, vec2};

use crate::{
    state::FrapiState,
    ui::{
        menu::widget::{
            logo, menu_button, menu_button_cancel_changes, menu_button_save_changes,
            panel_frame_surface, setup_buttons_style, setup_element_separator,
            setup_panel_separator, theme_button, unsaved_mark_title,
        },
        page::FrapiPages,
        theme::FrapiTheme,
    },
};

mod widget;

/// The top menu bar. Stateless — everything it shows comes from
/// [`FrapiState`].
pub struct PagesMenu {}

impl PagesMenu {
    /// Create the menu.
    pub fn new() -> Self {
        Self {}
    }

    /// Draw the bar.
    ///
    /// The Save/Cancel controls only appear when the *open* entity has unsaved
    /// changes, so they act on the selection rather than the whole document.
    pub fn update(&mut self, ui: &mut Ui, state: &mut FrapiState, theme: &FrapiTheme) {
        setup_panel_separator(ui, theme);
        Panel::top("menu-bar")
            .frame(panel_frame_surface(theme))
            .show_inside(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    // Logo
                    ui.add(logo(theme));

                    // Separator
                    setup_element_separator(ui, theme);
                    ui.add_sized(vec2(1., 17.), Separator::default().vertical());

                    setup_buttons_style(ui, theme);

                    // To Client - btn
                    if ui
                        .add(menu_button(
                            theme.icon().home(),
                            state.selected_page == FrapiPages::Client,
                            theme,
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Client);
                    }

                    // To Server - btn
                    if ui
                        .add(menu_button(
                            theme.icon().diamond(),
                            state.selected_page == FrapiPages::Server,
                            theme,
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Server);
                    }

                    ui.add_space(20.);

                    // Separator
                    let is_changed = match state.selected_page {
                        FrapiPages::Client => match state.data().client().get_selected_entity() {
                            Some((_, entity)) => entity.is_changed(),
                            None => false,
                        },
                        FrapiPages::Server => match state.data().server().get_selected() {
                            Some(entity) => entity.is_changed(),
                            None => false,
                        },
                        FrapiPages::Environment => match state.data().env().get_selected() {
                            Some(container) => container.is_changed(),
                            None => false,
                        },
                        FrapiPages::Settings => false,
                    };

                    if is_changed {
                        setup_element_separator(ui, theme);
                        ui.add_sized(vec2(1., 17.), Separator::default().vertical());

                        // Unsaved mark - lbl
                        ui.add(unsaved_mark_title(theme));

                        // Cancel changes - btn
                        if ui
                            .add_sized(vec2(70., 20.), menu_button_cancel_changes(theme))
                            .clicked()
                        {
                            state.action_cancel_selected();
                        }

                        // Save changes - btn
                        if ui
                            .add_sized(vec2(90., 26.), menu_button_save_changes(theme))
                            .clicked()
                        {
                            state.action_save_selected();
                        }
                    }

                    // Reserve room for the right-aligned controls: theme toggle
                    // (~70), the about, environment and settings buttons (~30 each).
                    ui.add_space(ui.available_width() - 205.);

                    // Switch theme - btn
                    if ui.add_sized(vec2(70., 25.), theme_button(theme)).clicked() {
                        state.toggle_theme();
                    };

                    // Environment variables - btn
                    if ui
                        .add(menu_button(
                            theme.icon().env(),
                            state.selected_page == FrapiPages::Environment,
                            theme,
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Environment);
                    }

                    // Settings - btn
                    if ui
                        .add(menu_button(
                            theme.icon().gear(),
                            state.selected_page == FrapiPages::Settings,
                            theme,
                        ))
                        .clicked()
                    {
                        state.select_page(FrapiPages::Settings);
                    }

                    // About - btn (opens the About modal; never a "selected" page)
                    if ui
                        .add(menu_button(theme.icon().about(), false, theme))
                        .clicked()
                    {
                        state.open_about();
                    }
                })
            });
    }
}
