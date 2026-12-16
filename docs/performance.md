# Performance and acceptance

Use a clean manual run of the upstream version and this fork on the same
Windows build and machine. Do not run them simultaneously: each owns the
same single instance and can replace the native taskbar.

1. Match enabled features, Windows transparency, power, wallpaper, resolution,
   scale, and number of monitors. Disable automatic update checks in both
   before taking a sample. Let each start for long enough to settle; then
   use the same 60-second sampling window three times.
2. For the same scenarios (idle, Dock visible, tray open, Tools expanded)
   record the median process private working set, working set, and private
   committed memory separately. Report the upstream and fork values and
   the delta; note whether the taskbar watchdog is included. Do not add
   shared working sets as if they were private. GPU/DWM costs are separate
   from process memory, and binary size is a separate metric.
3. Visual check: on the same background open the Dock, its chevron tray,
   and the Tools island. Verify you can still click the intact icon cells,
   invoke Show Desktop and restore, and open the screenshot/convert tools.
   Check a light background in addition to a dark desktop at two DPI scales.

Native diagnostic values stored only on the program's own windows:

| Window class | property |
|---|---|
| PixelPerchBar | `PixelPerch.DockGlass.State` |
| PixelPerchFlyout (tray only) | `PixelPerch.TrayGlass.State` |
| PixelPerchOverlay | `PixelPerch.IslandGlass.State` |

State 1 means the effect graph is accepted, not that the screenshot matches
Windhawk pixel-for-pixel; 2 means the host brush fallback, 3 means Windows
transparency effects are off, 4 means the Dock only has the center graph.
Sibling `.Stage` and `.Error` properties describe failures. GPU usage and
displayed pixels still require a Windows measurement. No logs or screenshots
are written by this diagnostic.
