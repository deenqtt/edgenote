# EdgeNote Desktop (Windows & macOS) — Design Specification

**Date:** 2026-12-29  
**Repository:** `deenqtt/edgenote` (monorepo: `extension/` for GNOME Shell 46–48, `desktop/` for Windows & macOS)  
**Status:** Approved for Spec Review  
**License:** MIT (matching `edgenote` root license)

---

## 1. Goal & Scope

Bring **EdgeNote** — the minimalist, edge-docked floating multi-note scratchpad — to **Windows (`x64`)** and **macOS (Universal Apple Silicon + Intel)** with **1:1 visual and functional parity** to the GNOME Shell extension (`v1.1.1`), while staying genuinely optimal for **24/7 always-on background operation**:

- **Ultra-low 24/7 idle RAM:** Target `~10–25 MB` RSS in a single native OS process (zero Chromium/WebView2, zero GPU shader context, zero multi-process browser overhead).
- **Minimal security attack surface:** 100% offline, zero HTTP/network crates, zero JavaScript/DOM/XSS/IPC origin surface, zero `npm` runtime dependencies, atomic crash-safe local storage.
- **Identical EdgeNote visual identity:** Exact Dark & Light palette, rounded pill & card radii, `#e95420` accent, protruding outer binder tabs (`1..12`, `+`, `×`), header controls, and calm spacing matching `extension/stylesheet.css`.
- **Zero disruption to GNOME Linux:** `extension/` remains completely untouched and continues as the recommended zero-RAM native Wayland/X11 edition for GNOME 46–48.

### Non-Goals (YAGNI for v1)
- No cloud sync, accounts, telemetry, or network calls.
- No rich text / Markdown preview / embedded images / plugin system.
- No Linux desktop bundle (`.AppImage`/`.deb`) in GitHub Releases; GNOME Linux users stay on `extension/`. (The `desktop/` binary still compiles & runs on Linux locally for developer visual testing and empirical RAM measurement.)

---

## 2. Tech Stack & Rationale

| Layer | Choice | Why |
| --- | --- | --- |
| **Core logic (`edgenote-core`)** | Pure Rust (MIT/Apache-2.0) | Zero GUI deps; 100% unit-tested on Linux, Windows, and macOS; shared data model identical to `extension/lib/*.js`. |
| **GUI runtime (`edgenote-desktop`)** | **`iced 0.14`** with **`tiny-skia`** software renderer (MIT) | Single OS process, `~10–25 MB` idle RAM, `~0%` idle CPU, native `transparent: true` + `decorations: false` + `Level::AlwaysOnTop`, built-in multiline `text_editor`, identical cross-OS rendering verifiable locally on Ubuntu. |
| **System Tray / Menu Bar** | `tray-icon` | Native Windows notification area & macOS menu bar icon without Dock/Taskbar clutter. |
| **Global Hotkey** | `global-hotkey` | Native OS shortcut registration (`Ctrl+Alt+N` on Windows, `Cmd+Option+N` on macOS, customizable in Settings). |
| **OS Theme Detection** | `dark-light` | Real-time/startup sync with Windows AppsUseLightTheme & macOS Dark/Light appearance. |
| **Autostart (Opt-in)** | `auto-launch` | Standard Windows `HKCU\...\Run` registry key & macOS `~/Library/LaunchAgents` plist, disabled by default unless user toggles it on. |
| **Single-Instance Guard** | Local lockfile / platform named mutex (`single-instance`) | Prevents duplicate pills or `notes.json` race conditions if launched twice. |
| **Thin OS Window Glue** | `windows-sys` (Win32) / `objc2` + `objc2-app-kit` (macOS) | ~40 lines per OS on the raw window handle: `WS_EX_TOOLWINDOW` (hide from Windows Taskbar & Alt-Tab); macOS `ActivationPolicy::Accessory` (hide from Dock & `Cmd+Tab`) + `CanJoinAllSpaces | FullScreenAuxiliary` (float across Spaces & fullscreen). |

---

## 3. Monorepo & Module Architecture

```text
edgenote/
├── extension/                       # Unchanged GNOME Shell 46–48 Extension
├── desktop/
│   ├── Cargo.toml                   # Rust workspace (edition 2021, release: lto=true, opt-level="z", strip=true)
│   ├── .cargo/
│   │   └── audit.toml               # Documented RustSec audit policy (empty unless verified unreachable)
│   ├── crates/
│   │   └── edgenote-core/           # Pure Rust domain & storage crate (zero GUI deps)
│   │       ├── Cargo.toml
│   │       └── src/
│   │           ├── lib.rs
│   │           ├── notes.rs         # Multi-note state (version 2, MAX_NOTES=12, CRUD & normalization)
│   │           ├── history.rs       # Per-note bounded Undo/Redo stack (100 steps, cursor-safe)
│   │           ├── layout.rs        # Monitor hit-testing, pill rect, drag snap, expanded card clamping
│   │           ├── settings.rs      # AppSettings struct, validation/clamping, default shortcut per OS
│   │           └── storage.rs       # Atomic JSON read/write (temp -> fsync -> rename, 0600 Unix) + legacy note.txt migration
│   └── app/                         # EdgeNote Desktop GUI binary (`edgenote`)
│       ├── Cargo.toml
│       ├── build.rs                 # Windows icon/manifest resource embedding
│       ├── assets/                  # App icon (.ico, .icns, .png, tray monochrome PNG)
│       └── src/
│           ├── main.rs              # Single-instance guard, logging, iced application launch
│           ├── state.rs             # App state machine (Collapsed/Dragging/Expanded/Settings, debounce flush)
│           ├── theme.rs             # Exact Dark & Light design tokens matching extension/stylesheet.css
│           ├── ui/
│           │   ├── mod.rs
│           │   ├── pill.rs          # Collapsed draggable edge pill (14->22->26 px, handle bar, content dot)
│           │   ├── card.rs          # Expanded floating card + header + multiline scrollable editor + side binder tabs
│           │   └── settings.rs      # Compact inline Settings overlay (edge, width, maxHeight%, fontSize, autostart)
│           └── platform/
│               ├── mod.rs           # Cross-OS window & desktop integration trait/functions
│               ├── windows.rs       # WS_EX_TOOLWINDOW, DPI monitor rects, Win32 click/focus helpers
│               ├── macos.rs         # NSApplicationActivationPolicyAccessory, CanJoinAllSpaces | FullScreenAuxiliary
│               └── fallback.rs      # Linux local dev preview fallback (X11/Wayland testing)
└── .github/
    └── workflows/
        └── build.yml                # GNOME tests + Rust security/audit/clippy/tests + Windows (.exe/.msi) + macOS (.dmg) + SLSA
```

### Component Boundaries & Responsibility
- **`edgenote-core`** owns 100% of data integrity, schema normalization, Undo/Redo, geometry math, settings validation, and atomic disk persistence. It has zero dependency on `iced`, `winit`, Win32, or AppKit and runs its full unit test suite natively on Linux, Windows, and macOS.
- **`desktop/app/src/state.rs`** owns the interaction state machine (collapsed ↔ expanded, pill drag threshold `>= 4 px` vs click, active tab switching, 400 ms debounced save scheduling, synchronous flush on quit/tab close).
- **`desktop/app/src/ui/`** is pure presentation driven by `AppState` and `theme.rs` tokens — no filesystem or OS FFI calls inside UI views.
- **`desktop/app/src/platform/`** isolates every `unsafe` OS window call behind small, audited `#[cfg(target_os = "...")]` functions with clear invariants.

---

## 4. Exact Visual Parity Specification (Matching `extension/stylesheet.css`)

Desktop EdgeNote reproduces GNOME EdgeNote's visual system 1:1 — zero stylistic drift:

### Geometry & Layout Constants (from `extension/lib/layout.js` & `stylesheet.css`)
- **Collapsed Pill:** Idle width `14 px`, Hover width `22 px`, Dragging width `26 px`, Height `64 px`.
  - Right edge: `border-radius: 10px 0 0 10px` (borderless on right screen edge).
  - Left edge: `border-radius: 0 10px 10px 0` (borderless on left screen edge).
  - Dragging state: `border-radius: 11px`, `1.5 px` border `#e95420`.
  - Inner handle bar: `3 × 20 px` (`3 × 26 px` on hover, `border-radius: 2 px`).
  - Has-content dot: `4 × 4 px` circle `#e95420` (shown whenever any note has non-whitespace text).
- **Expanded Card + Protruding Side Tab Rail:**
  - Card width: `240–560 px` (default `320 px`), `border-radius: 16 px`.
  - Dynamic card height: starts at `max(140 px, railHeight)`, grows with text lines up to `maxHeightPercent` (`25%–85%`, default `60%`) of active monitor height, then smoothly scrolls internally with slim `5 px` rounded scrollbar.
  - Side Tab Rail (`34 px` wide) attached flush to the **inner side** of the card (left of card when docked right; right of card when docked left), `padding-top: 14 px`, `5 px` gap between tabs:
    - Each tab: `min-width: 32 px`, rounded outer corners (`10px 0 0 10px` on right edge; `0 10px 10px 0` on left edge), bold `11.5 px` index number (`1..12`), and active-tab `18 × 18 px` `×` close button (hidden when only 1 note remains).
    - `+` Add button below tabs (`32 × 28 px`, hidden at `MAX_NOTES = 12`).
- **Header (`36 px` height):**
  - Left: `6 × 6 px` save-status dot (Green saved / Amber `#f59e0b` while debounce pending) + `EdgeNote` (`12.5 px` semi-bold).
  - Right: `26 × 26 px` rounded (`7 px`) icon buttons with `3 px` gap — **Pin**, **Copy All**, **Settings**, **Collapse (`›` / `‹`)**.
- **Typography:** Native OS UI sans-serif (`Segoe UI` on Windows, `SF Pro Text` on macOS, `Ubuntu Sans` on Linux dev preview), default editor font size `13 px` (configurable `10–22 px`).

### Dark & Light Color Tokens (Exact Values from `extension/stylesheet.css`)

| Element | Dark Theme | Light Theme |
| --- | --- | --- |
| **Pill Surface (idle / hover)** | `rgba(35, 37, 44, 0.90)` / `rgba(50, 52, 61, 0.96)` | `rgba(248, 250, 252, 0.94)` / `rgba(255, 255, 255, 0.98)` |
| **Pill Border (idle / hover)** | `rgba(255, 255, 255, 0.16)` / `rgba(255, 255, 255, 0.24)` | `rgba(15, 23, 42, 0.14)` / `rgba(15, 23, 42, 0.22)` |
| **Pill Handle Bar (idle / hover)** | `rgba(255, 255, 255, 0.48)` / `#e95420` | `rgba(15, 23, 42, 0.34)` / `#e95420` |
| **Card Surface & Border** | `rgba(35, 36, 42, 0.96)` · `rgba(255, 255, 255, 0.14)` | `rgba(255, 255, 255, 0.97)` · `rgba(15, 23, 42, 0.12)` |
| **Header Surface & Divider** | `rgba(43, 45, 53, 0.90)` · `rgba(255, 255, 255, 0.08)` | `rgba(244, 246, 250, 0.94)` · `rgba(15, 23, 42, 0.08)` |
| **Title & Editor Text** | `#f3f4f6` | `#18181b` |
| **Icon Button (default / hover)** | `#9ca3af` / `#f3f4f6` on `rgba(255,255,255,0.10)` | `#64748b` / `#18181b` on `rgba(15,23,42,0.08)` |
| **Pinned Button Active** | `#ff7849` on `rgba(233, 84, 32, 0.24)` | `#e95420` on `rgba(233, 84, 32, 0.16)` |
| **Tab Surface (idle / active)** | `rgba(28, 30, 36, 0.86)` / `rgba(39, 41, 48, 0.98)` | `rgba(241, 245, 249, 0.90)` / `rgba(255, 255, 255, 0.99)` |
| **Tab Active Border & Label** | `rgba(233, 84, 32, 0.55)` · `#ff7849` | `rgba(233, 84, 32, 0.55)` · `#e95420` |
| **Tab Close Hover** | `#fca5a5` on `rgba(239, 68, 68, 0.24)` | `#dc2626` on `rgba(239, 68, 68, 0.16)` |
| **Save Dot (saved / saving)** | `#4ade80` / `#f59e0b` | `#16a34a` / `#f59e0b` |
| **Scrollbar Handle (idle / active)** | `rgba(148, 163, 184, 0.40)` / `rgba(233, 84, 32, 0.72)` | `rgba(148, 163, 184, 0.40)` / `rgba(233, 84, 32, 0.72)` |

---

## 5. Window Lifecycle, Interaction & Data Flow

### Window State Machine
1. **Collapsed (Default on Launch):**
   - Window resizes tightly to `26 × 72 px` (accommodating the `14→22 px` pill + subtle shadow margin) and positions flush against the active monitor's `left` or `right` edge at `topOffsetPercent` (`4%–86%`, clamped within `[topMargin=36, height - pillHeight - 24]`).
   - Because the window bounding box is only `26 × 72 px`, **99.9% of the screen is never covered** — zero click-through hacks needed.
2. **Dragging Collapsed Pill:**
   - Pointer press + movement `>= 4 px` enters `Dragging`.
   - Window follows the cursor smoothly across monitors; on release, `compute_snap_from_drag()` finds the containing/nearest monitor, snaps to `left` or `right` half, clamps `topOffsetPercent`, persists to `settings.json`, and returns cleanly to `Collapsed`.
   - Pointer press + release with movement `< 4 px` expands to `Expanded`.
3. **Expanded:**
   - Window resizes to `(cardWidth + tabRailWidth) × computedHeight` (`edgeMargin = 10 px` from screen edge) and requests keyboard focus straight into the multiline `text_editor`.
   - **Click outside (`WindowEvent::Unfocused`):** If `pinned == false`, flushes pending save and collapses smoothly back to the `26 × 72 px` pill. If `pinned == true`, stays visible and floating above all windows while releasing typing focus cleanly.
   - **Dynamic Height:** Recomputed on text edit and tab switch via `compute_expanded_height()` (growing up to `maxHeightPercent`, then scrolling internally).
4. **Settings Overlay:**
   - Toggled via the header `⚙` button or System Tray → *Settings*. Renders cleanly inside the floating card (same window, zero extra OS windows) allowing configuration of: Docked Edge (`Right` / `Left`), Card Width (`240–560 px`), Vertical Offset (`4–86%`), Max Auto-Height (`25–85%`), Font Size (`10–22 px`), Theme (`Auto` / `Dark` / `Light`), and Launch at Login (`Off` / `On`).

### Keyboard Shortcuts (Platform-Native Modifiers)
- Global Toggle: `Ctrl+Alt+N` (Windows) / `Cmd+Option+N` (macOS)
- New Note Tab: `Ctrl+T` / `Ctrl+N` (Win) · `Cmd+T` / `Cmd+N` (Mac)
- Switch Note Tab: `Ctrl+1..9` (Win) · `Cmd+1..9` (Mac)
- Delete Active Tab: `Ctrl+W` (Win) · `Cmd+W` (Mac)
- Undo / Redo (per-note 100-step stack): `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y` (Win) · `Cmd+Z` / `Cmd+Shift+Z` (Mac)
- Collapse (unpinned) or Close Settings: `Esc`
- Indent: `Tab` (inserts 2 spaces)

### Persistence & Schema Compatibility
- **Windows data dir:** `%APPDATA%\edgenote\` (`notes.json`, `settings.json`)
- **macOS data dir:** `~/Library/Application Support/edgenote/` (`notes.json`, `settings.json`, directory `0700`, files `0600`)
- **`notes.json` format (100% compatible with GNOME EdgeNote v1.1.1):**
  ```json
  {
    "version": 2,
    "activeId": "note-1",
    "notes": [
      { "id": "note-1", "content": "..." }
    ]
  }
  ```
- **Crash-safe writes:** Serialize JSON → write sibling `.notes.json.<uuid>.tmp` (`0600` on Unix) → `sync_all()` → atomic `rename()` over target. Debounced `400 ms` during typing; synchronously flushed on window collapse, tab deletion, and app quit.
- **Corrupt file recovery:** If `notes.json` is malformed JSON, back up the unreadable file as `notes.json.corrupt.<ts>` before initializing clean state so user text is never silently destroyed.

---

## 6. Security, 24/7 Reliability & Supply-Chain Guarantees

1. **Zero network & zero browser engine:** No HTTP client, no WebView2/WKWebView, no JavaScript engine, no remote assets/fonts.
2. **24/7 idle resource discipline:** Zero background polling loops (`0%` CPU at rest, OS sleep/App Nap friendly), `tiny-skia` software rendering avoids GPU context allocation/driver leaks over multi-week uptime.
3. **Graceful error handling:**
   - Global hotkey registration failure (conflict with another app) logs a non-fatal warning and keeps the pill + tray fully usable.
   - Disk save failure keeps in-memory edits intact, turns the header save dot red/amber with tooltip feedback, and retries on next edit/flush.
   - Corrupt `notes.json` is preserved to a `.corrupt` backup before resetting.
4. **Production CI & Distribution (`.github/workflows/build.yml`):**
   - Least-privilege `permissions: contents: read` at workflow level.
   - **Quality & Security Gate:** GNOME extension tests (`node --test`, `glib-compile-schemas --strict`) + Rust `cargo audit` (RustSec) + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace`.
   - **Windows (`windows-latest`, `x64`):** Builds release binary + packages NSIS installer (`EdgeNote_<ver>_x64-setup.exe`) and portable zip (`EdgeNote_<ver>_x64-portable.zip`), computes `SHA256SUMS`, signs **SLSA v1 Build Provenance** (`actions/attest-build-provenance@v2`).
   - **macOS (`macos-latest`, Universal `aarch64` + `x86_64`):** Builds fat binary (`lipo`) + `.app` bundle (`LSUIElement=true` in `Info.plist` for native menu-bar-only behavior) + `.dmg` (`EdgeNote_<ver>_universal.dmg`), computes `SHA256SUMS`, signs **SLSA v1 Build Provenance**.
   - **Honest unsigned disclosure:** README & `SECURITY.md` clearly document SmartScreen/Gatekeeper unsigned verification steps (`sha256sum` + `gh attestation verify`).

---

## 7. Verification Plan

1. **Pure Rust Core Tests (`edgenote-core`):**
   - Multi-note CRUD, `MAX_NOTES = 12` cap, duplicate-ID normalization, and JSON byte-level compatibility with `extension/lib/notes.js`.
   - Per-note 100-step Undo/Redo stack edge cases (branching after undo, identical consecutive pushes, capacity eviction).
   - Geometry tests matching `extension/tests/layout.test.mjs` (pill rect left/right, multi-monitor `find_monitor_index_at_point`, `compute_snap_from_drag`, `compute_expanded_height` clamping, `compute_min_card_height`).
   - Atomic storage tests (roundtrip, `0600` mode on Unix, legacy `note.txt` migration, corrupt JSON backup preservation without panic).
2. **Local Visual & RAM Verification (Ubuntu 24.04):**
   - Run `desktop/app` locally, verify collapsed pill, hover peek, drag left/right, expanded card + binder tabs (`1..12`), Dark/Light theme parity against `extension/stylesheet.css`, multiline scrolling, and measure actual idle RSS via `/proc/<pid>/smaps_rollup`.
3. **Cross-OS CI Verification:**
   - Green `cargo test`, `cargo clippy -D warnings`, `cargo audit`, and native packaging on both `windows-latest` and `macos-latest`, plus verified `gh attestation verify` on produced release installers.
