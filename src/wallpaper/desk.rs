//! Read the first connected display's wallpaper for the island theme.

use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
use windows::core::{HSTRING, PWSTR, Result};

fn taken(s: PWSTR) -> String {
    if s.is_null() {
        return String::new();
    }
    unsafe {
        let out = s.to_string().unwrap_or_default();
        CoTaskMemFree(Some(s.0 as *const _));
        out
    }
}

pub fn picture() -> Result<Option<String>> {
    unsafe {
        let d: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
        for i in 0..d.GetMonitorDevicePathCount()? {
            let screen = HSTRING::from(taken(d.GetMonitorDevicePathAt(i)?));
            // Windows also lists disconnected screens.
            if d.GetMonitorRECT(&screen).is_ok_and(|r| r.right > r.left) {
                let path = taken(d.GetWallpaper(&screen)?);
                if !path.is_empty() {
                    return Ok(Some(path));
                }
            }
        }
        Ok(None)
    }
}
