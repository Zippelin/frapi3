#!/usr/bin/env bash
#
# Build FrAPI for Apple Silicon (macOS arm64), wrap the binary in a standard
# .app bundle and zip it.
#
# Output: dist/<version>/frapi_macos.zip   (unzips to FrAPI.app)
#
# Prerequisites:
#   rustup target add aarch64-apple-darwin   (installed automatically below)

set -euo pipefail

# Repo root (this script lives in scripts/).
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="aarch64-apple-darwin"
APP_NAME="FrAPI"
BIN_NAME="FrAPI"

# App version, read from Cargo.toml's first `version = "…"` line.
VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
ARCH="arm"
DIST="dist/$VERSION"
ZIP="$DIST/frapi_macos_$ARCH.zip"

echo "==> Building $APP_NAME $VERSION for $TARGET"
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo build --release --target "$TARGET"

echo "==> Assembling $APP_NAME.app"
STAGE="$(mktemp -d)"
APP="$STAGE/$APP_NAME.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

# Binary + icon.
cp "target/$TARGET/release/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"
chmod +x "$APP/Contents/MacOS/$BIN_NAME"
cp "assets/icon/icon.icns" "$APP/Contents/Resources/icon.icns"

# Info.plist (with the version substituted in) + PkgInfo.
sed "s/__VERSION__/$VERSION/g" "assets/macos/Info.plist" > "$APP/Contents/Info.plist"
cp "assets/macos/PkgInfo" "$APP/Contents/PkgInfo"

echo "==> Zipping $ZIP"
mkdir -p "$DIST"
rm -f "$ZIP"
# ditto preserves the bundle layout and executable bit (unlike a plain zip).
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"
rm -rf "$STAGE"

echo "==> Done: $ZIP"
