//! Befehlsliste (shadcn Command / ⌘K-Palette): Suchfeld, nach Treffergüte sortierte Einträge
//! in Gruppen, Tastenkürzel rechts. [`command`] steht im Layout (Tippen nach Klick oder Tab),
//! [`command_dialog`] öffnet sich als Palette über allem (das Tastenkürzel dafür, meist ⌘K,
//! legt die App selbst fest). Tastatur: Tippen filtert, ↑/↓ wählen, Enter führt aus,
//! Esc leert bzw. schließt.
//!
//! ```ignore
//! let open = use_state(|| false);
//! col()
//!     .on_key(move |k| k.modifiers.primary() && k.is_char("k") && { open.toggle(); true })
//!     .child(command_dialog(open, vec![
//!         CommandItem::new("Neue Datei", || {}).group("Datei").shortcut("⌘N"),
//!         CommandItem::new("Einstellungen", || {}).icon(Icon::Settings).keywords(&["prefs"]),
//!     ]))
//! ```

use std::rc::Rc;
use velt_core::{Color, Signal, Spring};

use super::glyphs::{Symbol, symbol};
use super::pickers::{filter_options, pop_word};
use super::{Action, claim_keys, keyboard_focus, owns_keys};
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{ScrollHandle, use_scroll_handle};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

const ITEM_H: f32 = 34.0;
const HEAD_H: f32 = 28.0;
const PAD: f32 = 4.0;
const LIST_H: f32 = 300.0;

/// Eintrag einer Befehlsliste.
#[derive(Clone)]
pub struct CommandItem {
    label: String,
    keywords: Vec<String>,
    group: Option<String>,
    icon: Option<Symbol>,
    shortcut: Option<String>,
    disabled: bool,
    action: Action,
}

impl CommandItem {
    /// Befehl mit Beschriftung und Aktion.
    #[track_caller]
    pub fn new<R>(label: &str, action: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        CommandItem {
            label: label.to_string(),
            keywords: Vec::new(),
            group: None,
            icon: None,
            shortcut: None,
            disabled: false,
            action: Rc::new(move || {
                action();
            }),
        }
    }
    /// Gruppe (Überschrift); Einträge derselben Gruppe stehen zusammen.
    pub fn group(mut self, g: &str) -> Self {
        self.group = Some(g.to_string());
        self
    }
    /// Symbol links ([`Icon`] oder Kit-[`Glyph`](crate::Glyph)).
    pub fn icon(mut self, s: impl Into<Symbol>) -> Self {
        self.icon = Some(s.into());
        self
    }
    /// Tastenkürzel rechts (nur Anzeige, z. B. „⌘N“).
    pub fn shortcut(mut self, s: &str) -> Self {
        self.shortcut = Some(s.to_string());
        self
    }
    /// Zusätzliche Suchwörter (Synonyme), die nicht angezeigt werden.
    pub fn keywords(mut self, words: &[&str]) -> Self {
        self.keywords = words.iter().map(|w| w.to_string()).collect();
        self
    }
    /// Ausgegraut, nicht wählbar.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
}

/// Treffer nach Gruppen: Gruppen in der Reihenfolge ihres besten Treffers, darin nach Güte.
pub(crate) fn grouped_matches(items: &[CommandItem], query: &str) -> Vec<(Option<String>, Vec<usize>)> {
    let hay: Vec<String> =
        items
            .iter()
            .map(|it| {
                if it.keywords.is_empty() {
                    it.label.clone()
                } else {
                    format!("{} {}", it.label, it.keywords.join(" "))
                }
            })
            .collect();
    let mut out: Vec<(Option<String>, Vec<usize>)> = Vec::new();
    for i in filter_options(&hay, query) {
        let g = items[i].group.clone();
        match out.iter_mut().find(|(k, _)| *k == g) {
            Some((_, v)) => v.push(i),
            None => out.push((g, vec![i])),
        }
    }
    out
}

/// Nächster wählbarer Eintrag in Richtung `dir` (mit Umlauf); `None`, wenn keiner wählbar ist.
pub(crate) fn next_enabled(flat: &[usize], items: &[CommandItem], cur: usize, dir: i32) -> Option<usize> {
    let n = flat.len();
    if n == 0 {
        return None;
    }
    let mut k = cur.min(n - 1);
    for _ in 0..n {
        k = if dir >= 0 { (k + 1) % n } else { (k + n - 1) % n };
        if !items[flat[k]].disabled {
            return Some(k);
        }
    }
    None
}

#[derive(Clone, Copy)]
struct CmdState {
    query: Signal<String>,
    hi: Signal<usize>,
    scroll: ScrollHandle,
}

/// Suchtext per Tastatur bearbeiten (Tippen, ⌫, ⌥⌫, ⌘⌫, ⌘V).
fn edit_query(k: &KeyEvent, query: Signal<String>) -> bool {
    let m = k.modifiers;
    match &k.key {
        Key::Backspace => query.update(|s| {
            if m.primary() {
                s.clear();
            } else if m.alt {
                pop_word(s);
            } else {
                s.pop();
            }
        }),
        Key::Char(c) if m.primary() && c.eq_ignore_ascii_case("v") => match velt_ui::clipboard::get() {
            Some(p) => query.update(|s| s.push_str(&p.replace(['\n', '\r'], " "))),
            None => return false,
        },
        _ => match &k.text {
            Some(tx) if !tx.is_empty() && !m.primary() && !m.ctrl && tx.chars().all(|c| !c.is_control()) => {
                query.update(|s| s.push_str(tx));
            }
            _ => return false,
        },
    }
    true
}

/// Gemeinsamer Inhalt: Suchzeile, Liste, Tastatur.
struct Body {
    el: Element,
    key: Rc<dyn Fn(&KeyEvent) -> bool>,
}

fn body(items: Rc<Vec<CommandItem>>, st: CmdState, active: bool, on_run: Action, t: Theme) -> Body {
    let q = st.query.get();
    let groups = grouped_matches(&items, &q);
    let flat: Rc<Vec<usize>> = Rc::new(groups.iter().flat_map(|(_, v)| v.iter().copied()).collect());
    let hi = st.hi.get().min(flat.len().saturating_sub(1));
    let hi = if flat.get(hi).is_some_and(|&i| items[i].disabled) {
        next_enabled(&flat, &items, hi, 1).unwrap_or(hi)
    } else {
        hi
    };

    // Oberkante jedes sichtbaren Eintrags in der Liste (für „ins Bild scrollen“).
    let mut tops: Vec<f32> = Vec::with_capacity(flat.len());
    let mut y = 0.0;
    for (gi, (g, v)) in groups.iter().enumerate() {
        if gi > 0 {
            y += 1.0;
        }
        y += PAD + if g.is_some() { HEAD_H } else { 0.0 };
        for _ in v {
            tops.push(y);
            y += ITEM_H;
        }
        y += PAD;
    }
    let tops = Rc::new(tops);

    let run = {
        let (items, on_run) = (items.clone(), on_run.clone());
        move |i: usize| {
            if let Some(it) = items.get(i)
                && !it.disabled
            {
                on_run();
                (it.action)();
            }
        }
    };

    let caret = div().w(1.5).h(16.0).bg(t.foreground).pulse();
    let search = row()
        .h(44.0)
        .w_full()
        .px(12.0)
        .gap(9.0)
        .items_center()
        .border_b(HAIRLINE, t.border)
        .child(icon(Icon::Search).icon_size(15.0).color(t.muted_foreground))
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .child_if(!q.is_empty(), || text(q.clone()).font_size(13.5).nowrap())
                .child_if(active, || caret)
                .child_if(q.is_empty(), || {
                    text(crate::tr("kit.command_placeholder"))
                        .font_size(13.5)
                        .color(t.muted_foreground)
                        .nowrap()
                        .ml(1.0)
                }),
        );

    let list: Element = if flat.is_empty() {
        row()
            .h(88.0)
            .w_full()
            .center()
            .child(text(crate::tr("kit.no_results")).font_size(13.0).color(t.muted_foreground))
    } else {
        let mut k = 0usize;
        let mut blocks = col().w_full();
        for (gi, (g, v)) in groups.iter().enumerate() {
            if gi > 0 {
                blocks = blocks.child(div().w_full().h(1.0).bg(t.border));
            }
            let mut block = col().w_full().p(PAD).role(Role::Group);
            if let Some(g) = g {
                block = block.aria_label(g.clone()).child(
                    row()
                        .h(HEAD_H)
                        .px(8.0)
                        .items_center()
                        .child(text(g.clone()).font_size(11.5).medium().color(t.muted_foreground).nowrap()),
                );
            }
            for &i in v {
                let it = &items[i];
                let on = k == hi && !it.disabled;
                let (hl, run) = (st.hi, run.clone());
                let kk = k;
                let disabled = it.disabled;
                block = block.child(
                    row()
                        .h(ITEM_H)
                        .w_full()
                        .px(8.0)
                        .gap(9.0)
                        .items_center()
                        .squircle(t.radius_sm().max(5.0))
                        .bg(if on { t.accent } else { Color::TRANSPARENT })
                        .color(if on { t.accent_foreground } else { t.popover_foreground })
                        .transition(Spring::SNAPPY)
                        .opacity(if disabled { 0.5 } else { 1.0 })
                        .cursor(if disabled { Cursor::NotAllowed } else { Cursor::Pointer })
                        .on_hover(move |h| {
                            if h && !disabled {
                                hl.set_if_changed(kk);
                            }
                        })
                        .on_click(move |_| run(i))
                        .no_focus()
                        .role(Role::MenuItem)
                        .aria_label(it.label.clone())
                        .aria_selected(on)
                        .child_opt(
                            it.icon.map(|s| symbol(s, 15.0, if on { t.accent_foreground } else { t.muted_foreground })),
                        )
                        .child(text(it.label.clone()).font_size(13.0).truncate().grow(1.0))
                        .child_opt(it.shortcut.as_ref().map(|s| {
                            text(velt_ui::shortcut_text(s))
                                .font_size(11.5)
                                .tracking(0.12)
                                .color(t.muted_foreground)
                                .nowrap()
                        })),
                );
                k += 1;
            }
            blocks = blocks.child(block);
        }
        scroll().w_full().max_h(LIST_H).scroll_handle(st.scroll).child(blocks)
    };

    let key = {
        let (items, flat) = (items.clone(), flat.clone());
        let run = run.clone();
        Rc::new(move |k: &KeyEvent| -> bool {
            let reveal = |kk: usize| {
                if let Some(&y) = tops.get(kk) {
                    st.scroll.reveal(y, ITEM_H);
                }
            };
            match k.key {
                Key::Down | Key::Up => {
                    let dir = if k.key == Key::Down { 1 } else { -1 };
                    if let Some(n) = next_enabled(&flat, &items, hi, dir) {
                        st.hi.set(n);
                        reveal(n);
                    }
                    true
                }
                Key::Enter => {
                    if let Some(&i) = flat.get(hi) {
                        run(i);
                    }
                    true
                }
                _ => {
                    let before = st.query.get();
                    if edit_query(k, st.query) {
                        if st.query.get() != before {
                            st.hi.set(0);
                            st.scroll.scroll_to_top();
                        }
                        true
                    } else {
                        false
                    }
                }
            }
        }) as Rc<dyn Fn(&KeyEvent) -> bool>
    };

    let el = col()
        .w_full()
        .role(Role::Menu)
        .aria_label(crate::tr("kit.commands"))
        .aria_value(q.clone())
        .child(search)
        .child(list);
    Body { el, key }
}

/// Befehlsliste im Layout (shadcn Command), z. B. in einer Seitenleiste oder einem Popover.
/// Nach Klick oder Tab nimmt sie Tastatur und Tippen an.
#[track_caller]
pub fn command(items: Vec<CommandItem>) -> Element {
    let owner = use_id();
    let st = CmdState { query: use_state(String::new), hi: use_state(|| 0usize), scroll: use_scroll_handle() };
    let t = theme();
    let active = owns_keys(owner);
    let b = body(Rc::new(items), st, active, Rc::new(|| {}), t);
    let key = b.key;
    let el = col()
        .w_full()
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .shadows(t.shadow_xs())
        .clip()
        .name("Command")
        .on_press(move |_| claim_keys(owner))
        .on_key(move |k| {
            if !owns_keys(owner) {
                return false;
            }
            if k.key == Key::Escape && !st.query.get().is_empty() {
                st.query.set(String::new());
                st.hi.set(0);
                return true;
            }
            key(k)
        })
        .child(b.el);
    keyboard_focus(el, owner, t)
}

/// Befehlspalette über allem (shadcn CommandDialog), solange `open` gilt. Esc, ein Klick
/// daneben oder ein ausgeführter Befehl schließen sie (die Suche beginnt dann wieder leer).
#[track_caller]
pub fn command_dialog(open: Signal<bool>, items: Vec<CommandItem>) -> Element {
    let st = CmdState { query: use_state(String::new), hi: use_state(|| 0usize), scroll: use_scroll_handle() };
    if !open.get() {
        return div().hidden(true);
    }
    let t = theme();
    let shut = move || {
        open.set(false);
        st.query.set(String::new());
        st.hi.set(0);
    };
    let close: Action = Rc::new(shut);
    let b = body(Rc::new(items), st, true, close, t);
    let key = b.key;
    let hint = |k: &str, label: String| {
        row()
            .gap(5.0)
            .items_center()
            .child(velt_ui::widgets::kbd(k))
            .child(text(label).font_size(11.5).color(t.muted_foreground).nowrap())
    };
    let footer = row()
        .h(36.0)
        .w_full()
        .px(12.0)
        .gap(14.0)
        .items_center()
        .border_t(HAIRLINE, t.border)
        .child(hint("↑↓", crate::tr("kit.navigate")))
        .child(hint("↵", crate::tr("kit.run")))
        .child(hint("esc", crate::tr("kit.close")));
    let panel = col()
        .w(540.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_xl())
        .hairline(t.elevated_border())
        .shadows(t.shadow_2xl())
        .clip()
        .opaque()
        .name("CommandDialog")
        .role(Role::Dialog)
        .aria_label(crate::tr("kit.commands"))
        .enter(Enter { opacity: 0.0, scale: 0.97, offset: velt_core::Point::new(0.0, -6.0) })
        .child(b.el)
        .child(footer);
    viewport_portal(
        col()
            .full()
            .items_center()
            .glass(t.overlay)
            .opaque()
            .on_click(move |_| shut())
            .no_focus()
            .on_key(move |k| {
                if k.key == Key::Escape {
                    shut();
                    return true;
                }
                key(k)
            })
            .enter(Enter::FADE)
            .child(div().h_pct(0.14))
            .child(panel),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<CommandItem> {
        vec![
            CommandItem::new("New file", || {}).group("File"),
            CommandItem::new("Open recent", || {}).group("File"),
            CommandItem::new("Settings", || {}).group("App").keywords(&["preferences"]),
            CommandItem::new("Profile", || {}).group("App").disabled(true),
            CommandItem::new("Help", || {}),
        ]
    }

    #[test]
    fn empty_query_keeps_groups_in_order() {
        let g = grouped_matches(&items(), "");
        assert_eq!(g.len(), 3);
        assert_eq!(g[0], (Some("File".into()), vec![0, 1]));
        assert_eq!(g[1], (Some("App".into()), vec![2, 3]));
        assert_eq!(g[2], (None, vec![4]));
    }

    #[test]
    fn keywords_match_and_groups_follow_best_hit() {
        let g = grouped_matches(&items(), "pref");
        assert_eq!(g, vec![(Some("App".into()), vec![2])], "Suchwort statt Beschriftung");
        let g = grouped_matches(&items(), "p");
        // „Profile“ beginnt mit p (beste Güte) → Gruppe App zuerst.
        assert_eq!(g[0].0.as_deref(), Some("App"));
        assert_eq!(g[0].1[0], 3);
    }

    #[test]
    fn navigation_skips_disabled_items() {
        let it = items();
        let flat = vec![0, 1, 2, 3, 4];
        assert_eq!(next_enabled(&flat, &it, 2, 1), Some(4), "Profile ist gesperrt");
        assert_eq!(next_enabled(&flat, &it, 4, -1), Some(2));
        assert_eq!(next_enabled(&flat, &it, 4, 1), Some(0), "Umlauf");
        assert_eq!(next_enabled(&[3], &it, 0, 1), None);
    }
}
