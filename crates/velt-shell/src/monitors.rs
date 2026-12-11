//! Bildschirme (`os::monitors()`) und die Platzierung neuer Fenster (`Window::monitor`,
//! `Window::centered`, `Window::position` bzw. dieselben Methoden an `App`).
//!
//! - Gerechnet wird in dem Raum, den das System selbst für Fensterpositionen benutzt: Windows und
//!   X11 physische Pixel, macOS logische Punkte (Ursprung oben links am Hauptbildschirm). So gibt
//!   es auch bei Monitoren mit verschiedener Skalierung keine Mehrdeutigkeit.
//! - Windows und macOS fragen das System direkt (geht auch vor `App::run`, liefert den
//!   Arbeitsbereich ohne Taskleiste bzw. Dock und Menüleiste); Linux fragt winit, braucht also ein
//!   Fenster, und kennt keinen Arbeitsbereich (er ist dort der ganze Bildschirm).
//! - Reihenfolge: Hauptbildschirm zuerst, dann von links nach rechts und oben nach unten – stabil
//!   über Neustarts, `Window::monitor(1)` meint also immer „den zweiten“.
//! - Headless und in `velt::testing` gibt es einen gedachten Bildschirm (1920 × 1080 pt), in
//!   Tests auch mehrere (`TestApp::monitors`), damit Code wie „ein Fenster je Bildschirm“
//!   prüfbar bleibt.

use std::cell::RefCell;

use velt_core::Rect;
use velt_ui::WindowParts;

/// Ein angeschlossener Bildschirm (`os::monitors()`). Alle Maße in pt dieses Bildschirms.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Monitor {
    /// Name des Systems, z. B. `\\.\DISPLAY1` (Windows), „LG UltraFine“ (macOS) – kann leer sein.
    pub name: String,
    /// Der ganze Bildschirm. Der Ursprung ist die Desktop-Position: der Hauptbildschirm beginnt
    /// bei (0, 0), einer links davon bei negativem `x`.
    pub bounds: Rect,
    /// Der Teil ohne Taskleiste (Windows) bzw. Dock und Menüleiste (macOS); unter Linux = `bounds`.
    pub work_area: Rect,
    /// Pixel je pt (1.0, 1.25, 1.5, 2.0 …).
    pub scale: f32,
    /// Der Hauptbildschirm (immer der erste in `os::monitors()`).
    pub primary: bool,
}

impl Monitor {
    /// Ein Bildschirm von Hand – für `TestApp::monitors` in Tests.
    pub fn new(bounds: Rect, work_area: Rect, scale: f32) -> Monitor {
        Monitor { name: String::new(), bounds, work_area, scale, primary: false }
    }
}

/// Rechteck im Koordinatenraum der Fensterpositionen (siehe Moduldoku).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Area {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) w: f64,
    pub(crate) h: f64,
}

impl Area {
    pub(crate) fn new(x: f64, y: f64, w: f64, h: f64) -> Area {
        Area { x, y, w, h }
    }
}

/// Ein Bildschirm, wie die Platzierung ihn braucht.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Screen {
    pub(crate) name: String,
    pub(crate) bounds: Area,
    pub(crate) work: Area,
    /// Pixel je pt.
    pub(crate) scale: f64,
    /// Einheiten des Koordinatenraums je pt: Windows/X11 = `scale`, macOS = 1.
    pub(crate) unit: f64,
    pub(crate) primary: bool,
}

impl Screen {
    pub(crate) fn to_monitor(&self) -> Monitor {
        let pt = |a: Area| {
            Rect::new(
                (a.x / self.unit) as f32,
                (a.y / self.unit) as f32,
                (a.w / self.unit) as f32,
                (a.h / self.unit) as f32,
            )
        };
        Monitor {
            name: self.name.clone(),
            bounds: pt(self.bounds),
            work_area: pt(self.work),
            scale: self.scale as f32,
            primary: self.primary,
        }
    }

    fn from_monitor(m: &Monitor) -> Screen {
        let a = |r: Rect| Area::new(r.x as f64, r.y as f64, r.w as f64, r.h as f64);
        Screen {
            name: m.name.clone(),
            bounds: a(m.bounds),
            work: a(m.work_area),
            scale: m.scale as f64,
            unit: 1.0,
            primary: m.primary,
        }
    }
}

/// Hauptbildschirm zuerst, dann nach Position (links nach rechts, oben nach unten). Gibt es
/// keinen als Hauptbildschirm gemeldeten, wird der erste dazu.
pub(crate) fn sort(screens: &mut [Screen]) {
    screens.sort_by(|a, b| {
        b.primary.cmp(&a.primary).then(a.bounds.x.total_cmp(&b.bounds.x)).then(a.bounds.y.total_cmp(&b.bounds.y))
    });
    if let Some(first) = screens.first_mut() {
        first.primary = true;
    }
    for s in screens.iter_mut().skip(1) {
        s.primary = false;
    }
}

/// Wohin das Fenster soll (aus `Window`/`App`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Placement {
    pub(crate) monitor: Option<usize>,
    pub(crate) position: Option<(f32, f32)>,
    pub(crate) centered: bool,
}

impl Placement {
    pub(crate) fn of(p: &WindowParts) -> Placement {
        Placement { monitor: p.monitor, position: p.position, centered: p.centered }
    }

    /// Will der Code einen Platz? Sonst wählt das System (bzw. der gemerkte Fensterzustand).
    pub(crate) fn is_set(&self) -> bool {
        self.monitor.is_some() || self.position.is_some() || self.centered
    }
}

/// Index des Bildschirms: der gewünschte, sonst der Hauptbildschirm (0). Ein Index hinter dem
/// letzten meint den letzten. `None` nur ohne Bildschirm.
pub(crate) fn pick(count: usize, wanted: Option<usize>) -> Option<usize> {
    count.checked_sub(1).map(|last| wanted.unwrap_or(0).min(last))
}

/// Linke obere Ecke eines Fensters der Größe `outer` (samt Rahmen, im Koordinatenraum der
/// Bildschirme). `None`: kein Wunsch oder kein Bildschirm – das System entscheidet.
///
/// - `position(x, y)`: Ursprung des Bildschirms plus (x, y) pt in dessen Skalierung.
/// - sonst (`centered()` oder nur `monitor(i)`): mittig im Arbeitsbereich; ist das Fenster
///   größer, beginnt es an dessen linkem bzw. oberem Rand (Titelleiste bleibt greifbar).
pub(crate) fn place(screens: &[Screen], p: Placement, outer: (f64, f64)) -> Option<(f64, f64)> {
    if !p.is_set() {
        return None;
    }
    let s = &screens[pick(screens.len(), p.monitor)?];
    if let Some((x, y)) = p.position {
        return Some(((s.bounds.x + x as f64 * s.unit).round(), (s.bounds.y + y as f64 * s.unit).round()));
    }
    let w = s.work;
    let x = w.x + ((w.w - outer.0) / 2.0).max(0.0);
    let y = w.y + ((w.h - outer.1) / 2.0).max(0.0);
    Some((x.round(), y.round()))
}

// ====================================================================== Bildschirme abfragen

thread_local! {
    /// Gedachte Bildschirme (headless, `velt::testing`); `None` = die echten.
    static VIRTUAL: RefCell<Option<Vec<Monitor>>> = const { RefCell::new(None) };
}

/// Gedachte Bildschirme statt der echten (headless, `TestApp::monitors`); `None` = die echten.
/// Der erste gilt als Hauptbildschirm.
pub(crate) fn set_virtual(list: Option<Vec<Monitor>>) {
    let list = list.map(|mut l| {
        for (i, m) in l.iter_mut().enumerate() {
            m.primary = i == 0;
        }
        l
    });
    VIRTUAL.with(|v| *v.borrow_mut() = list);
}

/// Der gedachte Bildschirm ohne Fenster: 1920 × 1080 pt.
pub(crate) fn virtual_default(scale: f32) -> Monitor {
    let r = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    Monitor { name: "virtual".into(), bounds: r, work_area: r, scale, primary: true }
}

fn virtual_screens() -> Option<Vec<Screen>> {
    VIRTUAL.with(|v| v.borrow().as_ref().map(|l| l.iter().map(Screen::from_monitor).collect()))
}

/// Alle Bildschirme, sortiert ([`sort`]). `winit` liefert winits Liste samt Hauptbildschirm –
/// gebraucht nur unter Linux (Windows und macOS fragen das System direkt).
pub(crate) fn screens(
    winit: impl FnOnce() -> (Vec<winit::monitor::MonitorHandle>, Option<winit::monitor::MonitorHandle>),
) -> Vec<Screen> {
    if let Some(v) = virtual_screens() {
        return v;
    }
    #[cfg(any(windows, target_os = "macos"))]
    let mut list = {
        let _ = winit;
        native::screens()
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut list = {
        let (handles, primary) = winit();
        from_winit(&handles, primary.as_ref())
    };
    sort(&mut list);
    list
}

/// Bildschirme rund um ein bestehendes Fenster.
pub(crate) fn screens_of(window: &winit::window::Window) -> Vec<Screen> {
    screens(|| (window.available_monitors().collect(), window.primary_monitor()))
}

/// Bildschirme aus der Ereignisschleife (vor dem Anlegen eines Fensters).
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub(crate) fn screens_of_loop(el: &winit::event_loop::ActiveEventLoop) -> Vec<Screen> {
    screens(|| (el.available_monitors().collect(), el.primary_monitor()))
}

/// Linux: winits Bildschirme (physische Pixel; ein Arbeitsbereich ist nicht bekannt).
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
fn from_winit(
    handles: &[winit::monitor::MonitorHandle],
    primary: Option<&winit::monitor::MonitorHandle>,
) -> Vec<Screen> {
    handles
        .iter()
        .map(|m| {
            let (p, s) = (m.position(), m.size());
            let bounds = Area::new(p.x as f64, p.y as f64, s.width as f64, s.height as f64);
            let scale = m.scale_factor();
            Screen {
                name: m.name().unwrap_or_default(),
                bounds,
                work: bounds,
                scale,
                unit: scale,
                primary: primary.is_some_and(|pm| pm == m),
            }
        })
        .collect()
}

/// winits Griff zu einem Bildschirm (für randloses Vollbild): der mit derselben linken oberen Ecke.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub(crate) fn winit_monitor(window: &winit::window::Window, s: &Screen) -> Option<winit::monitor::MonitorHandle> {
    window.available_monitors().min_by(|a, b| {
        let d = |m: &winit::monitor::MonitorHandle| {
            let p = m.position();
            // macOS meldet Punkte × Skalierung, sonst physische Pixel.
            let f = if cfg!(target_os = "macos") { m.scale_factor() } else { 1.0 };
            (p.x as f64 / f - s.bounds.x).abs() + (p.y as f64 / f - s.bounds.y).abs()
        };
        d(a).total_cmp(&d(b))
    })
}

/// Rahmengröße eines Fensters im Koordinatenraum der Bildschirme.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
pub(crate) fn outer_size(window: &winit::window::Window) -> (f64, f64) {
    let s = window.outer_size();
    if cfg!(target_os = "macos") {
        let l = s.to_logical::<f64>(window.scale_factor());
        (l.width, l.height)
    } else {
        (s.width as f64, s.height as f64)
    }
}

/// Position im Koordinatenraum der Bildschirme als winit-Position.
pub(crate) fn to_position(x: f64, y: f64) -> winit::dpi::Position {
    if cfg!(target_os = "macos") {
        winit::dpi::Position::Logical(winit::dpi::LogicalPosition::new(x, y))
    } else {
        winit::dpi::Position::Physical(winit::dpi::PhysicalPosition::new(x as i32, y as i32))
    }
}

/// Windows: EnumDisplayMonitors + GetMonitorInfoW (Arbeitsbereich) + GetDpiForMonitor.
#[cfg(windows)]
mod native {
    use std::mem::{size_of, zeroed};

    use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT, TRUE};
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW};
    use windows_sys::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI, SetProcessDpiAwarenessContext,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

    use super::{Area, Screen};

    pub(super) fn screens() -> Vec<Screen> {
        // Wie winit beim Anlegen der Ereignisschleife (dort schlägt der zweite Aufruf dann still
        // fehl): ohne „DPI-bewusst“ meldete Windows vor `App::run` umgerechnete Koordinaten.
        // SAFETY: setzt nur eine Prozesseinstellung; ist sie schon gesetzt, passiert nichts.
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
            // SAFETY: `data` zeigt auf den Vec unten, der den Aufruf überlebt.
            unsafe { (*(data as *mut Vec<HMONITOR>)).push(m) };
            TRUE
        }
        let mut handles: Vec<HMONITOR> = Vec::new();
        // SAFETY: Rückruf läuft nur während des Aufrufs, `handles` lebt so lange.
        unsafe { EnumDisplayMonitors(0, std::ptr::null(), Some(each), &mut handles as *mut _ as LPARAM) };
        handles.into_iter().filter_map(screen).collect()
    }

    fn screen(m: HMONITOR) -> Option<Screen> {
        // SAFETY: MONITORINFOEXW ist ein reines C-Struct; cbSize sagt Windows, welche Form es hat.
        let mut info: MONITORINFOEXW = unsafe { zeroed() };
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if unsafe { GetMonitorInfoW(m, &mut info.monitorInfo) } == 0 {
            return None;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        // SAFETY: gültiger Monitor, Ausgaben in lokale Variablen.
        let scale = if unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) } == 0 {
            dx as f64 / 96.0
        } else {
            1.0
        };
        let area =
            |r: RECT| Area::new(r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64);
        let end = info.szDevice.iter().position(|&c| c == 0).unwrap_or(info.szDevice.len());
        Some(Screen {
            name: String::from_utf16_lossy(&info.szDevice[..end]),
            bounds: area(info.monitorInfo.rcMonitor),
            work: area(info.monitorInfo.rcWork),
            scale,
            unit: scale,
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        })
    }
}

/// macOS: `NSScreen.screens` – `frame`, `visibleFrame` (ohne Dock und Menüleiste),
/// `backingScaleFactor`. Cocoa zählt y von unten; umgerechnet wird wie in winit auf „oben links
/// am Hauptbildschirm“. Nur auf dem Main-Thread (sonst leer).
#[cfg(target_os = "macos")]
mod native {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2_foundation::{NSRect, NSString};

    use super::{Area, Screen};

    pub(super) fn screens() -> Vec<Screen> {
        // SAFETY: Klassenmethoden ohne Vorbedingungen; NSScreen nur auf dem Main-Thread (geprüft).
        // Die Objekte gehören dem System (autoreleased) und werden nur gelesen.
        unsafe {
            let (Some(thread), Some(cls)) = (AnyClass::get(c"NSThread"), AnyClass::get(c"NSScreen")) else {
                return Vec::new();
            };
            let main: Bool = msg_send![thread, isMainThread];
            if !main.as_bool() {
                return Vec::new();
            }
            let list: *mut AnyObject = msg_send![cls, screens];
            if list.is_null() {
                return Vec::new();
            }
            let n: usize = msg_send![list, count];
            let mut out = Vec::with_capacity(n);
            let mut top_height = None;
            for i in 0..n {
                let s: *mut AnyObject = msg_send![list, objectAtIndex: i];
                if s.is_null() {
                    continue;
                }
                let frame: NSRect = msg_send![s, frame];
                let visible: NSRect = msg_send![s, visibleFrame];
                let scale: f64 = msg_send![s, backingScaleFactor];
                // Der erste Bildschirm trägt die Menüleiste und den Ursprung (0, 0).
                let h0 = *top_height.get_or_insert(frame.size.height);
                let flip =
                    |r: NSRect| Area::new(r.origin.x, h0 - (r.origin.y + r.size.height), r.size.width, r.size.height);
                let name: *const NSString = msg_send![s, localizedName];
                out.push(Screen {
                    name: if name.is_null() { String::new() } else { (*name).to_string() },
                    bounds: flip(frame),
                    work: flip(visible),
                    scale: if scale > 0.0 { scale } else { 1.0 },
                    unit: 1.0,
                    primary: i == 0,
                });
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: f64, y: f64, w: f64, h: f64, taskbar: f64, scale: f64, primary: bool) -> Screen {
        Screen {
            name: String::new(),
            bounds: Area::new(x, y, w, h),
            work: Area::new(x, y, w, h - taskbar),
            scale,
            unit: scale,
            primary,
        }
    }

    #[test]
    fn monitor_index_is_clamped() {
        assert_eq!(pick(0, Some(0)), None);
        assert_eq!(pick(0, None), None);
        assert_eq!(pick(2, None), Some(0));
        assert_eq!(pick(2, Some(1)), Some(1));
        // Abgesteckt: der letzte vorhandene.
        assert_eq!(pick(2, Some(5)), Some(1));
        assert_eq!(pick(1, Some(usize::MAX)), Some(0));
    }

    #[test]
    fn primary_first_then_left_to_right() {
        let mut list = vec![
            screen(1920.0, 0.0, 1920.0, 1080.0, 48.0, 1.0, false),
            screen(-2560.0, -200.0, 2560.0, 1440.0, 0.0, 1.0, false),
            screen(0.0, 0.0, 1920.0, 1080.0, 48.0, 1.0, true),
        ];
        sort(&mut list);
        let xs: Vec<f64> = list.iter().map(|s| s.bounds.x).collect();
        assert_eq!(xs, [0.0, -2560.0, 1920.0]);
        assert!(list[0].primary && !list[1].primary && !list[2].primary);
        // Ohne gemeldeten Hauptbildschirm wird der erste dazu.
        let mut list =
            vec![screen(1920.0, 0.0, 10.0, 10.0, 0.0, 1.0, false), screen(0.0, 0.0, 10.0, 10.0, 0.0, 1.0, false)];
        sort(&mut list);
        assert!(list[0].primary && list[0].bounds.x == 0.0);
    }

    #[test]
    fn centered_in_the_work_area() {
        // Zwei 1920×1080-Monitore, Taskleiste 48 px unten.
        let screens =
            [screen(0.0, 0.0, 1920.0, 1080.0, 48.0, 1.0, true), screen(1920.0, 0.0, 1920.0, 1080.0, 48.0, 1.0, false)];
        let centered = Placement { centered: true, ..Placement::default() };
        assert_eq!(place(&screens, centered, (800.0, 600.0)), Some((560.0, 216.0)));
        // Nur ein Monitor gewählt heißt ebenfalls mittig – dort.
        let second = Placement { monitor: Some(1), ..Placement::default() };
        assert_eq!(place(&screens, second, (800.0, 600.0)), Some((2480.0, 216.0)));
        // Ein abgesteckter Monitor: der letzte.
        let gone = Placement { monitor: Some(7), centered: true, ..Placement::default() };
        assert_eq!(place(&screens, gone, (800.0, 600.0)), Some((2480.0, 216.0)));
        // Ohne Wunsch entscheidet das System; ohne Bildschirm auch.
        assert_eq!(place(&screens, Placement::default(), (800.0, 600.0)), None);
        assert_eq!(place(&[], centered, (800.0, 600.0)), None);
    }

    #[test]
    fn too_large_windows_start_at_the_work_area_edge() {
        let screens = [screen(0.0, 0.0, 1280.0, 800.0, 40.0, 1.0, true)];
        let p = Placement { centered: true, ..Placement::default() };
        assert_eq!(place(&screens, p, (1600.0, 1000.0)), Some((0.0, 0.0)));
        // Arbeitsbereich mit Versatz (Taskleiste oben bzw. Menüleiste).
        let mut top_bar = screen(0.0, 0.0, 1280.0, 800.0, 0.0, 1.0, true);
        top_bar.work = Area::new(0.0, 25.0, 1280.0, 775.0);
        assert_eq!(place(&[top_bar], p, (1280.0, 900.0)), Some((0.0, 25.0)));
    }

    #[test]
    fn scale_and_position_per_monitor() {
        // Links ein 4K-Monitor mit 150 % (physische Pixel), rechts einer mit 100 %.
        let screens =
            [screen(0.0, 0.0, 3840.0, 2160.0, 72.0, 1.5, true), screen(3840.0, 0.0, 1920.0, 1080.0, 48.0, 1.0, false)];
        // `position` in pt des gewählten Bildschirms, ab dessen Ursprung.
        let at = |monitor, x, y| Placement { monitor, position: Some((x, y)), centered: false };
        assert_eq!(place(&screens, at(None, 100.0, 50.0), (0.0, 0.0)), Some((150.0, 75.0)));
        assert_eq!(place(&screens, at(Some(1), 100.0, 50.0), (0.0, 0.0)), Some((3940.0, 50.0)));
        // Mittig: das Fenster ist auf dem 150-%-Monitor 1200×900 px groß (800×600 pt).
        let c = Placement { monitor: Some(0), centered: true, position: None };
        assert_eq!(place(&screens, c, (1200.0, 900.0)), Some((1320.0, 594.0)));
        // Als Monitor in pt: Ursprung und Größe durch die Skalierung.
        let m = screens[1].to_monitor();
        assert_eq!(m.bounds, Rect::new(3840.0, 0.0, 1920.0, 1080.0));
        let m = screens[0].to_monitor();
        assert_eq!((m.bounds.w, m.bounds.h, m.work_area.h, m.scale), (2560.0, 1440.0, 1392.0, 1.5));
    }

    #[test]
    fn virtual_monitors_replace_the_real_ones() {
        set_virtual(Some(vec![
            Monitor::new(Rect::new(0.0, 0.0, 1440.0, 900.0), Rect::new(0.0, 25.0, 1440.0, 875.0), 2.0),
            Monitor::new(Rect::new(1440.0, 0.0, 1920.0, 1080.0), Rect::new(1440.0, 0.0, 1920.0, 1080.0), 1.0),
        ]));
        let list = screens(|| unreachable!("gedachte Bildschirme fragen winit nicht"));
        assert_eq!(list.len(), 2);
        assert!(list[0].primary && !list[1].primary);
        let p = Placement { monitor: Some(1), ..Placement::default() };
        assert_eq!(place(&list, p, (400.0, 300.0)), Some((1440.0 + 760.0, 390.0)));
        set_virtual(None);
    }
}
