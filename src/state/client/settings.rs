//! Per-entity connection settings (timeouts, retries, HTTP version) for requests
//! and WebSockets. All fields are persisted; `#[serde(default)]` lets older
//! configs load with sensible defaults as fields are added.

use std::fmt::Display;

use serde::{Deserialize, Serialize};

/// Connection/behaviour settings for an HTTP request entity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RequestSettings {
    /// Keep and resend cookies across requests.
    pub use_cookies: bool,
    /// Protocol version to negotiate.
    pub http_version: HttpVersion,
    /// Retries after a failed attempt (0 = no retry).
    pub reconnect_attempts: u32,
    /// Delay between retries, in milliseconds.
    pub reconnect_timeout_ms: u32,
    /// Abort the request after this long, in milliseconds.
    pub request_timeout_ms: u32,
}

impl Default for RequestSettings {
    fn default() -> Self {
        Self {
            use_cookies: false,
            http_version: HttpVersion::Auto,
            reconnect_attempts: 0,
            reconnect_timeout_ms: 1000,
            request_timeout_ms: 30000,
        }
    }
}

/// HTTP protocol version to negotiate for a request.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HttpVersion {
    #[default]
    Auto,
    Http1,
    Http2,
}

impl Display for HttpVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpVersion::Auto => write!(f, "Auto"),
            HttpVersion::Http1 => write!(f, "HTTP/1.1"),
            HttpVersion::Http2 => write!(f, "HTTP/2"),
        }
    }
}

/// Connection/behaviour settings for a WebSocket entity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WebsocketSettings {
    /// Reconnect attempts after the socket drops (0 = no retry).
    pub reconnect_attempts: u32,
    /// Delay between reconnect attempts, in milliseconds.
    pub reconnect_timeout_ms: u32,
    /// Handshake timeout, in milliseconds.
    pub request_timeout_ms: u32,
}

impl Default for WebsocketSettings {
    fn default() -> Self {
        Self {
            reconnect_attempts: 0,
            reconnect_timeout_ms: 1000,
            request_timeout_ms: 30000,
        }
    }
}
