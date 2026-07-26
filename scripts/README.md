# Build scripts

Packaging FrAPI for each platform. Each build produces a zip under
`dist/<version>/frapi_<platform>_<arch>.zip` (version read from `Cargo.toml`;
`<arch>` is `arm` or `x86`).

All assets (fonts, locales, icons) are compiled into the binary, so a build is a
single self-contained executable — the scripts only add the platform wrapper
(macOS `.app`) and, on Windows, the embedded icon/version resource.

| Script | Host | Produces |
|--------|------|----------|
| `build-macos.sh`   | macOS | `dist/<version>/frapi_macos_arm.zip` → `FrAPI.app` (Apple Silicon) |
| `build-windows.sh` | macOS | `dist/<version>/frapi_windows_x86.zip` → `FrAPI.exe` (64-bit, cross via mingw-w64) |
| `build-linux.sh`   | macOS | `dist/<version>/frapi_linux_x86.zip` → `FrAPI` (64-bit, cross via cargo-zigbuild) |
| `build-windows.bat`| Windows | `dist\<version>\frapi_windows_x86.zip` → `FrAPI.exe` (native, MSVC) |
| `build-all.sh`     | macOS | all three zips |

## Prerequisites

Cross-building from macOS:

```sh
# Windows (mingw-w64 provides the linker + the windres resource compiler winres needs)
brew install mingw-w64

# Linux (zig acts as the cross linker)
brew install zig
cargo install cargo-zigbuild
```

Rust targets are added automatically by each script (`rustup target add …`).

Native Windows build (`build-windows.bat`): Rust with the default MSVC toolchain
and the Visual Studio Build Tools (for the linker and `rc.exe`).

It builds with `cargo --config scripts/cargo-windows.toml`, a Windows-only cargo
config that redirects the target dir to `C:/rust-project/cargo_targets/frapi3/`.
The config is passed explicitly (not placed at `.cargo/config.toml`), so cargo
never auto-discovers it and the macOS/Linux scripts are unaffected. If you change
`target-dir` there, update `TARGET_ROOT` in `build-windows.bat` to match.

## Windows icon & metadata

`build.rs` uses [`winres`](https://crates.io/crates/winres) to embed the icon
(`assets/icon/icon.ico`) plus the product name, copyright and version into the
`.exe`. It runs for both the MSVC (native) and GNU (cross) Windows targets and is
a no-op on macOS/Linux.

## macOS .app

The bundle's standard files live in `assets/macos/` (`Info.plist`, `PkgInfo`);
`build-macos.sh` copies them, the binary and `assets/icon/icon.icns` into the
`FrAPI.app` layout and substitutes the version into `Info.plist`.

> Note on TLS: `reqwest` uses the default native TLS backend. If a cross build
> fails while linking TLS, switch reqwest to `rustls-tls` in `Cargo.toml`.
