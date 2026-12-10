//! Messwerkzeuge für `VELT_BENCH`, `VELT_TRACE` und `scripts/bench.sh`:
//!
//! - **Thread-CPU-Zeit** je Frame: zählt nur, solange der UI-Thread wirklich rechnet – robust gegen
//!   fremde Last (parallele Builds) und gegen das Warten auf VSync oder die GPU.
//! - **Speicher**: Resident Set und physischer Footprint (das, was die Aktivitätsanzeige zeigt).
//! - **Zeit seit Prozessstart**: ehrlicher Kaltstart inkl. dyld, statischer Initialisierung und `main`.
//!
//! Auf Systemen ohne die jeweilige Uhr/Abfrage liefern die Funktionen `None` bzw. fallen auf die
//! Wanduhr zurück – Messen darf nie eine App zum Absturz bringen.

use std::time::Instant;

/// CPU-Zeit des aufrufenden Threads in Mikrosekunden (Rückfall: Wanduhr seit erstem Aufruf).
pub(crate) fn thread_cpu_us() -> u64 {
    if let Some(ns) = sys::thread_cpu_ns() {
        return ns / 1000;
    }
    static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// Liefert die Thread-CPU-Uhr echte CPU-Zeit (und nicht nur die Wanduhr als Ersatz)?
pub(crate) fn has_thread_clock() -> bool {
    sys::thread_cpu_ns().is_some()
}

/// Speicher des Prozesses in KiB.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Memory {
    /// Resident Set Size (wie `ps -o rss`).
    pub rss_kb: u64,
    /// Physischer Footprint (macOS: wie Aktivitätsanzeige/`footprint`; Windows: private Bytes, also
    /// der eigene Speicher ohne geteilte Seiten von Treibern und Systembibliotheken; sonst = RSS).
    pub footprint_kb: u64,
}

pub(crate) fn memory() -> Option<Memory> {
    sys::memory()
}

/// Millisekunden seit dem Start des Prozesses (exec), falls das System es verrät.
pub(crate) fn since_process_start_ms() -> Option<f64> {
    sys::since_process_start_ms()
}

#[cfg(all(target_os = "macos", target_pointer_width = "64"))]
mod sys {
    use super::Memory;

    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }

    #[repr(C)]
    struct MachTimebase {
        numer: u32,
        denom: u32,
    }

    /// `CLOCK_THREAD_CPUTIME_ID` aus `<time.h>` (macOS).
    const CLOCK_THREAD_CPUTIME_ID: i32 = 16;
    /// `RUSAGE_INFO_V0` aus `<sys/resource.h>`.
    const RUSAGE_INFO_V0: i32 = 0;

    unsafe extern "C" {
        fn clock_gettime(clock: i32, tp: *mut Timespec) -> i32;
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut std::ffi::c_void) -> i32;
        fn mach_absolute_time() -> u64;
        fn mach_timebase_info(info: *mut MachTimebase) -> i32;
    }

    pub fn thread_cpu_ns() -> Option<u64> {
        let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: `ts` ist ein gültiger, beschreibbarer `timespec`; die Uhr-ID ist eine Konstante aus <time.h>.
        let r = unsafe { clock_gettime(CLOCK_THREAD_CPUTIME_ID, &mut ts) };
        (r == 0).then(|| ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64)
    }

    /// `struct rusage_info_v0`: 16 Byte UUID, dann zehn `uint64_t` (user, system, idle_wkups,
    /// interrupt_wkups, pageins, wired, resident, phys_footprint, start_abstime, exit_abstime).
    fn rusage() -> Option<[u64; 12]> {
        let mut buf = [0u64; 12];
        // SAFETY: `buf` ist 96 Byte groß und 8-Byte-ausgerichtet – genau `rusage_info_v0`.
        let r = unsafe { proc_pid_rusage(std::process::id() as i32, RUSAGE_INFO_V0, buf.as_mut_ptr().cast()) };
        (r == 0).then_some(buf)
    }

    pub fn memory() -> Option<Memory> {
        let ri = rusage()?;
        Some(Memory { rss_kb: ri[8] / 1024, footprint_kb: ri[9] / 1024 })
    }

    pub fn since_process_start_ms() -> Option<f64> {
        let start = rusage()?[10];
        let mut tb = MachTimebase { numer: 0, denom: 0 };
        // SAFETY: `tb` ist ein gültiger, beschreibbarer `mach_timebase_info_data_t`.
        if unsafe { mach_timebase_info(&mut tb) } != 0 || tb.denom == 0 || start == 0 {
            return None;
        }
        // SAFETY: reine Abfrage der monotonen Uhr.
        let now = unsafe { mach_absolute_time() };
        let ticks = now.saturating_sub(start) as f64;
        Some(ticks * tb.numer as f64 / tb.denom as f64 / 1e6)
    }
}

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
mod sys {
    use super::Memory;

    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }

    /// `CLOCK_THREAD_CPUTIME_ID` aus `<time.h>` (Linux).
    const CLOCK_THREAD_CPUTIME_ID: i32 = 3;

    unsafe extern "C" {
        fn clock_gettime(clock: i32, tp: *mut Timespec) -> i32;
    }

    pub fn thread_cpu_ns() -> Option<u64> {
        let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: `ts` ist ein gültiger, beschreibbarer `timespec`; die Uhr-ID ist eine Konstante aus <time.h>.
        let r = unsafe { clock_gettime(CLOCK_THREAD_CPUTIME_ID, &mut ts) };
        (r == 0).then(|| ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64)
    }

    pub fn memory() -> Option<Memory> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let rss_kb = status
            .lines()
            .find_map(|l| l.strip_prefix("VmRSS:"))
            .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok())?;
        Some(Memory { rss_kb, footprint_kb: rss_kb })
    }

    pub fn since_process_start_ms() -> Option<f64> {
        None
    }
}

#[cfg(windows)]
mod sys {
    use super::Memory;
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    /// Windows misst Thread-CPU nur im Takt des Schedulers (~15,6 ms) – für Frames unbrauchbar.
    pub fn thread_cpu_ns() -> Option<u64> {
        None
    }

    /// Working Set (wie „Arbeitssatz“ im Task-Manager); Footprint = private Bytes („Zugesicherte
    /// Größe“) – das Working Set zählt auch geteilte Seiten von GPU-Treiber und System mit.
    pub fn memory() -> Option<Memory> {
        // SAFETY: `mem` ist ein gültiger, beschreibbarer Puffer der angegebenen Größe (die
        // erweiterte Struktur beginnt mit der einfachen, `cb` sagt Windows, welche es ist); das
        // Pseudo-Handle von `GetCurrentProcess` muss nicht geschlossen werden.
        unsafe {
            let mut mem: PROCESS_MEMORY_COUNTERS_EX = zeroed();
            let cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            mem.cb = cb;
            let ptr = (&mut mem as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>();
            if K32GetProcessMemoryInfo(GetCurrentProcess(), ptr, cb) == 0 {
                return None;
            }
            Some(Memory { rss_kb: mem.WorkingSetSize as u64 / 1024, footprint_kb: mem.PrivateUsage as u64 / 1024 })
        }
    }

    fn ticks(t: FILETIME) -> u64 {
        (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
    }

    /// Erzeugungszeit des Prozesses bis jetzt (Systemzeit in 100-ns-Schritten).
    pub fn since_process_start_ms() -> Option<f64> {
        // SAFETY: alle Zeiger zeigen auf gültige, beschreibbare `FILETIME`.
        unsafe {
            let (mut created, mut exited, mut kernel, mut user): (FILETIME, FILETIME, FILETIME, FILETIME) =
                (zeroed(), zeroed(), zeroed(), zeroed());
            if GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) == 0 {
                return None;
            }
            let mut now: FILETIME = zeroed();
            GetSystemTimePreciseAsFileTime(&mut now);
            let ms = ticks(now).checked_sub(ticks(created))? as f64 / 10_000.0;
            Some(ms)
        }
    }
}

#[cfg(not(any(
    all(target_os = "macos", target_pointer_width = "64"),
    all(target_os = "linux", target_pointer_width = "64"),
    windows
)))]
mod sys {
    use super::Memory;

    pub fn thread_cpu_ns() -> Option<u64> {
        None
    }

    pub fn memory() -> Option<Memory> {
        None
    }

    pub fn since_process_start_ms() -> Option<f64> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_clock_is_monotonic_and_counts_work() {
        let a = thread_cpu_us();
        let mut x = 0u64;
        for i in 0..2_000_000u64 {
            x = x.wrapping_mul(31).wrapping_add(i);
        }
        std::hint::black_box(x);
        let b = thread_cpu_us();
        assert!(b >= a);
        if cfg!(any(target_os = "macos", target_os = "linux")) {
            assert!(has_thread_clock());
            assert!(memory().is_some_and(|m| m.rss_kb > 0));
        }
        if cfg!(target_os = "macos") {
            assert!(since_process_start_ms().is_some_and(|ms| ms > 0.0));
        }
    }
}
