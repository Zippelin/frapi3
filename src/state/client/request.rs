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

/// The HTTP verbs the client supports. `Display` renders the title-case name
/// (`"Get"`); the UI uppercases it for badges.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum Method {
    #[default]
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::Get => write!(f, "Get"),
            Method::Post => write!(f, "Post"),
            Method::Put => write!(f, "Put"),
            Method::Patch => write!(f, "Patch"),
            Method::Delete => write!(f, "Delete"),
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
