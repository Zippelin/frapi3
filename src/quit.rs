//! Catching the "quit the whole app" command, so unsaved work can be confirmed.
//!
//! On Windows and Linux, Ctrl+Q is an ordinary key press and egui sees it, so
//! the UI loop reads it straight from the input state and this module has
//! nothing to do. macOS is the exception — the app menu swallows Cmd+Q and
//! terminates the process behind our back — so it needs the interception in
//! [`macos`]. Both platforms end up in the same place: a flag the UI loop turns
//! into the same prompt the window close button shows.

#[cfg(target_os = "macos")]
mod macos;

/// Install the platform's quit hook. Call once at startup, on the main thread.
///
/// # Arguments
/// * `ctx` - used to wake the event loop when a quit request arrives.
pub fn install(ctx: &egui::Context) {
    #[cfg(target_os = "macos")]
    macos::install(ctx);
    #[cfg(not(target_os = "macos"))]
    let _ = ctx;
}

/// Take the pending OS-level quit request, if any, clearing it.
///
/// # Returns
/// `true` once per request. Always `false` where the platform delivers the quit
/// shortcut as a normal key press (everywhere but macOS).
pub fn take_request() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::take_request()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}
