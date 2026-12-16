//! On-demand helpers shared by the dock, clipboard and Quick Controls.
//! No task sampling loop or per-process statistics.

use std::ffi::c_void;

use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING,
};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
    QueryFullProcessImageNameW,
};
use windows::core::{HSTRING, PWSTR, w};

/// Only what the dock and accessibility controls need to identify an app.
pub struct Process {
    pub pid: u32,
    pub image: String,
}

/// The documented head of SYSTEM_PROCESS_INFORMATION. windows-rs hides the
/// private working set and the times inside `Reserved1`.
#[repr(C)]
struct SpiHead {
    next_entry_offset: u32,
    number_of_threads: u32,
    working_set_private_size: i64,
    hard_fault_count: u32,
    number_of_threads_high_watermark: u32,
    cycle_time: u64,
    create_time: i64,
    user_time: i64,
    kernel_time: i64,
    image_name: UNICODE_STRING,
    base_priority: i32,
    unique_process_id: usize,
}
const _: () = assert!(std::mem::offset_of!(SpiHead, image_name) == 56);
const _: () = assert!(std::mem::offset_of!(SpiHead, unique_process_id) == 80);

/// Reusable buffer for an on-demand process snapshot.
#[derive(Default)]
pub struct ProcReader {
    buf: Vec<u64>,
}

impl ProcReader {
    /// Every process except the System Idle Process (pid 0).
    pub fn read(&mut self) -> Vec<Process> {
        if self.buf.is_empty() {
            self.buf = vec![0; 64 * 1024];
        }
        loop {
            let bytes = (self.buf.len() * 8) as u32;
            let mut needed = 0u32;
            let st = unsafe {
                NtQuerySystemInformation(SystemProcessInformation, self.buf.as_mut_ptr().cast(), bytes, &mut needed)
            };
            if st == STATUS_INFO_LENGTH_MISMATCH {
                // Processes can start between calls; leave headroom.
                self.buf = vec![0; (needed as usize + 64 * 1024) / 8];
                continue;
            }
            if st.is_err() {
                return Vec::new();
            }
            return unsafe { parse_spi(self.buf.as_ptr().cast(), bytes as usize) };
        }
    }
}

unsafe fn parse_spi(base: *const u8, len: usize) -> Vec<Process> {
    let mut out = Vec::with_capacity(400);
    let mut off = 0usize;
    loop {
        if off + size_of::<SpiHead>() > len {
            break;
        }
        let e = unsafe { &*(base.add(off) as *const SpiHead) };
        let pid = e.unique_process_id as u32;
        if pid != 0 {
            let name = &e.image_name;
            let image = if name.Buffer.is_null() || name.Length == 0 {
                if pid == 4 { "System".to_string() } else { String::new() }
            } else {
                let s = unsafe { std::slice::from_raw_parts(name.Buffer.0, name.Length as usize / 2) };
                String::from_utf16_lossy(s)
            };
            out.push(Process { pid, image });
        }
        if e.next_entry_offset == 0 {
            break;
        }
        off += e.next_entry_offset as usize;
    }
    out
}

/// Octets received and sent on hardware interfaces that are up. Filter-layer
/// duplicates (QoS, WFP) and loopback are skipped so nothing counts twice.
pub fn net_octets_each_way() -> (u64, u64) {
    const HARDWARE: u8 = 1;
    const FILTER: u8 = 2;
    const LOOPBACK: u32 = 24;
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return (0, 0);
    }
    let total = unsafe {
        let t = &*table;
        std::slice::from_raw_parts(t.Table.as_ptr(), t.NumEntries as usize)
            .iter()
            .filter(|r| {
                let f = r.InterfaceAndOperStatusFlags._bitfield;
                r.Type != LOOPBACK && r.OperStatus == IfOperStatusUp && f & HARDWARE != 0 && f & FILTER == 0
            })
            .fold((0, 0), |(down, up), r| (down + r.InOctets, up + r.OutOctets))
    };
    unsafe { FreeMibTable(table as *const c_void) };
    total
}

/// Full Win32 path of a process's exe (None for protected processes).
pub fn exe_path(pid: u32) -> Option<String> {
    let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let r = unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len) };
    unsafe {
        let _ = CloseHandle(h);
    }
    r.ok()?;
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}

/// True when we are denied PROCESS_TERMINATE (the process runs elevated or
/// belongs to another user).
pub fn needs_admin(pid: u32) -> bool {
    match unsafe { OpenProcess(PROCESS_TERMINATE, false, pid) } {
        Ok(h) => {
            unsafe {
                let _ = CloseHandle(h);
            }
            false
        }
        Err(e) => e.code() == ERROR_ACCESS_DENIED.to_hresult(),
    }
}

/// The exe's FileDescription ("Google Chrome"), if it has one.
pub fn file_description(path: &str) -> Option<String> {
    let p = HSTRING::from(path);
    let size = unsafe { GetFileVersionInfoSizeW(&p, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    unsafe { GetFileVersionInfoW(&p, None, size, data.as_mut_ptr().cast()) }.ok()?;
    let block = data.as_ptr() as *const c_void;
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut len = 0u32;
    let lang = if unsafe { VerQueryValueW(block, w!("\\VarFileInfo\\Translation"), &mut ptr, &mut len) }.as_bool()
        && len >= 4
    {
        let pair = unsafe { std::slice::from_raw_parts(ptr as *const u16, 2) };
        format!("{:04x}{:04x}", pair[0], pair[1])
    } else {
        "040904b0".to_string()
    };
    let sub = HSTRING::from(format!("\\StringFileInfo\\{lang}\\FileDescription"));
    if !unsafe { VerQueryValueW(block, &sub, &mut ptr, &mut len) }.as_bool() || len == 0 {
        return None;
    }
    let text = unsafe { std::slice::from_raw_parts(ptr as *const u16, len as usize) };
    first_string(text)
}

/// Up to the first zero: some programs give a wrong length, and what follows
/// in their resources comes along.
fn first_string(text: &[u16]) -> Option<String> {
    let s = String::from_utf16_lossy(text.split(|c| *c == 0).next()?).trim().to_string();
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_ends_at_its_first_zero() {
        let name = |t: &str| first_string(&t.encode_utf16().collect::<Vec<u16>>());
        assert_eq!(name("Some App\0\08\u{18}\u{1}FileVer").as_deref(), Some("Some App"));
        assert_eq!((name("Other").as_deref(), name("\0x"), name("")), (Some("Other"), None, None));
    }
}
