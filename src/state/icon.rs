//! The icon glyphs used across the UI.
//!
//! Icons are plain Unicode characters, so a glyph only appears if the family it
//! is drawn with actually carries it — otherwise it renders as tofu. Two
//! families cover the set between them, and each icon must be drawn with one
//! that has it:
//!
//! * `FontFamily::Monospace` — egui backs it with
//!   `Hack → Ubuntu-Light → NotoEmoji → emoji-icon-font`. Source of the arrows
//!   ([`request`](FrapiIcon::request), [`websocket`](FrapiIcon::websocket),
//!   [`play`](FrapiIcon::play)) and the pictographs
//!   ([`folder`](FrapiIcon::folder)).
//! * `FontFamily::Name(font().noto_sans_regular())` — Noto Sans Symbols. Source
//!   of [`home`](FrapiIcon::home), [`diamond`](FrapiIcon::diamond),
//!   [`env`](FrapiIcon::env), [`sun`](FrapiIcon::sun) and [`moon`](FrapiIcon::moon),
//!   which the Monospace stack does *not* have.
//!
//! The app's other named families (`jb_mono_*`, `dm_sans_*`, `syne_*`) hold one
//! text font each with no fallback, so no icon may be drawn with those.

#[derive(Clone)]
pub struct FrapiIcon {
    circle: String,
    home: String,
    diamond: String,
    sun: String,
    moon: String,
    gear: String,
    env: String,
    folder: String,
    request: String,
    websocket: String,
    right_triangle: String,
    right_bottom_triangle: String,
    play: String,
    stop: String,
    logs: String,
    about: String,
}

impl Default for FrapiIcon {
    fn default() -> Self {
        Self::new()
    }
}

impl FrapiIcon {
    pub fn new() -> Self {
        Self {
            circle: "◉".to_string(),
            home: "⌂".to_string(),
            diamond: "⌬".to_string(),
            sun: "⛯".to_string(),
            moon: "☽".to_string(),
            gear: "⚙".to_string(),
            // Viewdata square (U+2317): a grid, for the env key/value table.
            env: "⌗".to_string(),
            folder: "📁".to_string(),
            // Request/response exchange (U+21C4) and a duplex link (U+21CC).
            request: "⇄".to_string(),
            websocket: "⇌".to_string(),
            right_triangle: "▶".to_string(),
            right_bottom_triangle: "◢".to_string(),
            play: "▶".to_string(),
            stop: "■".to_string(),
            logs: "⎗".to_string(),
            // Information source (U+2139); drawn with Noto Sans Symbols.
            about: "ℹ".to_string(),
        }
    }

    pub fn circle(&self) -> String {
        self.circle.clone()
    }
    pub fn home(&self) -> String {
        self.home.clone()
    }
    pub fn diamond(&self) -> String {
        self.diamond.clone()
    }
    pub fn sun(&self) -> String {
        self.sun.clone()
    }
    pub fn moon(&self) -> String {
        self.moon.clone()
    }
    pub fn gear(&self) -> String {
        self.gear.clone()
    }
    /// Marks the environment-variables section.
    pub fn env(&self) -> String {
        self.env.clone()
    }
    pub fn folder(&self) -> String {
        self.folder.clone()
    }
    /// Marks an HTTP request entity.
    pub fn request(&self) -> String {
        self.request.clone()
    }
    /// Marks a WebSocket entity.
    pub fn websocket(&self) -> String {
        self.websocket.clone()
    }
    pub fn play(&self) -> String {
        self.play.clone()
    }
    pub fn stop(&self) -> String {
        self.stop.clone()
    }
    pub fn right_triangle(&self) -> String {
        self.right_triangle.clone()
    }
    pub fn right_bottom_triangle(&self) -> String {
        self.right_bottom_triangle.clone()
    }
    pub fn logs(&self) -> String {
        self.logs.clone()
    }
    /// Marks the About dialog button.
    pub fn about(&self) -> String {
        self.about.clone()
    }
}
