#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EXT_SRC="$ROOT_DIR/extension"
DIST_DIR="$ROOT_DIR/dist"
UUID="edgenote@deden.local"
OUT_ZIP="$DIST_DIR/${UUID}.shell-extension.zip"

mkdir -p "$DIST_DIR"
glib-compile-schemas "$EXT_SRC/schemas"

rm -f "$OUT_ZIP"
(
    cd "$EXT_SRC"
    zip -r "$OUT_ZIP" . -x "*.swp"
)

echo "Built shareable GNOME extension package:"
echo "  $OUT_ZIP"
echo "Install on any Ubuntu 24.04+ / GNOME 46-48 machine with:"
echo "  gnome-extensions install --force \"$OUT_ZIP\""
