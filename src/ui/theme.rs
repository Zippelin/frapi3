use std::{
    hash::{DefaultHasher, Hash, Hasher},
    num::NonZeroUsize,
    sync::{Arc, LazyLock},
};

use egui::{Color32, FontId, TextBuffer, TextFormat, Ui, text::LayoutJob};
use lru::LruCache;
use regex::Regex;

use crate::state::{color::Color, icon::FrapiIcon};

// Compiled once on first use instead of on every cache miss (every keystroke).
static JSON_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""(?P<key>.+)"\s*:"#).unwrap());
static MARKUP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<\S+?>|<\S+\s|>|".+?""#).unwrap());

#[derive(Clone)]
pub enum FrapiTheme {
    Light { style: FrapiStyle, icon: FrapiIcon },
    Dark { style: FrapiStyle, icon: FrapiIcon },
}

impl FrapiTheme {
    pub fn dark() -> Self {
        Self::Dark {
            style: FrapiStyle::dark(),
            icon: FrapiIcon::new(),
        }
    }

    pub fn light() -> Self {
        Self::Light {
            style: FrapiStyle::light(),
            icon: FrapiIcon::new(),
        }
    }

    pub fn is_light(&self) -> bool {
        match &self {
            FrapiTheme::Light { style: _, icon: _ } => true,
            FrapiTheme::Dark { style: _, icon: _ } => false,
        }
    }

    pub fn style(&self) -> &FrapiStyle {
        match &self {
            FrapiTheme::Light { style, icon: _ } => style,
            FrapiTheme::Dark { style, icon: _ } => style,
        }
    }

    pub fn style_mut(&mut self) -> &mut FrapiStyle {
        match self {
            FrapiTheme::Light { style, icon: _ } => style,
            FrapiTheme::Dark { style, icon: _ } => style,
        }
    }

    pub fn icon(&self) -> &FrapiIcon {
        match &self {
            FrapiTheme::Light { style: _, icon } => icon,
            FrapiTheme::Dark { style: _, icon } => icon,
        }
    }
}

#[derive(Clone)]
pub struct FrapiStyle {
    color: Color,
    font: FrapiFont,
    code_highlighter: CodeHighlighter,
}

impl FrapiStyle {
    pub fn dark() -> Self {
        Self {
            color: Color::dark(),
            font: FrapiFont::new(),
            code_highlighter: CodeHighlighter::dark(),
        }
    }

    pub fn light() -> Self {
        Self {
            color: Color::light(),
            font: FrapiFont::new(),
            code_highlighter: CodeHighlighter::light(),
        }
    }

    pub fn color(&self) -> &Color {
        &self.color
    }
    pub fn font(&self) -> &FrapiFont {
        &self.font
    }

    pub fn highlight_json_layout(
        &mut self,
    ) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        self.code_highlighter.layout_json()
    }
    pub fn highlight_xml_layout(
        &mut self,
    ) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        self.code_highlighter.layout_xml()
    }
    pub fn highlight_html_layout(
        &mut self,
    ) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        self.code_highlighter.layout_html()
    }
    pub fn highlight_default_layout(
        &mut self,
    ) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        self.code_highlighter.layout_default()
    }
}

#[derive(Clone)]
pub struct FrapiFont {
    syne_bold: String,
    syne_extrabold: String,
    dm_sans_regular: String,
    dm_sans_extrabold: String,
    noto_sans_regular: String,
    jb_mono_thin: String,
    jb_mono_regular: String,
}

impl FrapiFont {
    pub fn new() -> Self {
        Self {
            syne_bold: "syne_bold".into(),
            syne_extrabold: "syne_extrabold".into(),
            dm_sans_regular: "dm_sans_regular".into(),
            dm_sans_extrabold: "dm_sans_extrabold".into(),
            noto_sans_regular: "noto_sans_regular".into(),
            jb_mono_thin: "jb_mono_thin".into(),
            jb_mono_regular: "jb_mono_regular".into(),
        }
    }

    pub fn syne_bold(&self) -> String {
        self.syne_bold.clone()
    }
    pub fn syne_extrabold(&self) -> String {
        self.syne_extrabold.clone()
    }
    pub fn dm_sans_regular(&self) -> String {
        self.dm_sans_regular.clone()
    }
    pub fn dm_sans_extrabold(&self) -> String {
        self.dm_sans_extrabold.clone()
    }
    pub fn noto_sans_regular(&self) -> String {
        self.noto_sans_regular.clone()
    }
    pub fn jb_mono_thin(&self) -> String {
        self.jb_mono_thin.clone()
    }
    pub fn jb_mono_regular(&self) -> String {
        self.jb_mono_regular.clone()
    }
}

#[derive(Clone)]
pub struct CodeHighlighter {
    cache: LruCache<(u64, String), LayoutJob>,
}

impl CodeHighlighter {
    pub fn dark() -> Self {
        Self {
            cache: LruCache::new(NonZeroUsize::new(64).unwrap()),
        }
    }

    pub fn light() -> Self {
        Self {
            cache: LruCache::new(NonZeroUsize::new(64).unwrap()),
        }
    }

    fn hash_text(text: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        hasher.finish()
    }

    // TODO: optimize layout calls
    pub fn highlight(&mut self, code: &str, lang: &str) -> LayoutJob {
        if lang == "json" {
            return self.highlight_json(code, lang);
        } else if lang == "xml" {
            return self.highlight_xml(code, lang);
        } else if lang == "html" {
            return self.highlight_html(code, lang);
        } else if lang == "default" {
            return self.highlight_default(code, lang);
        }
        LayoutJob::default()
    }

    pub fn highlight_default(&mut self, code: &str, lang: &str) -> LayoutJob {
        let key = (Self::hash_text(code), lang.to_string());

        if let Some(job) = self.cache.get(&key) {
            return job.clone();
        }

        let mut job = LayoutJob::default();
        job.append(
                &code,
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: Color32::GREEN,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
        self.cache.push(key, job.clone());
        job
    }
    pub fn highlight_xml(&mut self, code: &str, lang: &str) -> LayoutJob {
        let key = (Self::hash_text(code), lang.to_string());

        if let Some(job) = self.cache.get(&key) {
            return job.clone();
        }
        let mut job = LayoutJob::default();

        let re = &*MARKUP_RE;

        let color_other = Color32::from_rgb(168, 128, 108);
        let color_key = Color32::from_rgb(168, 215, 246);

        let mut buff = 0;

        for capture in re.captures_iter(code) {
            let matched = match capture.get(0) {
                Some(val) => val,
                None => continue,
            };
            job.append(
                &code[buff..matched.start()],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_other,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
            buff += &code[buff..matched.start()].len();

            job.append(
                &code[matched.start()..matched.end()],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_key,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );

            buff += &code[matched.start()..matched.end()].len();
        }

        if code.len() > buff {
            job.append(
                &code[buff..],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_other,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
        }
        self.cache.push(key, job.clone());
        job
    }

    pub fn highlight_html(&mut self, code: &str, lang: &str) -> LayoutJob {
        let key = (Self::hash_text(code), lang.to_string());

        if let Some(job) = self.cache.get(&key) {
            return job.clone();
        }
        let mut job = LayoutJob::default();

        let re = &*MARKUP_RE;

        let color_other = Color32::from_rgb(168, 128, 108);
        let color_key = Color32::from_rgb(168, 215, 246);

        let mut buff = 0;

        for capture in re.captures_iter(code) {
            let matched = match capture.get(0) {
                Some(val) => val,
                None => continue,
            };
            job.append(
                &code[buff..matched.start()],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_other,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
            buff += &code[buff..matched.start()].len();

            job.append(
                &code[matched.start()..matched.end()],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_key,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );

            buff += &code[matched.start()..matched.end()].len();
        }

        if code.len() > buff {
            job.append(
                &code[buff..],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_other,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
        }
        self.cache.push(key, job.clone());
        job
    }

    pub fn highlight_json(&mut self, code: &str, lang: &str) -> LayoutJob {
        let key = (Self::hash_text(code), lang.to_string());

        if let Some(job) = self.cache.get(&key) {
            return job.clone();
        }
        let mut job = LayoutJob::default();

        let re = &*JSON_RE;

        let color_other = Color32::from_rgb(168, 128, 108);
        let color_key = Color32::from_rgb(168, 215, 246);

        let mut buff = 0;

        for capture in re.captures_iter(code) {
            let matched = match capture.get(0) {
                Some(val) => val,
                None => continue,
            };
            job.append(
                &code[buff..matched.start()],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_other,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
            buff += &code[buff..matched.start()].len();

            job.append(
                &code[matched.start()..matched.end()],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_key,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );

            buff += &code[matched.start()..matched.end()].len();
        }

        if code.len() > buff {
            job.append(
                &code[buff..],
                0.0,
                TextFormat {
                    font_id: FontId::monospace(11.0),
                    color: color_other,
                    background: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
        }
        self.cache.push(key, job.clone());
        job
    }

    pub fn layout_json(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            let mut job = self.highlight_json(string.as_str(), "json");
            job.wrap.max_width = wrap_width;
            ui.fonts_mut(|f| f.layout_job(job))
        }
    }
    pub fn layout_xml(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            let mut job = self.highlight_xml(string.as_str(), "xml");
            job.wrap.max_width = wrap_width;
            ui.fonts_mut(|f| f.layout_job(job))
        }
    }
    pub fn layout_html(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            let mut job = self.highlight(string.as_str(), "html");
            job.wrap.max_width = wrap_width;
            ui.fonts_mut(|f| f.layout_job(job))
        }
    }
    pub fn layout_default(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            let mut job = self.highlight(string.as_str(), "default");
            job.wrap.max_width = wrap_width;
            ui.fonts_mut(|f| f.layout_job(job))
        }
    }
}
