# Third-party notices

- **PixelPerch** by Rover1218, MIT; base commit
  [1a185647ab010a7fdb2444cc28c166a5509524a5](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5).
  Its license, icon, package manifests, public certificate for legacy cleanup,
  and public update verification key are preserved as noted below. There are
  no private signing keys or official installer, packages, or binaries here.
- **LiquidGlass2** by [mohsinhasanpc](https://github.com/mohsinhasanpc),
  [published design](https://github.com/ramensoftware/windows-11-taskbar-styling-guide/blob/main/Themes/LiquidGlass2/README.md).
  Visual and parameter reference only. No original theme files, images, XAML,
  or Windhawk binaries bundled.
- **Windows 11 Taskbar Styler**, m417z,
  [GPLv3 reference implementation](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp).
  No Styler or Windhawk engine code included or linked. The native Rust
  graph uses standard Windows Composition and Direct2D effects directly.
- Locked Rust dependencies are listed in Cargo.lock. Direct dependencies:
  serde, serde_json, toml, windows, windows-core, and the build-only
  embed-resource. Refer to each crate's published license for exact terms;
  they are obtained by Cargo and are not separately vendored.
- `package/pixelperch.cer` is the original upstream **public X.509
  certificate**, not a private signing file. `res/update-key.txt` is the
  existing **public verification key**, not a signing secret; both files
  exactly match the pinned source. No new store listing or signing key is
  included. Windows system APIs are supplied by Windows.
