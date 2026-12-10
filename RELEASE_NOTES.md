# kTap 1.1.1

**kTap `1.1.1`** is a maintenance and polish release bringing **global hotkey chord disambiguation**, **Simple & Studio UI refinements**, **HiDPI icon crispness**, and **dialog & state reliability fixes** across Windows, macOS, and Linux.

## What's New

### Bug Fixes & Reliability
- **Global Hotkey Chord Disambiguation**: Multi-key chords (e.g., `Ctrl+F6` for a preset quick-switch) now cleanly suppress shorter bindings sharing the same primary key (`F6`) and prevent spurious triggers when releasing modifiers, while keeping **Panic Stop** (`F12`) unconditional.
- **Step Selection & State Sync**: Step selection now clamps safely on sequence edits, resets cleanly on profile load or preset switch, and follows reordered steps on **Flip**. Switching, clearing, or loading profiles clears pending countdowns and resets active hotkey polling, and **Apply Loop & Hotkey Settings** persists and confirms only when validation succeeds.
- **Step Editor (`MouseMove` & Key Capture)**: Switching `MouseMove` to **Relative** cancels/hides absolute `Pick XY` capture, relabels fields to `Offset dX / dY:`, and shows a coordinate hint; picking preset keys or toggling **Bind Key** clears stale capture/error state, and validation errors wrap cleanly inside the modal.
- **Software Updater Error Hygiene**: Failed update checks (`CheckErr`) now clear stale release notes and progress state and display wrapped error details in a styled banner.

### UI Polish & HiDPI Improvements
- **Simple Mode**: Full-width cards across both columns, full-width repeat interval slider with mint-emerald trailing fill, a new **Active Sequence Preview** card with an **Open in Studio ->** shortcut, and context-aware bottom status bar hints.
- **Studio Mode**: Monospace hotkey pills in the **Hotkeys** hero card, stronger `1.5px` active-step card border and muted-danger delete action, full-width Inspector cards, cleaner `SHA-256` / **Copy** spacing, Console empty-state notice, and wrapped toast banners.
- **Dialogs, Mini-HUD & HiDPI Icons**: Streamlined Step Editor action pill header, tightened Setup Installer window (`560x412`), state-colored Mini-HUD left accent stripe/border and `DRY` width allowance, `128x128` HiDPI icon textures, and Windows `GetSystemMetrics` icon sizing.

## Downloads & Integrity Verification

Every release binary is compiled on GitHub Actions (`windows-latest`, `macos-latest`, `ubuntu-latest`) alongside individual `.sha256.txt` manifests and a combined `SHA256SUMS.txt`:

- **Windows Setup Installer (`x64`)**: `kTap-Setup-Windows-x64.exe`
- **Windows Portable (`x64`)**: `kTap-Windows-x64.exe`
- **macOS (`arm64`)**: `kTap-macOS-arm64`
- **Linux (`x86_64`)**: `kTap-Linux-x64`
- **Combined SHA-256 Manifest**: `SHA256SUMS.txt`
