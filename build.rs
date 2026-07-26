//! Build script.
//!
//! On Windows targets it embeds the application icon and version metadata
//! (product name, copyright, version) into the `.exe` via [`winres`]. On every
//! other target it does nothing.
//!
//! This runs for both a native Windows build (MSVC toolchain → `rc.exe`) and a
//! cross build from macOS/Linux against the GNU target (mingw-w64 → `windres`),
//! see `scripts/build-windows.sh`.

fn main() {
    // The icon/version resource is a Windows-only concept.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // Rebuild the resource when the icon or this script changes.
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();

    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon/icon.ico");
    res.set("ProductName", "FrAPI");
    res.set("FileDescription", "FrAPI — HTTP & WebSocket client");
    res.set("LegalCopyright", "Copyright © 2026 FrAPI");
    res.set("ProductVersion", &version);
    res.set("FileVersion", &version);

    // Cross-compiling the GNU target from a non-Windows host needs the
    // mingw-w64 resource compiler and archiver, not the bare `windres`/`ar`.
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let host = std::env::var("HOST").unwrap_or_default();
    if target_env == "gnu" && !host.contains("windows") {
        res.set_windres_path("x86_64-w64-mingw32-windres");
        res.set_ar_path("x86_64-w64-mingw32-ar");
    }

    // Don't hard-fail a build when the resource compiler is missing: a plain
    // `cargo build` on a machine without the toolchain still produces a working
    // (icon-less) binary. The packaging scripts do install the toolchain.
    if let Err(err) = res.compile() {
        println!("cargo:warning=winres: could not embed Windows resources: {err}");
    }
}
