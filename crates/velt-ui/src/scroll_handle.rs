//! Programmgesteuertes Scrollen: ein [`ScrollHandle`] hängt an einem `scroll()` oder einer
//! `virtual_list(..)` und kann sie verschieben (z. B. die per Tastatur gewählte Zeile ins Bild
//! holen) sowie die zuletzt gelayoutete Position lesen.
//!
//! ```ignore
//! let list = use_scroll_handle();
//! virtual_list(10_000, 32.0, row).scroll_handle(list);
//! list.reveal_row(active); // in einem Tasten-Handler
//! ```

use std::cell::{Cell, RefCell};
use velt_core::FxHashMap;

use crate::state::ScrollState;

/// Ausstehender Scroll-Wunsch (wird im nächsten Layout angewendet).
#[derive(Clone, Debug, PartialEq)]
enum Request {
    /// Absolute Position (Inhaltskoordinaten, pt).
    Offset(f64),
    /// Bereich `[top, top + height]` mit möglichst kleiner Bewegung sichtbar machen.
    Reveal { top: f64, height: f64 },
    /// Zeile einer virtuellen Liste sichtbar machen (Zeilenhöhe kennt erst das Layout).
    Row(usize),
    /// Element mit dieser `test_id` an den oberen Rand (mit Abstand); löst das Layout auf.
    Id(String, f32),
}

/// Zuletzt gelayoutete Werte.
#[derive(Clone, Copy, Debug, Default)]
struct Metrics {
    offset: f64,
    viewport: f32,
    content: f32,
}

#[derive(Default)]
struct Entry {
    pending: Option<Request>,
    metrics: Metrics,
}

thread_local! {
    static HANDLES: RefCell<FxHashMap<u64, Entry>> = RefCell::new(FxHashMap::default());
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

/// Griff für eine Scroll-Fläche oder virtuelle Liste (`Copy`, 8 Byte).
///
/// Einmal erzeugen (`use_scroll_handle()` in einer Komponente oder `ScrollHandle::new()` in
/// `main()`), mit `.scroll_handle(h)` anhängen und aus Handlern heraus benutzen. Wünsche wirken
/// im nächsten Frame; die Lesefunktionen liefern die Werte des letzten Layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScrollHandle(u64);

impl Default for ScrollHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollHandle {
    /// Neuer, eindeutiger Griff.
    pub fn new() -> Self {
        ScrollHandle(NEXT_ID.with(|n| {
            let id = n.get();
            n.set(id + 1);
            id
        }))
    }

    fn request(self, r: Request) {
        HANDLES.with(|h| h.borrow_mut().entry(self.0).or_default().pending = Some(r));
        // Neues Layout erzwingen, auch wenn sich sonst nichts ändert.
        velt_core::mark_dirty();
    }

    fn metrics(self) -> Metrics {
        HANDLES.with(|h| h.borrow().get(&self.0).map(|e| e.metrics).unwrap_or_default())
    }

    /// Sofort an eine Position springen (pt vom Inhaltsanfang).
    pub fn scroll_to(self, offset: f32) {
        self.request(Request::Offset(offset as f64));
    }

    /// Ganz nach oben.
    pub fn scroll_to_top(self) {
        self.request(Request::Offset(0.0));
    }

    /// Ganz nach unten.
    pub fn scroll_to_bottom(self) {
        self.request(Request::Offset(f64::MAX));
    }

    /// Den Bereich `[top, top + height]` (Inhaltskoordinaten) mit möglichst kleiner Bewegung zeigen.
    pub fn reveal(self, top: f32, height: f32) {
        self.request(Request::Reveal { top: top as f64, height: height.max(0.0) as f64 });
    }

    /// Das Element mit dieser `.test_id(..)` an den oberen Rand holen, `margin` pt darunter (z. B.
    /// „zur Nachricht springen“). Gibt es das Element im nächsten Layout nicht, passiert nichts.
    pub fn scroll_to_id(self, test_id: &str, margin: f32) {
        self.request(Request::Id(test_id.to_string(), margin));
    }

    /// Zeile `index` einer `virtual_list` sichtbar machen (für Tastatur-Navigation).
    pub fn reveal_row(self, index: usize) {
        self.request(Request::Row(index));
    }

    /// Aktuelle Scroll-Position in pt (letztes Layout).
    pub fn offset(self) -> f32 {
        self.metrics().offset as f32
    }

    /// Sichtbare Höhe in pt (letztes Layout).
    pub fn viewport_height(self) -> f32 {
        self.metrics().viewport
    }

    /// Gesamthöhe des Inhalts in pt (letztes Layout).
    pub fn content_height(self) -> f32 {
        self.metrics().content
    }
}

/// Stabiler [`ScrollHandle`] für diese Aufrufstelle (gleiche Regeln wie `use_state`).
#[track_caller]
pub fn use_scroll_handle() -> ScrollHandle {
    crate::component::use_state(ScrollHandle::new).get()
}

/// Offener „zu `test_id` scrollen“-Wunsch: herausnehmen, damit das Layout ihn auflöst.
pub(crate) fn take_id_request(handle: ScrollHandle) -> Option<(String, f32)> {
    HANDLES.with(|h| {
        let mut h = h.borrow_mut();
        let e = h.get_mut(&handle.0)?;
        match e.pending.take() {
            Some(Request::Id(id, margin)) => Some((id, margin)),
            other => {
                e.pending = other;
                None
            }
        }
    })
}

/// Aufgelöster Wunsch als Position (ohne neues Layout anzustoßen – es läuft gerade).
pub(crate) fn set_offset_request(handle: ScrollHandle, offset: f32) {
    HANDLES.with(|h| h.borrow_mut().entry(handle.0).or_default().pending = Some(Request::Offset(offset as f64)));
}

/// Neue Position für einen Wunsch (ungeklemmt; `None` = nichts zu tun).
fn target_for(req: Request, offset: f64, viewport: f64, row_h: Option<f64>) -> Option<f64> {
    let (top, height) = match req {
        Request::Offset(o) => return Some(o),
        // Unaufgelöst (Element nicht gefunden): nichts tun.
        Request::Id(..) => return None,
        Request::Reveal { top, height } => (top, height),
        Request::Row(i) => {
            let h = row_h?;
            (i as f64 * h, h)
        }
    };
    if top < offset {
        Some(top)
    } else if top + height > offset + viewport {
        Some((top + height - viewport).min(top))
    } else {
        None
    }
}

/// Vom Layout aufgerufen, nachdem `st.max`/`st.viewport` feststehen: offenen Wunsch anwenden
/// und die Werte für die Lesefunktionen merken. `row_h` nur bei virtuellen Listen.
pub(crate) fn sync(handle: ScrollHandle, st: &mut ScrollState, row_h: Option<f32>) {
    HANDLES.with(|h| {
        let mut h = h.borrow_mut();
        let e = h.entry(handle.0).or_default();
        if let Some(req) = e.pending.take() {
            let row_h = row_h.map(|r| r as f64).filter(|r| *r > 0.0);
            if let Some(t) = target_for(req, st.offset.clamp(0.0, st.max), st.viewport as f64, row_h) {
                st.offset = t.clamp(0.0, st.max.max(0.0));
                st.target = None;
                st.velocity = 0.0;
            }
        }
        e.metrics = Metrics { offset: st.offset, viewport: st.viewport, content: st.content };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_moves_minimally() {
        // Schon sichtbar → nichts tun.
        assert_eq!(target_for(Request::Reveal { top: 40.0, height: 20.0 }, 0.0, 100.0, None), None);
        // Oberhalb → Oberkante an den Anfang.
        assert_eq!(target_for(Request::Reveal { top: 10.0, height: 20.0 }, 50.0, 100.0, None), Some(10.0));
        // Unterhalb → Unterkante an das Ende.
        assert_eq!(target_for(Request::Reveal { top: 180.0, height: 20.0 }, 0.0, 100.0, None), Some(100.0));
        // Höher als der Viewport → Oberkante gewinnt.
        assert_eq!(target_for(Request::Reveal { top: 300.0, height: 500.0 }, 0.0, 100.0, None), Some(300.0));
    }

    #[test]
    fn rows_need_a_row_height() {
        assert_eq!(target_for(Request::Row(10), 0.0, 100.0, None), None);
        assert_eq!(target_for(Request::Row(10), 0.0, 100.0, Some(32.0)), Some(252.0));
        assert_eq!(target_for(Request::Row(2), 200.0, 100.0, Some(32.0)), Some(64.0));
        assert_eq!(target_for(Request::Offset(5.0), 200.0, 100.0, None), Some(5.0));
    }

    #[test]
    fn sync_applies_once_and_clamps() {
        let h = ScrollHandle::new();
        let mut st = ScrollState::new();
        st.max = 1000.0;
        st.viewport = 100.0;
        st.content = 1100.0;
        h.scroll_to_bottom();
        sync(h, &mut st, None);
        assert_eq!(st.offset, 1000.0, "geklemmt auf max");
        assert_eq!(h.offset(), 1000.0);
        st.offset = 500.0;
        sync(h, &mut st, None);
        assert_eq!(st.offset, 500.0, "Wunsch wirkt nur einmal");
        h.reveal_row(3);
        sync(h, &mut st, Some(20.0));
        assert_eq!(st.offset, 60.0);
        assert_eq!(h.viewport_height(), 100.0);
        assert_eq!(h.content_height(), 1100.0);
    }
}
