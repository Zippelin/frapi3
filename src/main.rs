//! FrAPI — a desktop HTTP/WebSocket client with built-in mock servers.
//!
//! This entry point loads the persisted config, registers the bundled fonts,
//! restores the window geometry and starts the eframe event loop. Everything
//! else lives in [`state`] (data and the action pipeline) and [`ui`] (drawing).

// Build as a Windows GUI app in release, so launching it doesn't open a console
// window. Debug builds keep the console for logs/panics during development.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use eframe::{App, CreationContext, Frame, NativeOptions, run_native};
use egui::{FontData, FontDefinitions, FontFamily, IconData, ViewportBuilder};

use crate::{
    state::{FrapiState, persistence},
    ui::{FrapiUI, theme::FrapiFont},
};

pub mod i18n;
pub mod placeholder;
pub mod quit;
pub mod state;
pub mod ui;

/// FRapi application
pub struct Frapi {
    pub ui: FrapiUI,
}

impl Frapi {
    /// Build the application from an on-disk config (entity tree + window).
    fn new(config: &persistence::FrapiConfig) -> Self {
        Self {
            ui: FrapiUI::new(FrapiState::from_config(config)),
        }
    }

    // Add image cacher
    fn setup_loaders(self, cc: &CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        self
    }

    /// Route the OS quit command (macOS Cmd+Q) through our unsaved-changes
    /// prompt. Runs here because the app menu it patches only exists once the
    /// event loop has launched, which is what got us this `CreationContext`.
    fn setup_quit_hook(self, cc: &CreationContext<'_>) -> Self {
        crate::quit::install(&cc.egui_ctx);
        self
    }

    fn setup_fonts(self, cc: &CreationContext<'_>) -> Self {
        let mut fonts = FontDefinitions::default();
        // Syne
        let frapi_fonts = FrapiFont::new();

        fonts.font_data.insert(
            "Syne-ExtraBold".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/syne/Syne-ExtraBold.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.syne_extrabold().into()),
            // Syne has no Cyrillic — fall back to Noto Sans for those glyphs.
            vec!["Syne-ExtraBold".to_owned(), "NotoSans-Regular".to_owned()],
        );

        fonts.font_data.insert(
            "Syne-Bold".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/syne/Syne-Bold.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.syne_bold().into()),
            vec!["Syne-Bold".to_owned(), "NotoSans-Regular".to_owned()],
        );

        fonts.font_data.insert(
            "DMSans-Regular".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/dm_sans/DMSans-Regular.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.dm_sans_extrabold().into()),
            // DM Sans (bundled) has no Cyrillic — fall back to Noto Sans.
            vec!["DMSans-ExtraBold".to_owned(), "NotoSans-Regular".to_owned()],
        );

        fonts.font_data.insert(
            "DMSans-ExtraBold".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/dm_sans/DMSans-ExtraBold.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.dm_sans_regular().into()),
            vec!["DMSans-Regular".to_owned(), "NotoSans-Regular".to_owned()],
        );

        fonts.font_data.insert(
            "NotoSans-Regular".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/noto_sans/NotoSans-Regular.ttf"
            ))),
        );

        fonts.font_data.insert(
            "NotoSansSymbols-Regular".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/noto_sans/NotoSansSymbols-Regular.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.noto_sans_regular().into()),
            // Symbols first (icons), then the regular Noto for any text glyphs.
            vec![
                "NotoSansSymbols-Regular".to_owned(),
                "NotoSans-Regular".to_owned(),
            ],
        );

        fonts.font_data.insert(
            "JetBrainsMonoNL-Thin".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/jb_mono/JetBrainsMonoNL-Thin.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.jb_mono_thin().into()),
            vec!["JetBrainsMonoNL-Thin".to_owned()],
        );
        fonts.font_data.insert(
            "JetBrainsMono-Regular.ttf".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/jb_mono/JetBrainsMono-Regular.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.jb_mono_regular().into()),
            vec!["JetBrainsMono-Regular.ttf".to_owned()],
        );

        cc.egui_ctx.set_fonts(fonts);
        self
    }

    pub fn run() {
        let config = persistence::load();
        // Activate the persisted UI language before any widget is built.
        crate::i18n::init(config.locale);
        let window = config.window.clone();
        let frapi_app = Self::new(&config);
        let mut viewport = ViewportBuilder::default()
            .with_inner_size([window.width, window.height])
            .with_min_inner_size([1024.0, 600.])
            .with_icon(Arc::new(load_icon()));
        // Restore the saved on-screen position, when we have one.
        if let (Some(x), Some(y)) = (window.x, window.y) {
            viewport = viewport.with_position([x, y]);
        }

        let options = NativeOptions {
            viewport,
            ..Default::default()
        };

        let _ = run_native(
            "FrAPI",
            options,
            Box::new(|cc| {
                Ok(Box::new(
                    frapi_app
                        .setup_loaders(cc)
                        .setup_fonts(cc)
                        .setup_quit_hook(cc),
                ))
            }),
        );
    }
}

impl App for Frapi {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        let _ = frame;
        self.ui.update(ui);
    }

    // Persist window geometry on every exit path, including the macOS ones that
    // terminate the process without a `CloseRequested` event (Dock → Quit,
    // logout). Cmd+Q is not one of them any more — see `quit::macos`.
    fn on_exit(&mut self) {
        self.ui.on_exit();
    }
}

/// Decode the embedded PNG app icon into the RGBA pixels eframe needs for the
/// window/dock icon. Without an explicit icon, eframe replaces the `.app`
/// bundle's icon with the default egui logo on macOS once the window opens.
fn load_icon() -> IconData {
    let image = image::load_from_memory(include_bytes!("../assets/icon/icon.png"))
        .expect("embedded app icon should decode")
        .into_rgba8();
    let (width, height) = image.dimensions();
    IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

#[tokio::main]
async fn main() {
    Frapi::run();
}
