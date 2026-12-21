#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EXT_SRC="$ROOT_DIR/extension"
UUID="edgenote@deden.local"
DEST="$HOME/.local/share/gnome-shell/extensions/$UUID"

echo "==> Compiling GSettings schema..."
glib-compile-schemas "$EXT_SRC/schemas"

echo "==> Installing $UUID to $DEST..."
rm -rf "$DEST"
mkdir -p "$DEST"
cp -a "$EXT_SRC/." "$DEST/"

echo "==> Enabling extension..."
if gnome-extensions info "$UUID" >/dev/null 2>&1; then
    gnome-extensions enable "$UUID" || true
    echo "Done! Extension enabled."
else
    echo "Installed to $DEST."
    echo "Note (GNOME Wayland): Log out and log back in once so GNOME Shell discovers the new extension, then run:"
    echo "  gnome-extensions enable $UUID"
fi
