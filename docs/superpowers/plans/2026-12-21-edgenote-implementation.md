# EdgeNote Implementation Plan

**Goal:** Build and install a native GNOME Shell 46 floating edge scratchpad extension (`edgenote@deden.local`) matching the approved FigCraft design.

**Architecture:** Pure ESM logic modules (`lib/history.js`, `lib/layout.js`) separated from Gio storage (`lib/storage.js`) and GNOME Shell UI (`ui/edgeNoteOverlay.js`, `extension.js`, `prefs.js`, `stylesheet.css`), packaged with install and `.zip` distribution scripts.

**Tech Stack:** GJS 1.80 (ES Modules), GNOME Shell 46 (`St`, `Clutter`, `Meta`, `Shell`, `Main`), Libadwaita (`Adw`), GSettings (`glib-compile-schemas`), Node test runner (`node --test`).

## Global Constraints
- Target GNOME Shell 46+ (Ubuntu 24.04 Wayland & X11), zero external runtime dependencies.
- Default shortcut `<Super><Alt>n` (avoids `<Super>n` conflict with GNOME `focus-active-notification`).
- Strict GNOME extension lifecycle hygiene: zero leaked signals, timers, modal grabs, or actors after `disable()`.
- Atomic note persistence to `~/.local/share/edgenote/note.txt` with 400ms debounce and flush on disable.

---

### Task 1: Pure Core Logic (`lib/history.js`, `lib/layout.js`) with TDD
- Write failing tests in `tests/history.test.mjs` and `tests/layout.test.mjs`.
- Implement `UndoStack` and geometry/theme helper functions.
- Verify all unit tests pass via `node --test`.

### Task 2: Atomic Gio Storage (`lib/storage.js`) with GJS Test
- Write GJS test in `tests/storage.gjs.mjs` exercising load-missing, atomic save, debounced save, and immediate flush.
- Implement `NoteStorage` using `Gio` + `GLib`.
- Verify via `gjs -m tests/storage.gjs.mjs`.

### Task 3: Extension Metadata, GSettings Schema & Stylesheet
- Create `extension/metadata.json`, `extension/schemas/org.gnome.shell.extensions.edgenote.gschema.xml`, and `extension/stylesheet.css` (Dark & Light tokens matching FigCraft).
- Compile schema with `glib-compile-schemas`.

### Task 4: Floating Overlay UI (`ui/edgeNoteOverlay.js`), Entrypoint (`extension.js`), and Preferences (`prefs.js`)
- Implement collapsed pill + hover peek + Spring Morph expand/collapse animation + auto-height `Clutter.Text` editor + Copy/Pin/Collapse actions + modal/pinned focus model.
- Wire `extension.js` with system theme sync, monitor geometry updates, global keybinding, and spotless teardown.
- Implement `prefs.js` using Libadwaita (`Adw.PreferencesPage` / `Adw.ActionRow` / `Adw.SpinRow` / `Adw.SwitchRow`).

### Task 5: Install & Shareable Zip Scripts + README
- Create `scripts/install.sh` (compiles schema, installs to `~/.local/share/gnome-shell/extensions/edgenote@deden.local`, enables extension) and `scripts/package.sh` (builds shareable `.shell-extension.zip`).
- Write clear `README.md`.

### Task 6: Full Verification & Local Installation
- Run `node --test`, `gjs -m` tests, schema compilation, package build, and install locally.
- Commit cleanly to git.
