# PixelPerch Lite Glass

[简体中文](README.md) · **English**

A free, MIT-licensed Windows 11 Dock and Dynamic Island. This is an independent build based on [Rover1218’s PixelPerch 1.3.0](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5), not an official release. It does not require Windhawk.

## What changed

### Removed

- AI shortcuts
- Calendar and reminders
- To-do list
- Notes
- Widgets
- Wallpaper gallery and daily rotation
- Built-in task manager
- Screen time tracking
- Spacebar file preview in File Explorer
- Music controls
- Windows notification mirroring
- In-app search

The associated hotkeys and background listeners are gone. Windows Search, notifications, Task Manager, and wallpaper settings are unchanged.

### Added

- A Show Desktop button in the Dock. Click once to show the desktop; click again to restore your windows.
- A native glass Dock with light blur in the center, stronger blur around the inner rim, and a thin highlight.
- A glass background for the hidden system tray icons popup.
- A glass background for the Dynamic Island.

### Improved

- Darker system icons against light Dock backgrounds, with third-party app icons left unchanged.
- Lighter tint and blur, plus smaller corner radii, in the tray popup.
- Better contrast and borders for the screenshot and file conversion cards.
- Existing icon zoom and expand/collapse animations remain intact.
- Native Windows composition, with no additional screen capture loop, custom shader, or render thread.
- Optional hiding of the Dock network and microphone buttons without disabling Windows devices or services.

**Still included:** screenshots, file conversion, file shelf, clipboard history, quick controls, Dock, and system tray.

## Build and try it

On Windows x64, install stable Rust with the MSVC toolchain and Visual Studio Build Tools with C++ tools and a Windows SDK. From the repository directory:

```powershell
cargo +stable-x86_64-pc-windows-msvc build --locked --release
cargo +stable-x86_64-pc-windows-msvc test --locked
```

The executable is `target\release\pixelperch.exe`. Run it from a separate directory after quitting any other copy of PixelPerch, as the builds share the same single-instance behavior. Do not overwrite another installation just to try it. Enable Windows Transparency effects for the native blur. This repository does not provide a Microsoft Store publishing workflow.

Before first launch, you can save this example as `data\config.toml` beside the executable. Merge the keys rather than replacing an existing configuration.

```toml
[general]
updates = false
start_with_windows = false

[island]
liquid_glass = true

[taskbar]
enabled = true
liquid_glass = true
```

This fork does not provide its own signed update feed. The compatibility code still points to upstream PixelPerch, so leave automatic checks disabled and use this repository for future versions. To hide only the Dock’s dedicated microphone and network buttons, set `mic = false` and `network = false` under `[taskbar]`. Set `start_with_windows` to your preference.

## Performance

Several features and their background work were removed. Native glass still has a rendering cost. For a fair comparison, test on the same machine with the same display settings and usage state. See the [measurement guide](docs/performance.md).

### Short observations on one Windows 11 x64 laptop

| Version | Combined working sets | Combined private committed memory |
| --- | ---: | ---: |
| Upstream 1.3.0 (historical observation) | About 311.4 MiB | About 119.15 MiB |
| This fork’s earlier R3 (5 samples, 2 seconds apart) | About 104.44 MiB | About 51.80 MiB |
| Current R4 | No controlled device measurement | No controlled device measurement |

Both readings include the main process and watchdog. The observed gap was about **207 MiB** in summed working sets and **67 MiB** in private committed memory. Runtime and window state were not controlled, so these are not expected savings for R4 or attributable to a single change. The working-set sum can count shared pages twice. GPU and DWM usage were not measured.

## Credits and license

- **Upstream:** [Rover1218/PixelPerch, commit `1a185647`](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5). The original [MIT license and copyright notice](LICENSE) are retained.
- **Visual reference:** [LiquidGlass2 by mohsinhasanpc](https://github.com/ramensoftware/windows-11-taskbar-styling-guide/blob/main/Themes/LiquidGlass2/README.md). This independent Rust implementation adapts the visual treatment to lighter backgrounds. It does not ship the theme’s XAML, screenshots, source code, or binaries, and does not claim a pixel-for-pixel match.
- **Technical references:** [Windows 11 Taskbar Styler by m417z](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp), Microsoft’s [WinRT Composition backdrop brush](https://learn.microsoft.com/en-us/uwp/api/windows.ui.composition.compositor.createhostbackdropbrush), and [Direct2D Color Matrix](https://learn.microsoft.com/en-us/windows/win32/direct2d/color-matrix). The Styler declares GPLv3; its source is not included or executed, and Windhawk is not a dependency. See [Cargo.lock](Cargo.lock) and the [third-party notices](THIRD_PARTY_NOTICES.md) for Rust dependencies.
