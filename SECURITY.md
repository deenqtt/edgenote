# Security Policy

## Supported Versions

| Edition / Version | Supported |
| --- | --- |
| EdgeNote `1.1.x` (GNOME Shell 46–48 Extension) | Yes |
| EdgeNote Desktop `1.2.x` (Windows `x64`, macOS Universal) | Yes |
| `< 1.1.0` | No (please upgrade to the latest release) |

---

## Security & Privacy Architecture

EdgeNote is designed from the ground up for **24/7 always-on background use** with the smallest possible attack surface:

- **100% Offline:** EdgeNote Desktop contains **zero HTTP/network crates**, zero telemetry, zero remote fonts or assets, and zero background update checkers. The GNOME Shell extension makes zero network requests.
- **Zero WebView / Zero JavaScript Runtime (Desktop):** EdgeNote Desktop is compiled as a single native Rust binary using `iced 0.14` with the `tiny-skia` software renderer. There is no embedded Chromium, WebView2, WKWebView, Node.js, or DOM/XSS/IPC origin surface.
- **Crash-Safe, Private Local Storage:**
  - Notes (`notes.json`) and settings (`settings.json`) are written atomically (`sibling temp file` → `sync_all()` → `rename()`).
  - On Unix/macOS, the data directory is created with mode `0700` and files are written with mode `0600` (owner-only read/write).
  - If `notes.json` is ever externally corrupted, EdgeNote preserves the unreadable file as `notes.json.corrupt.<timestamp>` before initializing a fresh note state so your data is never silently overwritten.
  - Note data locations:
    - **Ubuntu / GNOME Linux:** `~/.local/share/edgenote/notes.json`
    - **Windows:** `%APPDATA%\EdgeNote\edgenote\data\notes.json`
    - **macOS:** `~/Library/Application Support/io.github.deenqtt.EdgeNote.edgenote/notes.json`
- **No Unnecessary Privileges:**
  - The Windows NSIS installer runs at **user level** (`RequestExecutionLevel user`, installing into `%LOCALAPPDATA%\Programs\EdgeNote`) and never requests Administrator UAC elevation.
  - Launch-at-login autostart is strictly opt-in (off by default).
- **Continuous Supply-Chain Auditing:**
  - Every push and pull request runs `cargo audit` (RustSec advisory database), `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, GNOME unit tests, and strict GSettings schema validation.
  - Security-only Dependabot monitoring is enabled for Cargo (`/desktop`) and GitHub Actions (`/`).

---

## Verifying Release Artifacts

Every official GitHub Release is built directly from this repository in GitHub Actions and published with:

1. **Unified SHA-256 checksums (`SHA256SUMS.txt`)**
2. **SLSA v1 Build Provenance attestations** signed via GitHub's Sigstore/OIDC pipeline (`actions/attest-build-provenance`)

### 1. Verify SHA-256 Checksum

Download both your installer/archive and `SHA256SUMS.txt` from the [GitHub Releases](https://github.com/deenqtt/edgenote/releases/latest) page:

```bash
# Linux / Git Bash
sha256sum -c --ignore-missing SHA256SUMS.txt

# macOS
grep 'EdgeNote_.*_universal\.dmg' SHA256SUMS.txt | shasum -a 256 -c -
```

```powershell
# Windows PowerShell
Get-FileHash .\EdgeNote_<version>_x64-setup.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

### 2. Verify SLSA v1 Build Provenance (Recommended)

Using the [GitHub CLI (`gh`)](https://cli.github.com/):

```bash
# Windows installer or portable ZIP
gh attestation verify EdgeNote_<version>_x64-setup.exe --repo deenqtt/edgenote
gh attestation verify EdgeNote_<version>_x64-portable.zip --repo deenqtt/edgenote

# macOS Universal DMG
gh attestation verify EdgeNote_<version>_universal.dmg --repo deenqtt/edgenote

# GNOME Shell extension ZIP
gh attestation verify edgenote@deden.local.shell-extension.zip --repo deenqtt/edgenote
```

A valid verification confirms the exact artifact hash was produced from `deenqtt/edgenote` by `.github/workflows/build.yml` on GitHub-hosted runners without tampering.

---

## Unsigned Binary Notice (Windows SmartScreen & macOS Gatekeeper)

EdgeNote is a free, open-source MIT project and does **not** currently use paid commercial Windows Authenticode EV or Apple Developer ID / Notarization certificates. Because of this:

- **Windows SmartScreen** may show *"Windows protected your PC"* on first run. After verifying the file with `SHA256SUMS.txt` and `gh attestation verify`, click **More info** → **Run anyway**.
- **macOS Gatekeeper** may show *"EdgeNote cannot be opened because the developer cannot be verified"* (the universal app bundle is ad-hoc signed so it runs natively on Apple Silicon and Intel once approved). After verifying the `.dmg` with `SHA256SUMS.txt` and `gh attestation verify`:
  1. Drag `EdgeNote.app` into `/Applications`.
  2. Right-click (or Control-click) `EdgeNote.app` in `/Applications` → **Open**, or open **System Settings → Privacy & Security** → **Open Anyway**.
  3. Alternatively, from Terminal: `xattr -dr com.apple.quarantine /Applications/EdgeNote.app`.

If you prefer not to run prebuilt unsigned binaries, you can build EdgeNote Desktop directly from source with `cd desktop && cargo build --release`.

---

## Reporting a Vulnerability

Please **do not** open public GitHub issues for undisclosed security vulnerabilities.

Instead, report vulnerabilities privately via **GitHub Security Advisories**:

- https://github.com/deenqtt/edgenote/security/advisories/new

Please include:
- Affected edition (GNOME Shell extension, Windows, or macOS) and version
- Clear steps to reproduce or proof of concept
- Potential security impact

We aim to acknowledge reports within **72 hours** and provide a coordinated remediation timeline once confirmed.
