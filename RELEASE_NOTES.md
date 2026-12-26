# kTap 1.3.0

Type text directly inside your macros with **`Type "..."`**, enjoy reliable multi-event live OS recording, faster background hotkey polling, and shareable browser DSL links.

```sh
ktap --expr 'Type "Hello, kTap!" (delay 20ms) -> Press Enter' --dry-run
```

## New Features

- **`Type Text` action (`ActionType::TypeText`)**: Add a **+ Type** step in Studio Mode, configure text (up to 500 characters) and per-character delay (`0–5000 ms`) in the Step Inspector, or write `Type "text" (delay 20ms)` in the Sequence DSL bar.
  - Native UTF-16 Unicode injection on **Windows** (`KEYEVENTF_UNICODE`) and **macOS** (`CGEventKeyboardSetUnicodeString`), plus US-layout keystroke fallback on **Linux** (X11 & Wayland) and `DryRunBackend` simulation.
  - Existing profiles remain 100% compatible — `text` and `char_delay_ms` are omitted from non-`TypeText` JSON payloads to preserve SHA-256 parity.

## Fixes & Optimizations

- **Live OS Recorder bug fix**: Fixed `feed_key_static` / `feed_mouse_static` accidentally constructing a temporary `MacroRecorder` whose `Drop` stopped recording after the very first captured event. Also added left-side modifier VK matching (`0xA2`, `0xA0`, `0xA4`) in `matches_ignored_combo`.
- **No duplicate releases on Panic Abort**: `KeyPress` and `MouseClick` teardown now only releases keys/buttons that are still held after `panic_abort()`.
- **Lower idle CPU & syscall overhead**:
  - `GlobalHotkeyManager::poll_state_with` now uses a zero-allocation fast path when no hotkey bindings are pressed.
  - Target-window checks pre-lowercase the filter once per run without per-step string allocations and pause mid-`TypeText` if focus leaves the target window.
  - Linux Wayland `evdev` polling caches `CString` device paths across `EVDEV_SCAN_TTL`.

## Website (`efeartn.github.io/kTap`)

- Added **`Type "..."`** support and a **Type Text** template chip to the interactive DSL playground, plus a **Share Link** button that encodes `?dsl=...&speed=...#dsl`.
- Fixed mobile lightbox image overflow inside `<dialog id="viewer">` and Mini-HUD enlargement scaling.
- Hardened `docs/dsl.js` with quoted-string splitting, integer coordinate validation, `scroll` direction scoping, and complexity caps matching `validator.rs`.
- Made the Hero demo steps clickable and added `prefers-reduced-motion` support.
