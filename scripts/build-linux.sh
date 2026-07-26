#!/usr/bin/env bash
#
# Cross-build FrAPI for Linux (64-bit Intel) from macOS and zip the binary.
#
# Uses cargo-zigbuild, which wraps `zig cc` as the cross linker so no system
# Linux toolchain or Docker is needed.
#
# Output: dist/<version>/frapi_linux.zip   (contains the FrAPI binary)
#
# Prerequisites:
#   brew install zig
#   cargo install cargo-zigbuild
#   rustup target add x86_64-unknown-linux-gnu   (installed automatically below)

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="x86_64-unknown-linux-gnu"
BIN_NAME="FrAPI"
VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
ARCH="x86"
DIST="dist/$VERSION"
ZIP="$DIST/frapi_linux_$ARCH.zip"

if ! command -v zig >/dev/null 2>&1; then
  echo "error: zig not found. Install it with: brew install zig" >&2
  exit 1
fi
if ! cargo zigbuild --help >/dev/null 2>&1; then
  echo "error: cargo-zigbuild not found. Install it with: cargo install cargo-zigbuild" >&2
  exit 1
fi

echo "==> Building FrAPI $VERSION for $TARGET"
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo zigbuild --release --target "$TARGET"

echo "==> Zipping $ZIP"
mkdir -p "$DIST"
rm -f "$ZIP"
# -j stores the binary at the zip root; zip preserves its executable bit.
zip -j "$ZIP" "target/$TARGET/release/$BIN_NAME"

echo "==> Done: $ZIP"
