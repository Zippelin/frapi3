#!/usr/bin/env bash
#
# Build FrAPI for every supported platform from macOS: macOS arm64 (.app),
# Windows x86_64 (.exe) and Linux x86_64. Each step is delegated to its own
# script; see those for per-target prerequisites.
#
# Output: dist/{macos,windows,linux}/

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRIPTS="$ROOT/scripts"

bash "$SCRIPTS/build-macos.sh"
bash "$SCRIPTS/build-windows.sh"
bash "$SCRIPTS/build-linux.sh"

echo "==> All targets built under $ROOT/dist"
