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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone)]
pub struct FrapiTheme {
    mode: ThemeMode,
    style: FrapiStyle,
    icon: FrapiIcon,
}

impl FrapiTheme {
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            style: FrapiStyle::dark(),
            icon: FrapiIcon::new(),
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            style: FrapiStyle::light(),
            icon: FrapiIcon::new(),
        }
    }

    pub fn is_light(&self) -> bool {
        self.mode == ThemeMode::Light
    }

    pub fn style(&self) -> &FrapiStyle {
        &self.style
    }

    pub fn style_mut(&mut self) -> &mut FrapiStyle {
        &mut self.style
    }

    pub fn icon(&self) -> &FrapiIcon {
        &self.icon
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

#[derive(Clone, Default)]
pub struct FrapiFont;

impl FrapiFont {
    pub fn new() -> Self {
        Self
    }

    pub fn syne_bold(&self) -> &'static str {
        "syne_bold"
    }
    pub fn syne_extrabold(&self) -> &'static str {
        "syne_extrabold"
    }
    pub fn dm_sans_regular(&self) -> &'static str {
        "dm_sans_regular"
    }
    pub fn dm_sans_extrabold(&self) -> &'static str {
        "dm_sans_extrabold"
    }
    pub fn noto_sans_regular(&self) -> &'static str {
        "noto_sans_regular"
    }
    pub fn jb_mono_thin(&self) -> &'static str {
        "jb_mono_thin"
    }
    pub fn jb_mono_regular(&self) -> &'static str {
        "jb_mono_regular"
    }
}

#[derive(Clone)]
pub struct CodeHighlighter {
    /// Highlighted `LayoutJob` per (text hash, lang) — avoids re-running the regex.
    cache: LruCache<(u64, String), LayoutJob>,
    /// Shaped galley per (text hash, wrap width, lang). On a hit the body is not
    /// re-highlighted nor the `LayoutJob` (and its text `String`) re-cloned.
    galley_cache: LruCache<(u64, u32, &'static str), Arc<egui::Galley>>,
}

impl CodeHighlighter {
    pub fn dark() -> Self {
        Self {
            cache: LruCache::new(NonZeroUsize::new(64).unwrap()),
            galley_cache: LruCache::new(NonZeroUsize::new(64).unwrap()),
        }
    }

    pub fn light() -> Self {
        Self {
            cache: LruCache::new(NonZeroUsize::new(64).unwrap()),
            galley_cache: LruCache::new(NonZeroUsize::new(64).unwrap()),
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
                code,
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

    /// Shared highlighter: paints regex matches with `color_key` and everything
    /// else with `color_other`. `lang` only participates in the cache key.
    fn highlight_with(&mut self, code: &str, lang: &str, re: &Regex) -> LayoutJob {
        let key = (Self::hash_text(code), lang.to_string());

        if let Some(job) = self.cache.get(&key) {
            return job.clone();
        }
        let mut job = LayoutJob::default();

        let color_other = Color32::from_rgb(168, 128, 108);
        let color_key = Color32::from_rgb(168, 215, 246);

        let mut buff = 0;
        for capture in re.captures_iter(code) {
            let matched = match capture.get(0) {
                Some(val) => val,
                None => continue,
            };
            Self::append_run(&mut job, &code[buff..matched.start()], color_other);
            Self::append_run(&mut job, &code[matched.start()..matched.end()], color_key);
            buff = matched.end();
        }

        if code.len() > buff {
            Self::append_run(&mut job, &code[buff..], color_other);
        }

        self.cache.push(key, job.clone());
        job
    }

    fn append_run(job: &mut LayoutJob, text: &str, color: Color32) {
        job.append(
            text,
            0.0,
            TextFormat {
                font_id: FontId::monospace(11.0),
                color,
                background: Color32::TRANSPARENT,
                ..Default::default()
            },
        );
    }

    pub fn highlight_xml(&mut self, code: &str, lang: &str) -> LayoutJob {
        self.highlight_with(code, lang, &MARKUP_RE)
    }

    pub fn highlight_html(&mut self, code: &str, lang: &str) -> LayoutJob {
        self.highlight_with(code, lang, &MARKUP_RE)
    }

    pub fn highlight_json(&mut self, code: &str, lang: &str) -> LayoutJob {
        self.highlight_with(code, lang, &JSON_RE)
    }

    /// Return a shaped galley for `text` at `wrap_width`, reusing the cached one
    /// when nothing changed. On a miss the body is highlighted once and shaped;
    /// on a hit neither the regex nor the `LayoutJob`/text clone run.
    fn layout_cached(
        &mut self,
        ui: &Ui,
        text: &str,
        wrap_width: f32,
        lang: &'static str,
    ) -> Arc<egui::Galley> {
        let key = (Self::hash_text(text), wrap_width.to_bits(), lang);
        if let Some(galley) = self.galley_cache.get(&key) {
            return galley.clone();
        }

        let mut job = self.highlight(text, lang);
        job.wrap.max_width = wrap_width;
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        self.galley_cache.push(key, galley.clone());
        galley
    }

    pub fn layout_json(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            self.layout_cached(ui, string.as_str(), wrap_width, "json")
        }
    }
    pub fn layout_xml(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            self.layout_cached(ui, string.as_str(), wrap_width, "xml")
        }
    }
    pub fn layout_html(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            self.layout_cached(ui, string.as_str(), wrap_width, "html")
        }
    }
    pub fn layout_default(&mut self) -> impl FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<egui::Galley> {
        move |ui: &Ui, string: &dyn TextBuffer, wrap_width: f32| {
            self.layout_cached(ui, string.as_str(), wrap_width, "default")
        }
    }
}
