//! Windows-Teil des Tray-Symbols: Pixelgröße je DPI, Farbe der Taskleiste, Symbol der `.exe`,
//! dunkles Kontextmenü und das Mithören von DPI-, Bildschirm- und Theme-Wechseln.
//!
//! Dunkle Kontextmenüs gibt es unter Windows nur über undokumentierte Einsprünge in `uxtheme.dll`
//! (dieselben, die Explorer, Notepad++ und Windows Terminal benutzen): `SetPreferredAppMode`
//! (Ordinal 135, ab Windows 10 1903) und `FlushMenuThemes` (136). Fehlen sie oder ist das System
//! älter, bleibt das Menü einfach hell. Im Kontrastmodus entscheidet das System.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use tray_icon::Icon;
use windows_sys::Win32::Foundation::{BOOL, HMODULE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
use windows_sys::Win32::System::LibraryLoader::{
    EnumResourceNamesW, GetModuleHandleW, GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, GetSystemMetricsForDpi, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, RegisterWindowMessageW, SM_CXSMICON, SPI_GETHIGHCONTRAST,
    SystemParametersInfoW, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_NCDESTROY, WM_SETTINGCHANGE, WM_THEMECHANGED,
};

/// Glyphe eines Template-Symbols auf dunkler Taskleiste (wie die System-Symbole).
pub(crate) const GLYPH_ON_DARK: [u8; 3] = [255, 255, 255];
/// … und auf heller Taskleiste.
pub(crate) const GLYPH_ON_LIGHT: [u8; 3] = [28, 28, 28];

/// Etwas hat sich geändert (DPI, Bildschirm, Taskleiste, Theme) – beim nächsten `pump` prüfen.
static CHANGED: AtomicBool = AtomicBool::new(true);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

// ---------------------------------------------------------------------- Größe und Farbe

/// Pixelgröße eines Symbols im Infobereich: `SM_CXSMICON` bei der DPI des Hauptbildschirms (dort
/// sitzt die Taskleiste mit dem Infobereich) – 16 bei 100 %, 20 bei 125 %, 24 bei 150 %, 32 bei 200 %.
pub(crate) fn icon_size() -> u32 {
    // SAFETY: reine Abfragen ohne Zeiger außer den beiden Ausgabewerten.
    let dpi = unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let (mut x, mut y) = (0u32, 0u32);
        if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) == 0 && x > 0 { x } else { GetDpiForSystem() }
    };
    size_for_dpi(dpi, unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) })
}

/// `SM_CXSMICON` oder – falls das System nichts liefert – 16 px je 96 DPI.
fn size_for_dpi(dpi: u32, metric: i32) -> u32 {
    if metric > 0 { metric as u32 } else { (16 * dpi.max(96)).div_ceil(96) }
}

/// Ist die Taskleiste hell (`SystemUsesLightTheme`)? Vorgabe: dunkel, wie bei Windows 11.
pub(crate) fn taskbar_light() -> bool {
    crate::desktop::reg::get_dword(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "SystemUsesLightTheme",
    )
    .is_some_and(|v| v != 0)
}

// ---------------------------------------------------------------------- Symbol der .exe

/// Name einer Ressource: Nummer (`MAKEINTRESOURCE`) oder Zeichenkette.
enum ResName {
    Id(u16),
    Name(Vec<u16>),
}

impl ResName {
    fn as_ptr(&self) -> *const u16 {
        match self {
            ResName::Id(id) => *id as usize as *const u16,
            ResName::Name(n) => n.as_ptr(),
        }
    }
}

/// Erste Symbolgruppe (`RT_GROUP_ICON`) der `.exe` – das Symbol, das Explorer zeigt
/// (`velt_build::windows_resources()` legt sie als Nummer 1 an).
fn exe_icon_name() -> Option<&'static ResName> {
    static NAME: OnceLock<Option<ResName>> = OnceLock::new();
    NAME.get_or_init(|| {
        unsafe extern "system" fn first(_: HMODULE, _: *const u16, name: *const u16, out: isize) -> BOOL {
            // SAFETY: `out` zeigt auf das `Option<ResName>` unten; `name` ist eine Nummer oder eine
            // nullterminierte Zeichenkette, gültig für die Dauer des Rückrufs.
            unsafe {
                let out = &mut *(out as *mut Option<ResName>);
                *out = Some(if (name as usize) >> 16 == 0 {
                    ResName::Id(name as usize as u16)
                } else {
                    let len = (0..).take_while(|&i| *name.add(i) != 0).count();
                    let mut v = std::slice::from_raw_parts(name, len).to_vec();
                    v.push(0);
                    ResName::Name(v)
                });
            }
            0 // nur die erste
        }
        let mut found: Option<ResName> = None;
        // SAFETY: Rückruf schreibt nur in `found`, das den Aufruf überlebt.
        unsafe {
            EnumResourceNamesW(
                GetModuleHandleW(std::ptr::null()),
                14 as *const u16,
                Some(first),
                &mut found as *mut _ as isize,
            );
        }
        found
    })
    .as_ref()
}

type LoadIconWithScaleDown = unsafe extern "system" fn(isize, *const u16, i32, i32, *mut isize) -> i32;

/// Das Symbol der `.exe` in genau `size` px – aus der passenden Größe der `.ico` und, wo sie
/// fehlt, sauber verkleinert (`LoadIconWithScaleDown`; ohne Common Controls 6: `LoadImageW`).
pub(crate) fn exe_icon(size: u32) -> Option<Icon> {
    let name = exe_icon_name()?;
    static SCALE_DOWN: OnceLock<Option<LoadIconWithScaleDown>> = OnceLock::new();
    let scale_down = *SCALE_DOWN.get_or_init(|| {
        // SAFETY: Systembibliothek aus System32; die Signatur ist die dokumentierte.
        unsafe {
            let lib = LoadLibraryExW(wide("comctl32.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
            if lib == 0 {
                return None;
            }
            GetProcAddress(lib, c"LoadIconWithScaleDown".as_ptr().cast())
                .map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, LoadIconWithScaleDown>(f))
        }
    });
    // SAFETY: Ressource der eigenen `.exe`; das Handle gehört danach dem `Icon` (DestroyIcon beim Drop).
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let mut icon = 0isize;
        if let Some(f) = scale_down
            && f(module, name.as_ptr(), size as i32, size as i32, &mut icon) >= 0
            && icon != 0
        {
            return Some(Icon::from_handle(icon));
        }
        let icon = LoadImageW(module, name.as_ptr(), IMAGE_ICON, size as i32, size as i32, LR_DEFAULTCOLOR);
        (icon != 0).then(|| Icon::from_handle(icon))
    }
}

// ---------------------------------------------------------------------- dunkles Menü

/// `PreferredAppMode` aus `uxtheme.dll`.
const APP_MODE_DEFAULT: i32 = 0;
const APP_MODE_FORCE_DARK: i32 = 2;
const APP_MODE_FORCE_LIGHT: i32 = 3;

struct UxTheme {
    set_preferred_app_mode: unsafe extern "system" fn(i32) -> i32,
    flush_menu_themes: unsafe extern "system" fn(),
}

/// Windows-Build (`RtlGetVersion` – unabhängig vom Manifest der App).
fn build_number() -> u32 {
    type RtlGetVersion = unsafe extern "system" fn(*mut OSVERSIONINFOW) -> i32;
    // SAFETY: ntdll ist immer geladen; Struktur mit gesetzter Größe.
    unsafe {
        let ntdll = GetModuleHandleW(wide("ntdll.dll").as_ptr());
        let Some(f) = GetProcAddress(ntdll, c"RtlGetVersion".as_ptr().cast()) else { return 0 };
        let f = std::mem::transmute::<unsafe extern "system" fn() -> isize, RtlGetVersion>(f);
        let mut info: OSVERSIONINFOW = std::mem::zeroed();
        info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        if f(&mut info) == 0 { info.dwBuildNumber } else { 0 }
    }
}

fn uxtheme() -> Option<&'static UxTheme> {
    static UX: OnceLock<Option<UxTheme>> = OnceLock::new();
    UX.get_or_init(|| {
        // Erst ab 1903 (Build 18362) ist Ordinal 135 `SetPreferredAppMode`; davor etwas anderes.
        if build_number() < 18362 {
            return None;
        }
        // SAFETY: Systembibliothek; Ordinale wie von Explorer & Co. benutzt, Signaturen bekannt.
        unsafe {
            let lib = LoadLibraryExW(wide("uxtheme.dll").as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32);
            if lib == 0 {
                return None;
            }
            let ordinal = |n: usize| GetProcAddress(lib, n as *const u8);
            Some(UxTheme {
                set_preferred_app_mode: std::mem::transmute::<
                    unsafe extern "system" fn() -> isize,
                    unsafe extern "system" fn(i32) -> i32,
                >(ordinal(135)?),
                flush_menu_themes: std::mem::transmute::<
                    unsafe extern "system" fn() -> isize,
                    unsafe extern "system" fn(),
                >(ordinal(136)?),
            })
        }
    })
    .as_ref()
}

fn high_contrast() -> bool {
    // SAFETY: Struktur mit gesetzter Größe, nur gelesen.
    unsafe {
        let mut hc: HIGHCONTRASTW = std::mem::zeroed();
        hc.cbSize = std::mem::size_of::<HIGHCONTRASTW>() as u32;
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, &mut hc as *mut _ as *mut _, 0) != 0
            && hc.dwFlags & HCF_HIGHCONTRASTON != 0
    }
}

/// Kontextmenüs des Prozesses (Tray-Menü, Systemmenü) hell oder dunkel – passend zur App.
pub(crate) fn menu_theme(dark: bool) {
    let Some(ux) = uxtheme() else { return };
    let mode = match (high_contrast(), dark) {
        (true, _) => APP_MODE_DEFAULT,
        (false, true) => APP_MODE_FORCE_DARK,
        (false, false) => APP_MODE_FORCE_LIGHT,
    };
    // SAFETY: siehe `uxtheme`.
    unsafe {
        (ux.set_preferred_app_mode)(mode);
        (ux.flush_menu_themes)();
    }
    if std::env::var_os("VELT_TRACE").is_some() {
        eprintln!(
            "velt trace: Tray-Menü {}",
            if mode == APP_MODE_DEFAULT {
                "System (Kontrast)"
            } else if dark {
                "dunkel"
            } else {
                "hell"
            }
        );
    }
}

// ---------------------------------------------------------------------- Wechsel mithören

/// Beim nächsten `pump` Größe, Taskleistenfarbe und Menü-Theme prüfen.
pub(crate) fn notify() {
    CHANGED.store(true, Ordering::Release);
    crate::wake_ui();
}

pub(crate) fn take_changed() -> bool {
    CHANGED.swap(false, Ordering::AcqRel)
}

/// Das unsichtbare Fenster des Tray-Symbols bekommt die Rundrufe, die uns interessieren: DPI,
/// Bildschirm, Einstellungen (Taskleistenfarbe, Kontrast), Theme und „Taskleiste neu gestartet“.
unsafe extern "system" fn subclass(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
    let taskbar_created =
        *TASKBAR_CREATED.get_or_init(|| unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) });
    match msg {
        WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED => notify(),
        m if m == taskbar_created && m != 0 => notify(),
        WM_NCDESTROY => {
            // SAFETY: dieselbe Kombination wie bei `SetWindowSubclass`.
            unsafe { RemoveWindowSubclass(hwnd, Some(subclass), id) };
        }
        _ => {}
    }
    // SAFETY: Weitergabe an die nächste Fensterprozedur (tray-icon).
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

/// Nach dem Anlegen des Tray-Symbols: auf dessen Fenster mithören.
pub(crate) fn watch(hwnd: isize) {
    const ID: usize = 0x7665_6c74; // "velt"
    // SAFETY: lebendes Fenster dieses Threads; die Unterklasse entfernt sich bei WM_NCDESTROY.
    unsafe {
        SetWindowSubclass(hwnd, Some(subclass), ID, 0);
    }
    CHANGED.store(true, Ordering::Release);
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_size_per_dpi() {
        use super::size_for_dpi;
        assert_eq!(size_for_dpi(96, 16), 16);
        assert_eq!(size_for_dpi(144, 24), 24);
        assert_eq!(size_for_dpi(120, 0), 20, "ohne Systemwert: 16 je 96 DPI");
        assert_eq!(size_for_dpi(192, 0), 32);
    }
}
