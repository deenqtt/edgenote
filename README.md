<div align="center">

# EdgeNote

**Minimalist edge-docked floating scratchpad for Ubuntu / GNOME Shell (46–48)**

[![GNOME Shell](https://img.shields.io/badge/GNOME%20Shell-46%20%7C%2047%20%7C%2048-4A86CF?style=flat-square&logo=gnome&logoColor=white)](https://extensions.gnome.org/)
[![Wayland & X11](https://img.shields.io/badge/Display-Wayland%20%26%20X11-E95420?style=flat-square&logo=ubuntu&logoColor=white)](https://ubuntu.com/)
[![Zero Dependencies](https://img.shields.io/badge/Dependencies-Zero%20(Native%20GJS)-16A34A?style=flat-square)](https://gjs.guide/)
[![License: MIT](https://img.shields.io/badge/License-MIT-334155?style=flat-square)](LICENSE)

*Hugs the left or right edge of your screen as a draggable `12 × 64 px` pill and smoothly morphs into a multi-note floating scratchpad with side index tabs and smooth internal scrolling.*

</div>

---

![EdgeNote Desktop States — GNOME Dark & Light](docs/images/desktop-states.png)

## ✨ Features

- **Draggable Edge Pill (Left or Right):** Docks natively to either the right or left edge of your primary monitor (`12 × 64 px`), peeks smoothly to `20 px` on hover, and can be dragged freely to any vertical position (`4%–90%`) or across to the opposite screen edge.
- **Multi-Note Side Index Tabs:** Protruding vertical binder-style tabs (`1`, `2`, `3`, ..., `+`) attached to the outer side of the card — switch notes with one click (or `Ctrl+1..9`), add new notes (`+` or `Ctrl+T`), and delete active tabs (`×`, middle-click, or `Ctrl+W`). Each note preserves its own independent Undo/Redo stack and scroll position.
- **Smooth Scrollable Multiline Editor:** Starts compact (`140 px`), grows dynamically up to `60%` of your monitor height (configurable), then smoothly scrolls via mouse wheel, Wayland touchpad gestures, visible slim scrollbar, `PageUp`/`PageDown`, and automatic caret-following scroll.
- **Smooth Spring Morph Animation:** Hardware-accelerated Clutter easing — zero taskbar or Alt-Tab clutter.
- **Automatic GNOME Dark & Light Theme:** Tracks `org.gnome.desktop.interface color-scheme` in real time — matches Ubuntu/Adwaita Light & Dark instantly with zero restart.
- **Pin Mode (Always-on-Top):** Toggle the pin button to keep your note floating above all windows across workspaces while you work in other apps. Clicking the card re-focuses it for editing; clicking outside releases keyboard focus without closing it.
- **Instant Atomic Auto-Save:** Debounced (`400 ms`) atomic writes to `~/.local/share/edgenote/notes.json` (with automatic seamless migration from legacy `note.txt`), header save-status dot, and synchronous flush on disable.
- **Native Notepad Ergonomics:** Per-note Undo/Redo (`Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y`, 100-step stack), Copy All button, `Ctrl+C/X/V/A`, `Tab` indentation, `Esc` / click-outside collapse, and global keyboard shortcut.
- **Libadwaita Preferences UI:** Customize docked edge, shortcut, card width, vertical offset, max auto-height %, font size, and fullscreen auto-hide right from GNOME Extensions.

---

## 📦 Installation

### Option 1 — Quick Install from Release `.zip` (Recommended)

Download the latest `edgenote@deden.local.shell-extension.zip` from [**Releases**](https://github.com/deenqtt/edgenote/releases/latest) and run:

```bash
gnome-extensions install --force edgenote@deden.local.shell-extension.zip
```

### Option 2 — Install from Source

Requires `glib-compile-schemas` (pre-installed on Ubuntu Desktop):

```bash
git clone https://github.com/deenqtt/edgenote.git
cd edgenote
./scripts/install.sh
```

### Activating on GNOME Wayland (Ubuntu 24.04+)

> **Note:** On Wayland, GNOME Shell discovers newly installed extensions on session start. After your **first install**, **Log out and Log back in once**, then enable it (or toggle **EdgeNote** on in the *Extension Manager* app):

```bash
gnome-extensions enable edgenote@deden.local
```

Want to preview it **immediately without logging out**? Launch a nested GNOME Shell test window:

```bash
dbus-run-session -- gnome-shell --nested --wayland
```

---

## 🚀 Usage & Shortcuts

| Action | Control |
| --- | --- |
| Expand / Collapse | Click the edge pill **or** press `Super + Alt + N` |
| Reposition Edge Pill | Click and **drag** the collapsed pill vertically or across to the left/right screen edge |
| New Note Tab | Click **`+`** on the side tab rail **or** press `Ctrl + T` / `Ctrl + N` |
| Switch Note Tab | Click tab `1`, `2`, `3`... **or** press `Ctrl + 1` .. `Ctrl + 9` |
| Delete Note Tab | Click **`×`** on the active tab, middle-click any tab, **or** press `Ctrl + W` |
| Collapse (Unpinned) | Click anywhere outside, press `Esc`, or click `›` / `‹` |
| Keep Floating (Pin) | Click the **Pin** icon in the card header (click outside releases typing focus while card stays visible) |
| Copy All Text | Click the **Copy** icon in the card header |
| Undo / Redo (per note) | `Ctrl + Z` / `Ctrl + Shift + Z` (or `Ctrl + Y`) |
| Clipboard & Select All | `Ctrl + C`, `Ctrl + X`, `Ctrl + V`, `Ctrl + A` |
| Scroll Long Notes | Mouse wheel, touchpad two-finger scroll, scrollbar drag, `PageUp` / `PageDown`, or arrow keys |
| Indent | `Tab` (inserts 2 spaces) |

### Note File Location

Your notes are stored locally in JSON format at:

```text
~/.local/share/edgenote/notes.json
```

*(Existing single-note users with `~/.local/share/edgenote/note.txt` are automatically migrated into Note 1 on first launch.)*

### Preferences

Open the native Adwaita settings window anytime:

```bash
gnome-extensions prefs edgenote@deden.local
```

Configurable options:
- **Docked Screen Edge** (`Right` or `Left`, also adjustable by dragging the pill)
- **Toggle Shortcut** (default `<Super><Alt>n` — chosen to avoid GNOME's built-in `<Super>n` notification shortcut)
- **Card Width** (`240–560 px`, default `320 px`)
- **Vertical Position** (`4–90%` from top, default `10%`, also adjustable by dragging the pill)
- **Maximum Auto-Height** (`25–85%` of monitor height, default `60%`)
- **Editor Font Size** (`10–22 px`, default `13 px`)
- **Hide in Fullscreen** (default `true`)

---

## 🎨 Design System & Interaction Flow

![EdgeNote Component States, Anatomy & Design Tokens](docs/images/components-tokens.png)

The editable source design file is included in [`docs/design/edgenote-design.figcraft`](docs/design/edgenote-design.figcraft) (openable with [FigCraft](https://github.com/storytold/figcraft)).

---

## 🛠 Development & Testing

### Project Structure

```text
edgenote/
├── extension/
│   ├── extension.js            # GNOME Shell 46 Extension lifecycle, theme sync & keybinding
│   ├── prefs.js                # Libadwaita preferences window
│   ├── metadata.json           # Extension metadata (UUID, GNOME 46–48)
│   ├── stylesheet.css          # Dark & Light GNOME styles
│   ├── ui/
│   │   └── edgeNoteOverlay.js  # Morphing edge pill + auto-height floating card UI
│   ├── lib/
│   │   ├── history.js          # Pure ESM bounded Undo/Redo stack
│   │   ├── layout.js           # Pure ESM geometry, clamping & color-scheme helpers
│   │   └── storage.js          # Debounced atomic Gio/GLib persistence
│   └── schemas/
│       └── org.gnome.shell.extensions.edgenote.gschema.xml
├── tests/
│   ├── history.test.mjs        # Node unit tests for UndoStack
│   ├── layout.test.mjs         # Node unit tests for layout & theme math
│   └── storage.gjs.mjs         # GJS integration test for Gio/GLib storage
├── scripts/
│   ├── install.sh              # Compile schema & install to ~/.local/share/gnome-shell/extensions/
│   └── package.sh              # Build shareable .shell-extension.zip
└── docs/
    ├── design/                 # Editable FigCraft design source
    ├── images/                 # Rendered preview screenshots
    └── superpowers/            # Design spec & implementation plan
```

### Run Tests & Build Shareable Package

```bash
# Pure logic unit tests (Node 20+)
node --test tests/history.test.mjs tests/layout.test.mjs tests/notes.test.mjs

# Gio/GLib storage test (GJS)
gjs -m tests/storage.gjs.mjs

# Strict GSettings schema validation
glib-compile-schemas --strict extension/schemas

# Build shareable .zip package in dist/
./scripts/package.sh
```

---

## 🧹 Uninstall

```bash
gnome-extensions disable edgenote@deden.local
rm -rf ~/.local/share/gnome-shell/extensions/edgenote@deden.local
```

*(Your saved note at `~/.local/share/edgenote/note.txt` is kept untouched unless you delete it manually.)*

---

## 📄 License

MIT © [deenqtt](https://github.com/deenqtt) — see [LICENSE](LICENSE).
