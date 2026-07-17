//! The routing rules a mock server matches incoming traffic against.
//!
//! HTTP is two levels: requests are routed to a [`UrlGroup`] by method + uri,
//! then the group's [`Condition`]s are tried in order; the group's `backup`
//! catches the rest. WebSocket servers skip the URL level and match message
//! bodies with a flat condition list.
//!
//! A matching condition names a
//! [`ResponseDataset`](crate::state::server::response::ResponseDataset) to
//! return.

use std::fmt::Display;

use serde::{Deserialize, Serialize};

use crate::state::client::request::Method;

/// A single matching condition. For HTTP it lives inside a [`UrlGroup`] and can
/// match by header / query-string / body. For WebSocket it matches by body only.
/// When it matches, the server responds with the dataset named by `response_name`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Condition {
    pub match_kind: ConditionKind,
    /// Key for Header / QueryString matching.
    pub key: String,
    /// Value (substring) for Header / QueryString matching.
    pub value: String,
    /// Substring to look for when matching by Body.
    pub body: String,
    /// Name of the response dataset to return, if chosen.
    pub response_name: Option<String>,
}

impl Default for Condition {
    fn default() -> Self {
        Self {
            match_kind: ConditionKind::Header,
            key: String::new(),
            value: String::new(),
            body: String::new(),
            response_name: None,
        }
    }
}

impl Condition {
    /// Fallback condition — only its response dataset is meaningful.
    pub fn backup() -> Self {
        Self::default()
    }

    /// A body-only condition (used by WebSocket servers).
    pub fn body() -> Self {
        Self {
            match_kind: ConditionKind::Body,
            ..Self::default()
        }
    }
}

/// What a condition matches on.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ConditionKind {
    #[default]
    Header,
    QueryString,
    Body,
}

impl Display for ConditionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConditionKind::Header => write!(f, "Header"),
            ConditionKind::QueryString => write!(f, "Query string"),
            ConditionKind::Body => write!(f, "Body"),
        }
    }
}

/// An HTTP URL path together with the conditions that route requests reaching
/// it. The `backup` condition (which cannot be removed) is used when none of
/// `conditions` match.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UrlGroup {
    /// HTTP method this route matches (requests split by method + uri).
    pub method: Method,
    pub uri: String,
    pub conditions: Vec<Condition>,
    pub backup: Condition,
    /// UI-only expand/collapse state.
    pub expanded: bool,
}

impl Default for UrlGroup {
    fn default() -> Self {
        Self {
            method: Method::default(),
            uri: "/".into(),
            conditions: Vec::new(),
            backup: Condition::backup(),
            expanded: true,
        }
    }
}
