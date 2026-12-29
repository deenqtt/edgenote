<div align="center">

# EdgeNote

**Minimalist edge-docked floating scratchpad for Ubuntu / GNOME, Windows, and macOS**

[![GNOME Shell](https://img.shields.io/badge/GNOME%20Shell-46%20%7C%2047%20%7C%2048-4A86CF?style=flat-square&logo=gnome&logoColor=white)](https://extensions.gnome.org/)
[![Windows x64](https://img.shields.io/badge/Windows-x64%20Installer%20%26%20Portable-0078D6?style=flat-square&logo=windows&logoColor=white)](https://github.com/deenqtt/edgenote/releases/latest)
[![macOS Universal](https://img.shields.io/badge/macOS-Universal%20(Apple%20Silicon%20%26%20Intel)-18181B?style=flat-square&logo=apple&logoColor=white)](https://github.com/deenqtt/edgenote/releases/latest)
[![100% Offline](https://img.shields.io/badge/Network-Zero%20%2F%20100%25%20Offline-16A34A?style=flat-square)](SECURITY.md)
[![License: MIT](https://img.shields.io/badge/License-MIT-334155?style=flat-square)](LICENSE)

*Hugs the left or right edge of your screen as a draggable pill and expands smoothly into a multi-note floating scratchpad with protruding side binder tabs, Pin mode, Dark & Light themes, and instant atomic auto-save.*

</div>

---

![EdgeNote Desktop States — Dark & Light](docs/images/desktop-states.png)

## 🖥️ Three Native Editions, One Visual System

| Platform | Edition | Package Format | Architecture |
| --- | --- | --- | --- |
| **Ubuntu / GNOME Linux** | Native GNOME Shell Extension (46–48, Wayland & X11) | `edgenote@deden.local.shell-extension.zip` | Native GJS / Clutter inside GNOME Shell — zero extra OS process |
| **Windows (`x64`)** | EdgeNote Desktop (Native Rust) | `EdgeNote_<ver>_x64-setup.exe` (user-level NSIS, no UAC) & `EdgeNote_<ver>_x64-portable.zip` | Single native process (`iced 0.14` + `tiny-skia`), `WS_EX_TOOLWINDOW` (hidden from Taskbar & Alt-Tab), system tray |
| **macOS (`12.0+`)** | EdgeNote Desktop (Native Rust Universal) | `EdgeNote_<ver>_universal.dmg` (`arm64` + `x86_64`) | Single native process (`iced 0.14` + `tiny-skia`), `LSUIElement` menu-bar app (hidden from Dock & `Cmd+Tab`), floats across Spaces & fullscreen |

### ⚡ 24/7 Footprint & Security Posture

EdgeNote Desktop is engineered for **always-on background use** without browser bloat:

- **Small native binary:** **`5.4 MB`** stripped Rust release executable (`LTO`, `opt-level = "z"`, single process).
- **Ultra-low idle memory:** Measured at **`11.1 MB` RSS / `7.0 MB` PSS** in idle single-process operation on Linux Xvfb (Windows and macOS idle RAM is expected around `~10–25 MB` RSS and will be empirically benchmarked separately on physical hosts).
- **Zero browser / zero GPU context:** Built on `iced 0.14` with the `tiny-skia` software renderer — **no Chromium, no WebView2, no WKWebView, no JavaScript runtime, no GPU shader memory leaks, and zero idle polling loops**.
- **Zero network attack surface:** Zero HTTP/network crates, zero telemetry, zero remote fonts or update pings — 100% local and offline. See [SECURITY.md](SECURITY.md) for full details.

---

## ✨ Features

- **Draggable Edge Pill (Left or Right):** Docks cleanly to the right or left edge of your display, peeks smoothly on hover, and drags freely to any vertical position (`4%–86%` Desktop / `4%–90%` GNOME) or across monitors and screen edges.
- **Multi-Note Protruding Side Index Tabs:** Binder-style vertical tabs (`1`..`12`, `+`, `×`) attached to the outer edge of the card — switch notes with one click (`Ctrl/Cmd+1..9`), create new notes (`+` or `Ctrl/Cmd+T`), and close active tabs (`×`, middle-click, or `Ctrl/Cmd+W`). Every note keeps its own independent 100-step Undo/Redo stack.
- **Smooth Scrollable Multiline Editor:** Starts compact (`140 px`), grows dynamically up to `60%` of your monitor height (configurable `25%–85%`), then scrolls smoothly with a slim rounded scrollbar.
- **Automatic Dark & Light Theme:** Follows your OS theme automatically (GNOME `color-scheme`, Windows Light/Dark, macOS Appearance), with manual `Auto / Dark / Light` override in Desktop Settings.
- **Pin Mode (Always-on-Top):** Toggle the pin button to keep your note floating above other windows while you work. Unpinned cards collapse automatically when you click outside or press `Esc`.
- **Crash-Safe Atomic Auto-Save:** Debounced (`400 ms`) atomic writes (`temp` → `fsync` → `rename`) to `notes.json` (100% shared v2 schema across GNOME, Windows, and macOS), automatic legacy `note.txt` migration, and `.corrupt.<timestamp>` preservation if a file is ever externally damaged.
- **Native Ergonomics:** Per-note Undo/Redo, Copy All button, `Tab` (2-space indent), global keyboard shortcut, single-instance guard, and opt-in Launch at Login (Windows & macOS).

---

## 📦 Installation

Download the latest packages from [**GitHub Releases**](https://github.com/deenqtt/edgenote/releases/latest).

### Windows (`x64`)

- **Installer (Recommended):** Run `EdgeNote_<version>_x64-setup.exe`. Installs per-user into `%LOCALAPPDATA%\Programs\EdgeNote` with Start Menu shortcuts and a clean Uninstaller — **no Administrator UAC prompt required**.
- **Portable ZIP:** Extract `EdgeNote_<version>_x64-portable.zip` anywhere and launch `edgenote.exe`.

> **Windows SmartScreen Notice:** EdgeNote binaries are built transparently in GitHub Actions with SLSA v1 attestations but are **not** signed with a paid Authenticode certificate. After verifying the checksum/attestation below, click **More info → Run anyway** if SmartScreen prompts on first launch.

### macOS (Apple Silicon & Intel Universal, macOS 12+)

1. Open `EdgeNote_<version>_universal.dmg` and drag **EdgeNote.app** into **Applications**.
2. Launch **EdgeNote** — it appears as an edge pill and a menu bar icon (no Dock clutter).

> **macOS Gatekeeper Notice:** EdgeNote is ad-hoc signed for Apple Silicon & Intel but is **not** notarized with a paid Apple Developer ID. After verifying the checksum/attestation below, right-click `EdgeNote.app` in `/Applications` → **Open** (or **System Settings → Privacy & Security → Open Anyway**, or run `xattr -dr com.apple.quarantine /Applications/EdgeNote.app`).

### Ubuntu / GNOME Linux (GNOME Shell 46–48)

#### Option 1 — Quick Install from Release `.zip` (Recommended)

```bash
gnome-extensions install --force edgenote@deden.local.shell-extension.zip
```

#### Option 2 — Install from Source

Requires `glib-compile-schemas` (pre-installed on Ubuntu Desktop):

```bash
git clone https://github.com/deenqtt/edgenote.git
cd edgenote
./scripts/install.sh
```

#### Activating on GNOME Wayland (Ubuntu 24.04+)

> **Note:** On Wayland, GNOME Shell discovers newly installed extensions on session start. After your **first install**, **Log out and Log back in once**, then enable it (or toggle **EdgeNote** on in the *Extension Manager* app):

```bash
gnome-extensions enable edgenote@deden.local
```

Preview immediately without logging out using a nested GNOME Shell window:

```bash
dbus-run-session -- gnome-shell --nested --wayland
```

---

## 🔐 Verify Downloads (SHA-256 & SLSA v1)

Every official release ships with `SHA256SUMS.txt` and **SLSA v1 Build Provenance** attestations.

```bash
# 1. Verify SHA-256 checksum
# Linux / Git Bash:
sha256sum -c --ignore-missing SHA256SUMS.txt
# macOS:
grep 'EdgeNote_.*_universal\.dmg' SHA256SUMS.txt | shasum -a 256 -c -

# 2. Verify SLSA v1 build provenance via GitHub CLI (gh)
gh attestation verify EdgeNote_<version>_x64-setup.exe --repo deenqtt/edgenote
gh attestation verify EdgeNote_<version>_x64-portable.zip --repo deenqtt/edgenote
gh attestation verify EdgeNote_<version>_universal.dmg --repo deenqtt/edgenote
gh attestation verify edgenote@deden.local.shell-extension.zip --repo deenqtt/edgenote
```

See [SECURITY.md](SECURITY.md) for PowerShell checksum commands and full security details.

---

## 🚀 Usage & Shortcuts

| Action | GNOME (Linux) | Windows | macOS |
| --- | --- | --- | --- |
| Expand / Collapse | Click pill or `Super + Alt + N` | Click pill, tray icon, or `Ctrl + Alt + N` | Click pill, menu bar icon, or `Cmd + Option + N` |
| Reposition Pill | Drag pill vertically or across edges | Drag pill vertically or across edges | Drag pill vertically or across edges |
| New Note Tab | `+` button or `Ctrl + T` / `Ctrl + N` | `+` button or `Ctrl + T` / `Ctrl + N` | `+` button or `Cmd + T` / `Cmd + N` |
| Switch Note Tab | Click tab or `Ctrl + 1..9` | Click tab or `Ctrl + 1..9` | Click tab or `Cmd + 1..9` |
| Delete Active Tab | `×`, middle-click, or `Ctrl + W` | `×`, middle-click, or `Ctrl + W` | `×`, middle-click, or `Cmd + W` |
| Undo / Redo (per note) | `Ctrl + Z` / `Ctrl + Shift + Z` (`Ctrl + Y`) | `Ctrl + Z` / `Ctrl + Shift + Z` (`Ctrl + Y`) | `Cmd + Z` / `Cmd + Shift + Z` |
| Pin / Unpin Card | Pin icon in card header | Pin icon in card header | Pin icon in card header |
| Copy All Text | Copy icon in card header | Copy icon in card header | Copy icon in card header |
| Collapse (Unpinned) | Click outside, `Esc`, or `›`/`‹` | Click outside, `Esc`, or `›`/`‹` | Click outside, `Esc`, or `›`/`‹` |
| Settings | `gnome-extensions prefs edgenote@deden.local` | Gear icon (`⚙`) or Tray → *Settings* | Gear icon (`⚙`) or Menu Bar → *Settings* |
| Indent | `Tab` (2 spaces) | `Tab` (2 spaces) | `Tab` (2 spaces) |

### Note & Settings File Locations

All editions share the exact same `notes.json` v2 format (`version: 2`, `activeId`, `notes: [{ id, content }]`):

| Platform | Path |
| --- | --- |
| **Ubuntu / GNOME Linux** | `~/.local/share/edgenote/notes.json` |
| **Windows** | `%APPDATA%\EdgeNote\edgenote\data\notes.json` (and `settings.json`) |
| **macOS** | `~/Library/Application Support/io.github.deenqtt.EdgeNote.edgenote/notes.json` (and `settings.json`) |

*(Legacy single-note `note.txt` files in the data directory are automatically migrated into Note 1 on first launch.)*

### Configurable Options

- **Docked Screen Edge:** `Right` or `Left` (also set by dragging the pill)
- **Card Width:** `240–560 px` (default `320 px`)
- **Vertical Position:** `4–86%` Desktop / `4–90%` GNOME (default `10%`, also set by dragging the pill)
- **Maximum Auto-Height:** `25–85%` of monitor height (default `60%`)
- **Editor Font Size:** `10–22 px` (default `13 px`)
- **Desktop extras:** Theme (`Auto` / `Dark` / `Light`), Launch at Login (`Off` by default)
- **GNOME extras:** Custom Toggle Shortcut (default `<Super><Alt>n`), Hide in Fullscreen (default `true`)

---

## 🎨 Design System & Interaction Flow

![EdgeNote Component States, Anatomy & Design Tokens](docs/images/components-tokens.png)

The editable source design file is included in [`docs/design/edgenote-design.figcraft`](docs/design/edgenote-design.figcraft) (openable with [FigCraft](https://github.com/storytold/figcraft)).

---

## 🛠 Development & Testing

### Project Structure

```text
edgenote/
├── extension/                       # Native GNOME Shell 46–48 Extension (GJS)
│   ├── extension.js                 # Lifecycle, theme sync & keybinding
│   ├── prefs.js                     # Libadwaita preferences window
│   ├── metadata.json                # Extension metadata (GNOME 46–48)
│   ├── stylesheet.css               # Dark & Light visual tokens
│   ├── ui/edgeNoteOverlay.js        # Morphing pill + floating card UI
│   ├── lib/                         # Pure ESM history, layout, notes & Gio storage
│   └── schemas/                     # GSettings XML schema
├── desktop/                         # Native Rust EdgeNote Desktop (Windows & macOS)
│   ├── Cargo.toml                   # Rust workspace (LTO, opt-level="z", strip=true)
│   ├── crates/edgenote-core/        # Pure Rust domain, history, layout, settings & atomic storage
│   ├── app/                         # iced 0.14 (tiny-skia) GUI + Win32/AppKit window glue
│   └── packaging/
│       ├── windows/installer.nsi    # User-level NSIS x64 installer
│       └── macos/Info.plist         # Universal LSUIElement app bundle template
├── tests/                           # GNOME extension Node & GJS tests
├── scripts/                         # GNOME install.sh & package.sh helpers
├── .github/workflows/build.yml      # CI/CD: GNOME + Rust audit/tests + Win/macOS + SLSA v1
├── SECURITY.md                      # Security architecture, checksums & SLSA verification
└── CHANGELOG.md                     # Version history
```

### Run All Checks Locally

```bash
# GNOME extension pure-logic unit tests (Node 20+)
node --test tests/history.test.mjs tests/layout.test.mjs tests/notes.test.mjs

# GNOME Gio/GLib storage test (GJS)
gjs -m tests/storage.gjs.mjs

# Strict GNOME GSettings schema validation
glib-compile-schemas --strict extension/schemas

# Build shareable GNOME .zip in dist/
./scripts/package.sh

# EdgeNote Desktop Rust formatting, lints, unit tests & security audit
cd desktop
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo audit

# Build native Desktop release binary
cargo build --release
```

---

## 🧹 Uninstall

- **Windows (Installer):** Uninstall **EdgeNote** from *Settings → Apps → Installed apps* or via the Start Menu *Uninstall EdgeNote* shortcut. Your notes in `%APPDATA%\EdgeNote\edgenote\data\` are preserved unless you remove them manually.
- **Windows (Portable):** Delete the extracted folder.
- **macOS:** Quit EdgeNote from the menu bar, then move `/Applications/EdgeNote.app` to Trash. Your notes in `~/Library/Application Support/io.github.deenqtt.EdgeNote.edgenote/` are preserved unless you remove them manually.
- **Ubuntu / GNOME Linux:**
  ```bash
  gnome-extensions disable edgenote@deden.local
  rm -rf ~/.local/share/gnome-shell/extensions/edgenote@deden.local
  ```
  *(Your notes in `~/.local/share/edgenote/` are kept untouched unless you delete them manually.)*

---

## 📄 License & Links

- **License:** MIT © [deenqtt](https://github.com/deenqtt) — see [LICENSE](LICENSE)
- **Security Policy:** [SECURITY.md](SECURITY.md)
- **Changelog:** [CHANGELOG.md](CHANGELOG.md)
- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md)
