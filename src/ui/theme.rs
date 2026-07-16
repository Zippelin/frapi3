use crate::state::{color::Color, icon::FrapiIcon};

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

    pub fn icon(&self) -> &FrapiIcon {
        &self.icon
    }
}

#[derive(Clone)]
pub struct FrapiStyle {
    color: Color,
    font: FrapiFont,
}

impl FrapiStyle {
    pub fn dark() -> Self {
        Self {
            color: Color::dark(),
            font: FrapiFont::new(),
        }
    }

    pub fn light() -> Self {
        Self {
            color: Color::light(),
            font: FrapiFont::new(),
        }
    }

    pub fn color(&self) -> &Color {
        &self.color
    }
    pub fn font(&self) -> &FrapiFont {
        &self.font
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
