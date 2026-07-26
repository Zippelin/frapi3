//! Persisted data for an HTTP request entity: target, method, auth, headers and
//! the per-format bodies.

use std::fmt::Display;

use serde::{Deserialize, Serialize};

use crate::state::client::settings::RequestSettings;

/// A request entity's saved data. Held inside an
/// [`EditableEntity`](crate::state::client::EditableEntity), so drafts of this
/// are what the details panel edits.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RequestEntityData {
    /// Stable unique identifier, persisted; used to match on import/merge.
    pub id: String,
    /// Display name in the entity list.
    pub name: String,
    /// Target URL.
    pub url: String,
    /// HTTP verb.
    pub method: Method,
    /// Auth scheme and its credentials.
    pub authentication: Authentication,
    /// Request headers as `(enabled, key, value)`.
    pub headers: Vec<(bool, String, String)>,
    /// Bodies, kept per format so switching tabs doesn't lose input.
    pub body: RequestBody,
    /// Timeout/cookie/HTTP-version behavior.
    pub settings: RequestSettings,
    /// Draft text of the not-yet-added header row. Not persisted.
    #[serde(skip)]
    pub headers_new_line: (String, String),
}

impl Default for RequestEntityData {
    fn default() -> Self {
        Self {
            id: crate::state::new_id(),
            name: "New Request".into(),
            url: Default::default(),
            method: Default::default(),
            authentication: Default::default(),
            headers: Default::default(),
            body: Default::default(),
            settings: Default::default(),
            headers_new_line: Default::default(),
        }
    }
}

impl RequestEntityData {
    /// Data for a freshly created request: the defaults, plus the handful of
    /// headers almost every request carries so the user rarely has to add them by
    /// hand. Kept separate from [`Default`] so imports and clipboard clones (which
    /// bring their own headers) aren't given these.
    pub fn new() -> Self {
        Self {
            headers: default_headers(),
            ..Default::default()
        }
    }
}

/// The common request headers pre-filled on a new request, each enabled.
fn default_headers() -> Vec<(bool, String, String)> {
    [
        ("Accept", "*/*"),
        ("Accept-Encoding", "gzip, deflate, br"),
        ("Connection", "keep-alive"),
        ("User-Agent", concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"))),
    ]
    .into_iter()
    .map(|(k, v)| (true, k.to_string(), v.to_string()))
    .collect()
}

/// The HTTP verbs the client supports, plus a free-form [`Custom`](Method::Custom)
/// verb the user can type. `Display` renders the title-case name (`"Get"`) for
/// the standard verbs and the stored (uppercase) token for a custom one; the UI
/// uppercases it for badges.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum Method {
    #[default]
    Get,
    Post,
    Put,
    Patch,
    Delete,
    /// A verb the user typed that isn't one of the standard ones (stored
    /// uppercase, e.g. `"PROPFIND"`).
    Custom(String),
}

impl Method {
    /// The standard verbs, in dropdown order.
    pub const STANDARD: [Method; 5] = [
        Method::Get,
        Method::Post,
        Method::Put,
        Method::Patch,
        Method::Delete,
    ];

    /// The uppercase token used to send and to show in the editable field
    /// (`"GET"`, `"PROPFIND"`).
    pub fn label(&self) -> String {
        self.to_string().to_uppercase()
    }

    /// Parse a user-typed token into a method: the standard verbs (case
    /// insensitive) map to their variant, anything else becomes [`Custom`]
    /// (uppercased). Empty input falls back to the default `Get`.
    ///
    /// [`Custom`]: Method::Custom
    pub fn from_label(text: &str) -> Method {
        match text.trim().to_ascii_uppercase().as_str() {
            "" | "GET" => Method::Get,
            "POST" => Method::Post,
            "PUT" => Method::Put,
            "PATCH" => Method::Patch,
            "DELETE" => Method::Delete,
            other => Method::Custom(other.to_string()),
        }
    }
}

impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::Get => write!(f, "Get"),
            Method::Post => write!(f, "Post"),
            Method::Put => write!(f, "Put"),
            Method::Patch => write!(f, "Patch"),
            Method::Delete => write!(f, "Delete"),
            Method::Custom(verb) => write!(f, "{verb}"),
        }
    }
}

impl From<Method> for reqwest::Method {
    fn from(val: Method) -> Self {
        match val {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Patch => reqwest::Method::PATCH,
            Method::Delete => reqwest::Method::DELETE,
            // Fall back to GET if the custom verb isn't a valid HTTP token.
            Method::Custom(verb) => reqwest::Method::from_bytes(verb.to_uppercase().as_bytes())
                .unwrap_or(reqwest::Method::GET),
        }
    }
}

/// Auth scheme and its credentials. `Display` renders just the scheme name
/// (`"None"`/`"Bearer"`/`"Basic"`), which is what the dropdown shows.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum Authentication {
    #[default]
    None,
    /// Bearer token.
    Bearer(String),
    /// HTTP basic credentials.
    Basic { login: String, password: String },
}

impl Authentication {
    /// No authentication.
    pub fn none() -> Self {
        Self::None
    }

    /// Bearer auth with an empty token, for when the user picks the scheme.
    pub fn default_bearer() -> Self {
        Self::Bearer("".into())
    }

    /// Basic auth with empty credentials, for when the user picks the scheme.
    pub fn default_basic() -> Self {
        Self::Basic {
            login: "".into(),
            password: "".into(),
        }
    }
}

impl Display for Authentication {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            Authentication::None => write!(f, "None"),
            Authentication::Bearer(_) => write!(f, "Bearer"),
            Authentication::Basic {
                login: _,
                password: _,
            } => write!(f, "Basic"),
        }
    }
}

/// The request body in every format at once.
///
/// Each format has its own field, so switching the Body tab (Raw/JSON/XML/…)
/// preserves what was typed in the others. Which one is actually sent is decided
/// by the selected body format at send time.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RequestBody {
    pub raw: String,
    pub json: String,
    pub xml: String,
    pub html: String,
    /// Form fields as `(key, value)`.
    pub form_data: Vec<(String, String)>,
    /// Draft text of the not-yet-added form row. Not persisted.
    #[serde(skip)]
    pub form_data_new_value: (String, String),
}

impl RequestBody {
    /// Create a body with each format's content set explicitly.
    pub fn new(
        raw: String,
        json: String,
        xml: String,
        form_data: Vec<(String, String)>,
        html: String,
    ) -> Self {
        Self {
            raw,
            json,
            xml,
            html,
            form_data,
            form_data_new_value: ("".into(), "".into()),
        }
    }
}

impl Default for RequestBody {
    fn default() -> Self {
        Self {
            raw: Default::default(),
            json: Default::default(),
            html: Default::default(),
            xml: Default::default(),
            form_data: Default::default(),
            form_data_new_value: ("".into(), "".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Method;

    #[test]
    fn from_label_maps_standard_and_custom() {
        // Standard verbs, case-insensitive.
        assert_eq!(Method::from_label("get"), Method::Get);
        assert_eq!(Method::from_label("  POST "), Method::Post);
        assert_eq!(Method::from_label("Delete"), Method::Delete);
        // Empty falls back to the default.
        assert_eq!(Method::from_label(""), Method::Get);
        // Anything else is a custom verb, stored uppercase.
        assert_eq!(
            Method::from_label("propfind"),
            Method::Custom("PROPFIND".into())
        );
    }

    #[test]
    fn label_roundtrips_through_from_label() {
        for m in [
            Method::Get,
            Method::Post,
            Method::Put,
            Method::Patch,
            Method::Delete,
            Method::Custom("PURGE".into()),
        ] {
            assert_eq!(Method::from_label(&m.label()), m);
        }
    }

    #[test]
    fn custom_verb_maps_to_reqwest_method() {
        let m: reqwest::Method = Method::Custom("PURGE".into()).into();
        assert_eq!(m.as_str(), "PURGE");
        // Invalid token falls back to GET.
        let m: reqwest::Method = Method::Custom("bad token".into()).into();
        assert_eq!(m, reqwest::Method::GET);
    }
}
