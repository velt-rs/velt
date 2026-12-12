//! Suchen im Text einer Scroll-Fläche – wie ⌘F im Browser: alle Treffer sind markiert, der
//! aktuelle kräftiger, und die Fläche holt ihn ins Bild.
//!
//! ```ignore
//! let find = use_find();
//! scroll().find(find).child(verlauf);
//! // in der Suchleiste:
//! find.set_query(&q);           // erster Treffer ab der sichtbaren Stelle
//! find.next(); find.prev();     // Enter / ⇧Enter
//! text(format!("{}/{}", find.current().map_or(0, |i| i + 1), find.count()))
//! ```
//!
//! Gesucht wird im gelayouteten Text (`text(..)`, auch in `markdown(..)` und in `memo`-Teilbäumen),
//! ohne Groß-/Kleinschreibung. Ein Treffer reicht nicht über zwei Textelemente hinweg. Zählen und
//! Markieren kosten nur etwas, solange ein Suchbegriff gesetzt ist.

use std::cell::{Cell, RefCell};
use std::ops::Range;

use velt_core::{Color, FxHashMap, Point, Rect, Transform};
use velt_render::Clip;
use velt_text::TextLayout;

use crate::element::{Element, Kind};
use crate::state::ScrollState;

/// Griff für die Suche in einer Scroll-Fläche (`Copy`, 8 Byte). Mit `.find(h)` an ein `scroll()`
/// hängen; die Lesefunktionen liefern den Stand des letzten Layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FindHandle(u64);

#[derive(Default)]
struct Entry {
    query: String,
    /// Index in die Treffer (Dokumentreihenfolge).
    current: Option<usize>,
    count: usize,
    /// Neuer Begriff: den ersten Treffer ab der sichtbaren Stelle wählen.
    fresh: bool,
    /// Aktuellen Treffer ins Bild holen.
    reveal: bool,
    /// Textelemente mit Markierungen (zum Aufräumen beim nächsten Durchlauf).
    marked: Vec<u64>,
}

/// Treffer eines Textelements: Byte-Bereiche im Text, `true` = der aktuelle.
type Marks = Vec<(Range<usize>, bool)>;

thread_local! {
    static HANDLES: RefCell<FxHashMap<u64, Entry>> = RefCell::new(FxHashMap::default());
    static MARKS: RefCell<FxHashMap<u64, Marks>> = RefCell::new(FxHashMap::default());
    /// Gibt es überhaupt Markierungen? (Spart beim Zeichnen jedes Textes den Blick in die Tabelle.)
    static ANY: Cell<bool> = const { Cell::new(false) };
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

impl Default for FindHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl FindHandle {
    /// Neuer, eindeutiger Griff.
    pub fn new() -> Self {
        FindHandle(NEXT_ID.with(|n| {
            let id = n.get();
            n.set(id + 1);
            id
        }))
    }

    fn with<R>(self, f: impl FnOnce(&mut Entry) -> R) -> R {
        HANDLES.with(|h| f(h.borrow_mut().entry(self.0).or_default()))
    }

    /// Suchbegriff setzen; leer = Suche aus, Markierungen weg. Ein neuer Begriff wählt den ersten
    /// Treffer ab der sichtbaren Stelle und holt ihn ins Bild.
    pub fn set_query(self, query: &str) {
        let changed = self.with(|e| {
            if e.query == query {
                return false;
            }
            e.query = query.to_string();
            e.fresh = true;
            e.reveal = true;
            if query.is_empty() {
                e.current = None;
                e.count = 0;
            }
            true
        });
        if changed {
            velt_core::mark_dirty();
        }
    }

    /// Der aktuelle Suchbegriff.
    pub fn query(self) -> String {
        self.with(|e| e.query.clone())
    }

    /// Nächster Treffer (am Ende wieder der erste).
    pub fn next(self) {
        self.step(1);
    }

    /// Vorheriger Treffer (am Anfang wieder der letzte).
    pub fn prev(self) {
        self.step(-1);
    }

    fn step(self, dir: i64) {
        self.with(|e| {
            if e.count == 0 {
                return;
            }
            let n = e.count as i64;
            let at = e.current.map(|c| c as i64).unwrap_or(if dir > 0 { -1 } else { 0 });
            e.current = Some((at + dir).rem_euclid(n) as usize);
            e.fresh = false;
            e.reveal = true;
        });
        velt_core::mark_dirty();
    }

    /// Den aktuellen Treffer erneut ins Bild holen (z. B. nachdem Gefaltetes aufgeklappt ist).
    pub fn reveal(self) {
        self.with(|e| e.reveal = true);
        velt_core::mark_dirty();
    }

    /// Zahl der Treffer im letzten Layout.
    pub fn count(self) -> usize {
        self.with(|e| e.count)
    }

    /// Der aktuelle Treffer (0-basiert), `None` ohne Treffer.
    pub fn current(self) -> Option<usize> {
        self.with(|e| e.current)
    }

    /// Suche beenden: Begriff leeren, Markierungen entfernen.
    pub fn clear(self) {
        self.set_query("");
    }
}

/// Stabiler [`FindHandle`] für diese Aufrufstelle (gleiche Regeln wie `use_state`).
#[track_caller]
pub fn use_find() -> FindHandle {
    crate::component::use_state(FindHandle::new).get()
}

/// Alle Nachfahren in Dokumentreihenfolge, auch in `memo`-Teilbäumen; Verstecktes und Portale nicht.
pub(crate) fn walk(el: &Element, f: &mut dyn FnMut(&Element) -> bool) -> bool {
    if el.layout.hidden || el.is_portal() {
        return true;
    }
    if !f(el) {
        return false;
    }
    if let Kind::Memo(cell) = &el.kind
        && let Ok(c) = cell.try_borrow()
        && !walk(&c.child, f)
    {
        return false;
    }
    el.children.iter().all(|c| walk(c, f))
}

/// Oberkante (Inhaltskoordinaten) des Elements mit dieser `test_id` unter `el`.
pub(crate) fn test_id_top(el: &Element, test_id: &str, content_top: f32) -> Option<f32> {
    let mut found = None;
    walk(el, &mut |e| {
        if e.extra.as_deref().and_then(|x| x.test_id.as_deref()) == Some(test_id) {
            found = Some(e.rect.y - content_top);
            return false;
        }
        true
    });
    found
}

/// Byte-Bereiche aller Vorkommen von `needle` in `hay`, ohne Groß-/Kleinschreibung, nicht überlappend.
pub(crate) fn occurrences(hay: &str, needle: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    if needle.is_empty() {
        return out;
    }
    let needle: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    let mut starts = hay.char_indices().peekable();
    while let Some((start, _)) = starts.next() {
        let mut it = hay[start..].char_indices().flat_map(|(i, c)| c.to_lowercase().map(move |l| (i, c, l)));
        let mut end = start;
        let mut ok = true;
        for n in &needle {
            match it.next() {
                Some((i, c, l)) if l == *n => end = start + i + c.len_utf8(),
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            out.push(start..end);
            // Nicht überlappend: hinter dem Treffer weitersuchen.
            while starts.peek().is_some_and(|(i, _)| *i < end) {
                starts.next();
            }
        }
    }
    out
}

/// Nach dem Layout einer Scroll-Fläche mit `.find(h)`: Treffer zählen, Markierungen für `paint`
/// ablegen, den aktuellen Treffer wählen und ins Bild holen. `content_top` = Oberkante des
/// Inhalts (ungescrollt), `st` = Zustand der Fläche.
pub(crate) fn update(handle: FindHandle, scroll: &Element, content_top: f32, st: &mut ScrollState) {
    let (query, fresh, reveal, old_current, old_count, marked) =
        handle.with(|e| (e.query.clone(), e.fresh, e.reveal, e.current, e.count, std::mem::take(&mut e.marked)));
    MARKS.with(|m| {
        let mut m = m.borrow_mut();
        for id in &marked {
            m.remove(id);
        }
    });
    if query.is_empty() {
        handle.with(|e| (e.count, e.current, e.fresh, e.reveal) = (0, None, false, false));
        ANY.with(|a| a.set(MARKS.with(|m| !m.borrow().is_empty())));
        return;
    }
    // Treffer in Dokumentreihenfolge: (Textelement, Bereich, Oberkante, Höhe).
    let mut hits: Vec<(u64, Range<usize>, f32, f32)> = Vec::new();
    for child in &scroll.children {
        walk(child, &mut |e| {
            if let Kind::Text(spec) = &e.kind
                && let Some(layout) = &e.text_layout
                && layout.text_len == spec.text.len()
            {
                let inner = e.rect.inset(e.layout.padding);
                for r in occurrences(&spec.text, &query) {
                    let (top, h) =
                        layout.lines.get(layout.line_of(r.start)).map(|l| (l.top, l.height)).unwrap_or((0.0, inner.h));
                    hits.push((e.id, r, inner.y - content_top + top, h));
                }
            }
            true
        });
    }
    let count = hits.len();
    let current = if count == 0 {
        None
    } else if fresh || old_current.is_none() {
        // Erster Treffer ab der sichtbaren Oberkante, sonst der letzte darüber.
        let top = st.offset.max(0.0) as f32;
        Some(hits.iter().position(|h| h.2 >= top).unwrap_or(count - 1))
    } else {
        old_current.map(|c| c.min(count - 1))
    };
    if reveal && let Some(&(_, _, y, h)) = current.and_then(|c| hits.get(c)) {
        let (off, vp) = (st.offset as f32, st.viewport);
        let pad = 24.0f32.min(vp * 0.2);
        if y < off + pad || y + h > off + vp - pad {
            // Ins obere Drittel, damit darüber noch etwas Zusammenhang steht.
            st.offset = ((y - vp * 0.33) as f64).clamp(0.0, st.max.max(0.0));
            st.target = None;
            st.velocity = 0.0;
        }
    }
    let mut marks: FxHashMap<u64, Marks> = FxHashMap::default();
    for (i, (id, r, _, _)) in hits.into_iter().enumerate() {
        marks.entry(id).or_default().push((r, Some(i) == current));
    }
    let ids: Vec<u64> = marks.keys().copied().collect();
    MARKS.with(|m| m.borrow_mut().extend(marks));
    ANY.with(|a| a.set(true));
    handle.with(|e| {
        e.count = count;
        e.current = current;
        e.fresh = false;
        e.reveal = false;
        e.marked = ids;
    });
    // Zähler und aktueller Treffer stehen erst jetzt fest: die Ansicht (z. B. „3/12“) nachziehen.
    if count != old_count || current != old_current {
        velt_core::mark_dirty();
    }
}

/// Markierungen eines Textelements hinter seine Glyphen zeichnen.
pub(crate) fn paint_marks(
    cx: &mut crate::paint::PaintCx,
    id: u64,
    layout: &TextLayout,
    origin: Point,
    xf: &Transform,
    opacity: f32,
    clip: Clip,
) {
    if !ANY.with(Cell::get) {
        return;
    }
    let Some(marks) = MARKS.with(|m| m.borrow().get(&id).cloned()) else { return };
    let dark = crate::theme::theme().dark;
    // Alle Treffer zart, der aktuelle kräftig – wie im Browser.
    let (all, current) = if dark {
        (Color::hexa(0xfacc1540), Color::hexa(0xf59e0bb8))
    } else {
        (Color::hexa(0xfde04780), Color::hexa(0xfbbf24e6))
    };
    let s = cx.scale;
    for (r, is_current) in marks {
        let color = if is_current { current } else { all }.fade(opacity);
        for (li, l) in layout.lines.iter().enumerate() {
            let (a, b) = (r.start.max(l.start), r.end.min(l.end));
            if a >= b {
                continue;
            }
            let x0 = layout.x_in_line(li, a);
            let x1 = layout.x_in_line(li, b);
            let rect =
                Rect::new(origin.x + x0 - 1.0, origin.y + l.top + 1.0, (x1 - x0) + 2.0, (l.height - 2.0).max(1.0));
            cx.scene.rect(xf.apply_rect(&rect).scale(s), 3.0 * s, color, clip);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn occurrences_ignore_case_and_do_not_overlap() {
        assert_eq!(occurrences("Schatten und SCHATTEN", "schatten"), vec![0..8, 13..21]);
        assert_eq!(occurrences("aaaa", "aa"), vec![0..2, 2..4]);
        assert_eq!(occurrences("Größe größer", "GRÖSSE"), Vec::<Range<usize>>::new());
        assert_eq!(occurrences("Größe größer", "größ"), vec![0..6, 8..14]);
        assert!(occurrences("abc", "").is_empty());
        assert!(occurrences("", "a").is_empty());
    }

    #[test]
    fn stepping_wraps_around() {
        let h = FindHandle::new();
        h.set_query("x");
        h.with(|e| e.count = 3);
        h.next();
        assert_eq!(h.current(), Some(0));
        h.prev();
        assert_eq!(h.current(), Some(2));
        h.next();
        assert_eq!(h.current(), Some(0));
        h.clear();
        assert_eq!((h.count(), h.current()), (0, None));
    }
}
