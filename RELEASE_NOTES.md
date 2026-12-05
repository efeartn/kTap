# kTap 1.1.0

**kTap `1.1.0`** adds **Active-Window Target Lock**, **Per-Profile Global Quick-Switch Hotkeys**, live **3-second `Pick XY`** coordinate capture, trailing relative move DSL syntax, Mini-HUD status badges, and cross-platform reliability & UI polish across Windows, macOS, and Linux.

## What's New

### New Features
- **Active-Window Target Lock**: Scope any macro profile to a target application window title substring using native foreground window detection (**Windows** `GetForegroundWindow`, **macOS** `CGWindowListCopyWindowInfo`, **Linux X11** `_NET_ACTIVE_WINDOW` / `_NET_WM_NAME`). Includes a 3-second `Pick` window capture button (with self-capture guard), `Lock:` status badges in Studio & Simple mode, Mini-HUD `WAITING` indicator, and automatic `PausedTarget` pause + `EmergencyInputSanitizer` held-key/button release on focus loss while honoring Stop, Panic (`F12`), and `Duration` deadlines.
- **Per-Profile Global Quick-Switch Hotkeys**: Bind global hotkeys to switch saved presets from anywhere (`AppConfig::preset_hotkeys`) via Studio's **Loop** inspector, with key-combo normalization, duplicate/control-hotkey collision filtering, and global hotkey suppression during modal dialogs and key capture.
- **3-Second Live `Pick XY` Coordinate Capture**: Countdown coordinate picker inside the Step Inspector displays live cursor coordinates and supports clean `Escape` cancellation without closing the dialog.
- **Trailing Relative Move DSL**: Sequence DSL now accepts `Move (+120, -40) rel` alongside `Move rel (dx, dy)`.

### UI Polish & Bug Fixes
- **Accurate `Duration` Clamping**: `RepeatMode::Duration` now clamps active waits cleanly at the deadline so timed macros exit on schedule.
- **Enhanced Always-on-Top Mini-HUD**: Dynamically sizes to fit live `WAITING`, `RECORDING`, and `DRY` status badges alongside cycle telemetry, with a 400ms auto-dismiss race guard.
- **Studio & Dialog Workflow Improvements**: Press `Enter` to edit the selected step; contextual Hold Duration controls; auto-height modals; `nearest_existing_dir` fallback for Setup Installer **Browse...**; one-click `SHA-256` digest copy and color-coded `KT-SEC-001..005` cards in the Security Inspector; Console copy button; and explicit error handling when spawning background threads.
- **Cross-Platform CI & Tooling Fixes**: Switched macOS/Linux X11 active-window atom/key lookups to `c"..."` literals for zero Clippy warnings across Windows, macOS, and Linux.

### Security & Compatibility
- `target_window` is strictly validated (`<= 120` characters, zero control characters) and omitted from canonical JSON payloads when unset, keeping legacy `ktap-v1` and `kfmacro-v1` `SHA-256` integrity digests byte-identical.

## Downloads & Integrity Verification

Every release binary is compiled on GitHub Actions (`windows-latest`, `macos-latest`, `ubuntu-latest`) alongside individual `.sha256.txt` manifests and a combined `SHA256SUMS.txt`:

- **Windows Setup Installer (`x64`)**: `kTap-Setup-Windows-x64.exe`
- **Windows Portable (`x64`)**: `kTap-Windows-x64.exe`
- **macOS (`arm64`)**: `kTap-macOS-arm64`
- **Linux (`x86_64`)**: `kTap-Linux-x64`
- **Combined SHA-256 Manifest**: `SHA256SUMS.txt`
