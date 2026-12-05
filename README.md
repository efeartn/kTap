<div align="center">

<img src="assets/icon.png" alt="kTap Logo" width="108" height="108" />

# kTap

**Minimalist Native Rust Keyboard & Macro Sequence Studio and Live Input Recorder.**  
Free, Open-Source (`GPL-3.0-or-later`), Cybersecurity-Hardened, Obsidian & Mint Emerald GUI, and Native for Windows, macOS & Linux — with Zero Python Runtime or WebView Bloat.

[![CI & Release Compiler](https://github.com/efeartn/kTap/actions/workflows/ci.yml/badge.svg)](https://github.com/efeartn/kTap/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/efeartn/kTap?color=2EE59D&label=Release)](https://github.com/efeartn/kTap/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/efeartn/kTap/total?color=2EE59D&label=Downloads)](https://github.com/efeartn/kTap/releases)
[![Platform: Windows | macOS | Linux](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-0EA5E9)](https://github.com/efeartn/kTap/releases/latest)
[![Built With: Pure Native Rust](https://img.shields.io/badge/Rust-Pure%20Native%20eframe%2Fegui-F97316)](Cargo.toml)
[![Security: SHA-256 Signed + Static Auditor](https://img.shields.io/badge/Security-SHA--256%20Verified%20%2B%20Static%20Auditor-10B981)](SECURITY.md)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-8B5CF6.svg)](LICENSE)

[**Download**](#download-standalone-executables) • [**Highlights**](#key-highlights) • [**Visual Tour**](#visual-tour) • [**Cross-Platform**](#cross-platform-support-windows--macos--linux) • [**Setup & Updater**](#setup-installer--auto-updater) • [**Sequence DSL**](#sequence-dsl-reference) • [**Cybersecurity**](#cybersecurity--safety-engineering) • [**CLI & Source**](#installation--quick-start) • [**Release Notes**](RELEASE_NOTES.md)

</div>

---

## Studio Workspace at a Glance

<div align="center">
  <img src="docs/screenshots/studio_mode.png" alt="kTap 1.0.0 Studio Mode Desktop Interface" width="100%" />
  <br />
  <sub><b>kTap 1.0.0 Studio Mode</b> — Minimalist Obsidian &amp; Mint Emerald workspace featuring the <b>4-Card Hero Control Strip</b> (Profile, Engine Telemetry, Hotkeys &amp; Dry-Run, Start Delay &amp; CTA), <b>All Steps / Keys / Waits / Mouse</b> filter pills with <code>/</code> quick search &amp; <code>Esc</code> / <code>×</code> clear, disabled-aware batch toolbar, one-line <b>DSL</b> editor, step cards with keyboard shortcuts (<code>Enter</code> / <code>Del</code> / <code>Ctrl+D</code> / <code>Space</code> / <code>Alt+Up/Dn</code>), and right-hand <b>Loop / Recorder / Security / Console</b> inspector with <b>Active-Window Target Lock</b> and <b>Preset Quick-Switch Hotkeys</b>.</sub>
</div>

---

## Key Highlights

- **Dual `Simple` & `Studio` Workspaces** — Switch seamlessly between a focused Key Repeater + Quick Sequence bar and a full timeline studio with 4-card telemetry, step filters, batch actions, and inspector tabs.
- **Active-Window Target Lock & Preset Quick-Switch Hotkeys** — Scope profiles to a target window title (3-second `Pick` capture, `Lock:` status badge, automatic pause + held-key release on focus loss) and bind global hotkeys to switch presets without opening kTap.
- **Live Input Recorder (`F7`) & Panic Kill-Switch (`F12`)** — Capture physical keyboard and mouse inputs into editable steps with automatic tap coalescing, self-injection filtering (`0x4B544150`), and `EmergencyInputSanitizer` cleanup so modifiers never stay stuck.
- **One-Line Sequence DSL** — Author or paste human-readable automation chains like `Press E -> Wait 200ms ±15ms -> Repeat 3 { Click } -> Press 1` directly in the UI or headless CLI.
- **Cross-Platform Native Engine** — Pure Rust FFI backends for Windows (`SendInput`), macOS (`CoreGraphics`), and Linux Wayland (`/dev/uinput` + `evdev`) / X11 (`libX11` + `libXtst`), compiled with zero Python runtime or WebView bloat.
- **Security-First Profiles & Static Auditor** — `eval`-free declarative `.ktap.json` profiles protected by constant-time `SHA-256` verification, anti-DoS complexity limits, and built-in `KT-SEC-001..005` safety checks.
- **Zero-Elevation Setup & Verified Auto-Updater** — Per-user installer/uninstaller that preserves user configs and macros, paired with HTTPS + `SHA-256` verified in-app updates.

---

## Download Standalone Executables

Every release is compiled with Cargo `--release --locked`, verified with `rustfmt`, `clippy -D warnings`, and cross-platform integration tests on [GitHub Actions](https://github.com/efeartn/kTap/actions), and published with individual checksums plus a combined [`SHA256SUMS.txt`](https://github.com/efeartn/kTap/releases/latest/download/SHA256SUMS.txt):

| Operating System | Variant | Standalone Binary | Checksum Manifest |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11** (`x64`) | **Setup Installer** (Shortcuts + Uninstaller) | [**`kTap-Setup-Windows-x64.exe`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-Setup-Windows-x64.exe) | [`kTap-Setup-Windows-x64.exe.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-Setup-Windows-x64.exe.sha256.txt) |
| **Windows 10 / 11** (`x64`) | **Portable Single-File** | [**`kTap-Windows-x64.exe`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-Windows-x64.exe) | [`kTap-Windows-x64.exe.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-Windows-x64.exe.sha256.txt) |
| **macOS** (`arm64`) | **Apple Silicon Standalone** | [**`kTap-macOS-arm64`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-macOS-arm64) | [`kTap-macOS-arm64.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-macOS-arm64.sha256.txt) |
| **Linux** (`x86_64`) | **Standalone ELF Binary** | [**`kTap-Linux-x64`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-Linux-x64) | [`kTap-Linux-x64.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-Linux-x64.sha256.txt) |

> [!NOTE]
> Because kTap releases are community-built and not yet Authenticode-signed, Windows SmartScreen may display an *"Unknown publisher"* prompt on first launch. You can verify the exact binary hash against [`SHA256SUMS.txt`](https://github.com/efeartn/kTap/releases/latest/download/SHA256SUMS.txt) or build directly from source with Cargo below.

<details>
<summary><b>Verify Binary Checksum Before Running (Optional)</b></summary>

```powershell
# Windows (PowerShell)
Get-FileHash .\kTap-Setup-Windows-x64.exe -Algorithm SHA256
Get-FileHash .\kTap-Windows-x64.exe -Algorithm SHA256
```

```bash
# macOS
shasum -a 256 kTap-macOS-arm64 && chmod +x kTap-macOS-arm64

# Linux
sha256sum -c kTap-Linux-x64.sha256.txt && chmod +x kTap-Linux-x64
```

</details>

---

## Visual Tour

### Dual Workspaces: `Simple` & `Studio`

kTap adapts cleanly from everyday key repeating to full multi-step macro engineering without forcing complex timelines onto simple tasks — styled in deep charcoal-obsidian (`#090C10` / `#0E1319`), hairline `1px` borders, and a restrained Mint Emerald primary CTA (`#2EE59D`).

<table>
  <tr>
    <td width="58%" valign="top">
      <img src="docs/screenshots/simple_mode.png" alt="kTap 1.0.0 Simple Mode Key Repeater and Control Center" width="100%" />
    </td>
    <td width="42%" valign="top">
      <h3>Everyday Keyboard Automation</h3>
      <ul>
        <li><b>Two Synchronized Modes:</b> Switch seamlessly between <b>Simple</b> (Key Repeater &amp; Quick Sequence) and <b>Studio</b> (4-card hero strip + timeline) with live bidirectional profile, timing, and repeat-mode sync, <code>Lock:</code> target-window status badges, and global preset quick-switch hotkeys.</li>
        <li><b>Click-to-Bind Key Capture &amp; Speed Presets:</b> Click <b>Bind Key</b> to capture any physical key or modifier combo (e.g. <code>Ctrl+Shift+F</code> or <code>Cmd+C</code>), pick highlighted speed presets (<code>25ms–500ms</code>), or toggle humanized timing variance (<code>±10%</code>).</li>
        <li><b>Fast Step Filtering &amp; Shortcuts:</b> Filter by <b>Keys</b>, <b>Waits</b>, or <b>Mouse</b>, press <code>/</code> to search (<code>Esc</code> or <code>×</code> to clear), press <code>Enter</code> (or double-click) to edit the selected step, and manage visible rows safely with <code>Del</code>, <code>Ctrl+D</code> / <code>⌘D</code>, <code>Space</code>, and <code>Alt+Up/Dn</code>.</li>
        <li><b>Native Rust Performance:</b> Compiled 100% in native Rust (<code>eframe</code> / <code>egui</code> + <code>glow</code>) with pre-compiled execution plans, cached metrics, zero Python or WebView bloat, and a compact standalone Windows x64 executable with embedded PE resources and native Win32 COM installation.</li>
      </ul>
    </td>
  </tr>
</table>

### Floating Mini-HUD & Setup Installer Wizard

<table>
  <tr>
    <td width="50%" valign="top" align="center">
      <br /><br />
      <img src="docs/screenshots/mini_hud.png" alt="kTap 1.0.0 Always-on-Top Compact Floating Mini-HUD Pill" width="90%" />
      <br /><br />
      <p align="left">
        <b>Compact Always-on-Top Mini-HUD</b><br />
        Click <b>Mini HUD</b> in the top bar to collapse kTap into a dynamically sized floating control pill above games or desktop apps on Windows, macOS, and Linux — showing live <code>WAITING</code> (target unfocused), <code>RECORDING</code>, and <code>DRY</code> indicators alongside cycle telemetry, Start/Stop (<code>F6</code>), Panic (<code>F12</code>), and one-click <b>Expand</b>.
      </p>
    </td>
    <td width="50%" valign="top" align="center">
      <img src="docs/screenshots/setup_installer.png" alt="kTap 1.0.0 Setup Installer Wizard" width="90%" />
      <p align="left">
        <b>Cross-Platform Setup Installer &amp; Uninstaller</b><br />
        Install per-user without admin elevation (<code>%LOCALAPPDATA%\Programs\kTap</code> on Windows, <code>~/Applications/kTap</code> on macOS, <code>~/.local/share/kTap</code> on Linux) with a native <b>Browse...</b> folder picker, Desktop/Start Menu shortcuts or <code>.desktop</code> launchers, and a config-preserving Uninstaller.
      </p>
    </td>
  </tr>
</table>

### Modal Step Inspector & Cryptographic In-App Updater

<table>
  <tr>
    <td width="50%" valign="top" align="center">
      <img src="docs/screenshots/step_inspector.png" alt="kTap 1.0.0 Modal Action Step Editor" width="94%" />
      <p align="left">
        <b>Precision Step Inspector</b><br />
        Double-click any step (or press <code>Enter</code> / click <code>Edit</code>) to configure key presses, waits with jitter, mouse clicks/moves/scrolls, or nested <code>Repeat</code> blocks, with direct <b>Bind Key</b> capture, contextual hold-duration controls, and a 3-second live countdown <b>Pick XY</b> coordinate capture.
      </p>
    </td>
    <td width="50%" valign="top" align="center">
      <img src="docs/screenshots/updater_modal.png" alt="kTap 1.0.0 SHA-256 Verified Software Update Sheet" width="94%" />
      <p align="left">
        <b>Startup Check &amp; SHA-256 Auto-Updater</b><br />
        Checks GitHub Releases over HTTPS on launch, displays release notes and SHA-256 status, verifies downloads against <code>SHA256SUMS.txt</code> with constant-time <code>subtle::ConstantTimeEq</code>, and applies non-destructive staged upgrades while preserving every config and macro.
      </p>
    </td>
  </tr>
</table>

### Built-In Static Security Audit & Integrity Verification

<div align="center">
  <img src="docs/screenshots/security_audit.png" alt="kTap 1.0.0 Security Inspector Tab and SHA-256 Digest" width="96%" />
  <br />
  <sub><b>Live Security Inspector Tab</b> — Displays the active profile's canonical <code>SHA-256</code> integrity digest (with one-click copy), complexity budget counters, and color-coded <code>KT-SEC-001..005</code> static safety checks.</sub>
</div>

---

## Cross-Platform Support (Windows · macOS · Linux)

kTap injects live keyboard and mouse events, polls global hotkeys, and captures live input natively on every desktop OS directly via Rust FFI (`windows-sys`, `CoreGraphics` / `ApplicationServices`, Linux `/dev/uinput` + `evdev`, and `libX11` / `libXtst`):

| Platform | Native Input & Hotkey Engine | Permissions & Notes |
| :--- | :--- | :--- |
| **Windows 10 / 11** | `Win32InputBackend` (`src/engine/platform_win32.rs`: `SendInput`, `GetAsyncKeyState`, `GetForegroundWindow`) | Works immediately out of the box with `0x4B544150` (`"KTAP"`) self-filter signature and full Active-Window Target Lock support |
| **macOS (Apple Silicon / Intel)** | `MacOSInputBackend` (`src/engine/platform_macos.rs`: `CGEventPost`, non-variadic scroll, `CGEventSourceKeyState`, `CGWindowListCopyWindowInfo`) | Grant **Accessibility** permission in *System Settings → Privacy & Security → Accessibility* for live injection & global hotkeys; supports Active-Window Target Lock, `Cmd` / `Option` aliases, and `⌘` shortcuts |
| **Linux (`x86_64` / `arm64`) — Wayland & X11** | `LinuxWaylandUinputBackend` (`src/engine/platform_linux_wayland.rs`: `/dev/uinput` + cached `evdev` polling) + `LinuxX11InputBackend` (`src/engine/platform_linux.rs`: `libX11` + `libXtst`, `_NET_ACTIVE_WINDOW`) | Native injection & global hotkeys on Wayland compositors (GNOME, KDE, Sway, Hyprland) via `/dev/uinput` with automatic `XWayland` / `X11` fallback. Run `ktap --wayland-setup` (or click **Copy Setup Cmd** in-app) to grant `/dev/uinput` access without running as root. Active-Window Target Lock is supported on X11 (Wayland compositors intentionally isolate foreground window titles). |

---

## Setup Installer & Auto-Updater

### Safe Setup & Uninstaller (Preserves User Data by Default)
- **Zero-Elevation Per-User Install**: Installs cleanly into `%LOCALAPPDATA%\Programs\kTap\kTap.exe` on Windows, `~/Applications/kTap/kTap` on macOS, or `~/.local/share/kTap/kTap` on Linux with a native folder picker (**Browse...**).
- **Native Shortcuts & Registration**: Creates optional Desktop shortcuts and Windows Start Menu / Uninstall registry entries or Linux `.desktop` Application Menu launchers, setting `0755` permissions on POSIX.
- **Uninstall Without Data Loss**: Removing kTap deletes binaries and shortcuts while keeping your config, custom presets, and active macro profile intact unless `--purge-data` is passed.
- **Silent CLI Support**: Supports headless `--install --silent` and `--uninstall --silent [--purge-data]`.

### Verified Auto-Updater & Atomic Config Storage
- **HTTPS + SHA-256 Enforcement**: Rejects insecure HTTP redirects, verifies downloads in constant time (`subtle::ConstantTimeEq`) against `SHA256SUMS.txt` / `.sha256.txt`, and executes non-destructive staged hot-swap replacement (`$TargetExe.new` -> `.old` backup -> atomic promote).
- **Crash-Safe Config & Presets**: Atomic temp-write with `.bak` recovery (overridable via `KTAP_CONFIG_DIR`). If you previously used KeyForge, kTap automatically migrates existing configs and continues verifying legacy `.kfmacro.json` files alongside `.ktap.json`.

| Platform | Configuration Directory | Stored Files |
| :--- | :--- | :--- |
| **Windows** | `%APPDATA%\kTap` | `config.json`, `active_profile.ktap.json` (+ `.bak`), `presets/` |
| **macOS** | `~/Library/Application Support/kTap` | `config.json`, `active_profile.ktap.json` (+ `.bak`), `presets/` |
| **Linux / BSD** | `$XDG_CONFIG_HOME/kTap` (or `~/.config/kTap`) | `config.json`, `active_profile.ktap.json` (+ `.bak`), `presets/` |

---

## Why kTap?

| Feature / Guarantee | **kTap (`GPL-3.0`)** | **TinyTask** | **AutoHotkey** | **Paid Macro Tools** |
| :--- | :---: | :---: | :---: | :---: |
| **100% Free, Native Rust & Open Source** | ✅ Yes (Compact single binary) | ❌ Closed binary | ✅ Yes | ❌ Paywalls / Bloat |
| **Simple Key Repeater + Visual Studio** | ✅ Dual UI Modes | ❌ Record-only blob | ❌ Scripts only | ⚠️ Often split tiers |
| **One-Line Sequence DSL Bar** | ✅ `Press E -> Wait 200ms -> Click` | ❌ No | ❌ Manual script | ❌ No |
| **Humanized Random Jitter (`±ms`)** | ✅ Built into Wait steps | ❌ Fixed delays | ⚠️ Manual `Random()` | ❌ Rare |
| **Active-Window Target Lock & Quick-Switch Hotkeys** | ✅ Auto-pause + focus guard | ❌ No | ⚠️ Manual `#IfWinActive` | ⚠️ Paid tiers |
| **Auto-Release Stuck Keys on Abort** | ✅ `EmergencyInputSanitizer` | ❌ Leaves Shift/Ctrl stuck | ❌ Manual cleanup | ⚠️ Unreliable |
| **SHA-256 Signed Profiles + Static Auditor** | ✅ Yes (`KT-SEC-001..005`) | ❌ Unverified binary blobs | ❌ Arbitrary execution | ❌ Closed format |
| **In-App Verified Updater + Config Sync** | ✅ HTTPS + SHA-256 | ❌ None | ⚠️ External installer | ⚠️ Telemetry-heavy |
| **Cross-Platform Native Binaries** | ✅ Windows, macOS & Linux | ⚠️ Windows only | ⚠️ Windows only | ⚠️ Windows only |

---

## Sequence DSL Reference

Type or paste human-readable macro recipes directly into the **DSL** bar and press `Enter` (or click **Replace** / **+ Append**):

| Action | Sequence DSL Syntax Examples | Description |
| :--- | :--- | :--- |
| **Key Tap** | `Press E` • `Press Space` • `Press 1 (hold 40ms)` | Presses and releases a key with configurable hold time |
| **Modifier Combo** | `Press Ctrl+Shift+E` • `Press Alt+F` | Holds modifiers in order, taps primary key, releases in reverse |
| **Key Hold / Release** | `KeyDown Shift` • `KeyUp Shift` | Explicit key state transitions (auto-sanitized on stop) |
| **Mouse Click** | `Click` • `Click Right` • `DoubleClick Left at (640, 480)` | Single, double, down, or up click at live cursor or fixed `(X, Y)` |
| **Mouse Move** | `Move (500, 500)` • `Move (+120, -40) rel` | Absolute screen coordinates or relative pixel delta |
| **Mouse Scroll** | `Scroll -3` • `Scroll +5` | Vertical (`+Up` / `-Down`) mouse wheel scrolling |
| **Wait + Jitter** | `Wait 200ms` • `Wait 150ms ±20ms` • `Wait 1.5s` | High-precision interruptible sleep with optional humanization jitter |
| **Nested Repeat** | `Repeat 3 { Press F -> Wait 120ms ±15ms } -> Click` | Repeats an inner sequence `N` times inside the main macro loop |

### Live Input Recorder (`F7`) & Hardware Panic Kill-Switch (`F12`)

- **Live Recorder (`F7`)**: Records live keyboard and mouse inputs into editable timeline cards, automatically coalesces `KeyDown + KeyUp` taps, and filters out kTap's own `0x4B544150` (`"KTAP"`) synthetic injection marker and active hotkeys.
- **Panic Kill-Switch (`F12`)**: Interrupts running macros immediately — even mid-`Wait` — and invokes **`EmergencyInputSanitizer`** to dispatch matching `KeyUp` / `MouseUp` events in reverse order so modifiers or mouse buttons never stay stuck down.

---

## Cybersecurity & Safety Engineering

kTap is built with defensive local and supply-chain safeguards documented in [`SECURITY.md`](SECURITY.md):

1. **Declarative JSON Profiles (Zero `eval` / `exec` / Arbitrary Scripts)**: `.ktap.json` profiles validate strictly against allowlists, bounds, and types in [`src/security/validator.rs`](src/security/validator.rs), rejecting `NaN`/`Infinity`, boolean-as-integer confusion, path traversal, NTFS ADS (`:`), and reserved device names (`CON`, `NUL`, `COM1`).
2. **Canonical `SHA-256` Signing**: Profiles embed an `integrity_sha256` digest computed via `sha2` (`ktap-v1`, plus legacy `kfmacro-v1` support) and verified using constant-time `subtle::ConstantTimeEq` in [`src/security/integrity.rs`](src/security/integrity.rs).
3. **Anti-DoS Complexity Budgets**: Caps `MAX_PROFILE_FILE_BYTES = 1 MiB`, `MAX_TOTAL_STEPS = 5,000`, `MAX_NESTING_DEPTH = 5`, `MAX_EXPANDED_OPS_PER_CYCLE = 100,000`, plus a `5ms` minimum inter-cycle flood governor.
4. **Built-In Static Security Auditor ([`src/security/auditor.rs`](src/security/auditor.rs))**:

| Rule Code | Severity | Security & Safety Check |
| :--- | :--- | :--- |
| **`KT-SEC-001`** | `WARNING` | Detects zero-wait infinite loops and confirms the `5ms` anti-flood governor is active |
| **`KT-SEC-002`** | `WARNING` | Detects unbalanced `KeyDown` / `MouseDown` actions without matching release steps |
| **`KT-SEC-003`** | `CRITICAL` | Flags suspicious shell/system shortcuts (`Win+R`, `Win+X`, `Alt+F4`), including split `KeyDown RWin -> Press R` sequences |
| **`KT-SEC-004`** | `WARNING` | Flags extreme mouse click rates (`> 100 CPS`) |
| **`KT-SEC-005`** | `INFO` | Alerts when a step injects a key also bound as a kTap control hotkey (`0x4B544150` self-filter active) |

---

## Architecture & Repository Layout

```mermaid
flowchart LR
    UI["kTap Native Rust GUI<br/>(eframe / egui + glow)"] --> DSL["Sequence DSL<br/>(src/models/dsl.rs)"]
    UI --> SEC["Security Layer<br/>(Validator + SHA-256 + Auditor)"]
    UI --> UPD["Auto-Updater + Config<br/>(src/updater.rs + src/config.rs)"]
    UI --> EXEC["MacroExecutor<br/>(Engine + Target-Window Guard)"]
    UI --> REC["MacroRecorder<br/>(src/engine/recorder.rs)"]
    HK["GlobalHotkeyManager<br/>(Run / Rec / Panic / Presets)"] --> EXEC
    HK --> UI
    HK --> REC
    EXEC --> SAN["EmergencyInputSanitizer<br/>(Auto-Release Ledger)"]
    SAN --> PLAT["Cross-Platform Backend Router<br/>(src/engine/platform.rs)"]
    PLAT --> WIN32["Win32 SendInput<br/>(Windows)"]
    PLAT --> MAC["CoreGraphics CGEvent<br/>(macOS)"]
    PLAT --> X11["X11 / Wayland uinput<br/>(Linux)"]
    SAN --> DRY["DryRunBackend<br/>(Offline Simulator)"]
```

```text
kTap/
├── .github/workflows/ci.yml      # Multi-OS Rust fmt, clippy, test & Release Pipeline
├── assets/                       # Embedded Icons & Windows UAC/DPI Manifest (icon.png, icon.ico, ktap.manifest)
├── docs/screenshots/             # kTap 1.0.0 Desktop Interface & Dialog Screenshots
├── examples/capture_screenshots.rs # Feature-gated screenshot generator (--features screenshots)
├── src/
│   ├── engine/
│   │   ├── backend.rs            # InputBackend Trait, Marker & DryRunBackend Simulator
│   │   ├── executor.rs           # Pre-Compiled MacroExecutor, Target-Window Focus Guard & Sanitizer
│   │   ├── hotkeys.rs            # Adaptive Cross-Platform Global Hotkey Polling Thread
│   │   ├── platform.rs           # Platform Backend Router (Win32 / macOS / Wayland / X11)
│   │   ├── platform_win32.rs     # Native Win32 SendInput, GetAsyncKeyState & GetForegroundWindow
│   │   ├── platform_macos.rs     # Native macOS CoreGraphics CGEvent, AX Trust & CGWindowListCopyWindowInfo
│   │   ├── platform_linux.rs     # Native Linux libX11 + libXtst Input, Query & _NET_ACTIVE_WINDOW Backend
│   │   ├── platform_linux_wayland.rs # Native Linux Wayland /dev/uinput & cached evdev Backend
│   │   └── recorder.rs           # Live Input Recorder with Tap Coalescing & Combo Filter
│   ├── models/
│   │   ├── action.rs             # MacroAction Struct, ActionType & Bounds Validation
│   │   ├── dsl.rs                # Sequence DSL Parser & Canonical Formatter
│   │   ├── keymap.rs             # Virtual-Key (VK), Scan-Code & Cross-OS Key Registry
│   │   └── profile.rs            # MacroProfile, RepeatMode & Built-In Starter Presets
│   ├── security/
│   │   ├── auditor.rs            # Static Security & Safety Analyzer (KT-SEC-001..005)
│   │   ├── integrity.rs          # Canonical SHA-256 Signing & Constant-Time Verification
│   │   └── validator.rs          # Allowlist Schema, Path & Complexity Budget Validator
│   ├── ui/
│   │   ├── app.rs                # Dual Simple/Studio Obsidian Desktop GUI & 4-Card Hero
│   │   ├── installer_window.rs   # Cross-Platform Setup & Uninstaller Wizard with Browse...
│   │   ├── mini_hud.rs           # Always-on-Top Floating Pill (WAITING / RECORDING / DRY states)
│   │   ├── step_dialog.rs        # Modal Step Inspector with Bind Key & 3s Pick XY Capture
│   │   ├── theme.rs              # Obsidian/Emerald Palette & Native Window Styling
│   │   └── update_dialog.rs      # SHA-256 Verified GitHub Releases Update Sheet
│   ├── config.rs                 # Crash-Safe Config, Preset Quick-Switch Hotkeys & Legacy Migration
│   ├── installer.rs              # Per-User Installer, Desktop Launchers & Registry Manager
│   ├── lib.rs                    # Library Crate Root & Version Metadata
│   ├── main.rs                   # Setup Wizard, CLI & Desktop GUI Entry Point
│   └── updater.rs                # SemVer Client, SHA-256 Verifier & Non-Destructive Hot-Swapper
├── tests/integration_tests.rs    # Full Rust Integration, SHA-256 Parity & CLI Suite
├── build.rs                      # Windows PE Icon, Manifest & VERSIONINFO Embedding (MSVC & GNU)
├── Cargo.toml                    # Dependencies & Size/Speed Optimized Release Profile
└── RELEASE_NOTES.md              # Latest Release Notes (Published to GitHub Releases)
```

---

## Installation & Quick Start

### Run from Source (Rust Toolchain)

```bash
git clone https://github.com/efeartn/kTap.git
cd kTap

# Launch kTap Desktop GUI (release optimized)
cargo run --release
```

### Command-Line Interface (CLI)

```bash
# Check installed version
cargo run -- --version

# Print the one-line Linux Wayland /dev/uinput setup command
cargo run -- --wayland-setup

# Simulate a Sequence DSL recipe in safe Dry-Run mode (no live OS inputs)
cargo run -- --expr "Press E -> Wait 200ms -> Click -> Press 1" --repeat 3 --dry-run

# Export the signed starter profile
cargo run -- --export-default my_combo.ktap.json

# Run the static security & safety audit on a saved profile
cargo run -- --profile my_combo.ktap.json --audit

# Execute a saved profile with live OS injection
cargo run -- --profile my_combo.ktap.json

# Launch Setup / Install / Uninstall workflows
cargo run -- --setup
cargo run -- --install --silent
cargo run -- --uninstall --silent
```

### Compile Standalone Binary & Run Tests

```bash
# Build single-file release executable under target/release/
cargo build --release --locked

# Run formatting, clippy (-D warnings), and full integration tests
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

---

## Contributing

Contributions, bug reports, and feature ideas are welcome!

- **Issues & Bugs**: Report platform quirks, key-mapping gaps, or UI issues via [GitHub Issues](https://github.com/efeartn/kTap/issues).
- **Pull Requests**: Keep changes focused, preserve existing safety/security invariants, and ensure `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets` pass before opening a PR.

---

## License & Security Policy

- **License**: Distributed under the [**GNU General Public License v3.0**](LICENSE).
- **Security Policy**: See [**SECURITY.md**](SECURITY.md) for architecture threat models, auto-updater verification details, and vulnerability disclosure guidelines.
