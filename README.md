# PixelPerch Lite

**English** · [简体中文](https://github.com/BohaoFU/PixelPerch-Lite/tree/main/docs/zh)

A free, MIT-licensed Windows 11 Dock and top-edge Island. This independent fork of [PixelPerch 1.3.0](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5) keeps everyday controls and drops background features you may not use. No Windhawk required.

## R7 interface

The Dock and top strip are rendered off-screen on Windows from R7, using a synthetic backdrop and demo icons. The expanded tools image is an illustration. None of the images capture a personal desktop.

**Dock**

![Dock with battery percentage, 24-hour clock and Show desktop](docs/images/r7-dock.png)

**Top strip**

![A thin translucent strip at the top of a window](docs/images/r7-strip.png)

**Expanded tools**

![Translucent Screenshot and Convert Files cards](docs/images/r7-tools.png)

## Removed

- Built-in AI, calendar and reminders, to-dos, notes and widgets.
- Wallpaper gallery and rotation, internal Task Manager, screen time and the File Explorer spacebar preview.
- Music, notification mirroring and PixelPerch's own search and indexing. Windows' built-in features still work.
- The Dock speaker button and the clock on the top strip. Windows volume and brightness keys still work.
- Automatic Island flyouts and hover-to-open. The strip opens when clicked.
- The one-setting Behavior page and the duplicate sidebar support link. The close delay remains under General; the support link remains under About.

## Added

- A Show Desktop button that also restores windows, like Win+D.
- A compact 24-hour clock and a restyled battery meter with charge fill, percentage and charging indicator.
- A larger invisible hit region for the Island strip: 144 × 16 DIP instead of 120 × 6 DIP at default settings. The visible strip and expanded panel are unchanged.

## Improved

- With Dock auto-hide and window overlap both off, PixelPerch now checks whether Windows actually reserved the Dock strip and restores the missing space so maximized apps do not sit behind it.
- More transparent native Windows glass on the Dock, overflow tray, Island and tool cards, with brighter edges and less tint. This is not Apple's exact refraction.
- Start and Windows Search can place a dismissal surface above the Dock. The Dock keeps both buttons reachable without taking focus and handles temporary shell-window replacement during either switch direction. Search → Start was confirmed on Windows. Start → Search now checks whether Search actually opened and can retry once if neither focus nor user input changed. Nine logic regressions passed; the follow-up fix still needs a live Start → Search check.
- The Start logo defaults to clear Windows blues; the accent-color option is still available.
- Volume and brightness sliders, selected control tiles, the active Dock indicator and clipboard link cards use coordinated blues.
- Settings uses native Windows acrylic with a readable fallback when transparency is unavailable.
- Hidden network and microphone Dock items can stay hidden without disabling either Windows device.
- The standard fork build has no automatic update feed and cannot stage the upstream installer. “Check for updates” opens this fork's Releases page instead.

## Build and try it

On Windows 11 x64, install Rust stable and Visual Studio Build Tools with C++ and the Windows SDK:

```powershell
cargo +stable-x86_64-pc-windows-msvc build --locked --release
cargo +stable-x86_64-pc-windows-msvc test --locked
```

The executable is `target\release\pixelperch.exe`. Start it from a separate directory after exiting any running PixelPerch version. To show the Dock, enable it in Settings. Turn on **Windows → Personalization → Colors → Transparency effects** for native glass. No Microsoft Store package or paid features are required.

## Performance

| Same Windows 11 x64 laptop | Combined working set | Combined private commit |
| --- | ---: | ---: |
| Upstream 1.3.0, historical observation | 311.4 MiB | 119.15 MiB |
| Earlier fork build R3, five samples two seconds apart | 104.44 MiB | 51.80 MiB |
| R7 / R8 | No matched measurement yet | No matched measurement yet |

The historical differences are roughly **207 MiB** in working set and **67 MiB** in private commit. Both figures include the main process and watchdog; conditions were not fully matched. They are not an R7 or R8 saving, and working sets can double-count shared pages. GPU/DWM usage was not measured. See [measurement notes](docs/performance.md).

## Credits and license

- [Rover1218 / PixelPerch](https://github.com/Rover1218/PixelPerch): original source. The [MIT license](LICENSE) and copyright notice are retained.
- [LiquidGlass2 by mohsinhasanpc](https://github.com/ramensoftware/windows-11-taskbar-styling-guide/blob/main/Themes/LiquidGlass2/README.md): visual reference for tint and edges.
- [Windows 11 Taskbar Styler by m417z](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp) and [Microsoft's WinRT Composition documentation](https://learn.microsoft.com/en-us/uwp/api/windows.ui.composition.compositor.createhostbackdropbrush): technical references. The fork implements its own effects in Rust and does not bundle or run Windhawk or Taskbar Styler code. See [third-party notices](THIRD_PARTY_NOTICES.md).
