//! Leisten für Desktop-Apps: [`toolbar`] (Radix Toolbar), [`status_bar`], [`menubar`]
//! (App-Menü im Fenster mit Tastatur) und [`navigation_menu`] (shadcn Navigation Menu).
//!
//! ```ignore
//! menubar(vec![
//!     ("Datei", vec![MenuEntry::item("Neu").shortcut("⌘N"), MenuEntry::item("Öffnen …")]),
//!     ("Bearbeiten", vec![MenuEntry::item("Rückgängig").shortcut("⌘Z")]),
//! ])
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use velt_core::{Color, Rect, Signal, Spring};

use super::glyphs::{Symbol, symbol};
use super::menu::{MenuEntry, menu_panel, step_index};
use super::{Action, claim_keys, keyboard_focus, modal_anchored, owns_keys, passive_layer, surface};
use velt_ui::Placement;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

// ------------------------------------------------------------------ Werkzeugleiste

/// Werkzeugleiste: Zeile aus [`toolbar_button`]s, [`toolbar_toggle`]s, Trennern und beliebigen
/// Elementen (Suchfeld, Buttons …). Ohne eigenen Rahmen – die App setzt Fläche und Linie.
pub fn toolbar(items: Vec<Element>) -> Element {
    row()
        .h(40.0)
        .px(6.0)
        .gap(2.0)
        .items_center()
        .name("Toolbar")
        .role(Role::Toolbar)
        .aria_label(crate::tr("kit.toolbar"))
        .children(items)
}

fn tool_square(active: bool, t: Theme) -> Element {
    let (hover, hover_fg) = (t.accent, t.accent_foreground);
    let el = stack()
        .square(30.0)
        .center()
        .squircle(t.radius_sm().max(5.0))
        .bg(if active { t.accent } else { Color::TRANSPARENT })
        .color(if active { t.accent_foreground } else { t.muted_foreground })
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(hover_fg))
        .active(|v| v.scale(0.94));
    super::focus_ring(el, t)
}

/// Symbol-Button der Werkzeugleiste (30×30, Tooltip und Screenreader-Name = `label`).
pub fn toolbar_button(sym: impl Into<Symbol>, label: &str) -> Element {
    let t = theme();
    tool_square(false, t)
        .tooltip(label)
        .aria_label(label)
        .role(Role::Button)
        .child(symbol(sym.into(), 16.0, t.foreground.fade(0.85)))
        .on_click(|_| {})
}

/// Umschalt-Button der Werkzeugleiste (fett, kursiv …): gedrückt = hinterlegt.
pub fn toolbar_toggle(on: Signal<bool>, sym: impl Into<Symbol>, label: &str) -> Element {
    let t = theme();
    let v = on.get();
    tool_square(v, t)
        .tooltip(label)
        .aria_label(label)
        .role(Role::Button)
        .aria_checked(v)
        .on_click(move |_| on.toggle())
        .child(symbol(sym.into(), 16.0, if v { t.accent_foreground } else { t.foreground.fade(0.85) }))
}

/// Senkrechter Trenner zwischen Gruppen der Werkzeugleiste.
pub fn toolbar_separator() -> Element {
    div().w(1.0).h(20.0).mx(6.0).bg(theme().border).aria_hidden()
}

// ------------------------------------------------------------------ Statusleiste

/// Statusleiste am Fensterrand: links Zustände, rechts Metadaten (Zeile/Spalte, Kodierung …).
pub fn status_bar(left: Vec<Element>, right: Vec<Element>) -> Element {
    let t = theme();
    row()
        .w_full()
        .h(26.0)
        .px(10.0)
        .gap(14.0)
        .items_center()
        .bg(t.sidebar)
        .color(t.muted_foreground)
        .border_t(HAIRLINE, t.border)
        .font_size(11.5)
        .name("StatusBar")
        .role(Role::Status)
        .children(left)
        .child(spacer())
        .children(right)
}

/// Eintrag der Statusleiste (Text, optional mit Symbol).
pub fn status_item(sym: Option<Symbol>, label: impl Into<String>) -> Element {
    let t = theme();
    row()
        .gap(5.0)
        .items_center()
        .child_opt(sym.map(|s| symbol(s, 12.5, t.muted_foreground)))
        .child(text(label.into()).font_size(11.5).nowrap())
}

/// Zustandspunkt mit Text (● Verbunden, ● Fehler …).
pub fn status_indicator(color: Color, label: impl Into<String>) -> Element {
    row()
        .gap(6.0)
        .items_center()
        .child(div().square(7.0).rounded_full().bg(color).ring(2.5, color.fade(0.18)))
        .child(text(label.into()).font_size(11.5).nowrap())
}

// ------------------------------------------------------------------ Menüleiste

/// Rechteck für „Zeiger liegt über Auslöser“ (Fensterkoordinaten, aus dem letzten Frame).
type Rects = Rc<RefCell<Vec<Rect>>>;

fn rect_probe(rects: Rects, i: usize) -> Element {
    canvas(move |c| {
        let mut r = rects.borrow_mut();
        if r.len() <= i {
            r.resize(i + 1, Rect::ZERO);
        }
        r[i] = c.rect;
    })
    .absolute()
    .inset(0.0)
    .aria_hidden()
}

fn hit_index(rects: &Rects, p: velt_core::Point) -> Option<usize> {
    rects.borrow().iter().position(|r| r.w > 0.0 && r.contains(p))
}

/// Erster wählbarer Eintrag eines Menüs.
fn first_entry(entries: &[MenuEntry]) -> Option<usize> {
    let en: Vec<bool> = entries.iter().map(MenuEntry::selectable).collect();
    step_index(&en, None, 1)
}

/// Menüleiste im Fenster (shadcn Menubar): Klick öffnet ein Menü, danach wechselt Überfahren
/// das Menü; ←/→ wandern zwischen den Menüs, ↓/Enter öffnet, ↑/↓ wählen, Esc schließt.
#[track_caller]
pub fn menubar(menus: Vec<(&str, Vec<MenuEntry>)>) -> Element {
    let owner = use_id();
    let open = use_state(|| None::<usize>);
    let active = use_state(|| 0usize);
    let hi = use_state(|| None::<usize>);
    let rects: Rects = use_state(|| Rc::new(RefCell::new(Vec::<Rect>::new()))).get();
    let t = theme();
    let n = menus.len();
    let cur = open.get();
    let has_keys = owns_keys(owner);
    let act = active.get().min(n.saturating_sub(1));
    let firsts: Rc<Vec<Option<usize>>> = Rc::new(menus.iter().map(|(_, e)| first_entry(e)).collect());

    let mut bar = row()
        .h(36.0)
        .p(4.0)
        .gap(2.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(t.background)
        .hairline(t.border)
        .shadows(t.shadow_2xs())
        .name("Menubar")
        .role(Role::MenuBar);
    for (i, (title_text, entries)) in menus.into_iter().enumerate() {
        let is_open = cur == Some(i);
        let lit = is_open || (has_keys && cur.is_none() && act == i);
        let hover = t.accent;
        let trigger = row()
            .h(28.0)
            .px(9.0)
            .items_center()
            .squircle(t.radius_sm().max(5.0))
            .bg(if lit { t.accent } else { Color::TRANSPARENT })
            .color(if lit { t.accent_foreground } else { t.foreground })
            .transition(Spring::SNAPPY)
            .hover(move |v| v.bg(hover))
            .cursor(Cursor::Default)
            .on_press(move |_| {
                claim_keys(owner);
                active.set(i);
                hi.set(None);
                open.set(if open.get() == Some(i) { None } else { Some(i) });
            })
            .no_focus()
            .role(Role::MenuItem)
            .aria_label(title_text)
            .aria_expanded(is_open)
            .child(text(title_text).font_size(13.0).medium().nowrap())
            .child(rect_probe(rects.clone(), i));
        let mut slot = stack().child(trigger);
        if is_open {
            let close: Action = Rc::new(move || open.set(None));
            slot = slot.child(modal_anchored(Placement::BottomStart, 6.0, menu_panel(Rc::new(entries), hi, close)));
        }
        bar = bar.child(slot);
    }

    let f = firsts.clone();
    let bar = bar.on_key(move |k| {
        if !owns_keys(owner) && open.get().is_none() {
            return false;
        }
        menubar_key(k, n, open, active, hi, &f)
    });
    let bar = keyboard_focus(bar, owner, t);
    if cur.is_none() {
        return bar;
    }
    // Klick außerhalb schließt; Überfahren eines anderen Auslösers wechselt das Menü.
    let (r1, r2) = (rects.clone(), rects);
    let layer = passive_layer(
        div()
            .full()
            .opaque()
            .cursor(Cursor::Default)
            .on_press(move |e| match hit_index(&r1, e.pos) {
                Some(j) if open.get() != Some(j) => {
                    active.set(j);
                    hi.set(None);
                    open.set(Some(j));
                }
                _ => open.set(None),
            })
            .on_pointer_move(move |e| {
                if let Some(j) = hit_index(&r2, e.pos)
                    && open.get().is_some_and(|o| o != j)
                {
                    active.set(j);
                    hi.set(None);
                    open.set(Some(j));
                }
            })
            .name("DismissLayer"),
    );
    stack().child(bar).child(layer)
}

fn menubar_key(
    k: &KeyEvent,
    n: usize,
    open: Signal<Option<usize>>,
    active: Signal<usize>,
    hi: Signal<Option<usize>>,
    firsts: &[Option<usize>],
) -> bool {
    if n == 0 {
        return false;
    }
    let a = active.get().min(n - 1);
    let is_open = open.get().is_some();
    match k.key {
        Key::Left | Key::Right => {
            let next = if k.key == Key::Left { (a + n - 1) % n } else { (a + 1) % n };
            active.set(next);
            if is_open {
                open.set(Some(next));
                hi.set(firsts[next]);
            }
            true
        }
        Key::Down | Key::Enter | Key::Space if !is_open => {
            open.set(Some(a));
            hi.set(firsts[a]);
            true
        }
        Key::Home if !is_open => {
            active.set(0);
            true
        }
        Key::End if !is_open => {
            active.set(n - 1);
            true
        }
        _ => false,
    }
}

// ------------------------------------------------------------------ Navigationsmenü

enum NavKind {
    Link(Option<Action>),
    Panel(Box<Element>),
}

/// Eintrag eines [`navigation_menu`] (Builder): Link oder Auslöser mit Inhaltsfläche.
pub struct NavItem {
    label: String,
    kind: NavKind,
    active: bool,
}

impl NavItem {
    /// Einfacher Link (Klick oder Enter löst aus).
    #[track_caller]
    pub fn link<R>(label: &str, on_click: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        let f: Rc<dyn Fn()> = Rc::new(move || {
            on_click();
        });
        NavItem { label: label.to_string(), kind: NavKind::Link(Some(f)), active: false }
    }
    /// Auslöser, der beim Überfahren oder Klick eine Fläche mit `content` öffnet.
    pub fn menu(label: &str, content: impl Into<Element>) -> Self {
        NavItem { label: label.to_string(), kind: NavKind::Panel(Box::new(content.into())), active: false }
    }
    /// Aktuelle Seite (hervorgehoben, `aria-selected`).
    pub fn active(mut self, on: bool) -> Self {
        self.active = on;
        self
    }
}

/// Eintrag für die Fläche eines Navigationsmenüs: Titel und gedämpfte Beschreibung.
pub fn nav_link<R>(title_text: &str, description: &str, on_click: impl Fn() -> R + 'static) -> Element {
    let t = theme();
    let hover = t.accent;
    let el = col()
        .w_full()
        .p(10.0)
        .gap(4.0)
        .squircle(t.radius_md().max(6.0))
        .bg(Color::TRANSPARENT)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .cursor(Cursor::Pointer)
        .on_click(move |_| on_click())
        .role(Role::Link)
        .aria_label(title_text)
        .child(text(title_text).font_size(13.0).medium().color(t.popover_foreground))
        .child(text(description).font_size(12.5).line_height(1.4).color(t.muted_foreground));
    super::focus_ring(el, t)
}

/// Navigationsmenü (shadcn Navigation Menu): Überfahren öffnet die Fläche eines Eintrags,
/// Verlassen schließt sie verzögert; ←/→ nach Tab oder Klick, Enter/↓ öffnet, Esc schließt.
#[track_caller]
pub fn navigation_menu(items: Vec<NavItem>) -> Element {
    let owner = use_id();
    let open = use_state(|| None::<usize>);
    let active = use_state(|| 0usize);
    // (Auslöser unter dem Zeiger, Zeiger über der Fläche) – ohne Neuaufbau bei jeder Bewegung.
    let over: Rc<Cell<(Option<usize>, bool)>> = use_state(|| Rc::new(Cell::new((None, false)))).get();
    let t = theme();
    let n = items.len();
    let cur = open.get();
    let has_keys = owns_keys(owner);
    let act = active.get().min(n.saturating_sub(1));

    let schedule_close = {
        let over = over.clone();
        Rc::new(move || {
            let over = over.clone();
            set_timeout(Duration::from_millis(180), move || {
                if over.get() == (None, false) {
                    open.set(None);
                }
            });
        })
    };
    let links: Rc<Vec<Option<Action>>> = Rc::new(
        items
            .iter()
            .map(|it| match &it.kind {
                NavKind::Link(a) => a.clone(),
                NavKind::Panel(_) => None,
            })
            .collect(),
    );

    let mut bar = row().h(40.0).gap(2.0).items_center().name("NavigationMenu").role(Role::Navigation);
    for (i, it) in items.into_iter().enumerate() {
        let is_open = cur == Some(i);
        let focus_mark = has_keys && act == i;
        let hover = t.accent;
        let (o1, o2) = (over.clone(), over.clone());
        let close1 = schedule_close.clone();
        let mut trigger = row()
            .h(36.0)
            .px(14.0)
            .gap(5.0)
            .items_center()
            .squircle(t.radius_md().max(6.0))
            .bg(if is_open || it.active { t.accent } else { Color::TRANSPARENT })
            .color(if is_open || it.active { t.accent_foreground } else { t.foreground })
            .transition(Spring::SNAPPY)
            .hover(move |v| v.bg(hover))
            .when(focus_mark, |r| r.ring(2.0, t.ring.fade(0.45)))
            .no_focus()
            .aria_label(it.label.clone())
            .child(text(it.label.clone()).font_size(13.5).medium().nowrap());
        match it.kind {
            NavKind::Link(action) => {
                trigger = trigger
                    .cursor(Cursor::Pointer)
                    .on_click(move |_| {
                        claim_keys(owner);
                        active.set(i);
                        if let Some(f) = &action {
                            f();
                        }
                    })
                    .no_focus()
                    .role(Role::Link)
                    .aria_selected(it.active);
                bar = bar.child(trigger);
            }
            NavKind::Panel(content) => {
                trigger = trigger
                    .cursor(Cursor::Default)
                    .on_hover(move |h| {
                        let (cur_t, p) = o1.get();
                        if h {
                            o1.set((Some(i), p));
                            open.set_if_changed(Some(i));
                        } else {
                            if cur_t == Some(i) {
                                o1.set((None, p));
                            }
                            close1();
                        }
                    })
                    .on_click(move |_| {
                        claim_keys(owner);
                        active.set(i);
                        open.set(if open.get() == Some(i) { None } else { Some(i) });
                    })
                    .no_focus()
                    .role(Role::Button)
                    .aria_expanded(is_open)
                    .child(
                        icon(if is_open { Icon::ChevronUp } else { Icon::ChevronDown })
                            .icon_size(12.5)
                            .icon_stroke(2.0)
                            .color(t.muted_foreground),
                    );
                let mut slot = stack().child(trigger);
                if is_open {
                    let close2 = schedule_close.clone();
                    let panel = surface(t)
                        .p(6.0)
                        .name("NavigationMenuContent")
                        .enter(super::POP_IN)
                        .on_hover(move |h| {
                            let (tr, _) = o2.get();
                            o2.set((tr, h));
                            if !h {
                                close2();
                            }
                        })
                        .child(*content);
                    slot = slot.child(anchored_portal(Placement::BottomStart, 6.0, panel));
                }
                bar = bar.child(slot);
            }
        }
    }
    let bar = bar.on_key(move |k| {
        if !owns_keys(owner) || n == 0 {
            return false;
        }
        let a = active.get().min(n - 1);
        match k.key {
            Key::Left | Key::Right => {
                let next = if k.key == Key::Left { (a + n - 1) % n } else { (a + 1) % n };
                active.set(next);
                if open.get().is_some() {
                    open.set(if links[next].is_none() { Some(next) } else { None });
                }
                true
            }
            Key::Enter | Key::Space | Key::Down => {
                if let Some(f) = &links[a] {
                    if k.key != Key::Down {
                        f();
                    }
                } else {
                    open.set(if open.get() == Some(a) { None } else { Some(a) });
                }
                true
            }
            Key::Escape if open.get().is_some() => {
                open.set(None);
                true
            }
            _ => false,
        }
    });
    keyboard_focus(bar.squircle(t.radius_md().max(6.0)), owner, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menubar_keys_wrap_and_open() {
        // Ohne laufende UI: Signale funktionieren auch hier.
        let open = Signal::new(None::<usize>);
        let active = Signal::new(0usize);
        let hi = Signal::new(None::<usize>);
        let firsts = [Some(0), Some(1), None];
        let key = |k: Key| KeyEvent { key: k, modifiers: Default::default(), text: None, repeat: false };
        assert!(menubar_key(&key(Key::Left), 3, open, active, hi, &firsts));
        assert_eq!(active.get(), 2, "Umlauf nach links");
        assert!(menubar_key(&key(Key::Down), 3, open, active, hi, &firsts));
        assert_eq!((open.get(), hi.get()), (Some(2), None));
        assert!(menubar_key(&key(Key::Right), 3, open, active, hi, &firsts));
        assert_eq!((active.get(), open.get(), hi.get()), (0, Some(0), Some(0)), "offen bleibt offen");
        assert!(!menubar_key(&key(Key::Up), 3, open, active, hi, &firsts), "↑/↓ gehören dem Menü");
    }
}
