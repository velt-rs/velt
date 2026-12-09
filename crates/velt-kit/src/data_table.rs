//! Daten-Tabelle als echte Komponente (shadcn Data Table, aber virtuell): baut nur sichtbare
//! Zeilen (100.000 Zeilen scrollen flüssig), sortiert per Klick auf den Spaltenkopf, Spaltenbreiten
//! lassen sich ziehen, die Kopfzeile bleibt stehen. Einfach-/Mehrfachauswahl mit ⇧ und ⌘/Strg,
//! Tastatur (↑↓, Bild↑↓, Pos1/Ende, Leertaste, ⌘A, Enter, Esc, ←→ scrollt seitlich),
//! eigene Zell-Renderer, Such- und Filter-Haken, Lade- und Leer-Zustand.
//!
//! ```ignore
//! let rows = Signal::new(orders);
//! let state = use_table_state();
//! DataTable::new(rows)
//!     .column(Column::text("Kunde", |o: &Order| o.customer.clone()).grow())
//!     .column(Column::new("Status", |o: &Order| badge_outline(&o.status)).width(120.0))
//!     .column(Column::text("Betrag", |o: &Order| eur(o.cents)).align_end().sort_by_key(|o| o.cents))
//!     .state(state)
//!     .search(query)
//! ```

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::hash::Hash;
use std::rc::Rc;
use velt_core::{Color, Signal, Spring, begin_track, deps_changed, end_track, hash_of};

use super::glyphs::{Glyph, glyph};
use super::{claim_keys, keyboard_focus, owns_keys};
use velt_ui::widgets::skeleton;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{ScrollHandle, use_scroll_handle};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

type CellFn<T> = Rc<dyn Fn(&T) -> Element>;
type TextFn<T> = Rc<dyn Fn(&T) -> String>;
type CmpFn<T> = Rc<dyn Fn(&T, &T) -> Ordering>;
type FilterFn<T> = Rc<dyn Fn(&T) -> bool>;

const HEADER_H: f32 = 40.0;
const CHECK_W: f32 = 40.0;
const CELL_PX: f32 = 12.0;

// ------------------------------------------------------------------ Typen

/// Sortierrichtung einer Spalte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortDir {
    Asc,
    Desc,
}

/// Wie Zeilen ausgewählt werden.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum SelectionMode {
    /// Keine Auswahl (Pfeiltasten bewegen nur die aktive Zeile).
    None,
    /// Genau eine Zeile.
    Single,
    /// Mehrere Zeilen: ⌘/Strg-Klick schaltet um, ⇧-Klick wählt Bereiche.
    #[default]
    Multi,
}

/// Spalte einer [`DataTable`] (Builder).
pub struct Column<T: 'static> {
    title: String,
    width: f32,
    min_width: f32,
    max_width: f32,
    grow: bool,
    align: Align,
    cell: Option<CellFn<T>>,
    text: Option<TextFn<T>>,
    cmp: Option<CmpFn<T>>,
}

impl<T: 'static> Clone for Column<T> {
    fn clone(&self) -> Self {
        Column {
            title: self.title.clone(),
            width: self.width,
            min_width: self.min_width,
            max_width: self.max_width,
            grow: self.grow,
            align: self.align,
            cell: self.cell.clone(),
            text: self.text.clone(),
            cmp: self.cmp.clone(),
        }
    }
}

impl<T: 'static> Column<T> {
    fn base(title: &str) -> Self {
        Column {
            title: title.to_string(),
            width: 160.0,
            min_width: 56.0,
            max_width: 2000.0,
            grow: false,
            align: Align::Start,
            cell: None,
            text: None,
            cmp: None,
        }
    }

    /// Textspalte: der Getter liefert Zelltext, Suchtext und (natürliche) Sortierung.
    pub fn text(title: &str, get: impl Fn(&T) -> String + 'static) -> Self {
        let get: TextFn<T> = Rc::new(get);
        let g = get.clone();
        let mut c = Self::base(title);
        c.cmp = Some(Rc::new(move |a: &T, b: &T| natural_cmp(&g(a), &g(b))));
        c.text = Some(get);
        c
    }

    /// Spalte mit eigenem Zell-Renderer (Badge, Avatar, Fortschritt …). Sortierbar erst mit
    /// [`Column::sort_by`] / [`Column::sort_by_key`], durchsuchbar mit [`Column::search_text`].
    pub fn new(title: &str, cell: impl Fn(&T) -> Element + 'static) -> Self {
        let mut c = Self::base(title);
        c.cell = Some(Rc::new(cell));
        c
    }

    /// Breite in pt (Standard 160). Ziehen am Spaltenrand ändert sie zur Laufzeit.
    pub fn width(mut self, w: f32) -> Self {
        self.width = w.max(1.0);
        self
    }
    /// Kleinste Breite beim Ziehen (Standard 56).
    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = w.max(1.0);
        self
    }
    /// Größte Breite beim Ziehen.
    pub fn max_width(mut self, w: f32) -> Self {
        self.max_width = w.max(self.min_width);
        self
    }
    /// Nimmt den restlichen Platz der Tabelle ein (mindestens `width`).
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
    /// Rechtsbündig (Zahlen, Beträge).
    pub fn align_end(mut self) -> Self {
        self.align = Align::End;
        self
    }
    /// Zentriert.
    pub fn align_center(mut self) -> Self {
        self.align = Align::Center;
        self
    }
    /// Eigene Sortierung (stabil; absteigend kehrt sie um).
    pub fn sort_by(mut self, cmp: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.cmp = Some(Rc::new(cmp));
        self
    }
    /// Sortierung nach einem Schlüssel.
    pub fn sort_by_key<K: Ord>(self, key: impl Fn(&T) -> K + 'static) -> Self {
        self.sort_by(move |a, b| key(a).cmp(&key(b)))
    }
    /// Nicht sortierbar.
    pub fn unsortable(mut self) -> Self {
        self.cmp = None;
        self
    }
    /// Überschrift der Spalte.
    pub fn title(&self) -> &str {
        &self.title
    }
    /// Text, den die Suche ([`DataTable::search`]) in dieser Spalte findet.
    pub fn search_text(mut self, get: impl Fn(&T) -> String + 'static) -> Self {
        self.text = Some(Rc::new(get));
        self
    }
}

// ------------------------------------------------------------------ Zustand

/// Zustand einer [`DataTable`]: Sortierung, Auswahl, Spaltenbreiten, Scroll-Position (`Copy`).
///
/// Mit [`use_table_state`] in einer Komponente oder [`TableState::new`] in `main()` anlegen und
/// per [`DataTable::state`] übergeben, um die Auswahl von außen zu lesen oder zu setzen.
/// Ausgewählte Zeilen sind **Indizes in `rows`** (nicht Positionen in der Ansicht).
#[derive(Clone, Copy)]
pub struct TableState {
    sort: Signal<Option<(usize, SortDir)>>,
    selected: Signal<Vec<usize>>,
    active: Signal<Option<usize>>,
    anchor: Signal<Option<usize>>,
    widths: Signal<Vec<f32>>,
    h_offset: Signal<f32>,
    resizing: Signal<Option<usize>>,
    scroll: ScrollHandle,
}

impl Default for TableState {
    fn default() -> Self {
        Self::new()
    }
}

impl TableState {
    /// Eigenständiger Zustand (z. B. in `main()`); in Komponenten [`use_table_state`] nehmen.
    pub fn new() -> Self {
        TableState {
            sort: Signal::new(None),
            selected: Signal::new(Vec::new()),
            active: Signal::new(None),
            anchor: Signal::new(None),
            widths: Signal::new(Vec::new()),
            h_offset: Signal::new(0.0),
            resizing: Signal::new(None),
            scroll: ScrollHandle::new(),
        }
    }
    /// Ausgewählte Zeilen (Indizes in `rows`, aufsteigend).
    pub fn selected(self) -> Vec<usize> {
        self.selected.get()
    }
    /// Anzahl ausgewählter Zeilen.
    pub fn selected_count(self) -> usize {
        self.selected.with(Vec::len)
    }
    /// Ist Zeile `row` (Index in `rows`) ausgewählt?
    pub fn is_selected(self, row: usize) -> bool {
        self.selected.with(|v| v.binary_search(&row).is_ok())
    }
    /// Auswahl setzen (Indizes in `rows`).
    pub fn set_selected(self, mut rows: Vec<usize>) {
        rows.sort_unstable();
        rows.dedup();
        self.selected.set(rows);
    }
    /// Auswahl aufheben.
    pub fn clear_selection(self) {
        if self.selected.with(|v| !v.is_empty()) {
            self.selected.set(Vec::new());
        }
        self.anchor.set(None);
    }
    /// Aktuelle Sortierung (Spaltenindex, Richtung).
    pub fn sort(self) -> Option<(usize, SortDir)> {
        self.sort.get()
    }
    /// Sortierung setzen (`None` = Reihenfolge von `rows`).
    pub fn set_sort(self, sort: Option<(usize, SortDir)>) {
        self.sort.set(sort);
    }
    /// Zeile mit dem Tastatur-Cursor (Index in `rows`).
    pub fn active(self) -> Option<usize> {
        self.active.get()
    }
    /// Gezogene Spaltenbreiten verwerfen.
    pub fn reset_widths(self) {
        self.widths.set(Vec::new());
    }
    /// Scroll-Griff des Tabellenkörpers (z. B. `state.scroll().scroll_to_top()` nach einer Suche).
    pub fn scroll(self) -> ScrollHandle {
        self.scroll
    }

    fn sel(self) -> Sel {
        Sel { selected: self.selected.get(), anchor: self.anchor.get(), active: self.active.get() }
    }

    fn apply(self, s: Sel) {
        self.selected.set_if_changed(s.selected);
        self.anchor.set_if_changed(s.anchor);
        self.active.set_if_changed(s.active);
    }
}

/// [`TableState`] als Komponenten-Zustand (gleiche Regeln wie `use_state`).
#[track_caller]
pub fn use_table_state() -> TableState {
    TableState {
        sort: use_state(|| None),
        selected: use_state(Vec::new),
        active: use_state(|| None),
        anchor: use_state(|| None),
        widths: use_state(Vec::new),
        h_offset: use_state(|| 0.0),
        resizing: use_state(|| None),
        scroll: use_scroll_handle(),
    }
}

// ------------------------------------------------------------------ Reine Logik

/// Natürliche Sortierung: Zahlen in Texten nach Wert („Datei 9“ < „Datei 10“), Groß/klein egal.
pub(crate) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut na = String::new();
                while let Some(ch) = x.peek().copied().filter(char::is_ascii_digit) {
                    na.push(ch);
                    x.next();
                }
                let mut nb = String::new();
                while let Some(ch) = y.peek().copied().filter(char::is_ascii_digit) {
                    nb.push(ch);
                    y.next();
                }
                let (ta, tb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let o = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// Klick auf einen Spaltenkopf: aufsteigend → absteigend → unsortiert.
pub(crate) fn next_sort(cur: Option<(usize, SortDir)>, col: usize) -> Option<(usize, SortDir)> {
    match cur {
        Some((c, SortDir::Asc)) if c == col => Some((col, SortDir::Desc)),
        Some((c, SortDir::Desc)) if c == col => None,
        _ => Some((col, SortDir::Asc)),
    }
}

/// Sichtbare Zeilen in Anzeigereihenfolge (Indizes in `rows`): Filter, Suche, dann stabile Sortierung.
pub(crate) fn compute_order<T>(
    rows: &[T],
    texts: &[TextFn<T>],
    cmp: Option<(&CmpFn<T>, SortDir)>,
    query: &str,
    filter: Option<&FilterFn<T>>,
) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    let mut idx: Vec<usize> = (0..rows.len())
        .filter(|&i| {
            let r = &rows[i];
            filter.is_none_or(|f| f(r)) && (q.is_empty() || texts.iter().any(|f| f(r).to_lowercase().contains(&q)))
        })
        .collect();
    if let Some((cmp, dir)) = cmp {
        idx.sort_by(|&a, &b| {
            let o = cmp(&rows[a], &rows[b]);
            if dir == SortDir::Desc { o.reverse() } else { o }
        });
    }
    idx
}

/// Auswahl-Zustand für die reine Logik (Indizes in `rows`, `selected` aufsteigend).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sel {
    pub selected: Vec<usize>,
    pub anchor: Option<usize>,
    pub active: Option<usize>,
}

fn toggle_sorted(v: &mut Vec<usize>, x: usize) {
    match v.binary_search(&x) {
        Ok(p) => {
            v.remove(p);
        }
        Err(p) => v.insert(p, x),
    }
}

fn range_of(view: &[usize], a: usize, b: usize) -> Vec<usize> {
    let (lo, hi) = (a.min(b), a.max(b));
    let mut r = view[lo..=hi.min(view.len() - 1)].to_vec();
    r.sort_unstable();
    r
}

fn union_sorted(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut v: Vec<usize> = a.iter().chain(b).copied().collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Klick auf die Zeile an Position `pos` der Ansicht. `toggle` = ⌘/Strg gedrückt.
pub(crate) fn sel_click(sel: &mut Sel, view: &[usize], pos: usize, shift: bool, toggle: bool, mode: SelectionMode) {
    let Some(&d) = view.get(pos) else { return };
    sel.active = Some(d);
    match mode {
        SelectionMode::None => {}
        SelectionMode::Single => {
            if toggle && sel.selected == [d] {
                sel.selected.clear();
            } else {
                sel.selected = vec![d];
            }
            sel.anchor = Some(d);
        }
        SelectionMode::Multi => {
            if shift {
                let a = sel.anchor.and_then(|a| view.iter().position(|&x| x == a)).unwrap_or(pos);
                let range = range_of(view, a, pos);
                sel.selected = if toggle { union_sorted(&sel.selected, &range) } else { range };
                if sel.anchor.is_none() {
                    sel.anchor = Some(d);
                }
            } else if toggle {
                toggle_sorted(&mut sel.selected, d);
                sel.anchor = Some(d);
            } else {
                sel.selected = vec![d];
                sel.anchor = Some(d);
            }
        }
    }
}

/// Tastatur-Bewegung des Cursors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Nav {
    Up,
    Down,
    PageUp(usize),
    PageDown(usize),
    Home,
    End,
}

/// Bewegt den Cursor (und je nach Modus die Auswahl). Rückgabe: neue Position in der Ansicht.
pub(crate) fn sel_move(sel: &mut Sel, view: &[usize], nav: Nav, shift: bool, mode: SelectionMode) -> Option<usize> {
    if view.is_empty() {
        return None;
    }
    let last = view.len() - 1;
    let cur = sel.active.and_then(|a| view.iter().position(|&x| x == a));
    let pos = match (nav, cur) {
        (Nav::Home, _) => 0,
        (Nav::End, _) => last,
        (Nav::Up | Nav::PageUp(_), None) => last,
        (Nav::Down | Nav::PageDown(_), None) => 0,
        (Nav::Up, Some(c)) => c.saturating_sub(1),
        (Nav::Down, Some(c)) => (c + 1).min(last),
        (Nav::PageUp(k), Some(c)) => c.saturating_sub(k.max(1)),
        (Nav::PageDown(k), Some(c)) => (c + k.max(1)).min(last),
    };
    let d = view[pos];
    let prev = sel.active;
    sel.active = Some(d);
    match mode {
        SelectionMode::None => {}
        SelectionMode::Multi if shift => {
            let anchor = sel.anchor.or(prev).unwrap_or(d);
            sel.anchor = Some(anchor);
            let a = view.iter().position(|&x| x == anchor).unwrap_or(pos);
            sel.selected = range_of(view, a, pos);
        }
        _ => {
            sel.selected = vec![d];
            sel.anchor = Some(d);
        }
    }
    Some(pos)
}

/// Leertaste: aktive Zeile umschalten (mehrfach) bzw. wählen (einfach).
pub(crate) fn sel_toggle_active(sel: &mut Sel, mode: SelectionMode) {
    let Some(d) = sel.active else { return };
    match mode {
        SelectionMode::None => {}
        SelectionMode::Single => sel.selected = vec![d],
        SelectionMode::Multi => toggle_sorted(&mut sel.selected, d),
    }
    sel.anchor = Some(d);
}

/// Kopf-Checkbox: alle sichtbaren an bzw. (wenn schon alle an) aus.
pub(crate) fn toggle_all(sel: &mut Sel, view: &[usize]) {
    let all = !view.is_empty() && view.iter().all(|d| sel.selected.binary_search(d).is_ok());
    if all {
        let mut drop = view.to_vec();
        drop.sort_unstable();
        sel.selected.retain(|d| drop.binary_search(d).is_err());
    } else {
        sel.selected = union_sorted(&sel.selected, view);
    }
}

/// Zustand der Kopf-Checkbox: (alle, einige).
fn check_state(selected: &[usize], view: &[usize]) -> (bool, bool) {
    if view.is_empty() || selected.is_empty() {
        return (false, false);
    }
    let n = view.iter().filter(|d| selected.binary_search(d).is_ok()).count();
    (n == view.len(), n > 0)
}

// ------------------------------------------------------------------ Tabelle

struct ViewCache {
    key: u64,
    deps: Vec<(u32, u64)>,
    order: Rc<Vec<usize>>,
}

/// Virtuelle Daten-Tabelle (Builder). Wird mit `.child(table)` oder `Element::from(table)` eingehängt.
///
/// `rows` bleibt die Quelle der Wahrheit; Sortierung und Filter ändern nur die Ansicht. Die Ansicht
/// wird neu berechnet, wenn sich `rows`, die Sortierung, die Suche, ein im Filter gelesenes
/// Signal oder der [`DataTable::filter_key`] ändert.
pub struct DataTable<T: 'static> {
    rows: Signal<Vec<T>>,
    columns: Vec<Column<T>>,
    state: TableState,
    owner: u64,
    cache: Rc<RefCell<Option<ViewCache>>>,
    probe: Rc<Cell<f32>>,
    mode: SelectionMode,
    checkboxes: bool,
    row_height: f32,
    search: Option<Signal<String>>,
    filter: Option<FilterFn<T>>,
    filter_key: u64,
    on_activate: Option<Rc<dyn Fn(usize)>>,
    loading: bool,
    empty: Option<(String, String)>,
    height: Option<f32>,
    label: Option<String>,
    borderless: bool,
}

impl<T: 'static> DataTable<T> {
    /// Neue Tabelle über `rows`. Eigenen Zustand gibt es automatisch; [`DataTable::state`] ersetzt ihn.
    #[track_caller]
    pub fn new(rows: Signal<Vec<T>>) -> Self {
        let owner = use_id();
        let state = use_table_state();
        let cache = use_state(|| Rc::new(RefCell::new(None::<ViewCache>))).get();
        let probe = use_state(|| Rc::new(Cell::new(0.0f32))).get();
        DataTable {
            rows,
            columns: Vec::new(),
            state,
            owner,
            cache,
            probe,
            mode: SelectionMode::Multi,
            checkboxes: false,
            row_height: 36.0,
            search: None,
            filter: None,
            filter_key: 0,
            on_activate: None,
            loading: false,
            empty: None,
            height: None,
            label: None,
            borderless: false,
        }
    }
    /// Spalte anhängen.
    pub fn column(mut self, c: Column<T>) -> Self {
        self.columns.push(c);
        self
    }
    /// Mehrere Spalten anhängen.
    pub fn columns(mut self, cs: impl IntoIterator<Item = Column<T>>) -> Self {
        self.columns.extend(cs);
        self
    }
    /// Eigener, von außen lesbarer Zustand (Auswahl, Sortierung …).
    pub fn state(mut self, s: TableState) -> Self {
        self.state = s;
        self
    }
    /// Auswahl-Modus (Standard: mehrfach).
    pub fn selection(mut self, mode: SelectionMode) -> Self {
        self.mode = mode;
        self
    }
    /// Checkbox-Spalte links (Kopf-Checkbox wählt alle sichtbaren Zeilen).
    pub fn checkboxes(mut self) -> Self {
        self.checkboxes = true;
        self
    }
    /// Zeilenhöhe in pt (Standard 36).
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = h.max(16.0);
        self
    }
    /// Volltextsuche über alle Spalten mit Text (`Column::text`, `.search_text`), Groß/klein egal.
    pub fn search(mut self, query: Signal<String>) -> Self {
        self.search = Some(query);
        self
    }
    /// Eigener Filter. Signale, die er liest, werden verfolgt; andere Werte über [`DataTable::filter_key`].
    pub fn filter(mut self, keep: impl Fn(&T) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(keep));
        self
    }
    /// Schlüssel für Werte, die der Filter benutzt, aber nicht aus Signalen liest.
    pub fn filter_key(mut self, key: impl Hash) -> Self {
        self.filter_key = hash_of(&key);
        self
    }
    /// Doppelklick oder Enter auf einer Zeile (Index in `rows`).
    #[track_caller]
    pub fn on_activate<R>(mut self, f: impl Fn(usize) -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_activate = Some(Rc::new(move |i: usize| {
            f(i);
        }));
        self
    }
    /// Lädt gerade: Platzhalter-Zeilen statt Inhalt.
    pub fn loading(mut self, on: bool) -> Self {
        self.loading = on;
        self
    }
    /// Text für den leeren Zustand (Standard: „Keine Ergebnisse.“).
    pub fn empty(mut self, title_text: &str, description: &str) -> Self {
        self.empty = Some((title_text.to_string(), description.to_string()));
        self
    }
    /// Feste Höhe in pt (sonst füllt die Tabelle ihren Container).
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }
    /// Ohne eigenen Rahmen, Hintergrund und Rundung – für Tabellen in Panes und Fenstern.
    pub fn borderless(mut self) -> Self {
        self.borderless = true;
        self
    }
    /// Name für Screenreader (z. B. „Bestellungen“).
    pub fn label(mut self, l: &str) -> Self {
        self.label = Some(l.to_string());
        self
    }

    /// Anzeigereihenfolge, gecacht bis sich Eingaben ändern.
    fn view_order(&self, sort: Option<(usize, SortDir)>, query: &str) -> Rc<Vec<usize>> {
        let key = hash_of(&(sort, query, self.filter_key, self.filter.is_some(), self.columns.len()));
        if let Some(c) = self.cache.borrow().as_ref()
            && c.key == key
            && !deps_changed(&c.deps)
        {
            // Lesezugriff melden, damit ein umgebendes `memo` die Daten weiter verfolgt.
            self.rows.with(|_| ());
            return c.order.clone();
        }
        let texts: Vec<TextFn<T>> = self.columns.iter().filter_map(|c| c.text.clone()).collect();
        let cmp = sort.and_then(|(i, d)| self.columns.get(i).and_then(|c| c.cmp.as_ref()).map(|f| (f, d)));
        begin_track();
        let order = self.rows.with(|rows| compute_order(rows, &texts, cmp, query, self.filter.as_ref()));
        let deps = end_track();
        let order = Rc::new(order);
        *self.cache.borrow_mut() = Some(ViewCache { key, deps, order: order.clone() });
        order
    }

    fn build(self) -> Element {
        let t = theme();
        let st = self.state;
        let owner = self.owner;
        let mode = self.mode;
        let row_h = self.row_height;
        let has_keys = owns_keys(owner);

        let overrides = st.widths.get();
        let widths: Rc<Vec<f32>> = Rc::new(
            self.columns
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    overrides.get(i).copied().filter(|w| *w > 0.0).unwrap_or(c.width).clamp(c.min_width, c.max_width)
                })
                .collect(),
        );
        let check_w = if self.checkboxes { CHECK_W } else { 0.0 };
        let content_w = check_w + widths.iter().sum::<f32>();
        let sort = st.sort.get().filter(|(c, _)| self.columns.get(*c).is_some_and(|c| c.cmp.is_some()));
        let query = self.search.map(|q| q.get()).unwrap_or_default();
        let order = self.view_order(sort, &query);
        let n = order.len();
        let selected = Rc::new(st.selected.get());
        let active = st.active.get();

        // Seitliches Scrollen: Breite aus dem letzten Frame (Sonde im Körper).
        let avail_w = self.probe.get();
        let max_off = if avail_w > 0.0 { (content_w - avail_w).max(0.0) } else { 0.0 };
        let h_off = st.h_offset.get().clamp(0.0, max_off);
        let overflow = max_off > 0.5;

        let cols = Rc::new(self.columns);
        let header = header_row(&cols, &widths, sort, &selected, &order, self.checkboxes, content_w, h_off, st, t);

        let body: Element = if self.loading {
            loading_rows(&widths, check_w, row_h, t)
        } else if n == 0 {
            let (title_text, desc) = self.empty.clone().unwrap_or_else(|| (crate::tr("kit.no_results"), String::new()));
            col()
                .w_full()
                .h_full()
                .min_h(96.0)
                .gap(4.0)
                .center()
                .name("DataTableEmpty")
                .child(text(title_text).font_size(13.0).medium().color(t.muted_foreground))
                .child_if(!desc.is_empty(), || {
                    text(desc).font_size(12.5).color(t.muted_foreground.fade(0.8)).text_center().max_w(360.0)
                })
        } else {
            let rows = self.rows;
            let ord = order.clone();
            let cols_b = cols.clone();
            let widths_b = widths.clone();
            let sel_b = selected.clone();
            let on_activate = self.on_activate.clone();
            let checkboxes = self.checkboxes;
            let builder = move |pos: usize| -> Element {
                let Some(&d) = ord.get(pos) else { return div() };
                let is_sel = sel_b.binary_search(&d).is_ok();
                let cells: Vec<Element> = rows.with(|v| match v.get(d) {
                    Some(r) => cols_b.iter().enumerate().map(|(i, c)| data_cell(c, r, widths_b[i], t)).collect(),
                    None => Vec::new(),
                });
                let view = ord.clone();
                let act = on_activate.clone();
                let hover = t.muted.fade(0.55);
                let sel_bg = t.muted;
                let check = checkboxes.then(|| {
                    let view = ord.clone();
                    stack()
                        .w(CHECK_W)
                        .h_full()
                        .center()
                        .cursor(Cursor::Pointer)
                        .on_click(move |_| {
                            claim_keys(owner);
                            let mut s = st.sel();
                            let m = if mode == SelectionMode::Multi { mode } else { SelectionMode::Single };
                            sel_click(&mut s, &view, pos, false, true, m);
                            st.apply(s);
                        })
                        .no_focus()
                        .aria_label(crate::tr("kit.select_row"))
                        .role(Role::CheckBox)
                        .aria_checked(is_sel)
                        .child(check_box(is_sel, false, t))
                });
                row()
                    .h(row_h)
                    .w_full()
                    .bg(if is_sel { sel_bg } else { Color::TRANSPARENT })
                    .border_b(HAIRLINE, t.border.fade(0.7))
                    .when(has_keys && active == Some(d), |r| r.border(1.5, t.ring.fade(0.65)))
                    .hover(move |v| if is_sel { v } else { v.bg(hover) })
                    .cursor(Cursor::Default)
                    .on_click(move |e| {
                        claim_keys(owner);
                        let mut s = st.sel();
                        sel_click(&mut s, &view, pos, e.modifiers.shift, e.modifiers.primary(), mode);
                        st.apply(s);
                        if e.click_count >= 2
                            && let Some(f) = &act
                        {
                            f(d);
                        }
                    })
                    .no_focus()
                    .role(Role::Row)
                    .aria_selected(is_sel)
                    .child(
                        row()
                            .h_full()
                            .w_full()
                            .min_w(content_w)
                            .offset(-h_off, 0.0)
                            .items_center()
                            .child_opt(check)
                            .children(cells),
                    )
            };
            virtual_list(n, row_h, builder).w_full().grow(1.0).max_h(4000.0).scroll_handle(st.scroll)
        };

        // Sonde: misst die sichtbare Breite (beim Zeichnen) und baut neu, wenn Überlauf kippt.
        let probe = self.probe.clone();
        let probe_el = canvas(move |c| {
            let old = probe.get();
            let w = c.width();
            if (old - w).abs() > 0.5 {
                probe.set(w);
                let was = old > 0.0 && content_w > old + 0.5;
                let is = content_w > w + 0.5;
                if was != is || old <= 0.0 {
                    request_rebuild();
                }
            }
        })
        .absolute()
        .inset(0.0)
        .aria_hidden();

        let hbar = overflow.then(|| h_scrollbar(st.h_offset, h_off, content_w, avail_w, t));
        let body_stack =
            stack().w_full().grow(1.0).min_h(0.0).items_start().child(body).child(probe_el).child_opt(hbar);

        let view_k = order.clone();
        let act_k = self.on_activate.clone();
        let probe_k = self.probe.clone();
        let label = self.label.clone().unwrap_or_else(|| crate::tr("kit.table"));
        let container = col()
            .w_full()
            .when(self.height.is_none(), |c| c.h_full())
            .when_some(self.height, |c, h| c.h(h))
            .min_h(140.0)
            .color(t.card_foreground)
            .when(!self.borderless, |c| c.bg(t.card).squircle(t.radius_lg()).hairline(t.border))
            .clip()
            .name("DataTable")
            .role(Role::Grid)
            .aria_label(label)
            .aria_value(crate::tr_n("kit.rows", n as i64))
            .on_key(move |k| {
                owns_keys(owner) && table_key(k, st, &view_k, mode, row_h, content_w, &probe_k, act_k.as_deref())
            })
            .child(header)
            .child(body_stack);
        keyboard_focus(container, owner, t)
    }
}

impl<T: 'static> From<DataTable<T>> for Element {
    fn from(t: DataTable<T>) -> Element {
        t.build()
    }
}

/// Kleine Erweiterung: `.when_some(Option<T>, |e, v| ..)`.
trait WhenSome: Sized {
    fn when_some<V>(self, v: Option<V>, f: impl FnOnce(Self, V) -> Self) -> Self;
}

impl WhenSome for Element {
    fn when_some<V>(self, v: Option<V>, f: impl FnOnce(Self, V) -> Self) -> Self {
        match v {
            Some(v) => f(self, v),
            None => self,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn table_key(
    k: &KeyEvent,
    st: TableState,
    view: &[usize],
    mode: SelectionMode,
    row_h: f32,
    content_w: f32,
    probe: &Cell<f32>,
    on_activate: Option<&dyn Fn(usize)>,
) -> bool {
    let m = k.modifiers;
    let page = ((st.scroll.viewport_height() / row_h).floor() as usize).saturating_sub(1).max(1);
    let nav = match k.key {
        Key::Up => Some(Nav::Up),
        Key::Down => Some(Nav::Down),
        Key::PageUp => Some(Nav::PageUp(page)),
        Key::PageDown => Some(Nav::PageDown(page)),
        Key::Home => Some(Nav::Home),
        Key::End => Some(Nav::End),
        _ => None,
    };
    if let Some(nav) = nav {
        let mut s = st.sel();
        if let Some(pos) = sel_move(&mut s, view, nav, m.shift, mode) {
            st.apply(s);
            st.scroll.reveal_row(pos);
        }
        return true;
    }
    match &k.key {
        Key::Space => {
            let mut s = st.sel();
            sel_toggle_active(&mut s, mode);
            st.apply(s);
            true
        }
        Key::Enter => {
            if let (Some(d), Some(f)) = (st.active.get(), on_activate) {
                f(d);
            }
            true
        }
        Key::Escape => {
            if st.selected.with(|v| v.is_empty()) {
                return false;
            }
            st.clear_selection();
            true
        }
        Key::Left | Key::Right => {
            let max = (content_w - probe.get()).max(0.0);
            let step = if k.key == Key::Left { -48.0 } else { 48.0 };
            st.h_offset.set((st.h_offset.get() + step).clamp(0.0, max));
            true
        }
        Key::Char(c) if m.primary() && c.eq_ignore_ascii_case("a") && mode == SelectionMode::Multi => {
            let mut all = view.to_vec();
            all.sort_unstable();
            st.selected.set(all);
            true
        }
        _ => false,
    }
}

// ------------------------------------------------------------------ Bausteine

/// Checkbox im shadcn-Stil (16×16), optional „teilweise“ (Minus).
fn check_box(on: bool, partial: bool, t: Theme) -> Element {
    let filled = on || partial;
    stack()
        .square(16.0)
        .squircle(4.0)
        .bg(if filled { t.primary } else { t.surface_input() })
        .hairline(if filled { t.primary } else { t.input })
        .shadows(t.shadow_2xs())
        .transition(Spring::SNAPPY)
        .center()
        .child(
            icon(if on { Icon::Check } else { Icon::Minus })
                .icon_size(12.0)
                .icon_stroke(2.4)
                .color(t.primary_foreground)
                .opacity(if filled { 1.0 } else { 0.0 })
                .scale(if filled { 1.0 } else { 0.45 })
                .transition(Spring::BOUNCY),
        )
}

fn justify_for(a: Align) -> Justify {
    match a {
        Align::End => Justify::End,
        Align::Center => Justify::Center,
        _ => Justify::Start,
    }
}

fn sized(e: Element, c: &Column<impl Sized>, w: f32) -> Element {
    if c.grow { e.grow(1.0).min_w(w) } else { e.w(w) }
}

fn data_cell<T>(c: &Column<T>, r: &T, w: f32, t: Theme) -> Element {
    let content = match (&c.cell, &c.text) {
        (Some(f), _) => f(r),
        // Ausrichtung über `justify` der Zelle: einzeilige Texte haben ihre natürliche Breite.
        (None, Some(g)) => {
            let el = text(g(r)).font_size(13.0).truncate();
            if c.align == Align::End { el.tabular() } else { el }
        }
        (None, None) => div(),
    };
    let cell = row()
        .h_full()
        .px(CELL_PX)
        .items_center()
        .justify(justify_for(c.align))
        .color(t.foreground)
        .clip()
        .role(Role::Cell)
        .child(content);
    sized(cell, c, w)
}

fn sort_glyph(dir: Option<SortDir>, t: Theme) -> Element {
    match dir {
        Some(SortDir::Asc) => glyph(Glyph::ArrowUp, 13.0, t.foreground),
        Some(SortDir::Desc) => glyph(Glyph::ArrowDown, 13.0, t.foreground),
        None => glyph(Glyph::ArrowUpDown, 13.0, t.muted_foreground.fade(0.7)),
    }
}

#[allow(clippy::too_many_arguments)]
fn header_row<T>(
    cols: &Rc<Vec<Column<T>>>,
    widths: &Rc<Vec<f32>>,
    sort: Option<(usize, SortDir)>,
    selected: &[usize],
    view: &Rc<Vec<usize>>,
    checkboxes: bool,
    content_w: f32,
    h_off: f32,
    st: TableState,
    t: Theme,
) -> Element {
    let n_cols = cols.len();
    let resizing = st.resizing.get();
    let mut cells: Vec<Element> = Vec::with_capacity(n_cols + 1);
    if checkboxes {
        let (all, some) = check_state(selected, view);
        let v = view.clone();
        cells.push(
            stack()
                .w(CHECK_W)
                .h_full()
                .center()
                .cursor(Cursor::Pointer)
                .on_click(move |_| {
                    let mut s = st.sel();
                    toggle_all(&mut s, &v);
                    st.apply(s);
                })
                .role(Role::CheckBox)
                .aria_checked(all)
                .aria_label(crate::tr("kit.select_all"))
                .child(check_box(all, some && !all, t)),
        );
    }
    for (i, c) in cols.iter().enumerate() {
        let dir = sort.filter(|(sc, _)| *sc == i).map(|(_, d)| d);
        let sortable = c.cmp.is_some();
        let w = widths[i];
        let fg = if dir.is_some() { t.foreground } else { t.muted_foreground };
        let mut title_el = row()
            .h(28.0)
            .px(8.0)
            .gap(6.0)
            .items_center()
            .squircle(t.radius_sm().max(5.0))
            .color(fg)
            // Rechtsbündig: Pfeil vor den Titel, damit Titel und Werte an derselben Kante enden.
            .child_if(sortable && c.align == Align::End, || sort_glyph(dir, t))
            .child(text(c.title.clone()).font_size(12.5).medium().nowrap())
            .child_if(sortable && c.align != Align::End, || sort_glyph(dir, t));
        if sortable {
            let (hover, hover_fg) = (t.accent, t.accent_foreground);
            title_el = title_el
                .bg(Color::TRANSPARENT)
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(hover).color(hover_fg))
                .on_click(move |_| st.sort.update(|s| *s = next_sort(*s, i)))
                .focused({
                    let ring = t.ring.fade(0.45);
                    move |v| v.ring(2.0, ring)
                });
        }
        let desc = match dir {
            Some(SortDir::Asc) => crate::tr("kit.sorted_asc"),
            Some(SortDir::Desc) => crate::tr("kit.sorted_desc"),
            None if sortable => crate::tr("kit.sortable"),
            None => String::new(),
        };
        let cell = row()
            .h_full()
            .px(CELL_PX - 8.0)
            .items_center()
            .justify(justify_for(c.align))
            .role(Role::ColumnHeader)
            .aria_label(c.title.clone())
            .when(!desc.is_empty(), |e| e.aria_description(desc))
            .child(title_el)
            .child(resize_handle(i, w, c.min_width, c.max_width, n_cols, resizing == Some(i), st, t));
        cells.push(sized(cell, c, w));
    }
    row()
        .h(HEADER_H)
        .w_full()
        .bg(t.muted.fade(if t.dark { 0.28 } else { 0.4 }))
        .border_b(HAIRLINE, t.border)
        .clip()
        .name("DataTableHeader")
        .child(row().h_full().w_full().min_w(content_w).offset(-h_off, 0.0).items_center().children(cells))
}

#[allow(clippy::too_many_arguments)]
fn resize_handle(
    i: usize,
    w: f32,
    min: f32,
    max: f32,
    n_cols: usize,
    active: bool,
    st: TableState,
    t: Theme,
) -> Element {
    let start = Rc::new(Cell::new(w));
    let line = t.ring.fade(0.85);
    let set = move |v: f32| {
        st.widths.update(|ws| {
            if ws.len() != n_cols {
                ws.resize(n_cols, 0.0);
            }
            ws[i] = v;
        })
    };
    stack()
        .absolute()
        .top(0.0)
        .bottom(0.0)
        .right(0.0)
        .w(9.0)
        .center()
        .cursor(Cursor::ResizeHorizontal)
        .group()
        .on_drag(move |e| match e.phase {
            DragPhase::Start => {
                start.set(w);
                st.resizing.set(Some(i));
            }
            DragPhase::Move => set((start.get() + e.total.x).clamp(min, max).round()),
            DragPhase::End => st.resizing.set(None),
        })
        .on_click(move |e| {
            // Doppelklick: Standardbreite.
            if e.click_count >= 2 {
                set(0.0);
            }
        })
        .no_focus()
        .aria_hidden()
        .child(
            div()
                .w(2.0)
                .h(20.0)
                .rounded_full()
                .bg(if active { line } else { Color::TRANSPARENT })
                .transition(Spring::SNAPPY)
                .group_hover(move |v| v.bg(line)),
        )
}

fn loading_rows(widths: &[f32], check_w: f32, row_h: f32, t: Theme) -> Element {
    col().w_full().name("DataTableLoading").aria_label(crate::tr("kit.loading")).children((0..8).map(|r| {
        row()
            .h(row_h)
            .w_full()
            .items_center()
            .border_b(HAIRLINE, t.border.fade(0.7))
            .child_if(check_w > 0.0, || stack().w(check_w).h_full().center().child(skeleton(16.0, 16.0)))
            .children(widths.iter().enumerate().map(|(i, w)| {
                let f = [0.62, 0.48, 0.7, 0.4, 0.55][(i + r) % 5];
                row()
                    .w(*w)
                    .h_full()
                    .px(CELL_PX)
                    .items_center()
                    .child(skeleton(((w - 2.0 * CELL_PX) * f).max(12.0), 11.0))
            }))
    }))
}

fn h_scrollbar(off: Signal<f32>, cur: f32, content_w: f32, avail_w: f32, t: Theme) -> Element {
    let ratio = (avail_w / content_w).clamp(0.05, 1.0);
    let track = (avail_w - 8.0).max(1.0);
    let thumb_w = (track * ratio).max(28.0);
    let max_off = (content_w - avail_w).max(1.0);
    let x = (cur / max_off).clamp(0.0, 1.0) * (track - thumb_w);
    let start = Rc::new(Cell::new(cur));
    let (idle, hot) = (t.foreground.fade(0.22), t.foreground.fade(0.42));
    row()
        .absolute()
        .left(4.0)
        .right(4.0)
        .bottom(2.0)
        .h(10.0)
        .items_center()
        .cursor(Cursor::Default)
        .group()
        .on_drag(move |e| {
            if e.phase == DragPhase::Start {
                start.set(off.get());
            }
            let px_per_pt = max_off / (track - thumb_w).max(1.0);
            off.set((start.get() + e.total.x * px_per_pt).clamp(0.0, max_off));
        })
        .no_focus()
        .aria_hidden()
        .child(div().w(x).h(1.0))
        .child(
            div().w(thumb_w).h(6.0).rounded_full().bg(idle).transition(Spring::SNAPPY).group_hover(move |v| v.bg(hot)),
        )
}

// ------------------------------------------------------------------ Statische Tabelle

/// Einfache shadcn-Tabelle (Builder): Kopfzeile, Zeilen aus Elementen, optional Fußzeile und Unterschrift.
/// Für viele Zeilen, Sortierung oder Auswahl: [`DataTable`].
pub struct Table {
    headers: Vec<String>,
    end: Vec<usize>,
    rows: Vec<Vec<Element>>,
    footer: Option<Vec<Element>>,
    caption: Option<String>,
}

impl Table {
    pub fn new(headers: &[&str]) -> Self {
        Table {
            headers: headers.iter().map(|s| s.to_string()).collect(),
            end: Vec::new(),
            rows: Vec::new(),
            footer: None,
            caption: None,
        }
    }
    /// Spalte `col` rechtsbündig (Beträge).
    pub fn align_end(mut self, col: usize) -> Self {
        self.end.push(col);
        self
    }
    /// Eine Zeile (eine Zelle je Spalte).
    pub fn row(mut self, cells: Vec<Element>) -> Self {
        self.rows.push(cells);
        self
    }
    /// Mehrere Zeilen.
    pub fn rows(mut self, rows: impl IntoIterator<Item = Vec<Element>>) -> Self {
        self.rows.extend(rows);
        self
    }
    /// Fußzeile (z. B. Summe), hervorgehoben.
    pub fn footer(mut self, cells: Vec<Element>) -> Self {
        self.footer = Some(cells);
        self
    }
    /// Unterschrift unter der Tabelle.
    pub fn caption(mut self, s: &str) -> Self {
        self.caption = Some(s.to_string());
        self
    }
}

fn table_line(cells: Vec<Element>, end: &[usize], h: f32, t: Theme) -> Element {
    row().w_full().h(h).items_center().children(cells.into_iter().enumerate().map(|(i, c)| {
        let right = end.contains(&i);
        row()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .px(10.0)
            .items_center()
            .justify(if right { Justify::End } else { Justify::Start })
            .color(t.foreground)
            .role(Role::Cell)
            .child(c)
    }))
}

impl From<Table> for Element {
    fn from(tb: Table) -> Element {
        let t = theme();
        let end = tb.end.clone();
        let header = row().w_full().h(40.0).items_center().border_b(HAIRLINE, t.border).children(
            tb.headers.iter().enumerate().map(|(i, h)| {
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .px(10.0)
                    .items_center()
                    .justify(if end.contains(&i) { Justify::End } else { Justify::Start })
                    .role(Role::ColumnHeader)
                    .child(text(h.clone()).font_size(12.5).medium().color(t.muted_foreground).nowrap())
            }),
        );
        let hover = t.muted.fade(0.5);
        let n = tb.rows.len();
        let body = col().w_full().children(tb.rows.into_iter().enumerate().map(|(k, cells)| {
            table_line(cells, &end, 44.0, t)
                .when(k + 1 < n, |r| r.border_b(HAIRLINE, t.border))
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(hover))
                .role(Role::Row)
        }));
        let footer = tb.footer.map(|cells| {
            table_line(cells, &end, 44.0, t)
                .bg(t.muted.fade(0.5))
                .border_t(HAIRLINE, t.border)
                .font_size(13.0)
                .medium()
                .role(Role::Row)
        });
        col()
            .w_full()
            .gap(10.0)
            .name("Table")
            .child(col().w_full().font_size(13.0).role(Role::Grid).child(header).child(body).child_opt(footer))
            .child_opt(tb.caption.map(|c| text(c).font_size(12.5).color(t.muted_foreground).text_center().w_full()))
    }
}

/// Einfache Tabelle in einem Aufruf (gleich breite Spalten).
pub fn table(headers: &[&str], rows: Vec<Vec<Element>>) -> Element {
    Table::new(headers).rows(rows).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_order_compares_numbers_by_value() {
        assert_eq!(natural_cmp("Datei 9", "Datei 10"), Ordering::Less);
        assert_eq!(natural_cmp("a2b", "a10b"), Ordering::Less);
        assert_eq!(natural_cmp("Zebra", "apfel"), Ordering::Greater, "Groß/klein egal");
        assert_eq!(natural_cmp("x007", "x7"), Ordering::Less, "gleicher Wert → eindeutiger Original-Vergleich");
        assert_eq!(natural_cmp("abc", "abcd"), Ordering::Less);
        let mut v = vec!["Item 20", "item 3", "Item 100", "Item 1"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, ["Item 1", "item 3", "Item 20", "Item 100"]);
    }

    #[test]
    fn sort_cycles_asc_desc_off() {
        assert_eq!(next_sort(None, 2), Some((2, SortDir::Asc)));
        assert_eq!(next_sort(Some((2, SortDir::Asc)), 2), Some((2, SortDir::Desc)));
        assert_eq!(next_sort(Some((2, SortDir::Desc)), 2), None);
        assert_eq!(next_sort(Some((1, SortDir::Desc)), 2), Some((2, SortDir::Asc)), "andere Spalte beginnt neu");
    }

    struct R {
        name: &'static str,
        n: i32,
    }

    fn rows() -> Vec<R> {
        vec![R { name: "Berta", n: 3 }, R { name: "anton", n: 1 }, R { name: "Cäsar", n: 3 }, R { name: "Dora", n: 2 }]
    }

    #[test]
    fn order_filters_searches_and_sorts_stably() {
        let rows = rows();
        let name: TextFn<R> = Rc::new(|r: &R| r.name.to_string());
        let by_n: CmpFn<R> = Rc::new(|a: &R, b: &R| a.n.cmp(&b.n));
        assert_eq!(compute_order(&rows, std::slice::from_ref(&name), None, "", None), vec![0, 1, 2, 3]);
        assert_eq!(compute_order(&rows, std::slice::from_ref(&name), None, "  AN ", None), vec![1], "Suche getrimmt");
        // Stabil: gleiche Werte behalten die Datenreihenfolge, auch absteigend.
        assert_eq!(compute_order(&rows, &[], Some((&by_n, SortDir::Asc)), "", None), vec![1, 3, 0, 2]);
        assert_eq!(compute_order(&rows, &[], Some((&by_n, SortDir::Desc)), "", None), vec![0, 2, 3, 1]);
        let odd: FilterFn<R> = Rc::new(|r: &R| r.n % 2 == 1);
        assert_eq!(compute_order(&rows, &[], Some((&by_n, SortDir::Desc)), "", Some(&odd)), vec![0, 2, 1]);
    }

    #[test]
    fn click_selection_with_modifiers() {
        let view = vec![4, 2, 7, 1, 9]; // Anzeigereihenfolge (Indizes in rows)
        let mut s = Sel::default();
        sel_click(&mut s, &view, 1, false, false, SelectionMode::Multi);
        assert_eq!((s.selected.clone(), s.anchor, s.active), (vec![2], Some(2), Some(2)));
        // ⇧-Klick: Bereich in Anzeigereihenfolge (Position 1..=3 → 2, 7, 1).
        sel_click(&mut s, &view, 3, true, false, SelectionMode::Multi);
        assert_eq!(s.selected, vec![1, 2, 7]);
        assert_eq!(s.anchor, Some(2), "Anker bleibt");
        // ⌘-Klick schaltet einzeln um.
        sel_click(&mut s, &view, 4, false, true, SelectionMode::Multi);
        assert_eq!(s.selected, vec![1, 2, 7, 9]);
        sel_click(&mut s, &view, 2, false, true, SelectionMode::Multi);
        assert_eq!(s.selected, vec![1, 2, 9]);
        assert_eq!(s.anchor, Some(7));
        // ⇧⌘-Klick erweitert, statt zu ersetzen.
        sel_click(&mut s, &view, 0, true, true, SelectionMode::Multi);
        assert_eq!(s.selected, vec![1, 2, 4, 7, 9]);
        // Einfach-Modus: immer genau eine, ⌘-Klick auf die gewählte hebt auf.
        let mut e = Sel::default();
        sel_click(&mut e, &view, 2, true, false, SelectionMode::Single);
        assert_eq!(e.selected, vec![7]);
        sel_click(&mut e, &view, 2, false, true, SelectionMode::Single);
        assert!(e.selected.is_empty());
        // Ohne Auswahl bewegt der Klick nur den Cursor.
        let mut none = Sel::default();
        sel_click(&mut none, &view, 0, false, false, SelectionMode::None);
        assert_eq!((none.selected.len(), none.active), (0, Some(4)));
    }

    #[test]
    fn keyboard_moves_and_extends() {
        let view = vec![10, 11, 12, 13, 14, 15];
        let mut s = Sel::default();
        assert_eq!(sel_move(&mut s, &view, Nav::Down, false, SelectionMode::Multi), Some(0), "von außen: erste");
        assert_eq!(sel_move(&mut s, &view, Nav::Down, false, SelectionMode::Multi), Some(1));
        assert_eq!(s.selected, vec![11]);
        // ⇧↓↓ erweitert ab dem Anker.
        sel_move(&mut s, &view, Nav::Down, true, SelectionMode::Multi);
        sel_move(&mut s, &view, Nav::Down, true, SelectionMode::Multi);
        assert_eq!(s.selected, vec![11, 12, 13]);
        // ⇧↑ verkleinert wieder.
        sel_move(&mut s, &view, Nav::Up, true, SelectionMode::Multi);
        assert_eq!(s.selected, vec![11, 12]);
        assert_eq!(sel_move(&mut s, &view, Nav::PageDown(10), false, SelectionMode::Multi), Some(5), "geklemmt");
        assert_eq!(sel_move(&mut s, &view, Nav::Home, false, SelectionMode::Multi), Some(0));
        assert_eq!(sel_move(&mut s, &view, Nav::Up, false, SelectionMode::Multi), Some(0), "bleibt oben");
        assert_eq!(sel_move(&mut s, &view, Nav::End, true, SelectionMode::Multi), Some(5));
        assert_eq!(s.selected, view, "⇧Ende wählt bis zum Ende");
        assert_eq!(sel_move(&mut Sel::default(), &[], Nav::Down, false, SelectionMode::Multi), None);
        // Leertaste schaltet um, Einfach-Modus wählt.
        let mut t = Sel { active: Some(12), ..Default::default() };
        sel_toggle_active(&mut t, SelectionMode::Multi);
        assert_eq!(t.selected, vec![12]);
        sel_toggle_active(&mut t, SelectionMode::Multi);
        assert!(t.selected.is_empty());
    }

    #[test]
    fn header_checkbox_toggles_visible_rows() {
        let view = vec![3, 1, 2];
        let mut s = Sel { selected: vec![1, 8], ..Default::default() };
        assert_eq!(check_state(&s.selected, &view), (false, true));
        toggle_all(&mut s, &view);
        assert_eq!(s.selected, vec![1, 2, 3, 8], "unsichtbare Auswahl bleibt");
        assert_eq!(check_state(&s.selected, &view), (true, true));
        toggle_all(&mut s, &view);
        assert_eq!(s.selected, vec![8]);
    }
}
