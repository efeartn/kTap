# kTap 1.4.0

Fixes the Windows Installed Apps / Programs & Features version staying stuck on `1.0.0`, streamlines both Simple and Studio modes, and improves the `Type Text` editor.

## Fixes

- **Windows Installed Apps version sync**: In-app updates now refresh `install_manifest.json` and the Windows Uninstall registry entry (`DisplayVersion`, `EstimatedSize`, `InstallDate`, and `DisplayIcon`). Installed builds also self-heal stale registry/manifest versions (such as `1.0.0`) automatically on launch, while portable executables leave the registry untouched.
- **Multi-line `Type Text` paste on Windows**: Pasting text containing `\r\n` or `\r` line endings into the Step Inspector now normalizes cleanly to `\n` instead of failing control-character validation.
- **Accurate scaled interval display**: Simple Mode's Key Repeater header now shows the effective interval when Playback Speed is changed from `1.00×`.
- **Consistent preset & target-window state**: Switching presets from the Studio dropdown now persists immediately, clearing or locking a target window re-runs the security audit, and pressing `Esc` during target-window pick shows clear cancellation feedback.

## UI Polish & Cleanup

- **Streamlined Studio toolbar**: Removed the redundant `Wait ÷2`, `Wait ×2`, and `Flip` buttons in favor of non-destructive Playback Speed (`0.25×–4×`), giving the filter bar more room and preventing overflow at smaller window widths. Added a `Keys` tooltip noting it includes `Type Text` steps.
- **Decluttered Simple Mode & unified update setting**: Removed the duplicate full-width `Panic Stop` button (always visible in the top bar) and redundant bottom update link. Moved **Check for updates on startup** into the **Software Update** modal so both Simple and Studio modes share it.
- **Updated Studio templates**: Added a **`Type Text`** template chip matching the browser playground.
- **Multi-line `Type Text` editor**: Replaced the single-line input in the Step Inspector with a 3-row text editor and live `N / 500 chars` counter.
- **Cleaner labels**: Simplified the Software Update modal's SHA-256 summary (`SHA-256 verified`, with full digest on hover) and updated installer/dialog labels to remove outdated legacy branding.
