# EdgeNote Desktop (Windows & macOS) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build **EdgeNote Desktop** (`desktop/`) for Windows (`x64`) and macOS (Universal `aarch64` + `x86_64`) inside the `edgenote` monorepo with 1:1 visual and functional parity to GNOME EdgeNote `v1.1.1`, targeting `~10–25 MB` 24/7 idle RAM and zero browser/network attack surface.

**Architecture:** A two-crate Rust workspace under `desktop/`: `edgenote-core` (zero GUI deps — owns `notes.json` v2 schema, 100-step per-note Undo/Redo, multi-monitor pill/card geometry, settings validation, and crash-safe atomic storage) and `edgenote-desktop` (`iced 0.14` with `tiny-skia` software renderer, exact Dark/Light design tokens from `extension/stylesheet.css`, and thin `#[cfg(target_os)]` OS glue for Windows `WS_EX_TOOLWINDOW` + macOS `Accessory`/`CanJoinAllSpaces`/`FullScreenAuxiliary`, plus `tray-icon`, `global-hotkey`, `auto-launch`, and `single-instance`).

**Tech Stack:** Rust (edition 2021), `iced 0.14` (`tiny-skia`, `crisp`, `tokio`), `serde`/`serde_json`, `directories 6`, `uuid 1`, `dark-light 3`, `tray-icon 0.29`, `global-hotkey 0.11`, `auto-launch 0.6`, `single-instance 0.3`, `windows-sys` (Win32), `objc2`/`objc2-app-kit` (macOS), GitHub Actions (Windows NSIS + portable zip, macOS Universal `.dmg`, `cargo audit`, SLSA v1 attestations).

## Global Constraints

- License: **MIT** across all workspace crates (no GPL/copyleft crates).
- **Zero WebView / zero JS / zero HTTP/network crates** in `desktop/`.
- **`extension/` GNOME Shell extension MUST remain untouched and all its tests (`node --test`, `glib-compile-schemas --strict`) MUST stay green.**
- **`notes.json` schema MUST be 100% compatible with `extension/lib/notes.js`** (`version: 2`, `activeId`, `notes: [{ id, content }]`, `MAX_NOTES = 12`).
- **Exact visual tokens from `extension/stylesheet.css`**: accent `#e95420` / `#ff7849`, Dark card `rgba(35,36,42,0.96)`, Light card `rgba(255,255,255,0.97)`, pill `14/22/26 × 64 px`, `TAB_RAIL_WIDTH = 34 px`, `border-radius: 16 px` card / `10 px` outer pill & tabs, `36 px` header, `#4ade80`/`#16a34a` saved dot, `#f59e0b` saving dot.
- **24/7 reliability:** Single OS process, `tiny-skia` software renderer (no `wgpu`), zero idle polling loops, atomic temp→`sync_all`→rename writes (`0600` on Unix), corrupt JSON preserved to `notes.json.corrupt.<ts>`.
- **Quality gates:** `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo audit` pass with zero errors.

---

### Task 1: Workspace Scaffold & `edgenote-core` Notes + History

**Files:**
- Create: `desktop/Cargo.toml`
- Create: `desktop/.cargo/audit.toml`
- Create: `desktop/crates/edgenote-core/Cargo.toml`
- Create: `desktop/crates/edgenote-core/src/lib.rs`
- Create: `desktop/crates/edgenote-core/src/notes.rs`
- Create: `desktop/crates/edgenote-core/src/history.rs`

**Interfaces:**
- Produces in `edgenote_core::notes`:
  - `pub const MAX_NOTES: usize = 12;`
  - `pub struct NoteItem { pub id: String, pub content: String }`
  - `pub struct NotesState { pub version: u32, pub active_id: String, pub notes: Vec<NoteItem> }` (JSON camelCase `activeId`)
  - `NotesState::initial(legacy_text: &str) -> Self`
  - `NotesState::normalize(self) -> Self`
  - `NotesState::active_note(&self) -> &NoteItem`
  - `NotesState::add_note(&mut self) -> Option<&NoteItem>`
  - `NotesState::delete_note(&mut self, id: &str) -> bool`
  - `NotesState::set_active(&mut self, id: &str) -> bool`
  - `NotesState::update_content(&mut self, id: &str, content: impl Into<String>) -> bool`
  - `NotesState::has_any_content(&self) -> bool`
- Produces in `edgenote_core::history`:
  - `pub const DEFAULT_MAX_HISTORY: usize = 100;`
  - `pub struct UndoStack` with `new(initial: impl Into<String>, max_size: usize)`, `current(&self) -> &str`, `push(&mut self, value: impl Into<String>) -> bool`, `undo(&mut self) -> Option<&str>`, `redo(&mut self) -> Option<&str>`, `can_undo(&self) -> bool`, `can_redo(&self) -> bool`, `reset(&mut self, initial: impl Into<String>)`

- [ ] **Step 1: Create workspace manifests (`desktop/Cargo.toml`, `desktop/.cargo/audit.toml`, `desktop/crates/edgenote-core/Cargo.toml`)**

Write the workspace `Cargo.toml` with `[profile.release]` (`lto = true`, `codegen-units = 1`, `opt-level = "z"`, `strip = true`, `panic = "abort"`), `edgenote-core` member (initially just `crates/edgenote-core`; `app` added in Task 3), and empty `desktop/.cargo/audit.toml`.

- [ ] **Step 2: Write `notes.rs` with complete TDD unit tests**

Implement `NoteItem`, `NotesState` (`#[serde(rename_all = "camelCase")]`), normalization (deduplicating IDs, capping to `MAX_NOTES = 12`, falling back to `note-1`), CRUD methods, and unit tests covering:
- `initial` & `normalize` fallback on empty/duplicate IDs
- `add_note` up to `MAX_NOTES = 12` (13th returns `None`)
- `delete_note` never deletes last remaining note, selects adjacent fallback when active deleted
- `update_content` returns `false` when unchanged, `true` when changed
- JSON serialization exact compatibility with `extension/lib/notes.js` (`{"version":2,"activeId":"note-1","notes":[{"id":"note-1","content":"hi"}]}`)

- [ ] **Step 3: Write `history.rs` with complete TDD unit tests**

Implement `UndoStack` (bounded to 100 steps, drops redo branch on new push, ignores duplicate consecutive pushes) and unit tests matching `extension/tests/history.test.mjs`.

- [ ] **Step 4: Run `cargo test` & `cargo clippy -D warnings` inside `desktop/`**

Run: `cd desktop && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`
Expected: All `notes` and `history` unit tests PASS, 0 clippy warnings.

- [ ] **Step 5: Commit**

```bash
git add desktop/
git commit -m "feat(desktop): scaffold workspace and implement edgenote-core notes & history"
```

---

### Task 2: `edgenote-core` — Layout Geometry, Settings & Crash-Safe Atomic Storage

**Files:**
- Create: `desktop/crates/edgenote-core/src/layout.rs`
- Create: `desktop/crates/edgenote-core/src/settings.rs`
- Create: `desktop/crates/edgenote-core/src/storage.rs`
- Modify: `desktop/crates/edgenote-core/src/lib.rs`

**Interfaces:**
- Consumes: `NotesState` from Task 1.
- Produces in `edgenote_core::layout`:
  - Constants: `PILL_WIDTH_IDLE = 14`, `PILL_WIDTH_HOVER = 22`, `PILL_WIDTH_DRAG = 26`, `PILL_HEIGHT = 64`, `TAB_RAIL_WIDTH = 34`, `MIN_TOP_OFFSET_PERCENT = 4`, `MAX_TOP_OFFSET_PERCENT = 86`, `PILL_WINDOW_WIDTH = 28`, `PILL_WINDOW_HEIGHT = 76`
  - `pub enum DockEdge { Left, Right }`
  - `pub struct MonitorRect { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }`
  - `pub struct Rect { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }`
  - `pub struct ExpandedHeight { pub height: i32, pub scrollable: bool, pub max_height: i32 }`
  - `pub struct SnapResult { pub edge: DockEdge, pub top_offset_percent: i32 }`
  - `find_monitor_index_at_point(monitors: &[MonitorRect], x: i32, y: i32) -> usize`
  - `compute_min_card_height(tab_count: usize, base_min_height: i32) -> i32`
  - `compute_expanded_height(text_natural_height: f32, chrome_height: i32, monitor_height: i32, min_height: i32, max_height_percent: i32) -> ExpandedHeight`
  - `compute_pill_rect(monitor: MonitorRect, top_offset_percent: i32, hovered: bool, edge: DockEdge) -> Rect`
  - `compute_snap_from_drag(monitor: MonitorRect, pointer_x: i32, pointer_y: i32) -> SnapResult`
  - `compute_card_rect(monitor: MonitorRect, top_offset_percent: i32, card_width: i32, card_height: i32, edge: DockEdge, tab_rail_width: i32) -> Rect`
- Produces in `edgenote_core::settings`:
  - `pub enum ThemePreference { Auto, Dark, Light }`
  - `pub struct AppSettings` (`edge`, `top_offset_percent`, `card_width`, `max_height_percent`, `font_size`, `theme`, `autostart`, `pinned`, `global_shortcut`) with `Default` and `clamped(self) -> Self`
- Produces in `edgenote_core::storage`:
  - `pub struct StorageError` (`thiserror::Error`)
  - `pub struct FileStore { data_dir: PathBuf }` with `default_location() -> Result<Self, StorageError>`, `new(dir: impl Into<PathBuf>) -> Result<Self, StorageError>`, `load_notes(&self) -> NotesState`, `save_notes(&self, state: &NotesState) -> Result<(), StorageError>`, `load_settings(&self) -> AppSettings`, `save_settings(&self, settings: &AppSettings) -> Result<(), StorageError>`

- [ ] **Step 1: Implement `layout.rs` + unit tests mirroring `extension/tests/layout.test.mjs`**

Port all pure geometry calculations from `extension/lib/layout.js` with exact integer rounding and clamping; add unit tests for left/right pill positioning, multi-monitor hit-testing + nearest fallback, drag snapping, `compute_min_card_height`, `compute_expanded_height` (compact vs scrollable), and `compute_card_rect` monitor clamping.

- [ ] **Step 2: Implement `settings.rs` + clamping/default unit tests**

Define `AppSettings` with serde defaults so partial/older `settings.json` files upgrade gracefully, default OS shortcut (`Ctrl+Alt+N` on Windows/Linux, `Cmd+Option+N` on macOS), and strict clamping (`card_width: 240..=560`, `top_offset_percent: 4..=86`, `max_height_percent: 25..=85`, `font_size: 10..=22`).

- [ ] **Step 3: Implement `storage.rs` + crash-safe atomic & corrupt-recovery unit tests**

Implement `FileStore`:
- `ensure_private_dir` (`0700` on Unix)
- `write_atomic_json`: sibling `.tmp` file (`0600` on Unix) → `write_all` → `sync_all()` → `fs::rename`
- `load_notes`: reads `notes.json`, normalizes; if corrupt JSON, renames original to `notes.json.corrupt.<epoch_ms>` so user text is preserved and returns fresh state; if missing and legacy `note.txt` exists, migrates into Note 1 and saves `notes.json`.
- Unit tests: roundtrip, Unix `0600` mode check, no leftover `.tmp` files, legacy `note.txt` migration, corrupt `notes.json` backup preservation without panic.

- [ ] **Step 4: Run tests & clippy**

Run: `cd desktop && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`
Expected: All `edgenote-core` tests PASS, 0 warnings.

- [ ] **Step 5: Commit**

```bash
git add desktop/crates/edgenote-core/
git commit -m "feat(desktop): add layout geometry, settings, and crash-safe atomic storage"
```

---

### Task 3: `edgenote-desktop` — Exact Visual Theme Tokens (`theme.rs`) & App State Machine (`state.rs`)

**Files:**
- Modify: `desktop/Cargo.toml` (add `"app"` member)
- Create: `desktop/app/Cargo.toml`
- Create: `desktop/app/src/theme.rs`
- Create: `desktop/app/src/state.rs`

**Interfaces:**
- Consumes: `edgenote_core::{notes, history, layout, settings, storage}`.
- Produces in `theme.rs`:
  - `pub struct Palette` containing every exact RGBA color token from `extension/stylesheet.css` for `Palette::dark()` and `Palette::light()`.
  - Helper style builders for `iced` containers, buttons, `text_editor`, and scrollbars.
- Produces in `state.rs`:
  - `pub enum ViewMode { Collapsed, Dragging, Expanded, Settings }`
  - `pub enum SaveIndicator { Saved, Saving, Error(String) }`
  - `pub struct EdgeNoteApp` holding `FileStore`, `NotesState`, `AppSettings`, per-note `HashMap<String, UndoStack>`, `text_editor::Content`, `ViewMode`, `SaveIndicator`, hover/drag state, and active monitor rect.
  - Pure transition methods (`handle_pill_press`, `handle_pill_move`, `handle_pill_release`, `expand`, `collapse`, `on_unfocused`, `add_tab`, `select_tab`, `delete_tab`, `toggle_pin`, `undo`, `redo`, `flush_now`) with unit tests.

- [ ] **Step 1: Add `desktop/app/Cargo.toml` (zero `wgpu`, `tiny-skia` only)**

Configure `iced = { version = "0.14", default-features = false, features = ["tiny-skia", "crisp", "tokio", "x11", "wayland", "linux-theme-detection"] }`, `edgenote-core`, `dark-light = "3"`, `single-instance = "0.3"`, and target-gated `tray-icon`, `global-hotkey`, `auto-launch`, `windows-sys`, `objc2` / `objc2-app-kit` for Windows & macOS.

- [ ] **Step 2: Implement `theme.rs` with verbatim tokens from `extension/stylesheet.css`**

Define `Palette::dark()` and `Palette::light()` matching every hex and `rgba(...)` value from Spec Section 4 (`#e95420`, `#ff7849`, `rgba(35,36,42,0.96)`, `rgba(255,255,255,0.97)`, etc.), plus `iced` widget style closures for pill, card, header, icon button, active/inactive binder tab, add tab, close tab, scrollable, and `text_editor`.

- [ ] **Step 3: Implement `state.rs` + state-machine unit tests**

Implement `EdgeNoteApp` core state transitions and unit tests verifying:
- Click (`< 4 px` drag) expands card; drag (`>= 4 px`) enters `Dragging` and snaps edge/offset on release.
- `on_unfocused` collapses when `pinned == false`, stays `Expanded` when `pinned == true`.
- Tab add/switch/delete preserves independent per-note `UndoStack` and never leaves 0 tabs.
- `undo` / `redo` updates active note content and schedules save.
- `flush_now` persists dirty state atomically and clears `SaveIndicator::Saving` → `SaveIndicator::Saved`.

- [ ] **Step 4: Commit**

```bash
git add desktop/Cargo.toml desktop/app/Cargo.toml desktop/app/src/theme.rs desktop/app/src/state.rs
git commit -m "feat(desktop): add exact EdgeNote Dark/Light theme tokens and app state machine"
```

---

### Task 4: `edgenote-desktop` — UI Views (`ui/pill.rs`, `ui/card.rs`, `ui/settings.rs`) & `iced 0.14` App (`main.rs`)

**Files:**
- Create: `desktop/app/src/ui/mod.rs`
- Create: `desktop/app/src/ui/pill.rs`
- Create: `desktop/app/src/ui/card.rs`
- Create: `desktop/app/src/ui/settings.rs`
- Create: `desktop/app/src/platform/mod.rs`
- Create: `desktop/app/src/platform/fallback.rs`
- Create: `desktop/app/src/main.rs`

**Interfaces:**
- Consumes: `EdgeNoteApp`, `Message`, `Palette` from Task 3.
- Produces: Complete runnable `edgenote` binary with `iced::application` (`transparent: true`, `decorations: false`, `level: Level::AlwaysOnTop`), window resize/reposition commands on state transitions, debounced `400 ms` Tokio save timer, `Esc`/`Ctrl+T`/`Ctrl+W`/`Ctrl+1..9`/`Ctrl+Z`/`Ctrl+Shift+Z`/`Tab` keyboard handling, and `iced::clipboard::write` for Copy All.

- [ ] **Step 1: Implement `ui/pill.rs`**

Render the `14/22/26 × 64 px` rounded edge pill with `3 × 20/26 px` center handle bar, `4 × 4 px` `#e95420` has-content dot, hover/drag styling, and mouse-area press/move/release events aligned cleanly to the left or right edge of the `28 × 76 px` pill window.

- [ ] **Step 2: Implement `ui/card.rs`**

Render the expanded horizontal row combining:
- Protruding `34 px` outer **Side Tab Rail** (`padding-top: 14 px`, `5 px` spacing) with tabs `1..N`, active-tab `×` button (when `notes.len() > 1`), and `+` button (when `notes.len() < 12`) — placed on the left of the card when docked Right, and on the right of the card when docked Left.
- `16 px` rounded **Floating Card** containing:
  - `36 px` Header (6 px save dot, `EdgeNote` title, Pin / Copy All / Settings / Collapse buttons)
  - Smooth scrollable `text_editor` with configured `font_size`, slim `5 px` scrollbar, and dynamic height updates.

- [ ] **Step 3: Implement `ui/settings.rs`**

Render a compact inline Settings panel inside the card (zero extra windows) with toggles/steppers for Docked Edge (`Right`/`Left`), Card Width (`240–560 px`), Vertical Offset (`4–86%`), Max Auto-Height (`25–85%`), Font Size (`10–22 px`), Theme (`Auto`/`Dark`/`Light`), Launch at Login (`Off`/`On`), and Back button (`Esc`).

- [ ] **Step 4: Implement `platform/mod.rs`, `platform/fallback.rs`, and `main.rs`**

Wire `iced::application(boot, update, view)` with `window::Settings` (`decorations: false`, `transparent: true`, `level: window::Level::AlwaysOnTop`, `resizable: false`, `exit_on_close_request: false`), `subscription` for keyboard events + window focus/cursor events + `400 ms` debounce timer + periodic `5s` OS theme check (zero fast polling!), and synchronous flush on exit.

- [ ] **Step 5: Build, test, and run local Ubuntu verification (including real idle RSS measurement)**

Run:
```bash
cd desktop && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo build --release
```
Expected: Compiles cleanly with zero warnings, all unit tests PASS, release binary size & idle RSS measured honestly on Ubuntu.

- [ ] **Step 6: Commit**

```bash
git add desktop/app/
git commit -m "feat(desktop): implement EdgeNote Desktop UI views and iced 0.14 runtime"
```

---

### Task 5: Native Windows & macOS Integration (Icons, Win32 ToolWindow, macOS Accessory/Spaces, Tray, Global Hotkey, Autostart, Single-Instance)

**Files:**
- Create: `desktop/app/assets/icon.png`, `icon.ico`, `icon.icns`, `tray.png`
- Create: `desktop/app/build.rs`
- Create: `desktop/app/src/platform/windows.rs`
- Create: `desktop/app/src/platform/macos.rs`
- Create: `desktop/app/src/platform/tray.rs`
- Modify: `desktop/app/src/platform/mod.rs`
- Modify: `desktop/app/src/main.rs`

**Interfaces:**
- Produces in `platform`:
  - `apply_native_window_chrome(handle: raw_window_handle::WindowHandle<'_>)`:
    - Windows: sets `WS_EX_TOOLWINDOW` (and clears `WS_EX_APPWINDOW`) on `HWND` via `windows-sys` so EdgeNote stays out of Taskbar & Alt-Tab.
    - macOS: sets `NSApplicationActivationPolicyAccessory` on `NSApp` and `NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorStationary` on `NSWindow` via `objc2-app-kit`.
  - `primary_and_all_monitors() -> Vec<MonitorRect>`: queries real monitor work-areas on Windows (`EnumDisplayMonitors`) & macOS (`NSScreen.screens`).
  - `DesktopServices` (Windows & macOS): initializes `tray-icon` menu (*Toggle EdgeNote*, *Switch Left/Right Edge*, *Settings*, *Quit*), `global-hotkey` (`Ctrl+Alt+N` Win / `Cmd+Option+N` Mac), and `auto-launch` toggle.
  - Single-instance lock via `single-instance::SingleInstance::new("dev.deenqtt.edgenote")`.

- [ ] **Step 1: Generate crisp EdgeNote app icons (`.png`, `.ico`, `.icns`, monochrome `tray.png`)**

Generate cleanly from an EdgeNote SVG/PNG motif (`#e95420` accent pill/card icon) via Python PIL + struct so Windows `.exe` and macOS `.app`/`.dmg` have crisp native Retina/HiDPI icons.

- [ ] **Step 2: Implement `platform/windows.rs`, `platform/macos.rs`, `platform/tray.rs`, and `build.rs`**

Write minimal, well-commented `#[cfg(target_os = "windows")]` and `#[cfg(target_os = "macos")]` modules, `tray-icon` + `global-hotkey` event bridge into `iced` via `tokio::sync::mpsc` stream subscription (zero polling!), `auto-launch` sync when user toggles Launch at Login, and `winres`/icon embedding in `build.rs` on Windows.

- [ ] **Step 3: Verify Linux compilation, clippy, and unit tests still pass**

Run: `cd desktop && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`
Expected: PASS, 0 warnings.

- [ ] **Step 4: Commit**

```bash
git add desktop/app/
git commit -m "feat(desktop): add Windows/macOS native window chrome, tray, global hotkey, autostart, and icons"
```

---

### Task 6: Production CI/CD (Windows + macOS + GNOME Tests + SLSA), Packaging Scripts & Documentation

**Files:**
- Create: `desktop/packaging/windows/installer.nsi` (NSIS installer script for Windows `x64`)
- Create: `desktop/packaging/macos/Info.plist` (`LSUIElement=true`, `CFBundleIdentifier=dev.deenqtt.edgenote`, Retina `NSHighResolutionCapable=true`)
- Create: `.github/workflows/build.yml`
- Create: `SECURITY.md`
- Modify: `README.md`
- Modify: `CHANGELOG.md`

**Interfaces:**
- CI pipeline triggers on `push` (`main` & `v*` tags), `pull_request`, and `workflow_dispatch`.
- Jobs:
  1. `quality-and-security` (`ubuntu-24.04`): GNOME extension tests (`node --test tests/*.test.mjs`, `glib-compile-schemas --strict extension/schemas`) + Rust `cargo audit`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
  2. `build-windows` (`windows-latest`): `cargo test --workspace`, `cargo clippy`, `cargo build --release`, packages `EdgeNote_<ver>_x64-setup.exe` (NSIS) + `EdgeNote_<ver>_x64-portable.zip`, `SHA256SUMS-windows.txt`, **SLSA v1 attestation**.
  3. `build-macos` (`macos-latest`): `cargo test --workspace`, `cargo clippy`, builds `aarch64-apple-darwin` + `x86_64-apple-darwin`, `lipo` universal binary → `EdgeNote.app` (with `Info.plist` + `icon.icns`) → `hdiutil create` `EdgeNote_<ver>_universal.dmg`, `SHA256SUMS-macos.txt`, **SLSA v1 attestation**.
  4. `build-gnome` (`ubuntu-24.04`): `./scripts/package.sh` → `edgenote@deden.local.shell-extension.zip`, `SHA256SUMS-gnome.txt`, **SLSA v1 attestation**.
  5. `publish-release` (on `v*` tag push): merges all platform assets + unified `SHA256SUMS.txt` into GitHub Release.

- [ ] **Step 1: Create Windows NSIS script, macOS `Info.plist`, and `.github/workflows/build.yml`**

Ensure top-level `permissions: contents: read`, least-privilege job permissions (`id-token: write`, `attestations: write` on build jobs; `contents: write` only on tag `publish-release`), and zero `linuxdeploy` or junk files in release artifacts.

- [ ] **Step 2: Create `SECURITY.md` and update `README.md` & `CHANGELOG.md`**

Document:
- All 3 editions cleanly: GNOME Extension (Linux GNOME 46–48), Windows (`x64` installer + portable zip), macOS (Universal `.dmg`).
- Honest measured RAM/binary numbers + zero-network/zero-WebView security posture.
- Cryptographic verification (`sha256sum -c SHA256SUMS.txt` & `gh attestation verify`) + honest unsigned SmartScreen/Gatekeeper guidance.

- [ ] **Step 3: Run full local verification (GNOME tests + Rust tests + YAML check)**

Run:
```bash
node --test tests/history.test.mjs tests/layout.test.mjs tests/notes.test.mjs
glib-compile-schemas --strict extension/schemas
cd desktop && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
python3 -c "import yaml; yaml.safe_load(open('.github/workflows/build.yml')); print('YAML OK')"
```

- [ ] **Step 4: Commit, push to `origin/main`, and verify ALL CI jobs (GNOME + Rust Audit + Windows + macOS) turn 100% GREEN!**
