# kTap 1.2.0

Adjust playback from **0.25× to 4×** without rewriting your macro. Find **Playback Speed** in Simple mode or **Studio → Loop** and watch the cycle estimate change. Select **Reset** to return to 1×.

Speed applies to waits, timing variance, holds, double-click gaps, and delays between cycles. Start countdowns and duration limits use real time. Loading a profile or preset or restarting kTap restores normal speed. Existing profiles need no conversion.

Try the [interactive playground](https://efeartn.github.io/kTap/#dsl) or preview a sequence locally without sending input.

```sh
ktap --expr "Press E -> Wait 200ms -> DoubleClick Left" --speed 0.5 --repeat 2 --dry-run
```

## Desktop improvements

- Active tabs and secondary labels are easier to read. An empty Studio timeline now offers a direct way to add a step.
- Dry Run and playback speed stay locked during countdowns and playback. The start button shows which mode will run.
- Simple mode preserves custom holds, jitter and inter-cycle delays when switching workspaces.
- Invalid settings stop profile saves. Timing estimates update after applying loop settings, and click-rate warnings account for playback speed.
- Double-clicks, bracketed shortcuts and custom mouse holds now survive parsing and copying. Long CLI sequences no longer fail the profile description length check.

## Website

Explore the new keyboard demo, enlarge screenshots, and preview macro timing with a speed slider. The playground checks key names and numeric limits before offering a CLI command. Mobile devices now get the desktop download list.

## Downloads

Windows x64 is available as an installer or portable executable. Choose the arm64 binary for Apple Silicon or the x64 binary for Linux. Compare the download with its individual SHA-256 checksum or the attached `SHA256SUMS.txt`.
