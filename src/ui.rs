//! The UI root: owns the state and every page, and drives one frame.
//!
//! Each frame runs in a fixed order — apply the theme, handle window/close and
//! shortcuts, pump worker events, draw the menu and the active page, then apply
//! the actions the widgets queued (see [`crate::state`] for why mutation is
//! deferred), and finally draw any modal on top.

use egui::{Key, Modifiers, Ui, ViewportCommand};

use crate::{
    state::{FrapiState, theme::SelectedTheme},
    ui::{
        menu::PagesMenu,
        page::{
            client::ClientPage, environment::EnvironmentPage, server::ServerPage,
            settings::FrapiSettings,
        },
        theme::FrapiTheme,
    },
};

mod about_dialog;
mod close_dialog;
pub mod common_headers;
pub mod context_menu;
pub mod data_table;
pub mod dropdown;
pub mod highlight;
pub mod list_row;
mod menu;
pub mod page;
pub mod placeholder_input;
pub mod suggest;
pub mod syntax;
pub mod theme;

/// Root of the interface. Holds the application state, the active theme and one
/// long-lived instance of each page.
pub struct FrapiUI {
    state: FrapiState,
    theme: FrapiTheme,
    pages_menu: PagesMenu,
    client_page: ClientPage,
    server_page: ServerPage,
    environment_page: EnvironmentPage,
    settings_page: FrapiSettings,
}

impl FrapiUI {
    /// Build the UI around already-loaded state.
    ///
    /// Starts on the dark theme; [`setup_theme`](Self::setup_theme) swaps it on
    /// the first frame if the state says otherwise.
    pub fn new(state: FrapiState) -> Self {
        Self {
            state,
            pages_menu: PagesMenu::new(),
            client_page: ClientPage::new(),
            server_page: ServerPage::new(),
            environment_page: EnvironmentPage::new(),
            settings_page: FrapiSettings::new(),
            theme: FrapiTheme::dark(),
        }
    }

    /// Draw one frame and apply everything it queued.
    pub fn update(&mut self, ui: &mut Ui) {
        self.setup_theme();

        // Track window size and intercept close requests before drawing.
        self.handle_window_and_close(ui);

        // Keyboard shortcuts (Cmd+S / Ctrl+S to save).
        self.handle_shortcuts(ui);

        // Drain running server workers' events (client lists, logs).
        self.state.poll_servers();

        self.pages_menu.update(ui, &mut self.state, &self.theme);

        // Take the suggestion popup's navigation keys before any field is drawn,
        // so a focused single-line field can't move its caret / blur on them.
        suggest::consume_navigation(ui);

        // Publish the environment container/key snapshot for this frame so the
        // placeholder-completion popup in the input fields can read it without
        // threading state through every field draw fn.
        let env_snapshot = self
            .state
            .data()
            .env()
            .iter()
            .map(|(_, container)| {
                let data = container.data();
                let keys = data.vars.iter().map(|(k, _)| k.clone()).collect();
                (data.name.clone(), keys)
            })
            .collect();
        placeholder_input::publish_suggestions(ui, env_snapshot);

        // Publish the custom methods in use anywhere in the tree, so the request
        // method dropdown can offer them as choices.
        let custom_methods = self.state.data().client().tree().custom_method_labels();
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("known-custom-methods"),
                std::sync::Arc::new(custom_methods),
            )
        });

        match &self.state.selected_page {
            page::FrapiPages::Client => {
                self.client_page
                    .update(ui, &mut self.state, &mut self.theme)
            }
            page::FrapiPages::Server => self.server_page.update(ui, &mut self.state, &self.theme),
            page::FrapiPages::Environment => {
                self.environment_page
                    .update(ui, &mut self.state, &self.theme)
            }
            page::FrapiPages::Settings => {
                self.settings_page.update(ui, &mut self.state, &self.theme)
            }
        }

        self.state.process_actions(ui);

        // The unsaved-changes prompt is drawn on top of everything.
        self.draw_close_dialog(ui);

        // The About modal, likewise on top.
        about_dialog::draw(ui, &mut self.state, &self.theme);
    }

    /// Global keyboard shortcuts:
    /// - Cmd/Ctrl+S saves the currently open entity (if it has changes).
    /// - Cmd/Ctrl+Shift+S saves everything.
    ///
    /// The shortcuts are consumed, so the key press never reaches a focused
    /// widget.
    fn handle_shortcuts(&mut self, ui: &mut Ui) {
        let (save_all, save_selected) = ui.ctx().input_mut(|i| {
            // Consume the Shift variant first so the plain variant can't also
            // fire from the same key press.
            let save_all = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S)
                || i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::S);
            let save_selected =
                i.consume_key(Modifiers::COMMAND, Key::S) || i.consume_key(Modifiers::CTRL, Key::S);
            (save_all, save_selected)
        });
        if save_all {
            self.state.action_save_all();
        } else if save_selected {
            self.state.action_save_selected();
        }
    }

    /// Called on shutdown via any exit path (window close button, Cmd+Q, OS
    /// quit). Persists the last known window geometry, which the per-frame
    /// tracking has kept up to date.
    pub fn on_exit(&mut self) {
        self.state.save_window_only();
    }

    /// Remember the live window geometry and decide what a close request means.
    ///
    /// Geometry is captured every frame so any exit path (including ones that
    /// skip our code) can persist the last known size. Quitting and closing the
    /// window are treated alike: both open the unsaved-changes prompt when there
    /// is anything to lose, and go straight through when there isn't.
    fn handle_window_and_close(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();

        // Capture current geometry. `inner_rect` can be `None` for the root
        // window, so fall back to `screen_rect` for the size. Position comes
        // from the outer rect (includes decorations) when available.
        let (inner, outer) = ctx.input(|i| {
            let vp = i.viewport();
            (vp.inner_rect, vp.outer_rect)
        });
        let size = inner
            .map(|rect| rect.size())
            .unwrap_or_else(|| ctx.content_rect().size());
        let pos = outer.or(inner).map(|rect| (rect.min.x, rect.min.y));
        self.state.set_window_geometry(size.x, size.y, pos);

        // A quit request reaches us one of two ways: as a plain key press
        // (Windows/Linux), or through `quit::take_request` on macOS, where the
        // app menu eats Cmd+Q before egui ever sees the key.
        let quit_requested = ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND, Key::Q) || i.consume_key(Modifiers::CTRL, Key::Q)
        }) || crate::quit::take_request();

        if quit_requested {
            // Window geometry is persisted on every exit path, prompt or not.
            self.state.save_window_only();
            if self.state.has_unsaved_changes() {
                // Nothing to cancel, unlike a close request: no close is in
                // flight yet, so we just ask before starting one.
                self.state.open_close_dialog();
            } else {
                self.state.confirm_close();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.state.is_close_confirmed() {
                // We already asked the user; let this close go through.
                return;
            }
            // Window geometry is always persisted on close, independent of the
            // unsaved-changes dialog.
            self.state.save_window_only();
            if self.state.has_unsaved_changes() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.state.open_close_dialog();
            }
        }
    }

    /// Modal prompt shown when closing with unsaved changes.
    fn draw_close_dialog(&mut self, ui: &mut Ui) {
        close_dialog::draw(ui, &mut self.state, &self.theme);
    }

    /// Rebuild the palette when the selected theme no longer matches the live
    /// one. Cheap no-op on the frames where they already agree.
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
