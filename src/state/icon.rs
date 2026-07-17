//! The icon glyphs used across the UI, rendered from the bundled symbol font.

#[derive(Clone)]
pub struct FrapiIcon {
    circle: String,
    home: String,
    diamond: String,
    sun: String,
    moon: String,
    gear: String,
    folder: String,
    right_triangle: String,
    right_bottom_triangle: String,
    play: String,
    stop: String,
    logs: String,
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
            folder: "📁".to_string(),
            right_triangle: "▶".to_string(),
            right_bottom_triangle: "◢".to_string(),
            play: "▶".to_string(),
            stop: "■".to_string(),
            logs: "⎗".to_string(),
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
    pub fn folder(&self) -> String {
        self.folder.clone()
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
}
