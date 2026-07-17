//! Application localization (i18n).
//!
//! Language tables are JSON files under `assets/locales/`, compiled into the
//! binary with `include_str!`. A process-global registry holds every parsed
//! table plus the active language; UI code looks strings up by key with [`t`]
//! (or [`tf`] for the few strings that interpolate values). Missing keys fall
//! back to English, then to the key itself, so a gap is visible rather than
//! blank.

use std::{
    collections::HashMap,
    sync::{OnceLock, RwLock},
};

use serde::{Deserialize, Serialize};

/// The languages the app ships with. Persisted in the config; the default is
/// English.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SelectedLocale {
    #[default]
    En,
    Ru,
}

impl SelectedLocale {
    /// Every selectable language, in menu order.
    pub const ALL: [SelectedLocale; 2] = [SelectedLocale::En, SelectedLocale::Ru];

    /// The language's own native name, for the settings dropdown.
    pub fn display_name(self) -> &'static str {
        match self {
            SelectedLocale::En => "English",
            SelectedLocale::Ru => "Русский",
        }
    }
}

const EN_JSON: &str = include_str!("../assets/locales/en.json");
const RU_JSON: &str = include_str!("../assets/locales/ru.json");

/// Parsed language tables plus the currently active language.
struct Registry {
    current: SelectedLocale,
    tables: HashMap<SelectedLocale, HashMap<String, String>>,
}

static REGISTRY: OnceLock<RwLock<Registry>> = OnceLock::new();

/// Parse one bundled JSON table; a malformed file yields an empty table (so the
/// app still runs and shows keys/English rather than crashing).
fn parse(json: &str) -> HashMap<String, String> {
    serde_json::from_str(json).unwrap_or_default()
}

/// Lazily build (once) and return the global registry, defaulting to English.
fn registry() -> &'static RwLock<Registry> {
    REGISTRY.get_or_init(|| {
        let mut tables = HashMap::new();
        tables.insert(SelectedLocale::En, parse(EN_JSON));
        tables.insert(SelectedLocale::Ru, parse(RU_JSON));
        RwLock::new(Registry {
            current: SelectedLocale::En,
            tables,
        })
    })
}

/// Set the active language at startup (from the loaded config).
///
/// # Arguments
/// * `locale` - the language to activate.
pub fn init(locale: SelectedLocale) {
    registry().write().unwrap().current = locale;
}

/// Switch the active language at runtime (from the settings dropdown). Takes
/// effect on the next frame.
pub fn set_locale(locale: SelectedLocale) {
    registry().write().unwrap().current = locale;
}

/// Translate `key` in the active language.
///
/// # Returns
/// The active-language string; if absent, the English string; if that is also
/// absent, `key` itself (so missing translations are visible).
pub fn t(key: &str) -> String {
    let reg = registry().read().unwrap();
    reg.tables
        .get(&reg.current)
        .and_then(|table| table.get(key))
        .or_else(|| {
            reg.tables
                .get(&SelectedLocale::En)
                .and_then(|table| table.get(key))
        })
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

/// Translate `key`, then substitute `{name}` placeholders from `args`.
///
/// # Arguments
/// * `key` - the translation key, whose value may contain `{name}` tokens.
/// * `args` - `(name, value)` pairs; each `{name}` occurrence is replaced.
///
/// # Returns
/// The translated, interpolated string.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut text = t(key);
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_tables_parse_and_share_the_same_keys() {
        let en = parse(EN_JSON);
        let ru = parse(RU_JSON);
        assert!(!en.is_empty(), "en.json failed to parse");
        assert!(!ru.is_empty(), "ru.json failed to parse");

        let en_keys: std::collections::BTreeSet<_> = en.keys().collect();
        let ru_keys: std::collections::BTreeSet<_> = ru.keys().collect();
        assert_eq!(
            en_keys, ru_keys,
            "en.json and ru.json must define the same keys"
        );
        assert!(
            en.values().chain(ru.values()).all(|v| !v.trim().is_empty()),
            "no translation value may be empty"
        );
    }

    // One test drives all lookup assertions so the shared global `current`
    // isn't mutated by tests running in parallel.
    #[test]
    fn lookup_switches_language_and_falls_back() {
        // English by default.
        set_locale(SelectedLocale::En);
        assert_eq!(t("common.save"), "Save");

        // Russian after switching.
        set_locale(SelectedLocale::Ru);
        assert_eq!(t("common.save"), "Сохранить");

        // Unknown key returns the key itself, in either language.
        assert_eq!(t("does.not.exist"), "does.not.exist");

        // Interpolation.
        set_locale(SelectedLocale::En);
        assert_eq!(
            tf("import.title", &[("noun", "Requests")]),
            "Import Requests"
        );
    }
}
