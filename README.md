# EdgeNote

Minimalist native floating scratchpad for **Ubuntu 24.04+ / GNOME Shell 46–48** (Wayland & X11).

Docks cleanly as a thin `12 × 64 px` pill on the right edge of your screen and smoothly morphs into a floating rounded card whose height grows dynamically with your note content.

## Features
- **Right-Edge Pill + Hover Peek:** Unobtrusive `12 × 64 px` edge handle (peeks to `20 px` on hover with a subtle dot when your note has content).
- **Smooth Spring Morph Animation:** Native Clutter `EASE_OUT_CUBIC` / `EASE_IN_OUT_QUAD` transitions between collapsed pill and expanded card.
- **Dynamic Auto-Height:** Compact `140 px` when short, grows smoothly up to `60%` of screen height, then activates internal scrolling.
- **Automatic GNOME Dark & Light Theme:** Follows `org.gnome.desktop.interface color-scheme` in real time.
- **Pin Mode:** Click the pin icon to keep the note floating above all windows across workspaces while you work in other apps.
- **Instant Auto-Save:** Debounced atomic writes (`400 ms`) to `~/.local/share/edgenote/note.txt`.
- **Keyboard Friendly:**
  - `Super + Alt + N` (configurable in Preferences): Toggle expand / collapse
  - `Esc` or click outside: Collapse (or release focus when pinned)
  - `Ctrl + Z` / `Ctrl + Shift + Z` / `Ctrl + Y`: Undo / Redo (100-step stack)
  - `Ctrl + C / V / X / A`: Standard clipboard & select-all
  - `Tab`: Insert 2 spaces

## Install Locally
```bash
./scripts/install.sh
```
On GNOME Wayland, if this is the first time installing the extension, **log out and log back in once** so GNOME Shell loads the new UUID, then enable it:
```bash
gnome-extensions enable edgenote@deden.local
```

Open preferences anytime with:
```bash
gnome-extensions prefs edgenote@deden.local
```

## Build a Shareable `.zip`
```bash
./scripts/package.sh
```
This creates `dist/edgenote@deden.local.shell-extension.zip`, which any GNOME 46–48 user can install in one command:
```bash
gnome-extensions install --force edgenote@deden.local.shell-extension.zip
```

## Tests
```bash
node --test tests/history.test.mjs tests/layout.test.mjs
gjs -m tests/storage.gjs.mjs
```
