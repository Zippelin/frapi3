//! The app's design tokens: colors, font-family names and icon glyphs, bundled
//! per theme.
//!
//! Widgets take a `&FrapiTheme` and read tokens from it rather than hard-coding
//! values, so switching themes is a matter of rebuilding this one struct — see
//! [`FrapiUI::setup_theme`](crate::ui::FrapiUI).

use crate::state::{color::Color, icon::FrapiIcon};

/// Which theme a [`FrapiTheme`] was built for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

/// Everything a widget needs to draw itself on-theme: the palette and fonts
/// (via [`FrapiStyle`]) plus the icon glyphs.
#[derive(Clone)]
pub struct FrapiTheme {
    mode: ThemeMode,
    style: FrapiStyle,
    icon: FrapiIcon,
}

impl FrapiTheme {
    /// Build the dark theme.
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            style: FrapiStyle::dark(),
            icon: FrapiIcon::new(),
        }
    }

    /// Build the light theme.
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            style: FrapiStyle::light(),
            icon: FrapiIcon::new(),
        }
    }

    /// Whether this is the light theme. Widgets use it to pick between two
    /// variants of something the palette doesn't cover.
    pub fn is_light(&self) -> bool {
        self.mode == ThemeMode::Light
    }

    /// Colors and fonts.
    pub fn style(&self) -> &FrapiStyle {
        &self.style
    }

    /// Icon glyphs.
    pub fn icon(&self) -> &FrapiIcon {
        &self.icon
    }
}

/// The palette and font names for one theme.
#[derive(Clone)]
pub struct FrapiStyle {
    color: Color,
    font: FrapiFont,
}

impl FrapiStyle {
    /// Dark palette; fonts are theme-independent.
    pub fn dark() -> Self {
        Self {
            color: Color::dark(),
            font: FrapiFont::new(),
        }
    }

    /// Light palette; fonts are theme-independent.
    pub fn light() -> Self {
        Self {
            color: Color::light(),
            font: FrapiFont::new(),
        }
    }

    /// The color palette.
    pub fn color(&self) -> &Color {
        &self.color
    }

    /// The font-family names.
    pub fn font(&self) -> &FrapiFont {
        &self.font
    }
}

/// The bundled font families, by name.
///
/// Each getter returns the key a family is registered under in
/// [`Frapi::setup_fonts`](crate::Frapi) — pass it to
/// `FontFamily::Name(theme.style().font().x().into())`. The names must stay in
/// sync with that registration; a typo silently falls back to egui's default
/// font rather than failing.
#[derive(Clone, Default)]
pub struct FrapiFont;

impl FrapiFont {
    /// The font-name registry (stateless).
    pub fn new() -> Self {
        Self
    }

    /// Display font, bold. Latin only — falls back to Noto Sans for Cyrillic.
    pub fn syne_bold(&self) -> &'static str {
        "syne_bold"
    }

    /// Display font, extra bold. Latin only — falls back to Noto Sans.
    pub fn syne_extrabold(&self) -> &'static str {
        "syne_extrabold"
    }

    /// Body font. Latin only — falls back to Noto Sans for Cyrillic.
    pub fn dm_sans_regular(&self) -> &'static str {
        "dm_sans_regular"
    }

    /// Body font, extra bold; used for headings. Falls back to Noto Sans.
    pub fn dm_sans_extrabold(&self) -> &'static str {
        "dm_sans_extrabold"
    }

    /// Wide-coverage font, including symbols — used for icon glyphs.
    pub fn noto_sans_regular(&self) -> &'static str {
        "noto_sans_regular"
    }

    /// Monospace, thin.
    pub fn jb_mono_thin(&self) -> &'static str {
        "jb_mono_thin"
    }

    /// Monospace; used for code, bodies and dropdown items. Ships Cyrillic.
    pub fn jb_mono_regular(&self) -> &'static str {
        "jb_mono_regular"
    }
}
