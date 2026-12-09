//! Fensterzustand merken (`App::remember_window_state()`, Feature `window-state`): Größe,
//! Position und „maximiert“ landen in `<Konfigurationsordner>/<app-id>/window-state.json` und
//! gelten beim nächsten Start wieder. Geschrieben wird eine halbe Sekunde nach dem letzten
//! Verschieben oder Größe-Ändern, beim Verstecken und beim Beenden – eine Tray-App endet oft nie
//! regulär (Abmelden, Herunterfahren).
//!
//! - Eine Position, die auf keinem angeschlossenen Bildschirm mehr liegt (Monitor abgesteckt),
//!   wird verworfen; das System platziert das Fenster dann selbst.
//! - Vollbild und „minimiert“ werden nie wiederhergestellt. Maximiert gilt erst, wenn das Fenster
//!   sichtbar ist – „Maximieren aufheben“ führt zurück zur gemerkten normalen Größe.
//! - Nur das sichtbare Fenster zählt: Ein versteckt gestartetes, nie gezeigtes Fenster
//!   überschreibt den gemerkten Stand nicht.
//! - Größe in logischen Punkten (wie `App::size`); Position in dem Raum, den das System selbst
//!   benutzt: macOS logische Punkte (über Monitore mit verschiedener Skalierung eindeutig),
//!   Windows/X11 physische Pixel. Unter Wayland kennt eine App ihre Position nicht.

use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use winit::window::Window;

/// So lange nach der letzten Änderung wird gespeichert.
const SAVE_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WindowState {
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) position: Option<(i32, i32)>,
    pub(crate) maximized: bool,
}

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    /// Aktueller Stand: normale (nicht maximierte) Grenzen + „maximiert“.
    static CURRENT: Cell<Option<WindowState>> = const { Cell::new(None) };
    /// Beim Start geladen; Position und Maximieren werden nachgereicht.
    static RESTORE: Cell<Option<WindowState>> = const { Cell::new(None) };
    /// Was zuletzt in der Datei steht (dann muss nichts geschrieben werden).
    static WRITTEN: Cell<Option<WindowState>> = const { Cell::new(None) };
    /// Ist das Fenster sichtbar? Nur dann zählen Änderungen.
    static SHOWN: Cell<bool> = const { Cell::new(false) };
    static LAST_CHANGE: Cell<Option<Instant>> = const { Cell::new(None) };
    static SAVE_PLANNED: Cell<bool> = const { Cell::new(false) };
}

impl crate::App {
    /// Merkt sich Größe, Position und „maximiert“ des Fensters und stellt sie beim nächsten
    /// Start wieder her. Die Datei liegt im Konfigurationsordner der App (siehe `App::app_id`).
    pub fn remember_window_state(mut self) -> Self {
        self.desktop.remember_window_state = true;
        self
    }
}

fn path() -> Option<PathBuf> {
    Some(crate::desktop::config_dir()?.join("window-state.json"))
}

/// Vor dem Fenster: gespeicherte Größe übernehmen (nie kleiner als `min`).
pub(crate) fn restore_size(size: &mut (f32, f32), min: (f32, f32)) {
    ENABLED.set(true);
    let Some(saved) = path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| parse(&t)) else {
        return;
    };
    let s = WindowState {
        width: saved.width.clamp(min.0.max(1.0), 16384.0),
        height: saved.height.clamp(min.1.max(1.0), 16384.0),
        ..saved
    };
    *size = (s.width, s.height);
    RESTORE.set(Some(s));
    CURRENT.set(Some(s));
    WRITTEN.set(Some(s));
}

/// X11 (vor dem Erzeugen): Position als Fensterattribut, wenn sie auf einem Bildschirm liegt.
/// Wayland übergeht sie ohnehin.
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn initial_position(
    attrs: winit::window::WindowAttributes,
    el: &winit::event_loop::ActiveEventLoop,
) -> winit::window::WindowAttributes {
    if !ENABLED.get() {
        return attrs;
    }
    let Some(WindowState { position: Some((x, y)), width, height, .. }) = RESTORE.get() else { return attrs };
    let monitors: Vec<_> = el.available_monitors().map(|m| native::monitor_rect(&m)).collect();
    if !monitors.is_empty() && !point_on_monitors(&monitors, (x, y), (width, height)) {
        return attrs;
    }
    attrs.with_position(native::to_position(x, y))
}

/// Fenster existiert, ist noch unsichtbar: Position setzen (macOS, Windows), wenn sie auf einem
/// Bildschirm liegt, und den Ausgangsstand festhalten.
pub(crate) fn apply_position(window: &Window) {
    if !ENABLED.get() {
        return;
    }
    #[cfg(any(target_os = "macos", windows))]
    if let Some(WindowState { position: Some((x, y)), width, height, .. }) = RESTORE.get()
        && on_some_monitor(window, (x, y), (width, height))
    {
        window.set_outer_position(native::to_position(x, y));
    }
    capture(window);
    // `capture` sieht das noch nicht maximierte Fenster – „maximiert“ aus der Datei bleibt bis `after_show`.
    if let (Some(mut cur), Some(saved)) = (CURRENT.get(), RESTORE.get()) {
        cur.maximized = saved.maximized;
        CURRENT.set(Some(cur));
    }
}

/// Fenster ist sichtbar (Start, `os::show_window`, Fokus): ab jetzt mitschreiben; Maximieren
/// nachholen (vorher würde Windows das Fenster ungefragt zeigen).
pub(crate) fn after_show(window: &Window) {
    SHOWN.set(true);
    if let Some(saved) = RESTORE.take()
        && saved.maximized
    {
        window.set_maximized(true);
    }
}

/// Fenster wird versteckt: letzten Stand festhalten und gleich schreiben.
pub(crate) fn before_hide(window: &Window) {
    if !ENABLED.get() {
        return;
    }
    track(window);
    SHOWN.set(false);
    write();
}

/// Nach `Moved`/`Resized`: Stand übernehmen, eine halbe Sekunde nach der letzten Änderung schreiben.
pub(crate) fn changed(window: &Window) {
    if !ENABLED.get() || !SHOWN.get() {
        return;
    }
    track(window);
    LAST_CHANGE.set(Some(Instant::now()));
    if !SAVE_PLANNED.replace(true) {
        velt_ui::set_timeout(SAVE_DELAY, save_when_quiet);
    }
}

fn save_when_quiet() {
    let quiet = LAST_CHANGE.get().map_or(SAVE_DELAY, |t| t.elapsed());
    if quiet < SAVE_DELAY {
        velt_ui::set_timeout(SAVE_DELAY - quiet, save_when_quiet);
        return;
    }
    SAVE_PLANNED.set(false);
    write();
}

/// Stand des sichtbaren Fensters übernehmen.
fn track(window: &Window) {
    if SHOWN.get() {
        capture(window);
    }
}

/// Normale Grenzen nur übernehmen, solange das Fenster normal ist.
fn capture(window: &Window) {
    if !ENABLED.get() || window.is_minimized() == Some(true) || window.fullscreen().is_some() {
        return;
    }
    let maximized = window.is_maximized();
    let mut s = CURRENT.get().unwrap_or(WindowState { width: 0.0, height: 0.0, position: None, maximized });
    s.maximized = maximized;
    if !maximized {
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        s.width = size.width as f32;
        s.height = size.height as f32;
        s.position = native::position(window).or(s.position);
    }
    if s.width >= 1.0 && s.height >= 1.0 {
        CURRENT.set(Some(s));
    }
}

/// Beim Beenden: letzten Stand schreiben.
pub(crate) fn save() {
    if !ENABLED.get() {
        return;
    }
    crate::desktop::with_window(track);
    write();
}

/// Stand schreiben, wenn er sich geändert hat (atomar über eine temporäre Datei).
fn write() {
    let (Some(state), Some(path)) = (CURRENT.get(), path()) else { return };
    if WRITTEN.get() == Some(state) {
        return;
    }
    match crate::desktop::write_atomic(&path, render(&state).as_bytes()) {
        Ok(()) => WRITTEN.set(Some(state)),
        Err(e) => eprintln!("velt: Fensterzustand nicht gespeichert ({e})"),
    }
}

/// Liegt der Titelleisten-Bereich des Fensters auf einem angeschlossenen Bildschirm?
#[cfg(any(target_os = "macos", windows))]
fn on_some_monitor(window: &Window, (x, y): (i32, i32), (w, h): (f32, f32)) -> bool {
    let monitors: Vec<_> = window.available_monitors().map(|m| native::monitor_rect(&m)).collect();
    if monitors.is_empty() {
        return true; // unbekannt (z. B. Wayland) – nicht verwerfen
    }
    point_on_monitors(&monitors, (x, y), (w, h))
}

/// Prüfpunkt ein Stück innerhalb der linken oberen Ecke (Titelleiste zum Greifen).
fn point_on_monitors(monitors: &[(i32, i32, i32, i32)], (x, y): (i32, i32), (w, h): (f32, f32)) -> bool {
    let px = x.saturating_add((w / 2.0).min(40.0) as i32);
    let py = y.saturating_add((h / 2.0).min(12.0) as i32);
    monitors.iter().any(|&(mx, my, mw, mh)| px >= mx && px < mx + mw && py >= my && py < my + mh)
}

fn render(s: &WindowState) -> String {
    let mut out = format!("{{\n  \"width\": {},\n  \"height\": {},\n", s.width, s.height);
    if let Some((x, y)) = s.position {
        out.push_str(&format!("  \"x\": {x},\n  \"y\": {y},\n"));
    }
    out.push_str(&format!("  \"maximized\": {}\n}}\n", s.maximized));
    out
}

/// Liest das eigene flache JSON (Zahlen und Wahrheitswerte); alles Unlesbare ergibt `None`.
fn parse(text: &str) -> Option<WindowState> {
    let body = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (mut w, mut h, mut x, mut y, mut maximized) = (None, None, None, None, false);
    for part in body.split(',').filter(|p| !p.trim().is_empty()) {
        let (k, v) = part.split_once(':')?;
        let v = v.trim();
        match k.trim().trim_matches('"') {
            "width" => w = v.parse::<f32>().ok(),
            "height" => h = v.parse::<f32>().ok(),
            "x" => x = v.parse::<i32>().ok(),
            "y" => y = v.parse::<i32>().ok(),
            "maximized" => maximized = v == "true",
            _ => {}
        }
    }
    let (width, height) = (w?, h?);
    if !(width.is_finite() && height.is_finite() && width >= 1.0 && height >= 1.0) {
        return None;
    }
    Some(WindowState { width, height, position: x.zip(y), maximized })
}

/// macOS: logische Punkte (ein Koordinatenraum über alle Monitore).
#[cfg(target_os = "macos")]
mod native {
    use winit::dpi::{LogicalPosition, Position};
    use winit::monitor::MonitorHandle;
    use winit::window::Window;

    pub(super) fn position(window: &Window) -> Option<(i32, i32)> {
        let p = window.outer_position().ok()?.to_logical::<f64>(window.scale_factor());
        Some((p.x.round() as i32, p.y.round() as i32))
    }

    pub(super) fn to_position(x: i32, y: i32) -> Position {
        Position::Logical(LogicalPosition::new(x as f64, y as f64))
    }

    pub(super) fn monitor_rect(m: &MonitorHandle) -> (i32, i32, i32, i32) {
        let scale = m.scale_factor();
        let p = m.position().to_logical::<f64>(scale);
        let s = m.size().to_logical::<f64>(scale);
        (p.x as i32, p.y as i32, s.width as i32, s.height as i32)
    }
}

/// Windows/X11: physische Pixel (so rechnen beide Systeme selbst).
#[cfg(not(target_os = "macos"))]
mod native {
    use winit::dpi::{PhysicalPosition, Position};
    use winit::monitor::MonitorHandle;
    use winit::window::Window;

    pub(super) fn position(window: &Window) -> Option<(i32, i32)> {
        let p = window.outer_position().ok()?;
        Some((p.x, p.y))
    }

    pub(super) fn to_position(x: i32, y: i32) -> Position {
        Position::Physical(PhysicalPosition::new(x, y))
    }

    pub(super) fn monitor_rect(m: &MonitorHandle) -> (i32, i32, i32, i32) {
        let (p, s) = (m.position(), m.size());
        (p.x, p.y, s.width as i32, s.height as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let s = WindowState { width: 1100.5, height: 720.0, position: Some((-1200, 80)), maximized: true };
        assert_eq!(parse(&render(&s)), Some(s));
        let no_pos = WindowState { position: None, maximized: false, ..s };
        assert_eq!(parse(&render(&no_pos)), Some(no_pos));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("{}"), None);
        assert_eq!(parse("{\"width\": 0, \"height\": 10}"), None);
        assert_eq!(parse("{\"width\": NaN, \"height\": 10}"), None);
        assert_eq!(parse("[1, 2]"), None);
        // Unbekannte Felder stören nicht, kaputte Position wird verworfen.
        let s = parse("{\"width\": 800, \"height\": 600, \"x\": 1.5, \"y\": 3, \"zoom\": 2}").unwrap();
        assert_eq!(s.position, None);
        assert_eq!((s.width, s.height, s.maximized), (800.0, 600.0, false));
    }

    #[test]
    fn position_must_be_on_a_monitor() {
        let monitors = [(0, 0, 1920, 1080), (1920, 0, 2560, 1440)];
        assert!(point_on_monitors(&monitors, (100, 100), (800.0, 600.0)));
        assert!(point_on_monitors(&monitors, (2000, 50), (800.0, 600.0)));
        // Rechts außerhalb (Monitor abgesteckt) und oberhalb des Bildschirms.
        assert!(!point_on_monitors(&monitors, (5000, 100), (800.0, 600.0)));
        assert!(!point_on_monitors(&monitors, (100, -500), (800.0, 600.0)));
        // Ein Stück links aus dem Bild ragend ist in Ordnung, solange die Titelleiste greifbar bleibt.
        assert!(point_on_monitors(&monitors, (-30, 10), (800.0, 600.0)));
    }
}
