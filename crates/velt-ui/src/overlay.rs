//! Overlays / Portale: schwebende Inhalte über dem gesamten Fenster
//! (Popover, Dropdown-Menü, Kontextmenü, Dialog, Command-Palette, Tooltip).
//!
//! Ein Portal hängt im Baum an seinem Auslöser (Anchor), wird aber beim Layout & Paint
//! ausgehängt und ganz oben über allem gezeichnet – frei von Eltern-Clipping.

use velt_core::{Point, Rect, Size};

use crate::element::{Element, Kind};

/// Wo ein verankertes Overlay relativ zum Anker erscheint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Placement {
    #[default]
    BottomStart,
    BottomCenter,
    BottomEnd,
    TopStart,
    TopCenter,
    TopEnd,
    RightStart,
    RightCenter,
    RightEnd,
    LeftStart,
    LeftCenter,
    LeftEnd,
}

/// Positionierungs-Art eines Portals.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Anchor {
    /// Relativ zum Eltern-Element, in dem das Portal eingehängt ist.
    #[default]
    Parent,
    /// Feste Position im Fenster (z. B. Rechtsklick-Kontextmenü).
    Point(Point),
    /// Über das ganze Fenster (Modal, Dialog, Command-Palette).
    Viewport,
}

#[derive(Clone, Copy, Debug)]
pub struct PortalSpec {
    pub anchor: Anchor,
    pub placement: Placement,
    pub offset: f32,
    /// Modal: Fokus-Falle (Tab bleibt drin, Fokus kehrt beim Schließen zurück) und
    /// Screenreader sehen nur dieses Portal. Setzen mit `Element::modal(bool)`.
    pub modal: bool,
}

impl Default for PortalSpec {
    fn default() -> Self {
        Self { anchor: Anchor::Parent, placement: Placement::BottomStart, offset: 6.0, modal: false }
    }
}

/// Schwebendes Overlay (Kind wird über dem gesamten Fenster gezeichnet).
pub fn portal(content: Element) -> Element {
    let mut e = Element::new(Kind::Portal(Box::default()));
    e.children.push(content);
    e
}

/// Portal, das das gesamte Fenster füllt (z. B. Dialog, Command-Palette) – modal;
/// für Ebenen ohne Fokus-Falle (Toasts, Banner) `.modal(false)` anhängen.
pub fn viewport_portal(content: Element) -> Element {
    let mut e = Element::new(Kind::Portal(Box::new(PortalSpec {
        anchor: Anchor::Viewport,
        placement: Placement::BottomStart,
        offset: 0.0,
        modal: true,
    })));
    e.children.push(content);
    e
}

/// Portal, relativ zum Eltern-Element ausgerichtet (Popover, Dropdown).
pub fn anchored_portal(placement: Placement, offset: f32, content: Element) -> Element {
    let mut e =
        Element::new(Kind::Portal(Box::new(PortalSpec { anchor: Anchor::Parent, placement, offset, modal: false })));
    e.children.push(content);
    e
}

/// Portal an einer festen Fenster-Koordinate (Kontextmenü).
pub fn point_portal(pos: Point, content: Element) -> Element {
    let mut e = Element::new(Kind::Portal(Box::new(PortalSpec {
        anchor: Anchor::Point(pos),
        placement: Placement::BottomStart,
        offset: 2.0,
        modal: false,
    })));
    e.children.push(content);
    e
}

/// Berechnet das Ziel-Rechteck eines Portals innerhalb des Viewports (mit Flip/Clamp).
pub(crate) fn place_portal(spec: &PortalSpec, anchor_rect: Rect, content: Size, viewport: Size) -> Rect {
    let pad = 8.0;
    match spec.anchor {
        Anchor::Viewport => Rect::new(0.0, 0.0, viewport.w, viewport.h),
        Anchor::Point(p) => {
            let x = p.x.min((viewport.w - content.w - pad).max(pad)).max(pad);
            let y = p.y.min((viewport.h - content.h - pad).max(pad)).max(pad);
            Rect::new(x, y, content.w, content.h)
        }
        Anchor::Parent => {
            let gap = spec.offset;
            let (mut x, mut y) = match spec.placement {
                Placement::BottomStart => (anchor_rect.x, anchor_rect.bottom() + gap),
                Placement::BottomCenter => {
                    (anchor_rect.x + (anchor_rect.w - content.w) * 0.5, anchor_rect.bottom() + gap)
                }
                Placement::BottomEnd => (anchor_rect.right() - content.w, anchor_rect.bottom() + gap),
                Placement::TopStart => (anchor_rect.x, anchor_rect.y - content.h - gap),
                Placement::TopCenter => {
                    (anchor_rect.x + (anchor_rect.w - content.w) * 0.5, anchor_rect.y - content.h - gap)
                }
                Placement::TopEnd => (anchor_rect.right() - content.w, anchor_rect.y - content.h - gap),
                Placement::RightStart => (anchor_rect.right() + gap, anchor_rect.y),
                Placement::RightCenter => {
                    (anchor_rect.right() + gap, anchor_rect.y + (anchor_rect.h - content.h) * 0.5)
                }
                Placement::RightEnd => (anchor_rect.right() + gap, anchor_rect.bottom() - content.h),
                Placement::LeftStart => (anchor_rect.x - content.w - gap, anchor_rect.y),
                Placement::LeftCenter => {
                    (anchor_rect.x - content.w - gap, anchor_rect.y + (anchor_rect.h - content.h) * 0.5)
                }
                Placement::LeftEnd => (anchor_rect.x - content.w - gap, anchor_rect.bottom() - content.h),
            };
            // Waagerecht umklappen, wenn rechts/links kein Platz ist.
            let right = matches!(spec.placement, Placement::RightStart | Placement::RightCenter | Placement::RightEnd);
            let left = matches!(spec.placement, Placement::LeftStart | Placement::LeftCenter | Placement::LeftEnd);
            if right && x + content.w + pad > viewport.w {
                let before = anchor_rect.x - content.w - gap;
                if before >= pad {
                    x = before;
                }
            } else if left && x < pad {
                let after = anchor_rect.right() + gap;
                if after + content.w + pad <= viewport.w {
                    x = after;
                }
            }
            // Vertikal umklappen, wenn unten/oben kein Platz ist.
            if y + content.h + pad > viewport.h
                && matches!(spec.placement, Placement::BottomStart | Placement::BottomCenter | Placement::BottomEnd)
            {
                let above = anchor_rect.y - content.h - gap;
                if above >= pad {
                    y = above;
                }
            } else if y < pad
                && matches!(spec.placement, Placement::TopStart | Placement::TopCenter | Placement::TopEnd)
            {
                let below = anchor_rect.bottom() + gap;
                if below + content.h + pad <= viewport.h {
                    y = below;
                }
            }
            x = x.clamp(pad, (viewport.w - content.w - pad).max(pad));
            y = y.clamp(pad, (viewport.h - content.h - pad).max(pad));
            Rect::new(x, y, content.w, content.h)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(placement: Placement, anchor: Rect) -> Rect {
        let spec = PortalSpec { placement, offset: 4.0, ..PortalSpec::default() };
        place_portal(&spec, anchor, Size::new(100.0, 50.0), Size::new(800.0, 600.0))
    }

    #[test]
    fn seitlich_am_ende_ausgerichtet_und_umgeklappt() {
        let a = Rect::new(300.0, 200.0, 80.0, 120.0);
        assert_eq!(place(Placement::RightEnd, a), Rect::new(384.0, 270.0, 100.0, 50.0));
        assert_eq!(place(Placement::LeftEnd, a), Rect::new(196.0, 270.0, 100.0, 50.0));
        assert_eq!(place(Placement::RightStart, a).y, 200.0);
        // am rechten Rand: nach links umklappen
        let a = Rect::new(720.0, 200.0, 60.0, 30.0);
        assert_eq!(place(Placement::RightCenter, a).x, 616.0);
        // am linken Rand: nach rechts umklappen
        let a = Rect::new(20.0, 200.0, 60.0, 30.0);
        assert_eq!(place(Placement::LeftEnd, a).x, 84.0);
    }
}
