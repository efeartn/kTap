<div align="center">

<img src="assets/icon.png" alt="kTap Logo" width="104" height="104" />

# kTap

**Fast, clean keyboard & mouse macro recorder, key repeater, and sequence studio.**  
A free, open-source, zero-bloat alternative to TinyTask and sketchy auto-clickers — built natively in Rust for **Windows, macOS, and Linux (X11 & Wayland)**.

[![Website](https://img.shields.io/badge/Website-efeartn.github.io%2FkTap-2EE59D)](https://efeartn.github.io/kTap/)
[![CI & Release Compiler](https://github.com/efeartn/kTap/actions/workflows/ci.yml/badge.svg)](https://github.com/efeartn/kTap/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/efeartn/kTap?color=2EE59D&label=Release)](https://github.com/efeartn/kTap/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/efeartn/kTap/total?color=2EE59D&label=Downloads)](https://github.com/efeartn/kTap/releases)
[![Platform: Windows | macOS | Linux](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-0EA5E9)](https://github.com/efeartn/kTap/releases/latest)
[![Built With: Pure Native Rust](https://img.shields.io/badge/Rust-Pure%20Native%20eframe%2Fegui-F97316)](Cargo.toml)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-8B5CF6.svg)](LICENSE)

[**Open Website ↗**](https://efeartn.github.io/kTap/) • [**Download**](#download) • [**Features**](#built-for-everyday-automation) • [**Screenshots**](#visual-tour) • [**Comparison**](#how-ktap-compares) • [**Sequence DSL**](#one-line-sequence-dsl) • [**Safe by Default**](#safe-by-default) • [**CLI & Source**](#cli-and-source) • [**Release Notes**](RELEASE_NOTES.md)

</div>

---

<div align="center">
  <img src="docs/screenshots/studio_mode.png" alt="kTap Studio Mode Desktop Interface" width="100%" />
  <br />
  <sub><b>kTap Studio Mode</b> — Visual macro timeline, one-line Sequence DSL bar, live input recorder, Active-Window Target Lock, and floating Mini-HUD in a fast native Rust desktop app.</sub>
</div>

---

## Built for Everyday Automation

Most macro tools force a bad trade-off: sketchy closed-source auto-clickers with zero editing, heavy peripheral suites, or hand-written scripts. kTap gives you both simplicity and real control in one compact app:

- **Simple Mode & Studio Mode** — Start repeating any key or combo in seconds with `25ms–500ms` speed presets and optional timing variance (10%, capped at ±15 ms), or switch to Studio Mode for a full multi-step timeline, filters, and batch editing.
- **Record Live Input, Then Edit Freely (`F7`)** — Capture physical keyboard and mouse actions into clean, editable step cards (with automatic tap coalescing), or type one-line automation chains directly in the DSL bar.
- **Type Text Action (`Type "..."`)** — Automate form filling, QA inputs, and chat commands with per-character delay control, full Unicode on Windows/macOS, and US-layout keystrokes on Linux.
- **Auto-Pause on Alt-Tab (`Target Lock`) & Preset Hotkeys** — Pick any target window in 3 seconds so macros automatically pause and release keys if you switch apps, and bind global hotkeys to switch presets on the fly.
- **Instant Panic Stop (`F12`) — No Stuck Keys** — Stop any running macro immediately (even mid-wait); `EmergencyInputSanitizer` releases every held modifier and mouse button in reverse order so `Shift` or `Ctrl` never stays stuck down.
- **Tiny Native App, Zero Bloat** — Compiled directly to native machine code with Rust (`eframe` / `egui` + `glow`). No Electron or WebView overhead, no Python runtime, no ads, and no telemetry.
- **True Cross-Platform Native Input** — Native input injection and global hotkeys on Windows (`SendInput`), macOS (`CoreGraphics`), and Linux Wayland (`/dev/uinput` + `evdev`) / X11 (`libX11` + `libXtst`).

---

## Download

Every release is compiled with Cargo `--release --locked` on [GitHub Actions](https://github.com/efeartn/kTap/actions) and published with individual checksums plus [`SHA256SUMS.txt`](https://github.com/efeartn/kTap/releases/latest/download/SHA256SUMS.txt):

| Operating System | Variant | Standalone Binary | Checksum Manifest |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11** (`x64`) | **Setup Installer** (Shortcuts + Uninstaller) | [**`kTap-Setup-Windows-x64.exe`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-Setup-Windows-x64.exe) | [`kTap-Setup-Windows-x64.exe.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-Setup-Windows-x64.exe.sha256.txt) |
| **Windows 10 / 11** (`x64`) | **Portable Single-File** | [**`kTap-Windows-x64.exe`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-Windows-x64.exe) | [`kTap-Windows-x64.exe.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-Windows-x64.exe.sha256.txt) |
| **macOS** (`arm64`) | **Apple Silicon Standalone** | [**`kTap-macOS-arm64`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-macOS-arm64) | [`kTap-macOS-arm64.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-macOS-arm64.sha256.txt) |
| **Linux** (`x86_64`) | **Standalone ELF Binary** | [**`kTap-Linux-x64`**](https://github.com/efeartn/kTap/releases/latest/download/kTap-Linux-x64) | [`kTap-Linux-x64.sha256.txt`](https://github.com/efeartn/kTap/releases/latest/download/kTap-Linux-x64.sha256.txt) |

> [!NOTE]
> Because kTap releases are community-built and not yet Authenticode-signed, Windows SmartScreen may show an *"Unknown publisher"* prompt on first launch. You can verify the exact download hash against [`SHA256SUMS.txt`](https://github.com/efeartn/kTap/releases/latest/download/SHA256SUMS.txt) or build from source below.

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

<table>
  <tr>
    <td width="58%" valign="top">
      <img src="docs/screenshots/simple_mode.png" alt="kTap Simple Mode Key Repeater and Control Center" width="100%" />
    </td>
    <td width="42%" valign="top">
      <h3>Simple Mode for Everyday Repeats</h3>
      <ul>
        <li><b>Click-to-Bind Key Capture:</b> Click <b>Bind Key</b> to capture any key or modifier combo (e.g. <code>Ctrl+Shift+F</code> or <code>Cmd+C</code>), pick speed presets (<code>25ms–500ms</code>), or toggle timing variance (up to ±15 ms).</li>
        <li><b>Two Synchronized Workspaces:</b> Switch between <b>Simple</b> (key repeater + active sequence preview) and <b>Studio</b> (full timeline, loop inspector, recorder, and console) without losing state.</li>
        <li><b>Fast Keyboard Navigation:</b> Filter by <b>Keys</b>, <b>Waits</b>, or <b>Mouse</b>, press <code>/</code> to search, <code>Enter</code> to edit, and reorder or duplicate rows with <code>Del</code>, <code>Ctrl+D</code> / <code>⌘D</code>, <code>Space</code>, and <code>Alt+Up/Dn</code>.</li>
      </ul>
    </td>
  </tr>
</table>

### Floating Mini-HUD & Zero-Elevation Installer

<table>
  <tr>
    <td width="50%" valign="top" align="center">
      <br /><br />
      <img src="docs/screenshots/mini_hud.png" alt="kTap Always-on-Top Compact Floating Mini-HUD Pill" width="90%" />
      <br /><br />
      <p align="left">
        <b>Always-on-Top Floating Mini-HUD</b><br />
        Click <b>Mini HUD</b> to collapse kTap into a compact floating pill over games or desktop apps — showing live cycle progress, <code>WAITING</code> (target unfocused), <code>RECORDING</code>, and <code>DRY</code> badges alongside Start/Stop (<code>F6</code>), Panic (<code>F12</code>), and one-click <b>Expand</b>.
      </p>
    </td>
    <td width="50%" valign="top" align="center">
      <img src="docs/screenshots/setup_installer.png" alt="kTap Setup Installer Wizard" width="90%" />
      <p align="left">
        <b>Clean Per-User Setup &amp; Uninstaller</b><br />
        Installs without admin elevation (<code>%LOCALAPPDATA%\Programs\kTap</code> on Windows, <code>~/Applications/kTap</code> on macOS, <code>~/.local/share/kTap</code> on Linux) with a native <b>Browse...</b> folder picker, optional shortcuts, and an uninstaller that keeps your saved macros intact by default.
      </p>
    </td>
  </tr>
</table>

### Precision Step Inspector & In-App Updates

<table>
  <tr>
    <td width="50%" valign="top" align="center">
      <img src="docs/screenshots/step_inspector.png" alt="kTap Modal Action Step Editor" width="94%" />
      <p align="left">
        <b>Visual Step Inspector &amp; 3s Coordinate Picker</b><br />
        Double-click any step (or press <code>Enter</code>) to adjust key holds, waits with random jitter, mouse clicks/moves/scrolls, or nested <code>Repeat</code> blocks — complete with <b>Bind Key</b> capture and a 3-second countdown <b>Pick XY</b> cursor picker.
      </p>
    </td>
    <td width="50%" valign="top" align="center">
      <img src="docs/screenshots/updater_modal.png" alt="kTap SHA-256 Verified Software Update Sheet" width="94%" />
      <p align="left">
        <b>One-Click Verified Updates</b><br />
        Checks GitHub Releases on launch, previews release notes, verifies every download against <code>SHA256SUMS.txt</code> over HTTPS, and swaps binaries cleanly while preserving all your configs and presets.
      </p>
    </td>
  </tr>
</table>

---

## Playback speed

Use **Playback Speed** in Simple mode or **Studio → Loop** to adjust a macro from **0.25× to 4×**. The cycle estimate updates as you drag. For example, a 500 ms cycle takes about 250 ms at 2×. **Reset** returns to 1×.

- Speed scales waits, jitter, key and click holds, double-click gaps, and inter-cycle delays. The countdown and duration limit still use real time.
- Choose a speed before starting playback. Stop the macro or cancel its countdown to change speed or switch between live input and Dry Run.
- Speed applies to the current session. Opening a profile, switching presets, creating a new profile, or restarting kTap restores 1×. Saved step timings stay intact. **Wait ÷2** and **Wait ×2** edit the waits themselves.
- Timing is approximate. OS scheduling, random variance and the minimum cycle interval can affect actual playback.

[Try playback speed in your browser](https://efeartn.github.io/kTap/#dsl).

## How kTap Compares

| Feature | **kTap (`GPL-3.0`)** | **TinyTask** | **AutoHotkey** | **Paid / Vendor Suites** |
| :--- | :---: | :---: | :---: | :---: |
| **Free, Open Source & Ad-Free** | ✅ Yes (single native binary) | ❌ Closed binary | ✅ Yes | ❌ Paywalls / Bloat |
| **Simple Repeater + Visual Timeline** | ✅ Dual UI modes | ❌ Record-only blob | ❌ Scripts only | ⚠️ Often split tiers |
| **Record Live Input & Edit Steps** | ✅ Editable step cards | ❌ Cannot edit steps | ❌ Manual scripting | ⚠️ Varies |
| **One-Line Sequence DSL** | ✅ `Press E -> Wait 200ms -> Click` | ❌ No | ❌ Manual script | ❌ No |
| **Auto-Pause on Alt-Tab (`Target Lock`)** | ✅ 3s window pick + preset hotkeys | ❌ No | ⚠️ Manual `#IfWinActive` | ⚠️ Paid / limited |
| **Auto-Release Stuck Keys on Stop** | ✅ `EmergencyInputSanitizer` | ❌ Leaves keys stuck | ❌ Manual cleanup | ⚠️ Unreliable |
| **Humanized Timing Jitter (`±ms`)** | ✅ Built into Wait steps | ❌ Fixed delays | ⚠️ Manual `Random()` | ❌ Rare |
| **Safe Declarative Profiles & Verified Updates** | ✅ JSON + SHA-256 checks | ❌ Unverified blobs | ❌ Arbitrary scripts | ❌ Telemetry-heavy |
| **Cross-Platform (Windows, macOS, Linux)** | ✅ Native (incl. Wayland) | ⚠️ Windows only | ⚠️ Windows only | ⚠️ Mostly Windows |

---

## One-Line Sequence DSL

Type or paste readable macro chains straight into the **DSL** bar and press `Enter` (or click **Replace** / **+ Append**):

```text
# Key + randomized wait + mouse click
Press E -> Wait 200ms ±15ms -> Click

# Nested repeat inside the main macro loop
Repeat 3 { Press F -> Wait 120ms ±15ms } -> Click Right at (640, 480)

# Copy -> Alt+Tab -> Paste workflow
Press Ctrl+C -> Wait 80ms -> Press Alt+Tab -> Wait 150ms -> Press Ctrl+V
```

| Action | Sequence DSL Syntax Examples | Description |
| :--- | :--- | :--- |
| **Key Tap** | `Press E` • `Press Space` • `Press 1 (hold 40ms)` | Presses and releases a key with configurable hold time |
| **Modifier Combo** | `Press Ctrl+Shift+E` • `Press Alt+F` | Holds modifiers in order, taps primary key, releases in reverse |
| **Key Hold / Release** | `KeyDown Shift` • `KeyUp Shift` | Explicit key state transitions (auto-sanitized on stop) |
| **Type Text** | `Type "hello@example.com"` • `Type "hi" (delay 20ms)` | Types text strings (up to 500 chars) with configurable per-character delay |
| **Mouse Click** | `Click` • `Click Right` • `DoubleClick Left at (640, 480) (hold 40ms)` | Single, double, down, or up click at live cursor or fixed `(X, Y)` |
| **Mouse Move** | `Move (500, 500)` • `Move (+120, -40) rel` | Absolute screen coordinates or relative pixel delta |
| **Mouse Scroll** | `Scroll -3` • `Scroll +5` | Vertical (`+Up` / `-Down`) mouse wheel scrolling |
| **Wait + Jitter** | `Wait 200ms` • `Wait 150ms ±20ms` • `Wait 1.5s` | High-precision interruptible sleep with optional humanization jitter |
| **Nested Repeat** | `Repeat 3 { Press F -> Wait 120ms ±15ms } -> Click` | Repeats an inner sequence `N` times inside the main macro loop |

---

## Cross-Platform Native Support

kTap injects keyboard and mouse events, polls global hotkeys, and captures live input directly via OS-native APIs:

| Platform | Native Input & Hotkey Engine | Setup Notes |
| :--- | :--- | :--- |
| **Windows 10 / 11** | `Win32InputBackend` (`SendInput`, `GetAsyncKeyState`, `GetForegroundWindow`) | Works out of the box with `0x4B544150` (`"KTAP"`) self-filter signature and full Active-Window Target Lock support |
| **macOS (Apple Silicon / Intel)** | `MacOSInputBackend` (`CGEventPost`, `CGEventSourceKeyState`, `CGWindowListCopyWindowInfo`) | Grant **Accessibility** permission in *System Settings → Privacy & Security → Accessibility*; supports Active-Window Target Lock, `Cmd`/`Option` aliases, and `⌘` shortcuts |
| **Linux (`x86_64` / `arm64`) — Wayland & X11** | `LinuxWaylandUinputBackend` (`/dev/uinput` + cached `evdev`) + `LinuxX11InputBackend` (`libX11` + `libXtst`, `_NET_ACTIVE_WINDOW`) | Works on Wayland (GNOME, KDE, Sway, Hyprland) and X11. Run `ktap --wayland-setup` (or click **Copy Setup Cmd** in-app) to grant `/dev/uinput` access without running as root. Active-Window Target Lock is supported on X11 (Wayland intentionally isolates foreground window titles). |

---

## Safe by Default

You shouldn't have to trust a mystery `.exe` or risky script engine just to automate keystrokes:

- **Declarative Profiles Only (No `eval` / Arbitrary Code)** — Saved `.ktap.json` profiles are pure, schema-validated action lists, never executable scripts.
- **Built-In Pre-Run Safety Checks** — kTap flags common macro footguns before you run them: zero-wait infinite loops, unbalanced `KeyDown`/`MouseDown` holds, extreme click rates (`> 100 CPS`), or accidental system shortcuts (`Alt+F4`, `Win+R`).
- **Verified Updates & Crash-Safe Storage** — In-app updates require HTTPS and constant-time `SHA-256` verification against `SHA256SUMS.txt`. Configs and profiles use atomic writes with `.bak` recovery, preserve user data on uninstall, and automatically migrate legacy KeyForge setups.

<details>
<summary><b>View Security Inspector, Audit Rules (KT-SEC-001..005) &amp; Technical Details</b></summary>

<br />

<div align="center">
  <img src="docs/screenshots/security_audit.png" alt="kTap Security Inspector Tab and SHA-256 Digest" width="94%" />
  <br />
  <sub><b>Security Inspector Tab</b> — Displays the active profile's canonical <code>SHA-256</code> integrity digest (with one-click copy), complexity budget counters, and color-coded <code>KT-SEC-001..005</code> safety checks.</sub>
</div>

<br />

- **Schema & Path Validation ([`src/security/validator.rs`](src/security/validator.rs)):** Enforces strict allowlists, finite bounds, and rejects `NaN`/`Infinity`, path traversal, NTFS ADS (`:`), and Windows reserved device names (`CON`, `NUL`, `COM1`).
- **Canonical `SHA-256` Signing ([`src/security/integrity.rs`](src/security/integrity.rs)):** Signs profiles (`ktap-v1`, plus legacy `kfmacro-v1`) and verifies digests via `subtle::ConstantTimeEq`.
- **Complexity Budgets:** Caps `MAX_PROFILE_FILE_BYTES = 1 MiB`, `MAX_TOTAL_STEPS = 5,000`, `MAX_NESTING_DEPTH = 5`, `MAX_EXPANDED_OPS_PER_CYCLE = 100,000`, plus a `5ms` minimum inter-cycle flood governor.
- **Static Safety Rules ([`src/security/auditor.rs`](src/security/auditor.rs)):** See [`SECURITY.md`](SECURITY.md) for the full threat model.

| Rule Code | Severity | Check |
| :--- | :--- | :--- |
| **`KT-SEC-001`** | `WARNING` | Detects zero-wait infinite loops and confirms the `5ms` anti-flood governor is active |
| **`KT-SEC-002`** | `WARNING` | Detects unbalanced `KeyDown` / `MouseDown` actions without matching release steps |
| **`KT-SEC-003`** | `CRITICAL` | Flags system/shell shortcuts (`Win+R`, `Win+X`, `Alt+F4`), including split `KeyDown RWin -> Press R` sequences |
| **`KT-SEC-004`** | `WARNING` | Flags extreme mouse click rates (`> 100 CPS`) |
| **`KT-SEC-005`** | `INFO` | Alerts when a step injects a key also bound as a kTap control hotkey (`0x4B544150` self-filter active) |

</details>

---

## CLI and Source

### Run from Source (Rust Toolchain)

```bash
git clone https://github.com/efeartn/kTap.git
cd kTap

# Launch kTap Desktop GUI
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

# Preview a finite sequence at half speed without sending input
cargo run -- --expr "Ctrl+C -> Wait 250ms -> Ctrl+V" --speed 0.5 --dry-run

# Export the signed starter profile
cargo run -- --export-default my_combo.ktap.json

# Run the static safety audit on a saved profile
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

# Check website navigation and playground examples with Node.js
node --test tests/website.test.js
```

<details>
<summary><b>Configuration Paths &amp; Architecture Overview (for Contributors)</b></summary>

### Configuration Storage (Overridable via `KTAP_CONFIG_DIR`)

| Platform | Configuration Directory | Stored Files |
| :--- | :--- | :--- |
| **Windows** | `%APPDATA%\kTap` | `config.json`, `active_profile.ktap.json` (+ `.bak`), `presets/` |
| **macOS** | `~/Library/Application Support/kTap` | `config.json`, `active_profile.ktap.json` (+ `.bak`), `presets/` |
| **Linux / BSD** | `$XDG_CONFIG_HOME/kTap` (or `~/.config/kTap`) | `config.json`, `active_profile.ktap.json` (+ `.bak`), `presets/` |

- **Non-Destructive Upgrades & Uninstalls:** In-app updates execute staged hot-swap replacement (`$TargetExe.new` -> `.old` backup -> atomic promote), and uninstalling preserves your config/profiles unless `--purge-data` is passed. Legacy KeyForge `.kfmacro.json` profiles are automatically migrated/supported.

### Architecture & Repository Layout

```mermaid
flowchart LR
    UI["kTap Native Rust GUI<br/>(eframe / egui + glow)"] --> DSL["Sequence DSL<br/>(src/models/dsl.rs)"]
    UI --> SEC["Safety & Integrity<br/>(Validator + SHA-256 + Auditor)"]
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
├── docs/screenshots/             # kTap Desktop Interface & Dialog Screenshots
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
│   │   ├── auditor.rs            # Static Safety Analyzer (KT-SEC-001..005)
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

</details>

---

## Contributing & License

- **Issues & Bugs**: Report platform quirks, key-mapping gaps, or UI ideas via [GitHub Issues](https://github.com/efeartn/kTap/issues).
- **Pull Requests**: Keep changes focused, preserve existing safety invariants, and ensure `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets` pass.
- **License**: Distributed under the [**GNU General Public License v3.0**](LICENSE).
- **Security Policy**: See [**SECURITY.md**](SECURITY.md) for the full threat model and vulnerability disclosure guidelines.
