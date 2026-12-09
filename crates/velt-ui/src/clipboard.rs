//! Plattformübergreifende Zwischenablage (macOS, Windows, Linux X11/Wayland) ohne Extra-Dependencies.

#[cfg(target_os = "macos")]
pub fn set(s: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if let Ok(mut child) = Command::new("pbcopy").env("LC_ALL", "en_US.UTF-8").stdin(Stdio::piped()).spawn() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(s.as_bytes());
        }
        let _ = child.wait();
    }
}

#[cfg(target_os = "macos")]
pub fn get() -> Option<String> {
    let out = std::process::Command::new("pbpaste").env("LC_ALL", "en_US.UTF-8").output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn set(s: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let try_cmd = |bin: &str, args: &[&str]| -> bool {
        let Ok(mut child) =
            Command::new(bin).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        else {
            return false;
        };
        if let Some(mut stdin) = child.stdin.take()
            && stdin.write_all(s.as_bytes()).is_err()
        {
            return false;
        }
        child.wait().is_ok_and(|st| st.success())
    };

    if std::env::var_os("WAYLAND_DISPLAY").is_some() && try_cmd("wl-copy", &[]) {
        return;
    }
    if try_cmd("xclip", &["-selection", "clipboard"]) {
        return;
    }
    let _ = try_cmd("xsel", &["--clipboard", "--input"]);
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn get() -> Option<String> {
    use std::process::Command;

    let try_out = |bin: &str, args: &[&str]| -> Option<String> {
        let out = Command::new(bin).args(args).output().ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8(out.stdout).ok()
    };

    if std::env::var_os("WAYLAND_DISPLAY").is_some()
        && let Some(txt) = try_out("wl-paste", &["--no-newline"])
    {
        return Some(txt);
    }
    try_out("xclip", &["-selection", "clipboard", "-o"]).or_else(|| try_out("xsel", &["--clipboard", "--output"]))
}

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::c_void;

    pub const CF_UNICODETEXT: u32 = 13;
    pub const GMEM_MOVEABLE: u32 = 0x0002;

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn OpenClipboard(hWndNewOwner: *mut c_void) -> i32;
        pub fn CloseClipboard() -> i32;
        pub fn EmptyClipboard() -> i32;
        pub fn GetClipboardData(uFormat: u32) -> *mut c_void;
        pub fn SetClipboardData(uFormat: u32, hMem: *mut c_void) -> *mut c_void;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> *mut c_void;
        pub fn GlobalFree(hMem: *mut c_void) -> *mut c_void;
        pub fn GlobalLock(hMem: *mut c_void) -> *mut c_void;
        pub fn GlobalUnlock(hMem: *mut c_void) -> i32;
    }
}

#[cfg(target_os = "windows")]
pub fn set(s: &str) {
    use std::ptr::{copy_nonoverlapping, null_mut};
    use win32::*;

    let utf16: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = utf16.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            CloseClipboard();
            return;
        }
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return;
        }
        copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
        GlobalUnlock(hmem);
        if SetClipboardData(CF_UNICODETEXT, hmem).is_null() {
            GlobalFree(hmem);
        }
        CloseClipboard();
    }
}

#[cfg(target_os = "windows")]
pub fn get() -> Option<String> {
    use std::ptr::null_mut;
    use win32::*;

    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return None;
        }
        let hmem = GetClipboardData(CF_UNICODETEXT);
        if hmem.is_null() {
            CloseClipboard();
            return None;
        }
        let ptr = GlobalLock(hmem) as *const u16;
        if ptr.is_null() {
            CloseClipboard();
            return None;
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let res = String::from_utf16(slice).ok();
        GlobalUnlock(hmem);
        CloseClipboard();
        res
    }
}

#[cfg(all(not(target_os = "macos"), not(unix), not(target_os = "windows")))]
pub fn set(_s: &str) {}

#[cfg(all(not(target_os = "macos"), not(unix), not(target_os = "windows")))]
pub fn get() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_roundtrip_if_available() {
        let prev = get();
        let probe = "Velt Zwischenablage ✓ 🦀";
        set(probe);
        if let Some(got) = get() {
            assert_eq!(got, probe);
        }
        if let Some(old) = prev {
            set(&old);
        }
    }
}
