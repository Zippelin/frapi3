//! The app's top-level pages. Exactly one is drawn at a time, chosen by
//! [`FrapiPages`] in the state and switched from the left menu.

pub mod client;
pub mod environment;
pub mod server;
pub mod settings;

/// Which top-level page is open.
#[derive(PartialEq)]
pub enum FrapiPages {
    /// Requests, folders and WebSocket entities.
    Client,
    /// Mock HTTP/WebSocket servers.
    Server,
    /// Environment-variable containers.
    Environment,
    /// Application settings.
    Settings,
}
