//! The app's color palette, split into semantic groups (panels, text, accents,
//! borders, HTTP method colors, response-code colors). Each group has a `dark()`
//! and `light()` constructor; the getters return the individual roles by name.
//! Colors are fixed hex values, not user-configurable.

use egui::Color32;

use crate::state::client::request::Method;

/// The full palette for one theme. Groups the semantic sub-palettes and exposes
/// each via an accessor (`panel()`, `text()`, `accents()`, …).
#[derive(Clone)]
pub struct Color {
    accents: AccentsColor,
    panel: PanelColor,
    text: TextColor,
    border: BorderColor,
    method: MethodColor,
    response_code: ResponseCodeColor,
}

impl Color {
    /// Build the dark-theme palette.
    pub fn dark() -> Self {
        Self {
            accents: AccentsColor::dark(),
            panel: PanelColor::dark(),
            text: TextColor::dark(),
            border: BorderColor::dark(),
            method: MethodColor::dark(),
            response_code: ResponseCodeColor::dark(),
        }
    }

    /// Build the light-theme palette.
    pub fn light() -> Self {
        Self {
            accents: AccentsColor::light(),
            panel: PanelColor::light(),
            text: TextColor::light(),
            border: BorderColor::light(),
            method: MethodColor::light(),
            response_code: ResponseCodeColor::light(),
        }
    }

    pub fn panel(&self) -> &PanelColor {
        &self.panel
    }
    pub fn text(&self) -> &TextColor {
        &self.text
    }
    pub fn accents(&self) -> &AccentsColor {
        &self.accents
    }
    pub fn border(&self) -> &BorderColor {
        &self.border
    }
    pub fn method(&self) -> &MethodColor {
        &self.method
    }
    pub fn response_code(&self) -> &ResponseCodeColor {
        &self.response_code
    }
}

/// Surface/background colors ordered by elevation (base → surface → elevated →
/// overlay), plus selection and hover fills.
#[derive(Clone)]
pub struct PanelColor {
    base: Color32,
    surface: Color32,
    elevated: Color32,
    overlay: Color32,
    selection: Color32,
    hover: Color32,
}

impl PanelColor {
    pub fn dark() -> Self {
        Self {
            base: Color32::from_hex("#0e0f11").unwrap(),
            surface: Color32::from_hex("#141519").unwrap(),
            elevated: Color32::from_hex("#1c1d23").unwrap(),
            overlay: Color32::from_hex("#232530").unwrap(),
            selection: Color32::from_hex("#1e2540").unwrap(),
            hover: Color32::from_hex("#2a2c38").unwrap(),
        }
    }
    pub fn light() -> Self {
        Self {
            base: Color32::from_hex("#f0f1f5").unwrap(),
            surface: Color32::from_hex("#fafafa").unwrap(),
            elevated: Color32::from_hex("#ffffff").unwrap(),
            overlay: Color32::from_hex("#f5f6fa").unwrap(),
            selection: Color32::from_hex("#1e2540").unwrap(),
            hover: Color32::from_hex("#eaecf4").unwrap(),
        }
    }

    pub fn base(&self) -> Color32 {
        self.base
    }
    pub fn surface(&self) -> Color32 {
        self.surface
    }
    pub fn elevated(&self) -> Color32 {
        self.elevated
    }
    pub fn overlay(&self) -> Color32 {
        self.overlay
    }
    pub fn selection(&self) -> Color32 {
        self.selection
    }
    pub fn hover(&self) -> Color32 {
        self.hover
    }
}

/// Foreground text colors ordered by emphasis (primary → secondary → muted →
/// disabled).
#[derive(Clone)]
pub struct TextColor {
    primary: Color32,
    secondary: Color32,
    muted: Color32,
    disabled: Color32,
}

impl TextColor {
    pub fn dark() -> Self {
        Self {
            primary: Color32::from_hex("#e8e9f0").unwrap(),
            secondary: Color32::from_hex("#8b8fa8").unwrap(),
            muted: Color32::from_hex("#555872").unwrap(),
            disabled: Color32::from_hex("#3a3c4e").unwrap(),
        }
    }
    pub fn light() -> Self {
        Self {
            primary: Color32::from_hex("#1a1c28").unwrap(),
            secondary: Color32::from_hex("#545870").unwrap(),
            muted: Color32::from_hex("#8b8fa8").unwrap(),
            disabled: Color32::from_hex("#c0c3d8").unwrap(),
        }
    }

    pub fn primary(&self) -> Color32 {
        self.primary
    }
    pub fn secondary(&self) -> Color32 {
        self.secondary
    }
    pub fn muted(&self) -> Color32 {
        self.muted
    }
    pub fn disabled(&self) -> Color32 {
        self.disabled
    }
}

/// Accent hues (blue, green, orange, red, purple, cyan), each paired with a
/// tinted `*_bg` background used behind the accent.
#[derive(Clone)]
pub struct AccentsColor {
    blue: Color32,
    blue_bg: Color32,
    green: Color32,
    green_bg: Color32,
    orange: Color32,
    orange_bg: Color32,
    red: Color32,
    red_bg: Color32,
    purple: Color32,
    purple_bg: Color32,
    cyan: Color32,
}

impl AccentsColor {
    pub fn dark() -> Self {
        Self {
            blue: Color32::from_hex("#4f8ef7").unwrap(),
            blue_bg: Color32::from_hex("#1a2540").unwrap(),
            green: Color32::from_hex("#3ecf8e").unwrap(),
            green_bg: Color32::from_hex("#0d2b1e").unwrap(),
            orange: Color32::from_hex("#f0883e").unwrap(),
            orange_bg: Color32::from_hex("#2b1a0a").unwrap(),
            red: Color32::from_hex("#f47067").unwrap(),
            red_bg: Color32::from_hex("#2b1312").unwrap(),
            purple: Color32::from_hex("#a78bfa").unwrap(),
            purple_bg: Color32::from_hex("#1e1530").unwrap(),
            cyan: Color32::from_hex("#38bdf8").unwrap(),
        }
    }

    pub fn light() -> Self {
        Self {
            blue: Color32::from_hex("#2563eb").unwrap(),
            blue_bg: Color32::from_hex("#eff4ff").unwrap(),
            green: Color32::from_hex("#059669").unwrap(),
            green_bg: Color32::from_hex("#ecfdf5").unwrap(),
            orange: Color32::from_hex("#d97706").unwrap(),
            orange_bg: Color32::from_hex("#fffbeb").unwrap(),
            red: Color32::from_hex("#dc2626").unwrap(),
            red_bg: Color32::from_hex("#fef2f2").unwrap(),
            purple: Color32::from_hex("#7c3aed").unwrap(),
            purple_bg: Color32::from_hex("#f5f3ff").unwrap(),
            cyan: Color32::from_hex("#0284c7").unwrap(),
        }
    }
    pub fn blue(&self) -> Color32 {
        self.blue
    }
    pub fn blue_bg(&self) -> Color32 {
        self.blue_bg
    }
    pub fn green(&self) -> Color32 {
        self.green
    }
    pub fn green_bg(&self) -> Color32 {
        self.green_bg
    }
    pub fn orange(&self) -> Color32 {
        self.orange
    }
    pub fn orange_bg(&self) -> Color32 {
        self.orange_bg
    }
    pub fn red(&self) -> Color32 {
        self.red
    }
    pub fn red_bg(&self) -> Color32 {
        self.red_bg
    }
    pub fn purple(&self) -> Color32 {
        self.purple
    }
    pub fn purple_bg(&self) -> Color32 {
        self.purple_bg
    }
    pub fn cyan(&self) -> Color32 {
        self.cyan
    }
}

/// Border and divider stroke colors (default, subtle, and the selection outline).
#[derive(Clone)]
pub struct BorderColor {
    subtle: Color32,
    strong: Color32,
    default: Color32,
    selection: Color32,
}

impl BorderColor {
    pub fn dark() -> Self {
        Self {
            subtle: Color32::from_hex("#1f2029").unwrap(),
            strong: Color32::from_hex("#3d3f52").unwrap(),
            default: Color32::from_hex("#2d2f3d").unwrap(),
            selection: Color32::from_hex("#4f8ef7").unwrap(),
        }
    }

    pub fn light() -> Self {
        Self {
            subtle: Color32::from_hex("#e8eaf2").unwrap(),
            strong: Color32::from_hex("#c0c3d8").unwrap(),
            default: Color32::from_hex("#d8dae8").unwrap(),
            selection: Color32::from_hex("#4f8ef7").unwrap(),
        }
    }

    pub fn subtle(&self) -> Color32 {
        self.subtle
    }
    pub fn strong(&self) -> Color32 {
        self.strong
    }
    pub fn default(&self) -> Color32 {
        self.default
    }
    pub fn selection(&self) -> Color32 {
        self.selection
    }
}

/// Per-HTTP-method badge colors (GET/POST/PUT/PATCH/DELETE plus WebSocket).
#[derive(Clone)]
pub struct MethodColor {
    get: Color32,
    post: Color32,
    put: Color32,
    patch: Color32,
    delete: Color32,
    ws: Color32,
    /// Neutral tone for custom (non-standard) verbs — reads as "no special
    /// method color".
    custom: Color32,
}

impl MethodColor {
    pub fn dark() -> Self {
        Self {
            get: Color32::from_hex("#3ecf8e").unwrap(),
            post: Color32::from_hex("#f0883e").unwrap(),
            put: Color32::from_hex("#4f8ef7").unwrap(),
            patch: Color32::from_hex("#a78bfa").unwrap(),
            delete: Color32::from_hex("#f47067").unwrap(),
            ws: Color32::from_hex("#38bdf8").unwrap(),
            custom: Color32::from_hex("#8b8fa8").unwrap(),
        }
    }

    pub fn light() -> Self {
        Self {
            get: Color32::from_hex("#3ecf8e").unwrap(),
            post: Color32::from_hex("#f0883e").unwrap(),
            put: Color32::from_hex("#4f8ef7").unwrap(),
            patch: Color32::from_hex("#a78bfa").unwrap(),
            delete: Color32::from_hex("#f47067").unwrap(),
            ws: Color32::from_hex("#38bdf8").unwrap(),
            custom: Color32::from_hex("#545870").unwrap(),
        }
    }

    pub fn get(&self) -> Color32 {
        self.get
    }
    pub fn post(&self) -> Color32 {
        self.post
    }
    pub fn put(&self) -> Color32 {
        self.put
    }
    pub fn patch(&self) -> Color32 {
        self.patch
    }
    pub fn delete(&self) -> Color32 {
        self.delete
    }
    pub fn ws(&self) -> Color32 {
        self.ws
    }
    /// Foreground and background colors for a method badge.
    ///
    /// # Returns
    /// `(fg, bg)` where `bg` is the foreground tinted to 12% for the badge fill.
    pub fn by_method(&self, method: &Method) -> (Color32, Color32) {
        match method {
            Method::Get => (self.get(), self.get().gamma_multiply(0.12)),
            Method::Post => (self.post(), self.post().gamma_multiply(0.12)),
            Method::Put => (self.put(), self.put().gamma_multiply(0.12)),
            Method::Patch => (self.patch(), self.patch().gamma_multiply(0.12)),
            Method::Delete => (self.delete(), self.delete().gamma_multiply(0.12)),
            // Custom verbs get a neutral tone (no special method color).
            Method::Custom(_) => (self.custom, self.custom.gamma_multiply(0.12)),
        }
    }
}

/// Colors for HTTP status-code classes (1xx–5xx), used to tint response codes.
#[derive(Clone)]
pub struct ResponseCodeColor {
    code_1xx: Color32,
    code_2xx: Color32,
    code_3xx: Color32,
    code_4xx: Color32,
    code_5xx: Color32,
}

impl ResponseCodeColor {
    pub fn dark() -> Self {
        Self {
            code_1xx: Color32::from_hex("#8b8fa8").unwrap(),
            code_2xx: Color32::from_hex("#3ecf8e").unwrap(),
            code_3xx: Color32::from_hex("#fffa66").unwrap(),
            code_4xx: Color32::from_hex("#f0883e").unwrap(),
            code_5xx: Color32::from_hex("#f47067").unwrap(),
        }
    }
    pub fn light() -> Self {
        Self {
            code_1xx: Color32::from_hex("#8b8fa8").unwrap(),
            code_2xx: Color32::from_hex("#3ecf8e").unwrap(),
            code_3xx: Color32::from_hex("#fffa66").unwrap(),
            code_4xx: Color32::from_hex("#f0883e").unwrap(),
            code_5xx: Color32::from_hex("#f47067").unwrap(),
        }
    }

    pub fn code_1xx(&self) -> Color32 {
        self.code_1xx
    }
    pub fn code_2xx(&self) -> Color32 {
        self.code_2xx
    }
    pub fn code_3xx(&self) -> Color32 {
        self.code_3xx
    }
    pub fn code_4xx(&self) -> Color32 {
        self.code_4xx
    }
    pub fn code_5xx(&self) -> Color32 {
        self.code_5xx
    }
    /// Foreground and background colors for a status code, by its class.
    ///
    /// # Arguments
    /// * `code` - the HTTP status code; anything ≥ 500 (or 0) maps to the 5xx class.
    ///
    /// # Returns
    /// `(fg, bg)` where `bg` is the foreground tinted to 12%.
    pub fn by_code(&self, code: u32) -> (Color32, Color32) {
        if 0 < code && code < 200 {
            (self.code_1xx(), self.code_1xx().gamma_multiply(0.12))
        } else if (200..300).contains(&code) {
            (self.code_2xx(), self.code_2xx().gamma_multiply(0.12))
        } else if (300..400).contains(&code) {
            (self.code_3xx(), self.code_3xx().gamma_multiply(0.12))
        } else if (400..500).contains(&code) {
            (self.code_4xx(), self.code_4xx().gamma_multiply(0.12))
        } else {
            (self.code_5xx(), self.code_5xx().gamma_multiply(0.12))
        }
    }
}
