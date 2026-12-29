# Changelog

All notable changes to **EdgeNote** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.0] - 2026-12-29

### Added
- **EdgeNote Desktop (`desktop/`) for Windows (`x64`) and macOS (Universal Apple Silicon + Intel):**
  - Pure-Rust domain & storage crate (`edgenote-core`) with 100% `notes.json` v2 compatibility, 100-step per-note Undo/Redo stacks, multi-monitor edge snapping and card geometry clamping, strict settings validation, and crash-safe atomic persistence (`0700`/`0600` on Unix, corrupt file preservation to `notes.json.corrupt.<ts>`).
  - Native GUI application (`edgenote-desktop`) built with `iced 0.14` + `tiny-skia` software renderer (single process, zero WebView/Chromium/JS/network crates, `5.4 MB` stripped binary, `11.1 MB` RSS / `7.0 MB` PSS measured on Linux Xvfb).
  - Exact 1:1 visual parity with GNOME EdgeNote Dark & Light palettes, rounded `14/22/26 × 64 px` draggable edge pill, `34 px` protruding outer binder tabs (`1..12`, `+`, `×`), header save-status dot, pin mode, inline Settings panel, and smooth scrollable multiline editor.
  - Native OS integration: Windows `WS_EX_TOOLWINDOW` (hidden from Taskbar & Alt-Tab), macOS `LSUIElement` / `Accessory` activation policy + `CanJoinAllSpaces | FullScreenAuxiliary` (hidden from Dock & `Cmd+Tab`, floats over fullscreen apps), system tray / menu bar icon, global hotkey (`Ctrl+Alt+N` on Windows, `Cmd+Option+N` on macOS), opt-in Launch at Login, and single-instance lock.
- **Native Packaging & Production CI/CD:**
  - Windows `x64` user-level NSIS installer (`desktop/packaging/windows/installer.nsi` — installs to `%LOCALAPPDATA%\Programs\EdgeNote` with no UAC elevation) and portable ZIP (`EdgeNote_<ver>_x64-portable.zip`).
  - macOS Universal `.app` bundle (`desktop/packaging/macos/Info.plist`, `lipo` `arm64` + `x86_64`, ad-hoc signed) packaged as drag-to-Applications `.dmg` (`EdgeNote_<ver>_universal.dmg`).
  - GitHub Actions workflow (`.github/workflows/build.yml`) with GNOME extension tests, strict GSettings schema check, `cargo audit`, `cargo fmt`, `cargo clippy -D warnings`, `cargo test`, multi-OS packaging, unified `SHA256SUMS.txt`, and SLSA v1 Build Provenance attestations (`actions/attest-build-provenance@v2`).
  - Security-only Dependabot configuration (`.github/dependabot.yml`) for Cargo and GitHub Actions.
  - `SECURITY.md` with cryptographic verification commands and honest unsigned SmartScreen/Gatekeeper guidance.

## [1.1.1] - 2026-12-22

### Fixed
- Acquired Wayland modal grab during pill drag for smooth cross-screen dragging on GNOME Wayland.
- Added multi-monitor snap support when dragging the collapsed pill across displays.
- Prevented the edge pill from becoming invisible after an interrupted collapse animation.

## [1.1.0] - 2026-12-22

### Added
- Multi-note protruding side binder tabs (`1..12`, `+`, `×`) with `notes.json` v2 storage and automatic migration from legacy `note.txt`.
- Draggable edge pill supporting both left and right screen edges with persistent vertical offset.
- Updated FigCraft design source and README preview images.

### Fixed
- Improved multiline editor scrolling, slim scrollbar, and caret-following scroll behavior.

## [1.0.0] - 2026-12-21

### Added
- Initial release of EdgeNote for Ubuntu / GNOME Shell 46–48 (Wayland & X11).
- Edge-docked morphing floating scratchpad with automatic Dark/Light GNOME theme sync, Pin mode, atomic auto-save, Undo/Redo, global shortcut, and Libadwaita preferences UI.
