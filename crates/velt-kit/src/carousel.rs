//! Karussell (shadcn Carousel): Folien nebeneinander, Ziehen mit Einrasten, Pfeile, Punkte
//! und Tastatur (←/→, Pos1/Ende nach Klick oder Tab). Mehrere Folien je Ansicht mit
//! `.per_view(3)`, Endlos-Modus mit `.looping(true)`.
//!
//! ```ignore
//! carousel((1..=5).map(|i| card().center().child(title(i.to_string()))).collect())
//!     .height(180.0)
//!     .per_view(2)
//! ```

use velt_core::{Color, Signal, Spring};

use super::{claim_keys, keyboard_focus, owns_keys};
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

/// Letzte mögliche Startposition (bei mehreren Folien je Ansicht).
pub(crate) fn last_index(count: usize, per_view: usize) -> usize {
    count.saturating_sub(per_view.max(1))
}

/// Eine Position weiter/zurück – mit Endlos-Modus oder an den Enden stehen bleibend.
pub(crate) fn step_index(i: usize, dir: i32, last: usize, looping: bool) -> usize {
    let i = i.min(last);
    match dir {
        d if d > 0 && i >= last => {
            if looping {
                0
            } else {
                last
            }
        }
        d if d < 0 && i == 0 => {
            if looping {
                last
            } else {
                0
            }
        }
        d if d > 0 => i + 1,
        d if d < 0 => i - 1,
        _ => i,
    }
}

/// Wohin rastet das Karussell nach dem Ziehen um `dx` pt ein? (−1, 0, +1 Positionen)
pub(crate) fn settle(dx: f32, pitch: f32) -> i32 {
    let threshold = (pitch * 0.18).clamp(24.0, 120.0);
    if dx <= -threshold {
        1
    } else if dx >= threshold {
        -1
    } else {
        0
    }
}

/// Karussell (Builder, wird per `.child(..)` eingehängt).
pub struct Carousel {
    slides: Vec<Element>,
    index: Signal<usize>,
    height: f32,
    per_view: usize,
    gap: f32,
    looping: bool,
    arrows: bool,
    dots: bool,
    label: Option<String>,
    width: Signal<f32>,
    drag: Signal<f32>,
    owner: u64,
}

/// Karussell aus Folien (je Folie ein Element, z. B. eine Karte oder ein Bild).
#[track_caller]
pub fn carousel(slides: Vec<Element>) -> Carousel {
    Carousel {
        slides,
        index: use_state(|| 0usize),
        height: 220.0,
        per_view: 1,
        gap: 16.0,
        looping: false,
        arrows: true,
        dots: true,
        label: None,
        width: use_state(|| 0.0f32),
        drag: use_state(|| 0.0f32),
        owner: use_id(),
    }
}

impl Carousel {
    /// Eigener Zustand für die aktuelle Position (z. B. um von außen zu blättern).
    pub fn index(mut self, index: Signal<usize>) -> Self {
        self.index = index;
        self
    }
    /// Höhe der Folien (Standard 220).
    pub fn height(mut self, h: f32) -> Self {
        self.height = h.max(24.0);
        self
    }
    /// Folien je Ansicht (Standard 1).
    pub fn per_view(mut self, n: usize) -> Self {
        self.per_view = n.max(1);
        self
    }
    /// Abstand zwischen Folien (Standard 16).
    pub fn gap(mut self, g: f32) -> Self {
        self.gap = g.max(0.0);
        self
    }
    /// Am Ende wieder von vorn beginnen.
    pub fn looping(mut self, on: bool) -> Self {
        self.looping = on;
        self
    }
    /// Pfeile links und rechts zeigen (Standard: ja).
    pub fn arrows(mut self, on: bool) -> Self {
        self.arrows = on;
        self
    }
    /// Punkte unter den Folien zeigen (Standard: ja).
    pub fn dots(mut self, on: bool) -> Self {
        self.dots = on;
        self
    }
    /// Name für Screenreader (Standard: „Karussell“).
    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }
}

fn arrow(prev: bool, enabled: bool, on: impl Fn() + 'static, t: Theme) -> Element {
    let (hover, hover_fg) = (t.accent, t.accent_foreground);
    stack()
        .size(32.0, 32.0)
        .center()
        .rounded_full()
        .bg(t.surface_control())
        .hairline(t.input)
        .color(t.foreground)
        .shadows(t.shadow_2xs())
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(hover_fg))
        .active(|v| v.scale(0.94))
        .disabled(!enabled)
        .on_click(move |_| on())
        .no_focus()
        .role(Role::Button)
        .aria_label(crate::tr(if prev { "kit.prev_slide" } else { "kit.next_slide" }))
        .child(icon(if prev { Icon::ChevronLeft } else { Icon::ChevronRight }).icon_size(15.0).icon_stroke(2.0))
}

fn carousel_key(k: &KeyEvent, index: Signal<usize>, last: usize, looping: bool) -> bool {
    let i = index.get();
    let next = match k.key {
        Key::Left | Key::Up => step_index(i, -1, last, looping),
        Key::Right | Key::Down => step_index(i, 1, last, looping),
        Key::Home => 0,
        Key::End => last,
        _ => return false,
    };
    index.set_if_changed(next);
    true
}

impl From<Carousel> for Element {
    fn from(c: Carousel) -> Element {
        let t = theme();
        let n = c.slides.len();
        let last = last_index(n, c.per_view);
        let (index, drag, width, owner, looping) = (c.index, c.drag, c.width, c.owner, c.looping);
        let i = index.get().min(last);
        let vw = width.get();
        let per = c.per_view.min(n.max(1)) as f32;
        let slide_w = ((vw - c.gap * (per - 1.0)) / per).max(1.0);
        let pitch = slide_w + c.gap;
        let dx = drag.get();
        // Gummiband an den Enden (ohne Endlos-Modus).
        let dx = if !looping && ((i == 0 && dx > 0.0) || (i == last && dx < 0.0)) { dx * 0.35 } else { dx };

        let slide_label = |k: usize| {
            velt_ui::i18n::fill(&crate::tr("kit.slide_of"), &[("i", (k + 1).to_string()), ("n", n.to_string())])
        };
        let track = if vw <= 0.0 {
            // Erstes Bild: Breite noch unbekannt – nur die aktuelle Folie.
            let first = c.slides.into_iter().nth(i).unwrap_or_else(div);
            row().w_full().h_full().child(first.w_full().h_full())
        } else {
            row()
                .gap(c.gap)
                .h_full()
                .offset(-(i as f32) * pitch + dx, 0.0)
                .transition(if dx != 0.0 { Spring::INTERACTIVE } else { Spring::SMOOTH })
                .children(c.slides.into_iter().enumerate().map(|(k, s)| {
                    stack().w(slide_w).h_full().role(Role::Group).aria_label(slide_label(k)).child(s.w_full().h_full())
                }))
        };
        let probe = canvas(move |cx| {
            let w = cx.width();
            if (width.get() - w).abs() > 0.5 {
                width.set(w);
            }
        })
        .absolute()
        .inset(0.0)
        .aria_hidden();
        let viewport = stack()
            .w_full()
            .h(c.height)
            .clip()
            .cursor(if dx != 0.0 { Cursor::Grabbing } else { Cursor::Grab })
            .on_drag(move |e| match e.phase {
                DragPhase::Start => {
                    claim_keys(owner);
                    drag.set(0.0);
                }
                DragPhase::End => {
                    let d = settle(e.total.x, pitch);
                    if d != 0 {
                        index.set(step_index(index.get().min(last), d, last, looping));
                    }
                    drag.set(0.0);
                }
                _ => drag.set(e.total.x),
            })
            .child(track)
            .child(probe);

        let go = move |d: i32| {
            move || {
                claim_keys(owner);
                index.set(step_index(index.get().min(last), d, last, looping));
            }
        };
        let main = if c.arrows && last > 0 {
            row()
                .w_full()
                .gap(12.0)
                .items_center()
                .child(arrow(true, looping || i > 0, go(-1), t))
                .child(viewport.grow(1.0).min_w(0.0))
                .child(arrow(false, looping || i < last, go(1), t))
        } else {
            row().w_full().child(viewport)
        };
        let dots = (c.dots && last > 0).then(|| {
            row().h(16.0).w_full().center().gap(2.0).children((0..=last).map(|k| {
                let on = k == i;
                stack()
                    .h(16.0)
                    .px(3.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .on_click(move |_| {
                        claim_keys(owner);
                        index.set(k);
                    })
                    .no_focus()
                    .role(Role::Button)
                    .aria_label(slide_label(k))
                    .aria_selected(on)
                    .child(
                        div()
                            .h(6.0)
                            .w(if on { 18.0 } else { 6.0 })
                            .rounded_full()
                            .bg(if on { t.primary } else { t.muted_foreground.fade(0.35) })
                            .transition(Spring::SNAPPY)
                            .animate_layout(Spring::SNAPPY),
                    )
            }))
        });
        let el = col()
            .w_full()
            .gap(12.0)
            .name("Carousel")
            .role(Role::Group)
            .aria_label(c.label.unwrap_or_else(|| crate::tr("kit.carousel")))
            .aria_value(slide_label(i))
            .bg(Color::TRANSPARENT)
            .squircle(t.radius_md())
            .on_key(move |k| owns_keys(owner) && carousel_key(k, index, last, looping))
            .child(main)
            .child_opt(dots);
        keyboard_focus(el, owner, t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stop_or_wrap_at_the_ends() {
        assert_eq!(step_index(0, 1, 4, false), 1);
        assert_eq!(step_index(4, 1, 4, false), 4, "Ende");
        assert_eq!(step_index(0, -1, 4, false), 0, "Anfang");
        assert_eq!(step_index(4, 1, 4, true), 0, "endlos vorwärts");
        assert_eq!(step_index(0, -1, 4, true), 4, "endlos rückwärts");
        assert_eq!(step_index(9, -1, 4, false), 3, "zu großer Index wird begrenzt");
    }

    #[test]
    fn last_position_respects_per_view() {
        assert_eq!(last_index(5, 1), 4);
        assert_eq!(last_index(5, 3), 2);
        assert_eq!(last_index(2, 3), 0);
        assert_eq!(last_index(0, 1), 0);
    }

    #[test]
    fn dragging_snaps_by_threshold() {
        assert_eq!(settle(-10.0, 400.0), 0, "zu kurz");
        assert_eq!(settle(-80.0, 400.0), 1, "nach links gezogen → nächste Folie");
        assert_eq!(settle(80.0, 400.0), -1);
        assert_eq!(settle(30.0, 100.0), -1, "Mindestweg 24 pt");
    }
}
