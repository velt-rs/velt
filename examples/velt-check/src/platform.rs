//! Betriebssystem, Prozessor, Speicher, Strom und Bildschirme für den Bericht – ohne Pfade,
//! Benutzernamen oder Seriennummern. Was ein System nicht verrät, bleibt `None`.

use std::sync::OnceLock;

/// Feste Angaben zum System (einmal gelesen).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct System {
    /// z. B. „Windows 11 Pro 23H2“, „macOS 15.2“, „Ubuntu 24.04.1 LTS“.
    pub os: String,
    /// z. B. „10.0.22631.4602“.
    pub os_build: Option<String>,
    pub cpu: Option<String>,
    pub ram_total_mib: Option<u64>,
}

/// Angaben, die sich während des Laufs ändern.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    pub ram_free_mib: Option<u64>,
    /// „Netzteil“, „Akku 54 %“, mit „, Energiesparmodus“.
    pub power: Option<String>,
    /// Remote-Desktop-Sitzung (dort zeichnet oft eine Software-GPU).
    pub remote_session: Option<bool>,
    /// DPI-Modus des Fensters: `per_monitor_v2`, `per_monitor`, `system`, `unaware`.
    pub dpi_awareness: Option<&'static str>,
    pub working_set_mib: Option<f64>,
    pub peak_working_set_mib: Option<f64>,
    /// Private Bytes (Windows): eigener Speicher ohne geteilte Treiber- und Systemseiten.
    pub private_mib: Option<f64>,
    /// Millisekunden seit Prozessstart.
    pub process_age_ms: Option<f64>,
}

/// Ein Bildschirm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    /// Skalierung in Prozent (100, 125, 150 …).
    pub scale_pct: Option<u32>,
    pub primary: bool,
    /// Auf diesem Bildschirm liegt das Fenster.
    pub current: bool,
}

/// Feste Systemangaben (beim ersten Aufruf gelesen).
pub fn system() -> System {
    static SYSTEM: OnceLock<System> = OnceLock::new();
    SYSTEM.get_or_init(imp::system).clone()
}

pub fn live() -> Live {
    imp::live()
}

/// Alle Bildschirme (nur Windows; sonst leer).
pub fn monitors() -> Vec<Monitor> {
    imp::monitors()
}

/// Sekunden seit dem Hochfahren des PCs (Windows, Linux) – zeigt, ob ein Start der erste nach dem
/// Einschalten war (kalte Treiber- und Dateicaches).
pub fn uptime_s() -> Option<u64> {
    imp::uptime_s()
}

/// Startgröße des Fensters in pt: passt auch auf kleine Laptop-Bildschirme mit 150 % Skalierung.
pub fn initial_window_size(wanted: (f32, f32), min: (f32, f32)) -> (f32, f32) {
    match imp::work_area_pt() {
        Some((w, h)) => fit_window(wanted, min, (w, h)),
        None => wanted,
    }
}

/// Fenster in den Arbeitsbereich einpassen (Rand für Titelleiste und Schatten), nie kleiner als `min`.
fn fit_window(wanted: (f32, f32), min: (f32, f32), work: (f32, f32)) -> (f32, f32) {
    let w = wanted.0.min(work.0 - 48.0).max(min.0);
    let h = wanted.1.min(work.1 - 64.0).max(min.1);
    (w.round(), h.round())
}

/// Meldung, die auch ohne Velt-Fenster erscheint (Windows: Meldungsfeld; sonst stderr).
pub fn message_box(title: &str, text: &str) {
    imp::message_box(title, text);
}

/// Windows: harte Abstürze (Zugriffsverletzung im Grafiktreiber …) melden, bevor das Programm endet.
pub fn install_crash_filter() {
    #[cfg(windows)]
    imp::install_crash_filter();
}

#[cfg(windows)]
mod imp {
    use super::{Live, Monitor, System};
    use std::cell::Cell;
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{BOOL, FILETIME, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, HDC, HMONITOR,
        MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW, MonitorFromWindow,
    };
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};
    use windows_sys::Win32::System::SystemInformation::{
        GetSystemTimeAsFileTime, GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX, OSVERSIONINFOW,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadId, GetProcessTimes};
    use windows_sys::Win32::UI::HiDpi::{
        AreDpiAwarenessContextsEqual, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, DPI_AWARENESS_PER_MONITOR_AWARE,
        DPI_AWARENESS_SYSTEM_AWARE, DPI_AWARENESS_UNAWARE, GetAwarenessFromDpiAwarenessContext, GetDpiForMonitor,
        GetThreadDpiAwarenessContext, MDT_EFFECTIVE_DPI,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumThreadWindows, GWL_EXSTYLE, GetSystemMetrics, GetWindowLongPtrW, IsWindowVisible, MB_ICONERROR, MB_OK,
        MB_SETFOREGROUND, MB_TOPMOST, MONITORINFOF_PRIMARY, MessageBoxW, SM_REMOTESESSION, SPI_GETWORKAREA,
        SystemParametersInfoW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    };

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    /// Zeichenkette aus HKLM (nur lesend; Werte ohne Personenbezug).
    fn reg_string(key: &str, value: &str) -> Option<String> {
        let (key, value) = (wide(key), wide(value));
        let mut buf = [0u16; 256];
        let mut len = (buf.len() * 2) as u32;
        // Puffer und Länge gehören uns; RegGetValueW schreibt höchstens `len` Bytes, nullterminiert.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            )
        };
        if status != 0 {
            return None;
        }
        let chars = (len as usize / 2).min(buf.len());
        let s = String::from_utf16_lossy(&buf[..chars]);
        let s = s.trim_end_matches('\0').trim().to_owned();
        (!s.is_empty()).then_some(s)
    }

    fn reg_dword(key: &str, value: &str) -> Option<u32> {
        let (key, value) = (wide(key), wide(value));
        let mut data = 0u32;
        let mut len = size_of::<u32>() as u32;
        // Ein DWORD passt genau in `data`.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&mut data as *mut u32).cast(),
                &mut len,
            )
        };
        (status == 0).then_some(data)
    }

    pub fn system() -> System {
        const NT: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
        // RtlGetVersion lügt nicht wie GetVersionEx (kein Kompatibilitäts-Manifest nötig).
        let version = unsafe {
            let mut v: OSVERSIONINFOW = zeroed();
            v.dwOSVersionInfoSize = size_of::<OSVERSIONINFOW>() as u32;
            (RtlGetVersion(&mut v) == 0).then_some((v.dwMajorVersion, v.dwMinorVersion, v.dwBuildNumber))
        };
        let ubr = reg_dword(NT, "UBR");
        let os_build = version.map(|(major, minor, build)| match ubr {
            Some(ubr) => format!("{major}.{minor}.{build}.{ubr}"),
            None => format!("{major}.{minor}.{build}"),
        });
        // ProductName sagt auch unter Windows 11 „Windows 10“; maßgeblich ist die Build-Nummer.
        let mut product = reg_string(NT, "ProductName").unwrap_or_else(|| "Windows".into());
        if version.is_some_and(|(_, _, build)| build >= 22000) {
            product = product.replacen("Windows 10", "Windows 11", 1);
        }
        let os = match reg_string(NT, "DisplayVersion") {
            Some(release) => format!("{product} {release}"),
            None => product,
        };
        let cpu = reg_string("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString");
        let ram_total_mib = memory_status().map(|m| m.ullTotalPhys / (1024 * 1024));
        System { os, os_build, cpu, ram_total_mib }
    }

    fn memory_status() -> Option<MEMORYSTATUSEX> {
        unsafe {
            let mut m: MEMORYSTATUSEX = zeroed();
            m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
            (GlobalMemoryStatusEx(&mut m) != 0).then_some(m)
        }
    }

    pub fn uptime_s() -> Option<u64> {
        // SAFETY: reine Abfrage ohne Argumente.
        Some(unsafe { GetTickCount64() } / 1000)
    }

    fn filetime_ms(t: FILETIME) -> f64 {
        ((u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)) as f64 / 10_000.0
    }

    pub fn live() -> Live {
        let ram_free_mib = memory_status().map(|m| m.ullAvailPhys / (1024 * 1024));
        let power = unsafe {
            let mut p: SYSTEM_POWER_STATUS = zeroed();
            (GetSystemPowerStatus(&mut p) != 0).then(|| {
                let mut s = match (p.ACLineStatus, p.BatteryLifePercent) {
                    (1, _) => "Netzteil".to_owned(),
                    (0, pct) if pct <= 100 => format!("Akku {pct} %"),
                    (0, _) => "Akku".to_owned(),
                    _ => "unbekannt".to_owned(),
                };
                if p.SystemStatusFlag == 1 {
                    s.push_str(", Energiesparmodus");
                }
                s
            })
        };
        let remote_session = Some(unsafe { GetSystemMetrics(SM_REMOTESESSION) } != 0);
        let dpi_awareness = unsafe {
            let ctx = GetThreadDpiAwarenessContext();
            if AreDpiAwarenessContextsEqual(ctx, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) != 0 {
                Some("per_monitor_v2")
            } else {
                match GetAwarenessFromDpiAwarenessContext(ctx) {
                    DPI_AWARENESS_PER_MONITOR_AWARE => Some("per_monitor"),
                    DPI_AWARENESS_SYSTEM_AWARE => Some("system"),
                    DPI_AWARENESS_UNAWARE => Some("unaware"),
                    _ => None,
                }
            }
        };
        // Erweiterte Zähler (mit privaten Bytes); `cb` sagt Windows, welche Struktur es ist.
        let (working_set_mib, peak_working_set_mib, private_mib) = unsafe {
            let mut mem: PROCESS_MEMORY_COUNTERS_EX = zeroed();
            let cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            mem.cb = cb;
            let ptr = (&mut mem as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>();
            if K32GetProcessMemoryInfo(GetCurrentProcess(), ptr, cb) != 0 {
                let mib = |b: usize| b as f64 / (1024.0 * 1024.0);
                (Some(mib(mem.WorkingSetSize)), Some(mib(mem.PeakWorkingSetSize)), Some(mib(mem.PrivateUsage)))
            } else {
                (None, None, None)
            }
        };
        let process_age_ms = unsafe {
            let (mut created, mut exited, mut kernel, mut user): (FILETIME, FILETIME, FILETIME, FILETIME) =
                (zeroed(), zeroed(), zeroed(), zeroed());
            let mut now: FILETIME = zeroed();
            GetSystemTimeAsFileTime(&mut now);
            (GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) != 0)
                .then(|| filetime_ms(now) - filetime_ms(created))
                .filter(|ms| *ms >= 0.0)
        };
        Live {
            ram_free_mib,
            power,
            remote_session,
            dpi_awareness,
            working_set_mib,
            peak_working_set_mib,
            private_mib,
            process_age_ms,
        }
    }

    thread_local! {
        static MAIN_WINDOW: Cell<HWND> = const { Cell::new(0) };
    }

    /// Velts Hauptfenster: sichtbar und kein Werkzeugfenster. winit legt auf demselben Thread ein
    /// Hilfsfenster für Ereignisse an, das als „sichtbar“ gilt (WS_VISIBLE, aber durchsichtig und
    /// als Werkzeugfenster) – nur nach Sichtbarkeit zu suchen, fand mitunter dieses.
    fn main_window() -> Option<HWND> {
        fn is_app_window(hwnd: HWND) -> bool {
            // SAFETY: reine Abfragen an ein Fensterhandle; ungültige Handles liefern 0.
            unsafe {
                IsWindowVisible(hwnd) != 0
                    && (GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & (WS_EX_TOOLWINDOW | WS_EX_LAYERED)) == 0
            }
        }
        unsafe extern "system" fn found(hwnd: HWND, out: LPARAM) -> BOOL {
            if is_app_window(hwnd) {
                // SAFETY: `out` zeigt auf das HWND im Aufrufer; es lebt, solange EnumThreadWindows läuft.
                unsafe { *(out as *mut HWND) = hwnd };
                return 0;
            }
            1
        }
        let cached = MAIN_WINDOW.with(Cell::get);
        if cached != 0 && is_app_window(cached) {
            return Some(cached);
        }
        let mut hwnd: HWND = 0;
        unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(found), &mut hwnd as *mut HWND as LPARAM) };
        MAIN_WINDOW.with(|c| c.set(hwnd));
        (hwnd != 0).then_some(hwnd)
    }

    pub fn monitors() -> Vec<Monitor> {
        unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
            // `out` zeigt auf den Vec im Aufrufer; EnumDisplayMonitors ruft synchron zurück.
            unsafe { (*(out as *mut Vec<HMONITOR>)).push(monitor) };
            1
        }
        let mut handles: Vec<HMONITOR> = Vec::new();
        unsafe {
            EnumDisplayMonitors(0, std::ptr::null(), Some(collect), &mut handles as *mut Vec<HMONITOR> as LPARAM)
        };
        let current = main_window().map(|hwnd| unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) });
        handles
            .into_iter()
            .filter_map(|handle| unsafe {
                let mut info: MONITORINFOEXW = zeroed();
                info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
                if GetMonitorInfoW(handle, (&mut info as *mut MONITORINFOEXW).cast::<MONITORINFO>()) == 0 {
                    return None;
                }
                let mut mode: DEVMODEW = zeroed();
                mode.dmSize = size_of::<DEVMODEW>() as u16;
                let (width, height, refresh_hz) =
                    if EnumDisplaySettingsW(info.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode) != 0 {
                        (mode.dmPelsWidth, mode.dmPelsHeight, mode.dmDisplayFrequency)
                    } else {
                        let r = info.monitorInfo.rcMonitor;
                        ((r.right - r.left) as u32, (r.bottom - r.top) as u32, 0)
                    };
                let (mut dpi_x, mut dpi_y) = (0u32, 0u32);
                let scale_pct = (GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) == 0 && dpi_x > 0)
                    .then(|| (dpi_x * 100 + 48) / 96);
                Some(Monitor {
                    width,
                    height,
                    refresh_hz,
                    scale_pct,
                    primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                    current: current == Some(handle),
                })
            })
            .collect()
    }

    /// Arbeitsbereich des Hauptbildschirms in pt. Vor `App::run` ist der Prozess noch nicht
    /// DPI-bewusst: Windows rechnet die Werte dann schon in 96-dpi-Einheiten (= pt) um.
    pub fn work_area_pt() -> Option<(f32, f32)> {
        let mut r: RECT = unsafe { zeroed() };
        let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0) } != 0;
        (ok && r.right > r.left && r.bottom > r.top).then(|| ((r.right - r.left) as f32, (r.bottom - r.top) as f32))
    }

    pub fn message_box(title: &str, text: &str) {
        let (title, text) = (wide(title), wide(text));
        // Nullterminierte Texte leben bis zur Rückkehr; ohne Elternfenster (es gibt evtl. keins).
        unsafe { MessageBoxW(0, text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST) };
    }

    pub fn install_crash_filter() {
        use windows_sys::Win32::System::Diagnostics::Debug::{EXCEPTION_POINTERS, SetUnhandledExceptionFilter};

        unsafe extern "system" fn filter(info: *const EXCEPTION_POINTERS) -> i32 {
            // Nur lesen: Ausnahme-Code und -Adresse aus dem Datensatz, den Windows übergibt.
            let (code, address) = unsafe {
                info.as_ref()
                    .and_then(|i| i.ExceptionRecord.as_ref())
                    .map_or((0, 0), |r| (r.ExceptionCode as u32, r.ExceptionAddress as usize))
            };
            crate::crash::hard_crash(code, address);
            0 // EXCEPTION_CONTINUE_SEARCH: Windows beendet das Programm wie sonst auch.
        }
        unsafe { SetUnhandledExceptionFilter(Some(filter)) };
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{Live, Monitor, System};
    use std::ffi::{CStr, c_char, c_void};

    unsafe extern "C" {
        fn sysctlbyname(
            name: *const c_char,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *mut c_void,
            newlen: usize,
        ) -> i32;
    }

    fn sysctl_string(name: &CStr) -> Option<String> {
        let mut buf = [0u8; 256];
        let mut len = buf.len();
        // Puffer und Länge gehören uns; sysctl schreibt höchstens `len` Bytes.
        let ok = unsafe { sysctlbyname(name.as_ptr(), buf.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) };
        if ok != 0 {
            return None;
        }
        let s = String::from_utf8_lossy(&buf[..len.min(buf.len())]).trim_end_matches('\0').trim().to_owned();
        (!s.is_empty()).then_some(s)
    }

    fn sysctl_u64(name: &CStr) -> Option<u64> {
        let mut value = 0u64;
        let mut len = std::mem::size_of::<u64>();
        // Ein u64 passt genau in `value`.
        let ok =
            unsafe { sysctlbyname(name.as_ptr(), (&mut value as *mut u64).cast(), &mut len, std::ptr::null_mut(), 0) };
        (ok == 0).then_some(value)
    }

    pub fn system() -> System {
        System {
            os: sysctl_string(c"kern.osproductversion").map_or_else(|| "macOS".into(), |v| format!("macOS {v}")),
            os_build: sysctl_string(c"kern.osversion"),
            cpu: sysctl_string(c"machdep.cpu.brand_string"),
            ram_total_mib: sysctl_u64(c"hw.memsize").map(|b| b / (1024 * 1024)),
        }
    }

    pub fn live() -> Live {
        Live::default()
    }

    pub fn monitors() -> Vec<Monitor> {
        Vec::new()
    }

    pub fn uptime_s() -> Option<u64> {
        None
    }

    pub fn work_area_pt() -> Option<(f32, f32)> {
        None
    }

    pub fn message_box(title: &str, text: &str) {
        eprintln!("{title}: {text}");
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use super::{Live, Monitor, System};

    fn field<'a>(text: &'a str, key: &str, sep: char) -> Option<&'a str> {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(sep)?;
            (k.trim() == key).then(|| v.trim().trim_matches('"'))
        })
    }

    fn kib(text: &str, key: &str) -> Option<u64> {
        field(text, key, ':')?.split_whitespace().next()?.parse().ok()
    }

    pub fn system() -> System {
        let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        System {
            os: field(&release, "PRETTY_NAME", '=').unwrap_or("Linux").to_owned(),
            os_build: std::fs::read_to_string("/proc/sys/kernel/osrelease").ok().map(|s| s.trim().to_owned()),
            cpu: field(&cpuinfo, "model name", ':').map(str::to_owned),
            ram_total_mib: kib(&meminfo, "MemTotal").map(|k| k / 1024),
        }
    }

    pub fn live() -> Live {
        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        Live {
            ram_free_mib: kib(&meminfo, "MemAvailable").map(|k| k / 1024),
            working_set_mib: kib(&status, "VmRSS").map(|k| k as f64 / 1024.0),
            peak_working_set_mib: kib(&status, "VmHWM").map(|k| k as f64 / 1024.0),
            ..Live::default()
        }
    }

    pub fn monitors() -> Vec<Monitor> {
        Vec::new()
    }

    pub fn uptime_s() -> Option<u64> {
        let text = std::fs::read_to_string("/proc/uptime").ok()?;
        text.split_whitespace().next()?.parse::<f64>().ok().map(|s| s as u64)
    }

    pub fn work_area_pt() -> Option<(f32, f32)> {
        None
    }

    pub fn message_box(title: &str, text: &str) {
        eprintln!("{title}: {text}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fenster_passt_in_den_arbeitsbereich() {
        // 1920×1080 bei 150 %: 1280×672 pt Arbeitsbereich.
        assert_eq!(fit_window((1040.0, 720.0), (720.0, 520.0), (1280.0, 672.0)), (1040.0, 608.0));
        // Großer Bildschirm: Wunschgröße.
        assert_eq!(fit_window((1040.0, 720.0), (720.0, 520.0), (2560.0, 1400.0)), (1040.0, 720.0));
        // Winziger Bildschirm: nie unter die Mindestgröße.
        assert_eq!(fit_window((1040.0, 720.0), (720.0, 520.0), (800.0, 560.0)), (752.0, 520.0));
    }

    #[test]
    fn systemangaben_sind_vorhanden() {
        let s = system();
        assert!(!s.os.is_empty());
    }
}
