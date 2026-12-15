//! Programmgesteuertes Scrollen: ein [`ScrollHandle`] hängt an einem `scroll()` oder einer
//! `virtual_list(..)` und kann sie verschieben (z. B. die per Tastatur gewählte Zeile ins Bild
//! holen) sowie ihre Position lesen – live, auch mitten im Scrollen und Zurückfedern.
//!
//! ```ignore
//! let list = use_scroll_handle();
//! virtual_list(10_000, 32.0, row).scroll_handle(list);
//! list.reveal_row(active); // in einem Tasten-Handler
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use velt_core::FxHashMap;

use crate::state::ScrollState;

/// Ausstehender Scroll-Wunsch (wird im nächsten Layout angewendet).
#[derive(Clone, Debug, PartialEq)]
enum Request {
    /// Absolute Position (Inhaltskoordinaten, pt); `f64::MAX` = ans Ende.
    Offset(f64),
    /// Wie `Offset`, aber weich (Feder des Mausrads).
    Smooth(f64),
    /// Bereich `[top, top + height]` mit möglichst kleiner Bewegung sichtbar machen.
    Reveal { top: f64, height: f64 },
    /// Zeile einer virtuellen Liste sichtbar machen (Zeilenhöhe kennt erst das Layout).
    Row(usize),
    /// Element mit dieser `test_id` an den oberen Rand (mit Abstand); löst das Layout auf.
    Id(String, f32),
}

/// Stand der Fläche: nach jedem Layout, jeder Eingabe und jedem Frame Physik.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    offset: f64,
    viewport: f32,
    content: f32,
    stuck: bool,
}

impl Default for Metrics {
    fn default() -> Self {
        Metrics { offset: 0.0, viewport: 0.0, content: 0.0, stuck: true }
    }
}

type OnScroll = Rc<dyn Fn(ScrollHandle)>;

#[derive(Default)]
struct Entry {
    pending: Option<Request>,
    metrics: Metrics,
    /// Element, mit dem das Layout den Griff zuletzt verbunden hat: nur dessen Werte zählen (eine
    /// eben verlassene Fläche federt vielleicht noch nach).
    owner: Option<u64>,
    on_scroll: Option<OnScroll>,
    /// Werte geändert seit dem letzten [`notify`].
    changed: bool,
}

thread_local! {
    static HANDLES: RefCell<FxHashMap<u64, Entry>> = RefCell::new(FxHashMap::default());
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
    /// Irgendein Griff mit `on_scroll` hat neue Werte (spart den Gang durch alle Griffe).
    static DIRTY: Cell<bool> = const { Cell::new(false) };
}

/// Griff für eine Scroll-Fläche oder virtuelle Liste (`Copy`, 8 Byte).
///
/// Einmal erzeugen (`use_scroll_handle()` in einer Komponente oder `ScrollHandle::new()` in
/// `main()`), mit `.scroll_handle(h)` anhängen und aus Handlern heraus benutzen. Wünsche wirken
/// im nächsten Frame; die Lesefunktionen liefern den aktuellen Stand (Scrollen und Zurückfedern
/// zählen sofort, Inhaltshöhe und sichtbare Höhe ab dem Layout, das sie misst).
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

    /// Ganz nach unten. Mit `.stick_to_end()` bleibt die Fläche danach am Ende. Federt sie gerade
    /// über das Ende hinaus, darf sie das zu Ende tun – sie ist ja schon dort.
    pub fn scroll_to_bottom(self) {
        self.request(Request::Offset(f64::MAX));
    }

    /// Weich an eine Position gleiten (wie ein Mausrad-Schritt, nur weiter).
    pub fn smooth_scroll_to(self, offset: f32) {
        self.request(Request::Smooth(offset as f64));
    }

    /// Weich ans Ende gleiten (etwa der Knopf „nach unten“ eines Chats). Kommt unterwegs Inhalt
    /// dazu, gleitet sie bis zum neuen Ende.
    pub fn smooth_scroll_to_bottom(self) {
        self.request(Request::Smooth(f64::MAX));
    }

    /// Steht die Fläche am Ende (oder passt der Inhalt ganz hinein)? Mit `.stick_to_end()` heißt
    /// das: neuer Inhalt nimmt sie mit.
    pub fn stuck_to_end(self) -> bool {
        self.metrics().stuck
    }

    /// Bei jeder Änderung des Stands aufrufen (Scrollen, Zurückfedern, neue Inhaltshöhe) – einmal
    /// je Frame, vor dem Aufbau. Für Anzeigen, die von der Position abhängen („nach unten“-Knopf,
    /// Lesefortschritt): `f` setzt ein Signal, und zwar nur, wenn sich dessen Wert ändert – sonst
    /// baut jede Scrollbewegung die Oberfläche neu. Ersetzt einen früheren Aufruf.
    pub fn on_scroll(self, f: impl Fn(ScrollHandle) + 'static) {
        HANDLES.with(|h| h.borrow_mut().entry(self.0).or_default().on_scroll = Some(Rc::new(f)));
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

    /// Aktuelle Scroll-Position in pt (beim Gummiband auch < 0 oder > Ende).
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
        Request::Offset(o) | Request::Smooth(o) => return Some(o),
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

/// Offenen `reveal_row`-Wunsch herausnehmen (für variable Höhen, wo das Layout die Zeilen-
/// Position aus dem `ListState` kennt, statt sie mit einer festen Zeilenhöhe zu schätzen).
pub(crate) fn take_row(handle: ScrollHandle) -> Option<usize> {
    HANDLES.with(|h| {
        let mut h = h.borrow_mut();
        let e = h.get_mut(&handle.0)?;
        match e.pending {
            Some(Request::Row(i)) => {
                e.pending = None;
                Some(i)
            }
            _ => None,
        }
    })
}

/// Vom Layout aufgerufen, nachdem `st.max`/`st.viewport` feststehen: offenen Wunsch anwenden
/// und den Stand merken. `id` = Element der Fläche, `row_h` nur bei virtuellen Listen.
pub(crate) fn sync(handle: ScrollHandle, id: u64, st: &mut ScrollState, row_h: Option<f32>) {
    let req = HANDLES.with(|h| {
        let mut h = h.borrow_mut();
        let e = h.entry(handle.0).or_default();
        e.owner = Some(id);
        e.pending.take()
    });
    if let Some(req) = req {
        apply(req, st, row_h);
    }
    publish(handle, id, st);
}

/// Einen Wunsch auf die Fläche anwenden.
fn apply(req: Request, st: &mut ScrollState, row_h: Option<f32>) {
    let smooth = matches!(req, Request::Smooth(_));
    let row_h = row_h.map(|r| r as f64).filter(|r| *r > 0.0);
    let Some(t) = target_for(req, st.offset.clamp(0.0, st.max), st.viewport as f64, row_h) else { return };
    let max = st.max.max(0.0);
    let t = t.clamp(0.0, max);
    let end = t >= max - crate::state::END_SLACK;
    if smooth {
        st.target = Some(t);
    } else if end && st.offset > max {
        // Schon am Ende, das Gummiband federt noch zurück: nicht abschneiden.
        st.target = None;
    } else {
        st.offset = t;
        st.target = None;
        st.velocity = 0.0;
    }
    st.stuck = end;
}

/// Stand einer Fläche für die Lesefunktionen merken – nur, wenn der Griff zuletzt an ihr hing.
pub(crate) fn publish(handle: ScrollHandle, id: u64, st: &ScrollState) {
    let m = Metrics { offset: st.offset, viewport: st.viewport, content: st.content, stuck: st.stuck };
    HANDLES.with(|h| {
        let mut h = h.borrow_mut();
        let Some(e) = h.get_mut(&handle.0) else { return };
        if e.owner != Some(id) || e.metrics == m {
            return;
        }
        e.metrics = m;
        if e.on_scroll.is_some() {
            e.changed = true;
            DIRTY.with(|d| d.set(true));
        }
    });
}

/// `on_scroll` der Griffe mit neuem Stand aufrufen. Läuft außerhalb jeder Ausleihe: die Handler
/// dürfen scrollen und Signale setzen.
pub(crate) fn notify() {
    if !DIRTY.with(|d| d.replace(false)) {
        return;
    }
    let calls: Vec<(ScrollHandle, OnScroll)> = HANDLES.with(|h| {
        h.borrow_mut()
            .iter_mut()
            .filter_map(|(id, e)| {
                if !std::mem::take(&mut e.changed) {
                    return None;
                }
                e.on_scroll.clone().map(|f| (ScrollHandle(*id), f))
            })
            .collect()
    });
    for (h, f) in calls {
        crate::ui::guard("Scroll-Handler", || f(h));
    }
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
        sync(h, 1, &mut st, None);
        assert_eq!(st.offset, 1000.0, "geklemmt auf max");
        assert_eq!(h.offset(), 1000.0);
        st.offset = 500.0;
        sync(h, 1, &mut st, None);
        assert_eq!(st.offset, 500.0, "Wunsch wirkt nur einmal");
        h.reveal_row(3);
        sync(h, 1, &mut st, Some(20.0));
        assert_eq!(st.offset, 60.0);
        assert_eq!(h.viewport_height(), 100.0);
        assert_eq!(h.content_height(), 1100.0);
    }

    #[test]
    fn values_are_live_but_only_from_the_owner() {
        let h = ScrollHandle::new();
        let mut st = ScrollState::new();
        st.max = 1000.0;
        st.viewport = 100.0;
        st.content = 1100.0;
        sync(h, 7, &mut st, None);
        st.offset = 420.0;
        publish(h, 7, &st);
        assert_eq!(h.offset(), 420.0, "ohne neues Layout");
        // Eine verlassene Fläche (anderes Element) federt noch nach: zählt nicht.
        let mut old = ScrollState::new();
        old.offset = 13.0;
        publish(h, 8, &old);
        assert_eq!(h.offset(), 420.0);
    }

    #[test]
    fn bottom_keeps_a_running_bounce() {
        let h = ScrollHandle::new();
        let mut st = ScrollState::new();
        st.max = 1000.0;
        st.viewport = 400.0;
        st.offset = 1030.0;
        st.velocity = -200.0;
        h.scroll_to_bottom();
        sync(h, 1, &mut st, None);
        assert_eq!(st.offset, 1030.0, "federt weiter zurück");
        assert_eq!(st.velocity, -200.0);
        assert!(st.stuck);
        st.offset = 300.0;
        h.scroll_to_bottom();
        sync(h, 1, &mut st, None);
        assert_eq!(st.offset, 1000.0);
        h.scroll_to(200.0);
        sync(h, 1, &mut st, None);
        assert!(!st.stuck, "weg vom Ende");
    }

    #[test]
    fn smooth_glides_and_on_scroll_fires_once_per_change() {
        use std::cell::Cell;
        use std::rc::Rc;
        let h = ScrollHandle::new();
        let calls = Rc::new(Cell::new(0));
        let c = calls.clone();
        h.on_scroll(move |_| c.set(c.get() + 1));
        let mut st = ScrollState::new();
        st.max = 1000.0;
        st.viewport = 400.0;
        st.content = 1400.0;
        st.offset = 100.0;
        h.smooth_scroll_to_bottom();
        sync(h, 1, &mut st, None);
        assert_eq!(st.offset, 100.0, "springt nicht");
        assert_eq!(st.target, Some(1000.0));
        notify();
        assert_eq!(calls.get(), 1);
        notify();
        assert_eq!(calls.get(), 1, "nichts Neues");
        publish(h, 1, &st);
        notify();
        assert_eq!(calls.get(), 1, "gleicher Stand");
        st.offset = 150.0;
        publish(h, 1, &st);
        notify();
        assert_eq!(calls.get(), 2);
    }
}
