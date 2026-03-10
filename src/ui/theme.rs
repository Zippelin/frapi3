use crate::state::{color::Color, icon::FrapiIcon};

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
