use serde::{Deserialize, Serialize};

/// A named set of data a mock server returns when a rule matches.
/// `headers` mirrors the request-headers shape used on the client side:
/// (enabled, key, value).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ResponseDataset {
    pub name: String,
    pub body: String,
    /// HTTP status code returned with this dataset.
    pub status: u16,
    pub headers: Vec<(bool, String, String)>,
    /// Temp field for the "new header" row, not persisted.
    #[serde(skip)]
    pub headers_new_line: (String, String),
}

impl Default for ResponseDataset {
    fn default() -> Self {
        Self {
            name: "New response".into(),
            body: String::new(),
            status: 200,
            headers: Vec::new(),
            headers_new_line: (String::new(), String::new()),
        }
    }
}

impl ResponseDataset {
    pub fn new(name: &str, body: &str) -> Self {
        Self {
            name: name.into(),
            body: body.into(),
            status: 200,
            headers: Vec::new(),
            headers_new_line: (String::new(), String::new()),
        }
    }
}
