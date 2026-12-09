//! Overlays: seitliches [`sheet`] / [`drawer`] (modal, mit Ein- **und** Ausfahr-Animation)
//! und [`hover_card`] (Popover beim Verweilen mit der Maus).

use std::cell::RefCell;
use std::time::Duration;
use velt_core::{FxHashMap, Point, Signal, Spring};

use super::{POP_IN, ghost_square, no_tab};
use crate::component::use_id;
use crate::element::*;
use crate::icons::{Icon, icon};
use crate::input::Key;
use crate::overlay::{Placement, anchored_portal, viewport_portal};
use crate::style::*;
use crate::theme::theme;
use crate::ui::{request_rebuild, set_timeout};

// ------------------------------------------------------------------ Präsenz (Ausfahr-Animation)

#[derive(Default, Clone, Copy)]
struct Presence {
    shown: bool,
    closing: bool,
    token: u64,
}

#[derive(Default, Clone, Copy)]
struct HoverState {
    open: bool,
    over_trigger: bool,
    over_card: bool,
    token: u64,
}

thread_local! {
    // Zustand, den Timer anfassen, liegt bewusst NICHT in `use_state`-Signals:
    // ein Timer darf nie auf ein bereits freigegebenes Signal treffen.
    static PRESENCE: RefCell<FxHashMap<u64, Presence>> = RefCell::new(FxHashMap::default());
    static HOVER: RefCell<FxHashMap<u64, HoverState>> = RefCell::new(FxHashMap::default());
}

/// Liefert (zeichnen?, fährt gerade aus?). Hält das Overlay nach dem Schließen noch `exit` lang sichtbar.
fn presence(id: u64, open: bool, exit: Duration) -> (bool, bool) {
    PRESENCE.with(|m| {
        let mut m = m.borrow_mut();
        let p = m.entry(id).or_default();
        if open {
            p.shown = true;
            p.closing = false;
            return (true, false);
        }
        if !p.shown {
            return (false, false);
        }
        if !p.closing {
            p.closing = true;
            p.token += 1;
            let tk = p.token;
            set_timeout(exit, move || {
                PRESENCE.with(|m| {
                    if let Some(p) = m.borrow_mut().get_mut(&id)
                        && p.closing
                        && p.token == tk
                    {
                        p.shown = false;
                        p.closing = false;
                    }
                });
                request_rebuild();
            });
        }
        (true, true)
    })
}

// ------------------------------------------------------------------ Sheet / Drawer

/// Seite, an der ein [`sheet`] andockt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SheetSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

const SHEET_EXIT: Duration = Duration::from_millis(300);

/// Modales Seitenpanel (shadcn Sheet): Backdrop, Esc & Klick daneben schließen, fährt weich ein und aus.
#[track_caller]
pub fn sheet(
    open: Signal<bool>,
    side: SheetSide,
    title_text: &str,
    description: &str,
    content: Element,
    footer: Element,
) -> Element {
    let size = if matches!(side, SheetSide::Left | SheetSide::Right) { 400.0 } else { 0.0 };
    sheet_impl(open, side, size, false, title_text, description, content, footer)
}

/// Wie [`sheet`] mit eigener Breite (links/rechts) bzw. Höhe (oben/unten; 0 = Inhaltshöhe).
#[track_caller]
pub fn sheet_with_size(
    open: Signal<bool>,
    side: SheetSide,
    size: f32,
    title_text: &str,
    description: &str,
    content: Element,
    footer: Element,
) -> Element {
    sheet_impl(open, side, size, false, title_text, description, content, footer)
}

/// Schublade von unten (vaul-Stil): runde obere Ecken, Griff, Inhalt zentriert.
#[track_caller]
pub fn drawer(open: Signal<bool>, title_text: &str, description: &str, content: Element, footer: Element) -> Element {
    sheet_impl(open, SheetSide::Bottom, 0.0, true, title_text, description, content, footer)
}

#[track_caller]
#[allow(clippy::too_many_arguments)]
fn sheet_impl(
    open: Signal<bool>,
    side: SheetSide,
    size: f32,
    handle: bool,
    title_text: &str,
    description: &str,
    content: Element,
    footer: Element,
) -> Element {
    let id = use_id();
    let (render, leaving) = presence(id, open.get(), SHEET_EXIT);
    if !render {
        return div().hidden(true);
    }
    let t = theme();
    let horizontal = matches!(side, SheetSide::Left | SheetSide::Right);
    // Weg, den das Panel beim Ein-/Ausfahren zurücklegt.
    let travel = if horizontal { size.max(320.0) + 40.0 } else { (size.max(260.0)) + 40.0 };
    let (dx, dy) = match side {
        SheetSide::Right => (travel, 0.0),
        SheetSide::Left => (-travel, 0.0),
        SheetSide::Bottom => (0.0, travel),
        SheetSide::Top => (0.0, -travel),
    };
    let r = t.radius_xl() + 4.0;
    let radii = match (side, handle) {
        (SheetSide::Bottom, true) => velt_core::Corners::new(r, r, 0.0, 0.0),
        _ => velt_core::Corners::ZERO,
    };
    let header = row()
        .w_full()
        .items_start()
        .gap(12.0)
        .child(
            col()
                .grow(1.0)
                .gap(4.0)
                .child(text(title_text).font_size(16.0).semibold().tracking(-0.015).color(t.foreground))
                .child_if(!description.is_empty(), || {
                    text(description).font_size(13.0).line_height(1.45).color(t.muted_foreground)
                }),
        )
        .child_if(!handle, || {
            ghost_square(28.0, icon(Icon::X).icon_size(15.0), t).tooltip("Schließen").on_click(move |_| open.set(false))
        });

    let inner = col()
        .gap(18.0)
        .p(24.0)
        .when(horizontal, |c| c.h_full())
        .when(handle, |c| c.w_full().max_w(560.0).mx_auto().pt(10.0))
        .child(header)
        .child(content.when(horizontal, |c| c.grow(1.0)))
        .child(footer);

    let mut panel = col()
        .name("Sheet")
        .bg(t.background)
        .color(t.foreground)
        .radii(radii)
        .shadows(t.shadow_2xl())
        .opaque()
        .offset(if leaving { dx } else { 0.0 }, if leaving { dy } else { 0.0 })
        .transition(Spring::new(0.36, 0.95))
        .enter(Enter { opacity: 1.0, scale: 1.0, offset: Point::new(dx, dy) });
    panel = match side {
        SheetSide::Right => panel.w(size).h_full().border_l(HAIRLINE, t.elevated_border()),
        SheetSide::Left => panel.w(size).h_full().border_r(HAIRLINE, t.elevated_border()),
        SheetSide::Top => panel.w_full().border_b(HAIRLINE, t.elevated_border()).when(size > 0.0, |p| p.h(size)),
        // Teil-Rahmen werden eckig gezeichnet – der Drawer (runde Oberkanten) bekommt einen
        // vollen Haarlinien-Rahmen, dessen Unterkante ohnehin am Fensterrand liegt (wie vaul).
        SheetSide::Bottom if handle => panel.w_full().hairline(t.elevated_border()).when(size > 0.0, |p| p.h(size)),
        SheetSide::Bottom => panel.w_full().border_t(HAIRLINE, t.elevated_border()).when(size > 0.0, |p| p.h(size)),
    };
    if handle {
        panel = panel.child(
            row()
                .w_full()
                .pt(10.0)
                .justify_center()
                .child(div().w(44.0).h(5.0).rounded_full().bg(t.muted_foreground.fade(0.3))),
        );
    }
    panel = panel.child(inner);

    let mut layer = match side {
        SheetSide::Right => row().full().justify_end().items_stretch(),
        SheetSide::Left => row().full().justify(Justify::Start).items_stretch(),
        SheetSide::Top => col().full().justify(Justify::Start),
        SheetSide::Bottom => col().full().justify_end(),
    }
    .glass(t.overlay)
    .opacity(if leaving { 0.0 } else { 1.0 })
    .transition(Spring::new(0.3, 1.0))
    .enter(Enter::FADE)
    .child(panel);
    if !leaving {
        layer = layer.opaque().cursor(Cursor::Default).on_press(move |_| open.set(false)).on_key(move |k| {
            if k.key == Key::Escape {
                open.set(false);
                return true;
            }
            false
        });
    }
    viewport_portal(no_tab(layer))
}

// ------------------------------------------------------------------ Hover Card

const HOVER_OPEN: Duration = Duration::from_millis(380);
const HOVER_CLOSE: Duration = Duration::from_millis(180);

fn hover_update(id: u64, f: impl FnOnce(&mut HoverState)) -> HoverState {
    HOVER.with(|m| {
        let mut m = m.borrow_mut();
        let s = m.entry(id).or_default();
        f(s);
        *s
    })
}

/// Zeiger betritt/verlässt Auslöser (`card = false`) oder Karte (`card = true`).
fn hover_event(id: u64, card: bool, inside: bool) {
    let s = hover_update(id, |s| {
        if card {
            s.over_card = inside;
        } else {
            s.over_trigger = inside;
        }
        s.token += 1;
    });
    let tk = s.token;
    let want_open = s.over_trigger || s.over_card;
    if want_open == s.open {
        return;
    }
    set_timeout(if want_open { HOVER_OPEN } else { HOVER_CLOSE }, move || {
        let mut changed = false;
        hover_update(id, |s| {
            if s.token == tk {
                let want = s.over_trigger || s.over_card;
                changed = s.open != want;
                s.open = want;
            }
        });
        if changed {
            request_rebuild();
        }
    });
}

/// Karte, die nach kurzem Verweilen über dem Auslöser erscheint (shadcn HoverCard).
/// Bleibt offen, solange die Maus auf Auslöser oder Karte ist.
#[track_caller]
pub fn hover_card(trigger: Element, content: Element) -> Element {
    let id = use_id();
    let t = theme();
    let open = HOVER.with(|m| m.borrow().get(&id).is_some_and(|s| s.open));
    let wrap = stack().name("HoverCard").child(trigger).on_hover(move |h| hover_event(id, false, h));
    if !open {
        return wrap;
    }
    let card = col()
        .w(300.0)
        .p(16.0)
        .gap(10.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_lg())
        .hairline(t.elevated_border())
        .shadows(t.shadow_lg())
        .opaque()
        .name("HoverCardContent")
        .enter(POP_IN)
        .on_hover(move |h| hover_event(id, true, h))
        .child(content);
    wrap.child(anchored_portal(Placement::BottomCenter, 8.0, card))
}
