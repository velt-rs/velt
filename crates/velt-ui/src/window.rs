//! Mehrere Fenster: [`open_window`] öffnet ein weiteres Fenster mit eigener View. Alle Fenster
//! laufen auf demselben UI-Thread und teilen sich Signals, Theme und Sprache; jedes hat sein eigenes
//! Layout, Fokus, Hover, Hook-Zustand und seinen eigenen Screenreader-Baum.
//!
//! ```ignore
//! let settings = open_window(Window::new("Einstellungen").id("settings").size(480.0, 360.0), move |_cx| {
//!     col().p(24.0).child(switch(dark)).child(button("Fertig").on_click(|_| current_window().close()))
//! });
//! ```
//!
//! Die Shell führt die Wünsche aus (öffnen, schließen, nach vorn holen, Titel, immer oben) – im
//! nächsten Durchlauf der Ereignisschleife, also nie mitten in einem Handler.
//!
//! Platzierung (`monitor`, `centered`, `position`), „immer oben“, Rahmen, Symbol und Vollbild
//! gelten schon, bevor das Fenster zum ersten Mal sichtbar wird – kein Springen, kein Flackern.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

pub use raw_window_handle;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

use crate::element::Element;
use crate::input::{WindowAction, WindowMetrics};
use crate::ui::Cx;

/// Ein Fenster der App: das Hauptfenster ([`WindowHandle::MAIN`]) oder eines aus [`open_window`].
/// `Copy`, darf in Handlern und Signals stecken; nach dem Schließen tun die Methoden nichts mehr.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowHandle(u32);

/// View-Funktion eines Fensters.
pub type WindowView = Box<dyn FnMut(&mut Cx) -> Element>;

impl WindowHandle {
    /// Das Hauptfenster (die View aus `App::new`).
    pub const MAIN: WindowHandle = WindowHandle(0);

    /// Ist das das Hauptfenster?
    pub fn is_main(self) -> bool {
        self.0 == 0
    }

    /// Laufende Nummer (Hauptfenster 0, danach 1, 2, … – nie wiederverwendet).
    pub fn index(self) -> u32 {
        self.0
    }

    /// Griff zu einer laufenden Nummer (Devtools: `--window 2`).
    #[doc(hidden)]
    pub fn from_index(index: u32) -> WindowHandle {
        WindowHandle(index)
    }

    /// Schließt das Fenster. Beim Hauptfenster heißt das dasselbe wie der Schließen-Knopf: die App
    /// endet – oder versteckt sich mit `App::hide_on_close(true)`.
    pub fn close(self) {
        if self.is_main() {
            push_action(0, WindowAction::Close);
            return;
        }
        let was_open = with_registry(|r| {
            let before = r.open.len();
            r.open.retain(|e| e.handle != self.0);
            let was_open = r.open.len() != before;
            if was_open {
                r.requests.push(WindowRequest::Close(self));
            }
            was_open
        });
        if was_open {
            // Views, die `is_open()` lesen, bauen neu.
            velt_core::mark_dirty();
            crate::ui::request_frame();
        }
    }

    /// Zeigt das Fenster und holt es nach vorn – auch vor die Fenster anderer Apps und auch ein
    /// verstecktes oder minimiertes Hauptfenster. (Wayland erlaubt das nicht; dort hebt der
    /// Compositor das Fenster nur hervor.)
    pub fn focus(self) {
        if self.is_open() {
            with_registry(|r| r.requests.push(WindowRequest::Focus(self)));
        }
    }

    /// Ändert den Fenstertitel.
    pub fn set_title(self, title: impl Into<String>) {
        let title = title.into();
        with_registry(|r| {
            if let Some(e) = r.open.iter_mut().find(|e| e.handle == self.0) {
                e.title.clone_from(&title);
            } else if !self.is_main() {
                return; // schon zu
            }
            r.requests.push(WindowRequest::SetTitle(self, title));
        });
    }

    /// Hält das Fenster über allen anderen Fenstern, auch über denen anderer Apps (`true`), oder
    /// gibt es wieder frei (`false`). Für das Öffnen: [`Window::always_on_top`].
    pub fn set_always_on_top(self, on: bool) {
        let changed = with_registry(|r| {
            let flag = if self.is_main() {
                &mut r.main_on_top
            } else if let Some(e) = r.open.iter_mut().find(|e| e.handle == self.0) {
                &mut e.on_top
            } else {
                return false; // schon zu
            };
            let changed = std::mem::replace(flag, on) != on;
            r.requests.push(WindowRequest::SetAlwaysOnTop(self, on));
            changed
        });
        // Views, die `is_always_on_top()` lesen, bauen neu; der Frame führt den Wunsch aus.
        if changed {
            velt_core::mark_dirty();
        }
        crate::ui::request_frame();
    }

    /// Liegt das Fenster immer oben ([`Window::always_on_top`], [`set_always_on_top`](Self::set_always_on_top))?
    /// Auch in `velt::testing` und headless abfragbar.
    pub fn is_always_on_top(self) -> bool {
        with_registry(|r| {
            if self.is_main() { r.main_on_top } else { r.open.iter().any(|e| e.handle == self.0 && e.on_top) }
        })
    }

    /// Das native Fenster für eigene Systemaufrufe (raw-window-handle 0.6, auch als
    /// `velt::raw_window_handle`): HWND unter Windows, NSView unter macOS, X11-Fenster bzw.
    /// Wayland-Oberfläche unter Linux. `None`, solange das Fenster noch nicht existiert (ein
    /// gerade angefragtes Fenster: erst in [`Window::on_open`]), nachdem es zu ist, headless und
    /// in `velt::testing`. Nur auf dem UI-Thread benutzen und nicht über das Schließen hinaus
    /// aufheben.
    pub fn raw_window_handle(self) -> Option<RawWindowHandle> {
        with_registry(|r| r.raw.iter().find(|(h, ..)| *h == self.0).map(|(_, w, _)| *w))
    }

    /// Die zugehörige Verbindung zum Fenstersystem (`RawDisplayHandle`), wie
    /// [`raw_window_handle`](Self::raw_window_handle).
    pub fn raw_display_handle(self) -> Option<RawDisplayHandle> {
        with_registry(|r| r.raw.iter().find(|(h, ..)| *h == self.0).map(|(.., d)| *d))
    }

    /// Ist das Fenster offen (bzw. schon zum Öffnen angefragt)? Das Hauptfenster ist es immer,
    /// auch versteckt. Öffnet oder schließt ein Fenster, bauen alle Views einmal neu – eine View,
    /// die das hier liest, zeigt also immer den aktuellen Stand.
    pub fn is_open(self) -> bool {
        self.is_main() || with_registry(|r| r.open.iter().any(|e| e.handle == self.0))
    }
}

/// Ein weiteres Fenster: Titel, Größe, Platz, Verhalten. Geöffnet wird es mit [`open_window`].
/// Alles hier gilt schon, bevor das Fenster zum ersten Mal sichtbar wird.
#[derive(Clone, Debug)]
pub struct Window {
    title: String,
    size: (f32, f32),
    min_size: Option<(f32, f32)>,
    resizable: bool,
    id: Option<String>,
    monitor: Option<usize>,
    position: Option<(f32, f32)>,
    centered: bool,
    always_on_top: bool,
    decorations: bool,
    custom_titlebar: bool,
    skip_taskbar: bool,
    fullscreen: bool,
    icon: Option<Arc<[u8]>>,
    on_open: Option<OnOpen>,
}

/// Rückruf aus [`Window::on_open`].
#[derive(Clone)]
struct OnOpen(Rc<dyn Fn(WindowHandle)>);

impl std::fmt::Debug for OnOpen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OnOpen(..)")
    }
}

impl Default for Window {
    fn default() -> Window {
        Window::new("")
    }
}

impl Window {
    /// Fenster mit Titel (Vorgabe 640 × 480 pt, in der Größe veränderbar, das System wählt den Platz).
    pub fn new(title: impl Into<String>) -> Window {
        Window {
            title: title.into(),
            size: (640.0, 480.0),
            min_size: None,
            resizable: true,
            id: None,
            monitor: None,
            position: None,
            centered: false,
            always_on_top: false,
            decorations: true,
            custom_titlebar: false,
            skip_taskbar: false,
            fullscreen: false,
            icon: None,
            on_open: None,
        }
    }

    /// Innere Größe in pt.
    pub fn size(mut self, w: f32, h: f32) -> Window {
        self.size = (w, h);
        self
    }

    /// Kleinste innere Größe in pt.
    pub fn min_size(mut self, w: f32, h: f32) -> Window {
        self.min_size = Some((w, h));
        self
    }

    /// Lässt sich die Größe ändern? (Vorgabe `true`; `false` auch ohne Zoom-Knopf.)
    pub fn resizable(mut self, on: bool) -> Window {
        self.resizable = on;
        self
    }

    /// Feste Kennung, z. B. `"settings"`:
    /// - Ist schon ein Fenster mit dieser Kennung offen, holt [`open_window`] es nach vorn,
    ///   statt ein zweites zu öffnen (Einstellungen, Über, Inspector …).
    /// - Mit `App::remember_window_state()` merkt sich die App die Position je Kennung, bei
    ///   veränderbarer Größe auch die Größe.
    /// - `velt devtools --window settings` wählt das Fenster.
    pub fn id(mut self, id: impl Into<String>) -> Window {
        self.id = Some(id.into());
        self
    }

    /// Auf diesem Bildschirm öffnen: Index in `os::monitors()` (0 = Hauptbildschirm, dann von
    /// links nach rechts). Ohne [`position`](Self::position) mittig in dessen Arbeitsbereich (ohne
    /// Taskleiste, Dock, Menüleiste). Ein Index hinter dem letzten Bildschirm meint den letzten –
    /// ein abgesteckter Monitor lässt das Fenster also nicht im Nichts öffnen.
    pub fn monitor(mut self, index: usize) -> Window {
        self.monitor = Some(index);
        self
    }

    /// Mittig im Arbeitsbereich öffnen – des Bildschirms aus [`monitor`](Self::monitor), sonst des
    /// Hauptbildschirms. Ein Fenster, das größer als der Arbeitsbereich ist, beginnt oben links darin.
    pub fn centered(mut self) -> Window {
        self.centered = true;
        self.position = None;
        self
    }

    /// Linke obere Ecke des Fensters (samt Rahmen) in pt, gemessen ab der linken oberen Ecke des
    /// Bildschirms aus [`monitor`](Self::monitor) – sonst des Hauptbildschirms, dann sind es
    /// einfach Desktop-Koordinaten. Wayland lässt Apps ihre Fenster nicht platzieren.
    pub fn position(mut self, x: f32, y: f32) -> Window {
        self.position = Some((x, y));
        self.centered = false;
        self
    }

    /// Über allen anderen Fenstern bleiben, auch über denen anderer Apps (Vorgabe `false`).
    /// Zur Laufzeit: [`WindowHandle::set_always_on_top`].
    pub fn always_on_top(mut self, on: bool) -> Window {
        self.always_on_top = on;
        self
    }

    /// Mit Titelleiste und Rahmen des Systems (Vorgabe `true`). `false`: nur der Inhalt –
    /// Ziehen dann mit `window_action(WindowAction::Drag)` aus einem eigenen Griff.
    pub fn decorations(mut self, on: bool) -> Window {
        self.decorations = on;
        self
    }

    /// Eigene Titelleiste. Unter Windows fehlt die des Systems, das Fenster behält aber Schatten,
    /// runde Ecken (Windows 11) und lässt sich an den Kanten in der Größe ändern. Die Leiste
    /// zeichnet die App: ziehen mit `drag_window()` (Doppelklick maximiert), die Knöpfe mit
    /// [`window_action`](crate::window_action) (`Minimize`, `ToggleMaximize`, `Close`);
    /// [`WindowMetrics::maximized`](crate::WindowMetrics::maximized) sagt, welches Symbol der
    /// mittlere Knopf zeigt. macOS hat die Titelleiste ohnehin im Inhalt (die Ampeln bleiben),
    /// Linux behält die des Systems.
    pub fn custom_titlebar(mut self, on: bool) -> Window {
        self.custom_titlebar = on;
        self
    }

    /// Windows: kein Eintrag in der Taskleiste (Hinweis- und Pausenfenster). macOS zeigt Fenster
    /// ohnehin nicht einzeln an; Linux ignoriert es.
    pub fn skip_taskbar(mut self, on: bool) -> Window {
        self.skip_taskbar = on;
        self
    }

    /// Randloses Vollbild auf dem Bildschirm aus [`monitor`](Self::monitor) (sonst dem
    /// Hauptbildschirm). Unter macOS ohne eigenen Space – das Fenster deckt den Bildschirm ab.
    pub fn fullscreen(mut self, on: bool) -> Window {
        self.fullscreen = on;
        self
    }

    /// Fenstersymbol als PNG (oder JPEG), z. B. `include_bytes!("icon.png")`, ideal 256 × 256
    /// Pixel: Windows zeigt es in Titelleiste, Taskleiste und Alt+Tab, X11 in der Fensterliste.
    /// Ohne Angabe gilt das Symbol der App (`App::icon`, unter Windows sonst das in die `.exe`
    /// eingebettete). macOS-Fenster haben keine eigenen Symbole.
    pub fn icon(mut self, png: &[u8]) -> Window {
        self.icon = Some(Arc::from(png));
        self
    }

    /// Läuft einmal, sobald das Fenster offen ist: angelegt, erster Frame gezeichnet, sichtbar.
    /// Ab hier liefern [`WindowHandle::raw_window_handle`] und `current_window()` dieses Fenster –
    /// der Ort für eigene Systemaufrufe. Für Platz, „immer oben“ & Co. braucht es ihn nicht: die
    /// gelten schon vor dem ersten Zeigen.
    pub fn on_open(mut self, f: impl Fn(WindowHandle) + 'static) -> Window {
        self.on_open = Some(OnOpen(Rc::new(f)));
        self
    }

    /// Für die Shell: die Einstellungen als Felder.
    #[doc(hidden)]
    pub fn parts(&self) -> WindowParts<'_> {
        WindowParts {
            title: &self.title,
            size: self.size,
            min_size: self.min_size,
            resizable: self.resizable,
            id: self.id.as_deref(),
            monitor: self.monitor,
            position: self.position,
            centered: self.centered,
            always_on_top: self.always_on_top,
            decorations: self.decorations,
            custom_titlebar: self.custom_titlebar,
            skip_taskbar: self.skip_taskbar,
            fullscreen: self.fullscreen,
            icon: self.icon.as_deref(),
            on_open: self.on_open.as_ref().map(|f| &f.0),
        }
    }
}

/// Die Einstellungen eines [`Window`] (für die Shell).
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct WindowParts<'a> {
    pub title: &'a str,
    pub size: (f32, f32),
    pub min_size: Option<(f32, f32)>,
    pub resizable: bool,
    pub id: Option<&'a str>,
    pub monitor: Option<usize>,
    pub position: Option<(f32, f32)>,
    pub centered: bool,
    pub always_on_top: bool,
    pub decorations: bool,
    pub custom_titlebar: bool,
    pub skip_taskbar: bool,
    pub fullscreen: bool,
    pub icon: Option<&'a [u8]>,
    pub on_open: Option<&'a Rc<dyn Fn(WindowHandle)>>,
}

/// Öffnet ein weiteres Fenster mit eigener View und liefert seinen Griff. Die View läuft wie die
/// des Hauptfensters: Sie baut neu, sobald sich ein gelesenes Signal ändert – Signals von außen
/// (per `move` hineingereicht) teilen sich beide Fenster.
///
/// Mit [`Window::id`] gibt es das Fenster höchstens einmal: ein zweiter Aufruf holt das offene
/// nach vorn und liefert dessen Griff. Geht vor `App::run` (öffnet dann mit dem Hauptfenster) und
/// in jedem Handler; geöffnet wird im nächsten Durchlauf der Ereignisschleife.
pub fn open_window(window: Window, view: impl FnMut(&mut Cx) -> Element + 'static) -> WindowHandle {
    let existing = window.id.as_deref().and_then(|id| {
        with_registry(|r| r.open.iter().find(|e| e.id.as_deref() == Some(id)).map(|e| WindowHandle(e.handle)))
    });
    if let Some(h) = existing {
        h.focus();
        return h;
    }
    let handle = with_registry(|r| {
        r.next += 1;
        let h = WindowHandle(r.next);
        r.open.push(Entry {
            handle: h.0,
            id: window.id.clone(),
            title: window.title.clone(),
            on_top: window.always_on_top,
        });
        r.requests.push(WindowRequest::Open { handle: h, window, view: Box::new(view) });
        h
    });
    velt_core::mark_dirty();
    crate::ui::request_frame();
    handle
}

/// Das Fenster, dessen View, Handler oder Timer gerade läuft (sonst das Hauptfenster). Ein Knopf
/// schließt so sein eigenes Fenster: `current_window().close()`.
pub fn current_window() -> WindowHandle {
    WindowHandle(CURRENT.with(Cell::get))
}

// ====================================================================== Für die Shell

/// Ein Wunsch an die Shell (in der Reihenfolge der Aufrufe auszuführen).
#[doc(hidden)]
pub enum WindowRequest {
    Open { handle: WindowHandle, window: Window, view: WindowView },
    Close(WindowHandle),
    Focus(WindowHandle),
    SetTitle(WindowHandle, String),
    SetAlwaysOnTop(WindowHandle, bool),
}

/// Liegen Wünsche an die Shell vor? (Billig: eine Längenabfrage.)
#[doc(hidden)]
pub fn has_window_requests() -> bool {
    with_registry(|r| !r.requests.is_empty())
}

/// Wünsche an die Shell abholen.
#[doc(hidden)]
pub fn take_window_requests() -> Vec<WindowRequest> {
    with_registry(|r| std::mem::take(&mut r.requests))
}

/// Die Shell meldet: das Fenster ist zu (Schließen-Knopf, ⌘W, nicht zu öffnen).
#[doc(hidden)]
pub fn window_closed(handle: WindowHandle) {
    // Auch beim Abbau des Threads (Fenster fallen dann evtl. nach der Registry).
    let removed = REGISTRY.try_with(|r| {
        let mut r = r.borrow_mut();
        let before = r.open.len();
        r.open.retain(|e| e.handle != handle.0);
        r.raw.retain(|(h, ..)| *h != handle.0);
        r.open.len() != before
    });
    if removed == Ok(true) {
        // Views, die `is_open()` lesen, bauen neu.
        velt_core::mark_dirty();
    }
}

pub(crate) fn multiple() -> bool {
    REGISTRY.with(|r| !r.borrow().open.is_empty())
}

/// Die Shell meldet: das native Fenster existiert (`None`: es ist weg).
#[doc(hidden)]
pub fn set_raw_handles(handle: WindowHandle, raw: Option<(RawWindowHandle, RawDisplayHandle)>) {
    let _ = REGISTRY.try_with(|r| {
        let mut r = r.borrow_mut();
        r.raw.retain(|(h, ..)| *h != handle.0);
        if let Some((w, d)) = raw {
            r.raw.push((handle.0, w, d));
        }
    });
}

/// `App::always_on_top`: Ausgangszustand des Hauptfensters (ohne Wunsch an die Shell – die
/// setzt ihn beim Anlegen).
#[doc(hidden)]
pub fn set_main_always_on_top(on: bool) {
    with_registry(|r| r.main_on_top = on);
}

/// `f` im Kontext des Fensters `handle` ausführen (`current_window()` meint es) – für Rückrufe
/// der Shell wie [`Window::on_open`].
#[doc(hidden)]
pub fn in_window<R>(handle: WindowHandle, f: impl FnOnce() -> R) -> R {
    let _scope = Scope::handle_only(handle.0);
    f()
}

/// Offene weitere Fenster mit Kennung und Titel (ohne das Hauptfenster).
#[doc(hidden)]
pub fn open_windows() -> Vec<(WindowHandle, Option<String>, String)> {
    with_registry(|r| r.open.iter().map(|e| (WindowHandle(e.handle), e.id.clone(), e.title.clone())).collect())
}

struct Entry {
    handle: u32,
    id: Option<String>,
    title: String,
    on_top: bool,
}

#[derive(Default)]
struct Registry {
    next: u32,
    open: Vec<Entry>,
    requests: Vec<WindowRequest>,
    /// Hauptfenster immer oben?
    main_on_top: bool,
    /// Native Griffe der existierenden Fenster (nur im echten Fenster-Modus).
    raw: Vec<(u32, RawWindowHandle, RawDisplayHandle)>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
    /// Fenster, in dessen Kontext gerade Code läuft (0 = Hauptfenster bzw. keines).
    static CURRENT: Cell<u32> = const { Cell::new(0) };
}

fn with_registry<R>(f: impl FnOnce(&mut Registry) -> R) -> R {
    REGISTRY.with(|r| f(&mut r.borrow_mut()))
}

/// Während ein Fenster baut, zeichnet oder Ereignisse verteilt: [`current_window`] und
/// `window_metrics()` meinen dieses Fenster. Stellt beim Verlassen den vorigen Stand wieder her.
pub(crate) struct Scope {
    prev: u32,
    prev_metrics: Option<WindowMetrics>,
}

impl Scope {
    pub(crate) fn enter(handle: WindowHandle, metrics: WindowMetrics) -> Scope {
        let prev = CURRENT.with(|c| c.replace(handle.0));
        // Nur umschreiben, wenn es sich unterscheidet (ein einziges Fenster: nie).
        let prev_metrics = crate::ui::swap_window_metrics(metrics);
        Scope { prev, prev_metrics }
    }

    /// Nur das Fenster (Timer: dessen Metriken kennt hier niemand, die globalen bleiben).
    pub(crate) fn handle_only(handle: u32) -> Scope {
        let prev = CURRENT.with(|c| c.replace(handle));
        Scope { prev, prev_metrics: None }
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        CURRENT.with(|c| c.set(self.prev));
        if let Some(m) = self.prev_metrics {
            crate::ui::swap_window_metrics(m);
        }
    }
}

/// Fenster-Aktion für das Fenster `handle` vormerken.
pub(crate) fn push_action(handle: u32, a: WindowAction) {
    crate::ui::push_window_action(handle, a);
}

/// Fenster, in dessen Kontext gerade Code läuft (roh).
pub(crate) fn current_raw() -> u32 {
    CURRENT.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_focus_close_and_singletons() {
        let a = open_window(Window::new("Notiz"), |_| crate::element::div());
        let b = open_window(Window::new("Notiz"), |_| crate::element::div());
        assert_ne!(a, b);
        assert!(a.is_open() && b.is_open() && WindowHandle::MAIN.is_open());
        // Mit Kennung gibt es ein Fenster nur einmal: der zweite Aufruf holt das erste nach vorn.
        let s1 = open_window(Window::new("Einstellungen").id("settings"), |_| crate::element::div());
        let s2 = open_window(Window::new("Einstellungen").id("settings"), |_| crate::element::div());
        assert_eq!(s1, s2);
        a.set_title("Notiz 1");
        a.close();
        assert!(!a.is_open());
        let reqs = take_window_requests();
        let kinds: Vec<&str> = reqs
            .iter()
            .map(|r| match r {
                WindowRequest::Open { .. } => "open",
                WindowRequest::Close(_) => "close",
                WindowRequest::Focus(_) => "focus",
                WindowRequest::SetTitle(..) => "title",
                WindowRequest::SetAlwaysOnTop(..) => "top",
            })
            .collect();
        assert_eq!(kinds, ["open", "open", "open", "focus", "title", "close"]);
        assert!(!has_window_requests());
        // Die Shell meldet ein vom Nutzer geschlossenes Fenster.
        window_closed(b);
        assert!(!b.is_open());
        assert_eq!(open_windows().len(), 1);
        // Geschlossene Fenster: nichts mehr anfragen.
        b.close();
        b.focus();
        b.set_title("weg");
        b.set_always_on_top(true);
        assert!(!has_window_requests());
        assert!(!b.is_always_on_top());
    }

    #[test]
    fn always_on_top_from_builder_and_at_runtime() {
        let w = open_window(Window::new("Pause").always_on_top(true), |_| crate::element::div());
        assert!(w.is_always_on_top());
        w.set_always_on_top(false);
        assert!(!w.is_always_on_top());
        assert!(!WindowHandle::MAIN.is_always_on_top());
        WindowHandle::MAIN.set_always_on_top(true);
        assert!(WindowHandle::MAIN.is_always_on_top());
        let reqs = take_window_requests();
        let tops: Vec<(u32, bool)> = reqs
            .iter()
            .filter_map(|r| match r {
                WindowRequest::SetAlwaysOnTop(h, on) => Some((h.index(), *on)),
                _ => None,
            })
            .collect();
        assert_eq!(tops, [(w.index(), false), (0, true)]);
        // Ohne natives Fenster (Tests, headless) gibt es keinen Griff.
        assert!(w.raw_window_handle().is_none());
    }

    #[test]
    fn placement_options_are_exclusive_and_reach_the_shell() {
        let w = Window::new("Pause").monitor(1).position(10.0, 20.0).centered();
        let p = w.parts();
        assert_eq!((p.monitor, p.position, p.centered), (Some(1), None, true));
        let w = w.position(5.0, 6.0).decorations(false).skip_taskbar(true).icon(&[1, 2, 3]);
        let p = w.parts();
        assert_eq!((p.position, p.centered, p.decorations, p.skip_taskbar), (Some((5.0, 6.0)), false, false, true));
        assert_eq!(p.icon, Some(&[1u8, 2, 3][..]));
        let seen = Rc::new(Cell::new(0));
        let s = seen.clone();
        let w = Window::new("x").on_open(move |h| s.set(h.index()));
        let f = w.parts().on_open.cloned().expect("Rückruf");
        in_window(WindowHandle(4), || f(current_window()));
        assert_eq!(seen.get(), 4);
        assert_eq!(current_window(), WindowHandle::MAIN);
    }

    #[test]
    fn current_window_follows_the_scope() {
        assert_eq!(current_window(), WindowHandle::MAIN);
        {
            let _s = Scope::enter(WindowHandle(7), WindowMetrics::default());
            assert_eq!(current_window(), WindowHandle(7));
        }
        assert_eq!(current_window(), WindowHandle::MAIN);
    }
}
