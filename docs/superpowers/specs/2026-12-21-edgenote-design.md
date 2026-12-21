# EdgeNote — Floating Edge Scratchpad Design Spec

**Date:** 2026-12-21  
**Target Platform:** Ubuntu 24.04 LTS — GNOME Shell 46+ (Wayland & X11)  
**Visual Design:** [edgenote-design.figcraft](file:///home/deden/Documents/ArtCraft/Agents/FigCraft/edgenote-design.figcraft)  
**Extension UUID:** `edgenote@deden.local`

## 1. Purpose & Scope
A single-note, ultra-lightweight native GNOME desktop scratchpad that docks unobtrusively to the right edge of the primary monitor as a thin vertical pill (`12 × 64 px`) and smoothly morphs into a floating rounded card (`320 px` wide) whose height automatically adapts to its text content.

**In scope (v1.0):**
- Single plain-text scratchpad with debounced atomic auto-save (`~/.local/share/edgenote/note.txt`).
- Right-edge collapsed pill with hover peek (`12 px → 20 px`) and has-content accent dot.
- Smooth Clutter Spring Morph transition (`260 ms` expand / `200 ms` collapse).
- Dynamic auto-height (`min 140 px` up to `max 60%` of monitor height) with seamless internal `St.ScrollView`.
- Click pill / global shortcut (`Super+Alt+N`, configurable) to toggle; click outside / `Esc` / collapse button to close.
- Pin toggle: keeps the floating card visible above all windows across workspaces while letting the user interact with apps underneath; clicking the card re-acquires edit focus.
- Real-time GNOME system Light/Dark theme synchronization (`org.gnome.desktop.interface color-scheme`).
- Copy-all button, Undo/Redo (`Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y`), and Adwaita Preferences UI.
- One-command local install script and shareable `.shell-extension.zip` bundler.

**Out of scope (v1.0):** Multi-tab notes, Markdown rendering, cloud sync, non-GNOME compositors.

## 2. Architecture & Module Boundaries

| File | Responsibility | Dependencies |
| --- | --- | --- |
| `extension/lib/history.js` | Pure `UndoStack` (100-entry snapshot history, undo/redo) | None (pure ESM) |
| `extension/lib/layout.js` | Pure geometry & clamping math (`computeExpandedHeight`, `computePillRect`, `computeCardRect`, `isDarkColorScheme`) | None (pure ESM) |
| `extension/lib/storage.js` | Atomic file read/write (`~/.local/share/edgenote/note.txt`) with 400ms debounce and synchronous flush on teardown | `gi://Gio`, `gi://GLib` |
| `extension/ui/edgeNoteOverlay.js` | Native `St`/`Clutter` pill + card actor, animations, `Main.pushModal` focus/outside-click handling, `Clutter.Text` editing + keybindings | `gi://St`, `gi://Clutter`, `gi://Pango`, `Main`, `layout.js`, `history.js` |
| `extension/extension.js` | GNOME Shell 46 `Extension` lifecycle (`enable`/`disable`), GSettings binding, global keybinding, system theme watcher | `Extension`, `Main`, `edgeNoteOverlay.js`, `storage.js` |
| `extension/prefs.js` | Libadwaita (`Adw`) preferences window (shortcut, width, vertical offset %, max height %, font size, hide-in-fullscreen) | `ExtensionPreferences`, `Adw`, `Gtk`, `Gio` |
| `extension/stylesheet.css` | Dark (`.edgenote-dark`) and Light (`.edgenote-light`) surface, header, button, and scrollbar styles | GNOME St CSS |

## 3. Interaction & Data Flow
1. **Startup (`enable()`):** Reads saved note via `NoteStorage.load()`, mounts `EdgeNoteOverlay` onto `Main.layoutManager.addChrome(..., { affectsInputRegion: true, trackFullscreen })`, registers global keybinding (`toggle-edgenote`), and listens to `org.gnome.desktop.interface::changed::color-scheme` plus `monitors-changed`.
2. **Expand:** Clicking the edge pill or pressing `Super+Alt+N` computes target height via `computeExpandedHeight()`, runs a `260 ms` `EASE_OUT_CUBIC` morph animation from pill rect to card rect, calls `Main.pushModal()` to focus `Clutter.Text`, and fades in the editor body.
3. **Editing & Auto-Save:** Every `text-changed` signal pushes onto `UndoStack`, recomputes card height smoothly (animated `120 ms` height adjustment when un-scrolled), updates the collapsed pill's content dot, turns the header save dot amber, and schedules a `400 ms` debounced atomic write (`GLib.file_set_contents` / `Gio.File.replace_contents`) turning the dot back to green on completion.
4. **Collapse vs. Pin:**
   - **Unpinned:** Clicking outside the card, pressing `Esc`, clicking `›`, or pressing `Super+Alt+N` pops the modal grab and morphs back (`200 ms` `EASE_IN_OUT_QUAD`) to the `12 × 64 px` edge pill.
   - **Pinned:** Clicking outside or pressing `Esc` pops the modal grab (releasing keyboard/pointer focus to the underlying app) while leaving the floating card visible on top; clicking inside the card re-enters modal edit focus; clicking `›` or pressing `Super+Alt+N` collapses normally.
5. **Teardown (`disable()`):** Immediately flushes any pending debounced save synchronously, pops modal if held, cancels timers, disconnects all signals, removes keybinding and chrome actor, and nulls references.

## 4. Verification Plan
- **Unit tests (`node --test`):** Exhaustive tests for `history.js` and `layout.js`.
- **GJS runtime test (`gjs -m`):** Verifies `storage.js` atomic read/write/debounce/flush against a temp directory using real `Gio`/`GLib`, and verifies ESM syntax of all extension files.
- **Schema compilation:** `glib-compile-schemas extension/schemas` exits `0` with zero warnings.
- **Nested GNOME Shell smoke test:** Launches `dbus-run-session gnome-shell --nested --wayland` (or headless check) to verify extension loads cleanly in GNOME 46 without JS exceptions.
