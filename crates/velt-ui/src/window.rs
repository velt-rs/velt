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
//! Die Shell führt die Wünsche aus (öffnen, schließen, nach vorn holen, Titel) – im nächsten
//! Durchlauf der Ereignisschleife, also nie mitten in einem Handler.

use std::cell::{Cell, RefCell};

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

    /// Zeigt das Fenster und holt es nach vorn (auch ein verstecktes Hauptfenster).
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

    /// Ist das Fenster offen (bzw. schon zum Öffnen angefragt)? Das Hauptfenster ist es immer,
    /// auch versteckt. Öffnet oder schließt ein Fenster, bauen alle Views einmal neu – eine View,
    /// die das hier liest, zeigt also immer den aktuellen Stand.
    pub fn is_open(self) -> bool {
        self.is_main() || with_registry(|r| r.open.iter().any(|e| e.handle == self.0))
    }
}

/// Ein weiteres Fenster: Titel, Größe, Verhalten. Geöffnet wird es mit [`open_window`].
#[derive(Clone, Debug)]
pub struct Window {
    title: String,
    size: (f32, f32),
    min_size: Option<(f32, f32)>,
    resizable: bool,
    id: Option<String>,
}

impl Window {
    /// Fenster mit Titel (Vorgabe 640 × 480 pt, in der Größe veränderbar).
    pub fn new(title: impl Into<String>) -> Window {
        Window { title: title.into(), size: (640.0, 480.0), min_size: None, resizable: true, id: None }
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

    /// Für die Shell: die Einstellungen als Felder.
    #[doc(hidden)]
    pub fn parts(&self) -> WindowParts<'_> {
        WindowParts {
            title: &self.title,
            size: self.size,
            min_size: self.min_size,
            resizable: self.resizable,
            id: self.id.as_deref(),
        }
    }
}

/// Die Einstellungen eines [`Window`] (für die Shell).
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct WindowParts<'a> {
    pub title: &'a str,
    pub size: (f32, f32),
    pub min_size: Option<(f32, f32)>,
    pub resizable: bool,
    pub id: Option<&'a str>,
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
        r.open.push(Entry { handle: h.0, id: window.id.clone(), title: window.title.clone() });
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

/// Offene weitere Fenster mit Kennung und Titel (ohne das Hauptfenster).
#[doc(hidden)]
pub fn open_windows() -> Vec<(WindowHandle, Option<String>, String)> {
    with_registry(|r| r.open.iter().map(|e| (WindowHandle(e.handle), e.id.clone(), e.title.clone())).collect())
}

struct Entry {
    handle: u32,
    id: Option<String>,
    title: String,
}

#[derive(Default)]
struct Registry {
    next: u32,
    open: Vec<Entry>,
    requests: Vec<WindowRequest>,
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
        assert!(!has_window_requests());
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
