//! Shell actions shared by the retained file shelf and screenshot tools.

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SHGetIDListFromObject, SHOpenFolderAndSelectItems};
use windows::core::{HSTRING, Result};

use crate::log;

/// Opens the folder `path` is in, with it selected.
pub fn show_in_folder(path: &str) {
    let shown = || -> Result<()> {
        unsafe {
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
            let list = SHGetIDListFromObject(&item)?;
            let done = SHOpenFolderAndSelectItems(list, None, 0);
            CoTaskMemFree(Some(list as *const _));
            done
        }
    };
    if let Err(e) = shown() {
        log::debug(&format!("showing a file in its folder failed: {e}"));
    }
}
