#!/usr/bin/env bash
#
# Cross-build FrAPI for Windows (64-bit Intel) from macOS and zip the .exe.
#
# Uses the Windows GNU target + the mingw-w64 toolchain, which lets `winres`
# (see build.rs) embed the icon and version metadata during the build.
#
# Output: dist/<version>/frapi_windows.zip   (contains FrAPI.exe)
#
# Prerequisites:
#   brew install mingw-w64
#   rustup target add x86_64-pc-windows-gnu   (installed automatically below)
#
# For a 32-bit build, switch TARGET to i686-pc-windows-gnu and the mingw prefix
# to i686-w64-mingw32 (and match it in build.rs).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="x86_64-pc-windows-gnu"
BIN_NAME="FrAPI.exe"
VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
ARCH="x86"
DIST="dist/$VERSION"
ZIP="$DIST/frapi_windows_$ARCH.zip"

# Fail early with a clear message if the mingw toolchain is missing.
if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  echo "error: mingw-w64 not found. Install it with: brew install mingw-w64" >&2
  exit 1
fi

# Point cargo (and thus the final link step) at the mingw linker without
# touching the repo's cargo config — this stays local to the build.
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="x86_64-w64-mingw32-gcc"

echo "==> Building FrAPI $VERSION for $TARGET"
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo build --release --target "$TARGET"

echo "==> Zipping $ZIP"
mkdir -p "$DIST"
rm -f "$ZIP"
zip -j "$ZIP" "target/$TARGET/release/$BIN_NAME"

echo "==> Done: $ZIP"
