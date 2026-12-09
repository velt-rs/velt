//! App-Seitenleiste (shadcn Sidebar): Kopf, Gruppen mit Einträgen (Symbol, Text, Zähler),
//! Fuß – und eingeklappt nur Symbole mit Tooltip. Dazu [`sidebar_trigger`] zum Ein-/Ausklappen
//! und [`item`] (shadcn Item) für Listen- und Einstellungszeilen.
//!
//! ```ignore
//! let collapsed = use_state(|| false);
//! sidebar()
//!     .collapsed(collapsed)
//!     .header(text("Acme"))
//!     .group("Workspace", vec![
//!         SidebarItem::new("Inbox").icon(Glyph::Inbox).badge("12").active(true).on_click(|| {}),
//!         SidebarItem::new("Settings").icon(Icon::Settings).on_click(|| {}),
//!     ])
//! ```

use std::rc::Rc;
use velt_core::{Color, Signal, Spring};

use super::Action;
use super::glyphs::{Glyph, Symbol, symbol};
use velt_ui::theme;
use velt_ui::*;

/// Eintrag einer [`Sidebar`].
pub struct SidebarItem {
    label: String,
    icon: Option<Symbol>,
    badge: Option<String>,
    active: bool,
    on_click: Option<Action>,
}

impl SidebarItem {
    pub fn new(label: &str) -> Self {
        SidebarItem { label: label.to_string(), icon: None, badge: None, active: false, on_click: None }
    }
    /// Symbol links (bleibt im eingeklappten Zustand sichtbar).
    pub fn icon(mut self, s: impl Into<Symbol>) -> Self {
        self.icon = Some(s.into());
        self
    }
    /// Zähler oder Kurztext rechts.
    pub fn badge(mut self, b: impl Into<String>) -> Self {
        self.badge = Some(b.into());
        self
    }
    /// Aktuelle Seite.
    pub fn active(mut self, on: bool) -> Self {
        self.active = on;
        self
    }
    #[track_caller]
    pub fn on_click<R>(mut self, f: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_click = Some(Rc::new(move || {
            f();
        }));
        self
    }
}

/// Seitenleiste (Builder, wird per `.child(..)` eingehängt).
pub struct Sidebar {
    header: Option<Element>,
    groups: Vec<(Option<String>, Vec<SidebarItem>)>,
    footer: Option<Element>,
    collapsed: Option<Signal<bool>>,
    width: f32,
}

/// Leere Seitenleiste (240 pt breit).
pub fn sidebar() -> Sidebar {
    Sidebar { header: None, groups: Vec::new(), footer: None, collapsed: None, width: 240.0 }
}

/// Breite im eingeklappten Zustand (nur Symbole).
pub(crate) const RAIL_W: f32 = 52.0;

impl Sidebar {
    /// Kopfbereich (Logo, Team-Auswahl …); eingeklappt ausgeblendet.
    pub fn header(mut self, el: impl Into<Element>) -> Self {
        self.header = Some(el.into());
        self
    }
    /// Gruppe mit Überschrift.
    pub fn group(mut self, label: &str, items: Vec<SidebarItem>) -> Self {
        self.groups.push((Some(label.to_string()), items));
        self
    }
    /// Gruppe ohne Überschrift.
    pub fn items(mut self, items: Vec<SidebarItem>) -> Self {
        self.groups.push((None, items));
        self
    }
    /// Fußbereich (Benutzer, Einstellungen …); eingeklappt ausgeblendet.
    pub fn footer(mut self, el: impl Into<Element>) -> Self {
        self.footer = Some(el.into());
        self
    }
    /// Ein-/ausgeklappt über dieses Signal (`true` = nur Symbole).
    pub fn collapsed(mut self, c: Signal<bool>) -> Self {
        self.collapsed = Some(c);
        self
    }
    /// Breite ausgeklappt (Standard 240).
    pub fn width(mut self, w: f32) -> Self {
        self.width = w.max(RAIL_W);
        self
    }
}

impl From<Sidebar> for Element {
    fn from(s: Sidebar) -> Element {
        let t = theme();
        let rail = s.collapsed.is_some_and(|c| c.get());
        let mut body = col().w_full().gap(14.0).grow(1.0).min_h(0.0);
        for (label, items) in s.groups {
            let mut g = col().w_full().gap(2.0).role(Role::List);
            if let Some(l) = &label {
                g = g.aria_label(l.clone());
                if !rail {
                    g = g.child(row().h(26.0).px(9.0).items_center().child(
                        text(l.clone()).font_size(11.5).medium().color(t.sidebar_foreground.fade(0.62)).nowrap(),
                    ));
                }
            }
            for it in items {
                g = g.child(entry(it, rail));
            }
            body = body.child(g);
        }
        col()
            .w(if rail { RAIL_W } else { s.width })
            .h_full()
            .p(8.0)
            .gap(12.0)
            .bg(t.sidebar)
            .color(t.sidebar_foreground)
            .border_r(HAIRLINE, t.sidebar_border)
            .clip()
            .animate_layout(Spring::SNAPPY)
            .name("Sidebar")
            .role(Role::Navigation)
            .child_opt(s.header.filter(|_| !rail))
            .child(scroll().w_full().grow(1.0).min_h(0.0).child(body))
            .child_opt(s.footer.filter(|_| !rail))
    }
}

fn entry(it: SidebarItem, rail: bool) -> Element {
    let t = theme();
    let (bg, fg) = if it.active {
        (t.sidebar_accent, t.sidebar_accent_foreground)
    } else {
        (Color::TRANSPARENT, t.sidebar_foreground)
    };
    let hover = t.sidebar_accent.fade(if it.active { 1.0 } else { 0.7 });
    let ring = t.sidebar_ring.fade(0.5);
    let icon_el = it.icon.map(|s| symbol(s, 15.0, if it.active { fg } else { fg.fade(0.8) }));
    let mut e = row()
        .h(32.0)
        .w_full()
        .px(if rail { 0.0 } else { 9.0 })
        .gap(9.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .color(fg)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .focused(move |v| v.ring(2.0, ring))
        .cursor(Cursor::Pointer)
        .role(Role::Link)
        .aria_label(it.label.clone())
        .aria_selected(it.active);
    if let Some(f) = it.on_click {
        e = e.on_click(move |_| f());
    } else {
        e = e.focusable();
    }
    if rail {
        let mut e = e.justify_center().tooltip(it.label);
        if let Some(i) = icon_el {
            e = e.child(i);
        }
        return e;
    }
    e.child_opt(icon_el)
        .child(text(it.label).font_size(13.0).weight(if it.active { 550 } else { 450 }).truncate().grow(1.0))
        .child_opt(it.badge.map(|b| {
            row()
                .h(18.0)
                .px(6.0)
                .center()
                .rounded_full()
                .bg(t.sidebar_accent)
                .child(text(b).font_size(11.0).medium().tabular().color(t.sidebar_accent_foreground).nowrap())
        }))
}

/// Knopf zum Ein-/Ausklappen der Seitenleiste (Symbol „Seitenleiste“, ⌘B nach Konvention).
pub fn sidebar_trigger(collapsed: Signal<bool>) -> Element {
    let t = theme();
    let (hover, ring) = (t.accent, t.ring.fade(0.45));
    stack()
        .size(28.0, 28.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .active(|v| v.scale(0.94))
        .focused(move |v| v.ring(2.0, ring))
        .on_click(move |_| collapsed.toggle())
        .role(Role::Button)
        .aria_label(crate::tr("kit.toggle_sidebar"))
        .aria_expanded(!collapsed.get())
        .tooltip(crate::tr("kit.toggle_sidebar"))
        .child(super::glyphs::glyph(Glyph::PanelLeft, 16.0, t.foreground))
}

// ------------------------------------------------------------------ Item

/// Listen- oder Einstellungszeile (shadcn Item): Symbol/Bild, Titel, Beschreibung, Aktionen.
pub struct Item {
    title: String,
    description: Option<String>,
    media: Option<Element>,
    actions: Option<Element>,
    variant: u8,
    on_click: Option<Action>,
}

/// Zeile mit Titel (Varianten: `.outline()`, `.muted()`).
pub fn item(title: &str) -> Item {
    Item { title: title.to_string(), description: None, media: None, actions: None, variant: 0, on_click: None }
}

impl Item {
    /// Gedämpfte zweite Zeile.
    pub fn description(mut self, d: &str) -> Self {
        self.description = Some(d.to_string());
        self
    }
    /// Symbol in einem Kästchen links.
    pub fn icon(mut self, s: impl Into<Symbol>) -> Self {
        let t = theme();
        self.media = Some(
            stack()
                .size(36.0, 36.0)
                .center()
                .squircle(t.radius_md().max(6.0))
                .bg(t.muted)
                .hairline(t.border)
                .child(symbol(s.into(), 17.0, t.foreground)),
        );
        self
    }
    /// Beliebiges Element links (Avatar, Bild …).
    pub fn media(mut self, el: impl Into<Element>) -> Self {
        self.media = Some(el.into());
        self
    }
    /// Aktionen rechts (Button, Schalter, Badge …).
    pub fn actions(mut self, el: impl Into<Element>) -> Self {
        self.actions = Some(el.into());
        self
    }
    /// Mit Rahmen.
    pub fn outline(mut self) -> Self {
        self.variant = 1;
        self
    }
    /// Gedämpfte Fläche.
    pub fn muted(mut self) -> Self {
        self.variant = 2;
        self
    }
    /// Ganze Zeile klickbar.
    #[track_caller]
    pub fn on_click<R>(mut self, f: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_click = Some(Rc::new(move || {
            f();
        }));
        self
    }
}

impl From<Item> for Element {
    fn from(i: Item) -> Element {
        let t = theme();
        let mut e = row()
            .w_full()
            .p(12.0)
            .gap(12.0)
            .items_center()
            .squircle(t.radius_lg())
            .name("Item")
            .role(Role::ListItem)
            .aria_label(i.title.clone());
        e = match i.variant {
            1 => e.hairline(t.border),
            2 => e.bg(t.muted.fade(0.6)),
            _ => e,
        };
        if let Some(f) = i.on_click {
            let (hover, ring) = (t.accent.fade(0.6), t.ring.fade(0.45));
            e = e
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(hover))
                .focused(move |v| v.ring(2.0, ring))
                .on_click(move |_| f());
        }
        e.child_opt(i.media)
            .child(
                col().grow(1.0).min_w(0.0).gap(3.0).child(text(i.title).font_size(13.5).medium().truncate()).child_opt(
                    i.description.map(|d| text(d).font_size(12.5).line_height(1.4).color(t.muted_foreground)),
                ),
            )
            .child_opt(i.actions)
    }
}
