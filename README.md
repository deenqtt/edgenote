<div align="center">

# EdgeNote

**Minimalist right-edge floating scratchpad for Ubuntu / GNOME Shell (46–48)**

[![GNOME Shell](https://img.shields.io/badge/GNOME%20Shell-46%20%7C%2047%20%7C%2048-4A86CF?style=flat-square&logo=gnome&logoColor=white)](https://extensions.gnome.org/)
[![Wayland & X11](https://img.shields.io/badge/Display-Wayland%20%26%20X11-E95420?style=flat-square&logo=ubuntu&logoColor=white)](https://ubuntu.com/)
[![Zero Dependencies](https://img.shields.io/badge/Dependencies-Zero%20(Native%20GJS)-16A34A?style=flat-square)](https://gjs.guide/)
[![License: MIT](https://img.shields.io/badge/License-MIT-334155?style=flat-square)](LICENSE)

*Hugs the right edge of your screen as a slim `12 × 64 px` pill and smoothly morphs into a floating rounded scratchpad whose height grows automatically with your note.*

</div>

---

![EdgeNote Desktop States — GNOME Dark & Light](docs/images/desktop-states.png)

## ✨ Features

- **Unobtrusive Right-Edge Pill:** Docks natively to the right edge of your primary monitor (`12 × 64 px`), peeks smoothly to `20 px` on hover, and shows a subtle orange dot whenever your note has content.
- **Smooth Spring Morph Animation:** Hardware-accelerated Clutter easing (`260 ms` `EASE_OUT_CUBIC` expand / `200 ms` `EASE_IN_OUT_QUAD` collapse) — zero taskbar or Alt-Tab clutter.
- **Dynamic Auto-Height:** Starts compact (`140 px`), grows smoothly line-by-line up to `60%` of your monitor height (configurable), then seamlessly switches to an internal slim scrollbar.
- **Automatic GNOME Dark & Light Theme:** Tracks `org.gnome.desktop.interface color-scheme` in real time — matches Ubuntu/Adwaita Light & Dark instantly with zero restart.
- **Pin Mode (Always-on-Top):** Toggle the pin button to keep your note floating above all windows across workspaces while you work in other apps. Clicking the card re-focuses it for editing; clicking outside releases keyboard focus without closing it.
- **Instant Atomic Auto-Save:** Debounced (`400 ms`) atomic writes to `~/.local/share/edgenote/note.txt` with a header save-status dot (green = saved, amber = saving) and synchronous flush on disable.
- **Native Notepad Ergonomics:** Built-in Undo/Redo (`Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y`, 100-step stack), Copy All button, `Tab` indentation, `Esc` / click-outside collapse, and global keyboard shortcut.
- **Libadwaita Preferences UI:** Customize shortcut, card width, vertical offset, max auto-height %, font size, and fullscreen auto-hide right from GNOME Extensions.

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
| Expand / Collapse | Click the right-edge pill **or** press `Super + Alt + N` |
| Collapse (Unpinned) | Click anywhere outside, press `Esc`, or click `›` |
| Keep Floating (Pin) | Click the **Pin** icon in the card header (click outside releases typing focus while card stays visible) |
| Copy All Text | Click the **Copy** icon in the card header |
| Undo / Redo | `Ctrl + Z` / `Ctrl + Shift + Z` (or `Ctrl + Y`) |
| Clipboard & Select All | `Ctrl + C`, `Ctrl + X`, `Ctrl + V`, `Ctrl + A` |
| Indent | `Tab` (inserts 2 spaces) |

### Note File Location

Your scratchpad is stored as plain UTF-8 text at:

```text
~/.local/share/edgenote/note.txt
```

Because it is a plain text file, you can easily read, back up, or inspect it from any terminal or editor.

### Preferences

Open the native Adwaita settings window anytime:

```bash
gnome-extensions prefs edgenote@deden.local
```

Configurable options:
- **Toggle Shortcut** (default `<Super><Alt>n` — chosen to avoid GNOME's built-in `<Super>n` notification shortcut)
- **Card Width** (`240–560 px`, default `320 px`)
- **Vertical Position** (`4–75%` from top, default `10%`)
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
node --test tests/history.test.mjs tests/layout.test.mjs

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
