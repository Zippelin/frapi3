use std::sync::Arc;

use eframe::{App, CreationContext, Frame, NativeOptions, run_native};
use egui::{FontData, FontDefinitions, FontFamily, ViewportBuilder};

use crate::{
    state::FrapiState,
    ui::{FrapiUI, theme::FrapiFont},
};

pub mod state;
pub mod ui;

/// FRapi application
pub struct Frapi {
    pub ui: FrapiUI,
}

impl Frapi {
    /// Load application settings, convert to States
    fn new() -> Self {
        Self {
            ui: FrapiUI::new(FrapiState::new()),
        }
    }

    // Add image cacher
    fn setup_loaders(self, cc: &CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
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
            // Syne has no Cyrillic — fall back to JetBrains Mono for those glyphs.
            vec![
                "Syne-ExtraBold".to_owned(),
                "JetBrainsMono-Regular.ttf".to_owned(),
            ],
        );

        fonts.font_data.insert(
            "Syne-Bold".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/syne/Syne-Bold.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.syne_bold().into()),
            vec![
                "Syne-Bold".to_owned(),
                "JetBrainsMono-Regular.ttf".to_owned(),
            ],
        );

        fonts.font_data.insert(
            "DMSans-Regular".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/dm_sans/DMSans-Regular.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.dm_sans_extrabold().into()),
            // DM Sans (bundled) has no Cyrillic — fall back to JetBrains Mono.
            vec![
                "DMSans-ExtraBold".to_owned(),
                "JetBrainsMono-Regular.ttf".to_owned(),
            ],
        );

        fonts.font_data.insert(
            "DMSans-ExtraBold".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/dm_sans/DMSans-ExtraBold.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.dm_sans_regular().into()),
            vec![
                "DMSans-Regular".to_owned(),
                "JetBrainsMono-Regular.ttf".to_owned(),
            ],
        );

        fonts.font_data.insert(
            "NotoSansSymbols-Regular".into(),
            Arc::new(FontData::from_static(include_bytes!(
                "../assets/fonts/noto_sans_symbols/NotoSansSymbols-Regular.ttf"
            ))),
        );

        fonts.families.insert(
            FontFamily::Name(frapi_fonts.noto_sans_regular().into()),
            vec!["NotoSansSymbols-Regular".to_owned()],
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
        let frapi_app = Self::new();
        let viewport = ViewportBuilder::default()
            .with_inner_size([1024.0, 600.])
            .with_min_inner_size([1024.0, 600.]);

        let options = NativeOptions {
            viewport,
            ..Default::default()
        };

        let _ = run_native(
            "FrAPI",
            options,
            Box::new(|cc| Ok(Box::new(frapi_app.setup_loaders(cc).setup_fonts(cc)))),
        );
    }
}

impl App for Frapi {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        let _ = frame;
        self.ui.update(ui);
    }
}

#[tokio::main]
async fn main() {
    Frapi::run();
}
