//! Kontext- und Dropdown-Menüs (Radix/shadcn-Stil) mit Tastatur-Navigation:
//! ↑/↓/Pos1/Ende wandern über wählbare Einträge, Enter/Leertaste löst aus, Esc schließt,
//! Buchstaben springen zum nächsten passenden Eintrag (Typeahead).
//!
//! ```ignore
//! let items = vec![
//!     MenuEntry::label("Datei"),
//!     MenuEntry::item("Kopieren").icon(Icon::Copy).shortcut("⌘C").on_select(|| copy()),
//!     MenuEntry::separator(),
//!     MenuEntry::item("Löschen").destructive().shortcut("⌫").on_select(|| delete()),
//! ];
//! context_menu(karte, items.clone());
//! dropdown_menu(button_outline("Optionen"), items);
//! ```

use std::rc::Rc;
use velt_core::{Color, Point, Rect, Signal, Spring};

use super::glyphs::Glyph;
use super::{Action, POP_IN, dismiss_layer, modal_anchored, modal_point, rect_has, surface};
use velt_ui::Placement;
use velt_ui::use_state;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EntryKind {
    Item,
    Separator,
    Label,
}

/// Eintrag eines Kontext- oder Dropdown-Menüs (Builder).
#[derive(Clone)]
pub struct MenuEntry {
    kind: EntryKind,
    text: String,
    icon: Option<Icon>,
    glyph: Option<Glyph>,
    shortcut: Option<String>,
    destructive: bool,
    disabled: bool,
    checked: Option<bool>,
    on_select: Option<Action>,
}

impl MenuEntry {
    fn base(kind: EntryKind, text: String) -> Self {
        MenuEntry {
            kind,
            text,
            icon: None,
            glyph: None,
            shortcut: None,
            destructive: false,
            disabled: false,
            checked: None,
            on_select: None,
        }
    }
    /// Normaler, auswählbarer Eintrag.
    pub fn item(label: impl Into<String>) -> Self {
        Self::base(EntryKind::Item, label.into())
    }
    /// Trennlinie.
    pub fn separator() -> Self {
        Self::base(EntryKind::Separator, String::new())
    }
    /// Nicht wählbare Gruppen-Überschrift.
    pub fn label(text: impl Into<String>) -> Self {
        Self::base(EntryKind::Label, text.into())
    }
    pub fn icon(mut self, ic: Icon) -> Self {
        self.icon = Some(ic);
        self
    }
    /// Kit-Symbol statt eingebautem Icon (z. B. `Glyph::Trash`).
    pub fn glyph(mut self, g: Glyph) -> Self {
        self.glyph = Some(g);
        self
    }
    /// Tastenkürzel rechts (nur Anzeige, z. B. „⌘C“).
    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    /// Rot hervorgehoben (Löschen & Co.).
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    /// Häkchen-Eintrag (an/aus).
    pub fn checked(mut self, c: bool) -> Self {
        self.checked = Some(c);
        self
    }
    #[track_caller]
    pub fn on_select<R>(mut self, f: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_select = Some(Rc::new(move || {
            f();
        }));
        self
    }
    pub(crate) fn selectable(&self) -> bool {
        self.kind == EntryKind::Item && !self.disabled
    }
}

// ------------------------------------------------------------------ Navigation (reine Logik)

/// Nächster wählbarer Index in Richtung `dir` (±1), mit Umlauf. `None` als Start = von außen.
pub(crate) fn step_index(enabled: &[bool], cur: Option<usize>, dir: i32) -> Option<usize> {
    let n = enabled.len();
    if n == 0 || !enabled.iter().any(|e| *e) {
        return None;
    }
    let mut i = match (cur, dir >= 0) {
        (Some(c), true) => (c + 1) % n,
        (Some(c), false) => (c + n - 1) % n,
        (None, true) => 0,
        (None, false) => n - 1,
    };
    for _ in 0..n {
        if enabled[i] {
            return Some(i);
        }
        i = if dir >= 0 { (i + 1) % n } else { (i + n - 1) % n };
    }
    None
}

/// Typeahead: nächster wählbarer Eintrag nach `cur`, dessen Text mit `ch` beginnt.
pub(crate) fn typeahead(labels: &[(&str, bool)], cur: Option<usize>, ch: &str) -> Option<usize> {
    let n = labels.len();
    if n == 0 || ch.is_empty() {
        return None;
    }
    let ch = ch.to_lowercase();
    let start = cur.map(|c| c + 1).unwrap_or(0);
    (0..n).map(|k| (start + k) % n).find(|&i| labels[i].1 && labels[i].0.to_lowercase().starts_with(&ch))
}

// ------------------------------------------------------------------ Darstellung

fn entry_row(
    e: &MenuEntry,
    i: usize,
    active: bool,
    lead: bool,
    hi: Signal<Option<usize>>,
    close: Action,
    t: Theme,
) -> Element {
    match e.kind {
        // Keine `w_full()`/Spacer im Portal: sie würden auf Fensterbreite messen – Spalte streckt ohnehin.
        EntryKind::Separator => return div().h(0.5).my(4.0).mx(-4.0).bg(t.border),
        EntryKind::Label => {
            return row()
                .h(28.0)
                .px(8.0)
                .items_center()
                .child(text(e.text.clone()).font_size(11.5).semibold().color(t.muted_foreground).nowrap());
        }
        EntryKind::Item => {}
    }
    let (fg, hi_bg, hi_fg, ic_col) = if e.destructive {
        (t.destructive, t.destructive.fade(0.12), t.destructive, t.destructive)
    } else {
        (t.popover_foreground, t.accent, t.accent_foreground, t.muted_foreground)
    };
    let lead_el = if let Some(c) = e.checked {
        Some(icon(Icon::Check).icon_size(14.0).icon_stroke(2.2).color(fg).opacity(if c { 1.0 } else { 0.0 }))
    } else if let Some(ic) = e.icon {
        Some(icon(ic).icon_size(14.5).color(if active { hi_fg } else { ic_col }))
    } else {
        e.glyph.map(|g| super::glyphs::glyph(g, 14.5, if active { hi_fg } else { ic_col }))
    };
    let act = e.on_select.clone();
    let selectable = e.selectable();
    let mut r = row()
        .h(32.0)
        .px(8.0)
        .gap(28.0)
        .items_center()
        .justify_between()
        .squircle(t.radius_sm().max(5.0))
        .bg(if active { hi_bg } else { Color::TRANSPARENT })
        .color(if active { hi_fg } else { fg })
        .transition(Spring::SNAPPY)
        .name("MenuItem")
        .disabled(e.disabled)
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child_if(lead, || stack().square(16.0).center().child_opt(lead_el))
                .child(text(e.text.clone()).font_size(13.0).nowrap()),
        )
        .child_opt(e.shortcut.clone().map(|s| {
            text(velt_ui::shortcut_text(&s))
                .font_size(11.5)
                .tracking(0.06)
                .color(if active { hi_fg.fade(0.7) } else { t.muted_foreground })
                .nowrap()
        }));
    if selectable {
        r = r
            .cursor(Cursor::Pointer)
            .on_hover(move |h| {
                if h {
                    hi.set_if_changed(Some(i));
                } else if hi.get() == Some(i) {
                    hi.set(None);
                }
            })
            .on_click(move |_| {
                close();
                if let Some(f) = &act {
                    f();
                }
            });
    }
    r
}

/// Menü-Fläche inkl. Tastatur-Handler.
pub(crate) fn menu_panel(entries: Rc<Vec<MenuEntry>>, hi: Signal<Option<usize>>, close: Action) -> Element {
    let t = theme();
    let cur = hi.get();
    let lead = entries.iter().any(|e| e.icon.is_some() || e.glyph.is_some() || e.checked.is_some());
    let rows: Vec<Element> =
        entries.iter().enumerate().map(|(i, e)| entry_row(e, i, cur == Some(i), lead, hi, close.clone(), t)).collect();
    let ents = entries.clone();
    surface(t).min_w(212.0).name("Menu").enter(POP_IN).on_key(move |k| menu_key(k, &ents, hi, &close)).children(rows)
}

fn menu_key(k: &KeyEvent, entries: &[MenuEntry], hi: Signal<Option<usize>>, close: &Action) -> bool {
    let enabled: Vec<bool> = entries.iter().map(MenuEntry::selectable).collect();
    let cur = hi.get();
    match &k.key {
        Key::Escape | Key::Tab => {
            close();
            true
        }
        Key::Down => {
            hi.set(step_index(&enabled, cur, 1));
            true
        }
        Key::Up => {
            hi.set(step_index(&enabled, cur, -1));
            true
        }
        Key::Home | Key::PageUp => {
            hi.set(step_index(&enabled, None, 1));
            true
        }
        Key::End | Key::PageDown => {
            hi.set(step_index(&enabled, None, -1));
            true
        }
        Key::Enter | Key::Space => {
            if let Some(i) = cur.filter(|&i| enabled.get(i).copied().unwrap_or(false)) {
                close();
                if let Some(f) = &entries[i].on_select {
                    f();
                }
            }
            true
        }
        Key::Char(c) if k.modifiers.types_text() => {
            let labels: Vec<(&str, bool)> = entries.iter().map(|e| (e.text.as_str(), e.selectable())).collect();
            if let Some(i) = typeahead(&labels, cur, c) {
                hi.set(Some(i));
            }
            true
        }
        _ => false,
    }
}

/// Rechtsklick-Menü an der Mausposition (Zustand intern).
/// Esc, Klick oder Rechtsklick außerhalb schließen es.
#[track_caller]
pub fn context_menu(trigger: Element, items: Vec<MenuEntry>) -> Element {
    let at = use_state(|| None::<Point>);
    context_menu_at(at, trigger, items)
}

/// Wie [`context_menu`], aber mit eigenem Zustand: `Some(pos)` = offen an `pos` (Fensterkoordinaten).
#[track_caller]
pub fn context_menu_at(open_at: Signal<Option<Point>>, trigger: Element, items: Vec<MenuEntry>) -> Element {
    let hi = use_state(|| None::<usize>);
    let area = use_state(|| Rect::ZERO);
    let wrap = stack().name("ContextMenu").child(trigger).on_context_menu(move |e| {
        area.set(e.rect);
        hi.set(None);
        open_at.set(Some(e.pos));
    });
    let Some(pos) = open_at.get() else { return wrap };
    let close: Action = Rc::new(move || open_at.set(None));
    let entries = Rc::new(items);
    wrap.child(dismiss_layer(
        move |_| open_at.set(None),
        move |e| {
            // Erneuter Rechtsklick im selben Bereich → Menü wandert mit, sonst schließen.
            if rect_has(area.get(), e.pos) {
                hi.set(None);
                open_at.set(Some(e.pos));
            } else {
                open_at.set(None);
            }
        },
    ))
    .child(modal_point(pos, menu_panel(entries, hi, close)).key((pos.x.to_bits(), pos.y.to_bits())))
}

/// Dropdown-Menü unter einem Auslöser (Klick öffnet/schließt, Zustand intern).
#[track_caller]
pub fn dropdown_menu(trigger: Element, items: Vec<MenuEntry>) -> Element {
    let open = use_state(|| false);
    dropdown_menu_with(open, Placement::BottomStart, trigger, items)
}

/// Dropdown-Menü mit eigenem Offen-Zustand und Platzierung.
#[track_caller]
pub fn dropdown_menu_with(
    open: Signal<bool>,
    placement: Placement,
    trigger: Element,
    items: Vec<MenuEntry>,
) -> Element {
    let hi = use_state(|| None::<usize>);
    let is_open = open.get();
    let trig = trigger.on_click(move |_| {
        hi.set(None);
        open.toggle();
    });
    let wrap = stack().name("DropdownMenu").child(trig);
    if !is_open {
        return wrap;
    }
    let close: Action = Rc::new(move || open.set(false));
    let entries = Rc::new(items);
    wrap.child(dismiss_layer(move |_| open.set(false), move |_| open.set(false))).child(modal_anchored(
        placement,
        6.0,
        menu_panel(entries, hi, close),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_skips_disabled_and_wraps() {
        let en = [false, true, false, true, true];
        assert_eq!(step_index(&en, None, 1), Some(1));
        assert_eq!(step_index(&en, None, -1), Some(4));
        assert_eq!(step_index(&en, Some(1), 1), Some(3));
        assert_eq!(step_index(&en, Some(4), 1), Some(1), "Umlauf ans Ende");
        assert_eq!(step_index(&en, Some(1), -1), Some(4), "Umlauf an den Anfang");
        assert_eq!(step_index(&[false, false], None, 1), None);
        assert_eq!(step_index(&[], Some(0), 1), None);
    }

    #[test]
    fn typeahead_finds_next_match() {
        let labels = [("Kopieren", true), ("Einfügen", true), ("Kürzen", false), ("Kommentar", true)];
        assert_eq!(typeahead(&labels, None, "k"), Some(0));
        assert_eq!(typeahead(&labels, Some(0), "K"), Some(3), "deaktivierte werden übersprungen");
        assert_eq!(typeahead(&labels, Some(3), "k"), Some(0), "Umlauf");
        assert_eq!(typeahead(&labels, None, "x"), None);
    }

    #[test]
    fn entries_selectable() {
        assert!(MenuEntry::item("A").selectable());
        assert!(!MenuEntry::item("A").disabled(true).selectable());
        assert!(!MenuEntry::separator().selectable());
        assert!(!MenuEntry::label("L").selectable());
    }
}
