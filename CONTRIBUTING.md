# Contributing to EdgeNote

Contributions, bug reports, and UI/animation refinements are welcome!

## Prerequisites
- Ubuntu 24.04+ (or any distro running **GNOME Shell 46–48**)
- `glib-compile-schemas`, `gjs`, `zip`
- Node.js 20+ (only for running unit tests via `node --test`)

## Local Development Workflow
1. Clone and run tests:
   ```bash
   git clone https://github.com/deenqtt/edgenote.git
   cd edgenote
   node --test tests/history.test.mjs tests/layout.test.mjs
   gjs -m tests/storage.gjs.mjs
   ```
2. Install your local build:
   ```bash
   ./scripts/install.sh
   ```
3. Preview safely in a nested GNOME Shell without logging out:
   ```bash
   dbus-run-session -- gnome-shell --nested --wayland
   ```
4. Inspect GNOME Shell logs if debugging:
   ```bash
   journalctl -f -o cat /usr/bin/gnome-shell
   ```

## Guidelines
- Keep pure logic in `extension/lib/` (zero GI imports in `history.js` and `layout.js`) so it stays fast to unit-test.
- Every signal, timeout, modal grab, and chrome actor created in `enable()` **must** be torn down in `disable()`.
- Run all unit tests + `glib-compile-schemas --strict extension/schemas` before opening a Pull Request.
