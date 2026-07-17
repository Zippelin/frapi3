//! Re-target the macOS app menu's "Quit" item so it asks us before quitting.
//!
//! winit installs a default menu bar whose "Quit FrAPI" item is wired straight
//! to AppKit's `terminate:` selector, with Cmd+Q as its key equivalent. That has
//! two consequences we have to undo:
//!
//! * The menu bar handles key equivalents in `NSApplication::sendEvent` — before
//!   the responder chain — so Cmd+Q never reaches the window, and egui never
//!   sees the key at all.
//! * `terminate:` is not cancellable by the time we hear about it. Neither winit
//!   nor eframe implements `applicationShouldTerminate:` (the one hook that
//!   could veto it), so the first callback we get is
//!   `applicationWillTerminate:`, at which point the process is already going
//!   down and a prompt is pointless.
//!
//! So we take the item over: same title, same Cmd+Q, but the action now lands on
//! [`QuitHandler`], which just raises a flag. The UI loop picks it up and treats
//! it exactly like the window close button.
//!
//! Paths that still bypass this (Dock → Quit, Force Quit, logout) call
//! `terminate:` on the application directly rather than going through the menu
//! item. Those keep the old behaviour: the app exits and `on_exit` persists the
//! window geometry.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{AllocAnyThread, MainThreadMarker, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSMenu};

/// Raised when the user asks to quit; consumed by [`take_request`].
static REQUESTED: AtomicBool = AtomicBool::new(false);
/// Repaint handle, so a quit request wakes an otherwise idle event loop.
static CTX: OnceLock<egui::Context> = OnceLock::new();

define_class!(
    // SAFETY:
    // - `NSObject` imposes no subclassing requirements.
    // - `QuitHandler` does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "FrapiQuitHandler"]
    struct QuitHandler;

    impl QuitHandler {
        /// Target action for the "Quit" menu item, and so for Cmd+Q.
        ///
        /// Runs on the main thread inside AppKit's event handling, so it only
        /// raises a flag and asks for a repaint; the decision to actually quit
        /// belongs to the UI loop.
        #[unsafe(method(frapiRequestQuit:))]
        fn request_quit(&self, _sender: Option<&AnyObject>) {
            REQUESTED.store(true, Ordering::SeqCst);
            if let Some(ctx) = CTX.get() {
                ctx.request_repaint();
            }
        }
    }

    unsafe impl NSObjectProtocol for QuitHandler {}
);

impl QuitHandler {
    fn new() -> Retained<Self> {
        let this = Self::alloc().set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

/// Point every `terminate:` menu item at [`QuitHandler`] instead.
///
/// Must run on the main thread, after winit has built the menu bar (it does so
/// in `applicationDidFinishLaunching`, before the first window exists — so any
/// point from eframe's app creator onwards is safe).
///
/// # Arguments
/// * `ctx` - stored so a quit request can wake a sleeping event loop.
///
/// # Edge cases
/// A no-op off the main thread, or if the menu bar has no `terminate:` item
/// (e.g. winit stopped installing its default menu). Quitting then keeps its
/// stock behaviour — immediate, with no prompt — rather than breaking.
pub fn install(ctx: &egui::Context) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let _ = CTX.set(ctx.clone());

    let app = NSApplication::sharedApplication(mtm);
    let Some(menu) = app.mainMenu() else {
        return;
    };

    let handler = QuitHandler::new();
    if retarget_quit_items(&menu, &handler) > 0 {
        // `NSMenuItem` holds its target weakly, so dropping our only strong
        // reference here would leave the item pointing at a dead object (or, in
        // practice, at nil — silently un-quittable). The handler has to live as
        // long as the menu does, which is as long as the process: leak it.
        std::mem::forget(handler);
    }
}

/// Recursively re-target `terminate:` items in `menu` and its submenus.
///
/// # Returns
/// How many items were re-targeted. Zero means we found nothing to intercept.
fn retarget_quit_items(menu: &NSMenu, handler: &QuitHandler) -> usize {
    let mut found = 0;

    for index in 0..menu.numberOfItems() {
        let Some(item) = menu.itemAtIndex(index) else {
            continue;
        };
        // The Quit item lives one level down, under the application menu.
        if let Some(submenu) = item.submenu() {
            found += retarget_quit_items(&submenu, handler);
        }
        if item.action() == Some(sel!(terminate:)) {
            // SAFETY: `handler` responds to `frapiRequestQuit:` and is kept
            // alive for the lifetime of the process by `install`.
            unsafe {
                item.setTarget(Some(handler));
                item.setAction(Some(sel!(frapiRequestQuit:)));
            }
            found += 1;
        }
    }

    found
}

/// Take the pending quit request, if any, clearing it.
///
/// # Returns
/// `true` exactly once per quit request, so a single Cmd+Q can't be handled
/// twice.
pub fn take_request() -> bool {
    REQUESTED.swap(false, Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The selector `retarget_quit_items` installs has to be one the handler
    /// really implements. Objective-C resolves it by name at click time, so a
    /// rename on either side compiles fine and only shows up as Cmd+Q silently
    /// doing nothing.
    #[test]
    fn handler_responds_to_the_installed_selector() {
        let handler = QuitHandler::new();
        assert!(handler.respondsToSelector(sel!(frapiRequestQuit:)));
    }

    /// A request must be delivered once and only once, or one Cmd+Q would
    /// re-open the prompt on every later frame.
    #[test]
    fn a_request_is_delivered_exactly_once() {
        REQUESTED.store(true, Ordering::SeqCst);
        assert!(take_request());
        assert!(!take_request());
    }
}
