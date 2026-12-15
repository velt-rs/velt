//! Zustand, der Rebuilds überlebt – per stabiler Element-ID (Pfad-Hash bzw. `key`).
//! Federn, Scroll-Positionen, Cursor in Textfeldern. Nicht mehr gesehene IDs werden
//! automatisch eingesammelt.

use std::time::{Duration, Instant};
use velt_core::{Animated, Color, FxHashMap, Point, Rect, Spring};

use crate::element::Enter;
use crate::style::{Background, Visual};

pub(crate) struct TransitionState {
    pub rel: Animated<Rect>,
    pub bg: Animated<Color>,
    pub border: Animated<Color>,
    pub text: Animated<Color>,
    pub opacity: Animated<f32>,
    pub scale: Animated<f32>,
    pub offset: Animated<Point>,
    spring: Spring,
}

pub(crate) fn solid_bg(v: &Visual) -> Option<Color> {
    match v.bg {
        Some(Background::Solid(c)) => Some(c),
        _ => None,
    }
}

impl TransitionState {
    pub fn new(v: &Visual, rel: Rect, spring: Spring, enter: Option<Enter>) -> Self {
        let mut s = Self {
            rel: Animated::new(rel, spring),
            bg: Animated::new(solid_bg(v).unwrap_or(Color::TRANSPARENT), spring),
            border: Animated::new(v.border_color, spring),
            text: Animated::new(v.text_color.unwrap_or(Color::TRANSPARENT), spring),
            opacity: Animated::new(v.opacity, spring),
            scale: Animated::new(v.scale, spring),
            offset: Animated::new(v.offset, spring),
            spring,
        };
        if let Some(e) = enter {
            s.opacity.snap_to(e.opacity);
            s.scale.snap_to(e.scale);
            s.offset.snap_to(v.offset + e.offset);
            s.opacity.set_target(v.opacity);
            s.scale.set_target(v.scale);
            s.offset.set_target(v.offset);
        }
        s
    }

    pub fn set_spring(&mut self, spring: Spring) {
        if spring != self.spring {
            self.spring = spring;
            self.rel.spring = spring;
            self.bg.spring = spring;
            self.border.spring = spring;
            self.text.spring = spring;
            self.opacity.spring = spring;
            self.scale.spring = spring;
            self.offset.spring = spring;
        }
    }

    /// Ziele setzen, einen Schritt simulieren. Rückgabe: noch in Bewegung?
    pub fn update(&mut self, v: &Visual, rel: Rect, animate_layout: bool, dt: f32) -> bool {
        if animate_layout {
            self.rel.set_target(rel);
        } else {
            self.rel.snap_to(rel);
        }
        if let Some(c) = solid_bg(v) {
            self.bg.set_target(c);
        }
        self.border.set_target(v.border_color);
        if let Some(c) = v.text_color {
            self.text.set_target(c);
        }
        self.opacity.set_target(v.opacity);
        self.scale.set_target(v.scale);
        self.offset.set_target(v.offset);
        let mut m = self.rel.step(dt);
        m |= self.bg.step(dt);
        m |= self.border.step(dt);
        m |= self.text.step(dt);
        m |= self.opacity.step(dt);
        m |= self.scale.step(dt);
        m |= self.offset.step(dt);
        m
    }

    /// Animierte Werte in ein Visual zurückschreiben.
    pub fn apply(&self, v: &mut Visual) {
        if solid_bg(v).is_some() {
            v.bg = Some(Background::Solid(self.bg.value()));
        }
        v.border_color = self.border.value();
        if v.text_color.is_some() {
            v.text_color = Some(self.text.value());
        }
        v.opacity = self.opacity.value();
        v.scale = self.scale.value();
        v.offset = self.offset.value();
    }
}

pub(crate) struct ScrollState {
    /// Aktuelle Position (f64: Listen mit Millionen Zeilen bleiben pixelgenau).
    pub offset: f64,
    pub max: f64,
    pub viewport: f32,
    pub content: f32,
    pub velocity: f32,
    /// Ziel für weiches Mausrad-Scrollen.
    pub target: Option<f64>,
    pub last_input: Option<Instant>,
    pub gesture: bool,
    pub snap_now: bool,
    pub is_virtual: bool,
    pub bar: Animated<f32>,
    /// Zeiger über der Scrollleiste: sie bleibt sichtbar und wird breiter.
    pub bar_hover: bool,
    /// Der Daumen der Leiste wird gezogen.
    pub bar_drag: bool,
    /// Zeiger bewegte sich über dem Bereich (Windows/Linux zeigen die Leiste dann kurz).
    pub peek: Option<Instant>,
    /// 0 = schmale Leiste, 1 = breite (beim Überfahren und Ziehen).
    pub wide: Animated<f32>,
}

const SCROLL_IDLE: Duration = Duration::from_millis(32);
pub(crate) const SCROLLBAR_LINGER: Duration = Duration::from_millis(900);
pub(crate) const MAX_OVERSCROLL: f64 = 44.0;
/// Scrollleiste: Abstand zum Rand, Dicke schmal und breit, Greifzone am Rand (alles pt).
const BAR_EDGE: f32 = 2.5;
const BAR_THIN: f32 = 5.0;
const BAR_WIDE: f32 = 9.0;
pub(crate) const BAR_HIT: f32 = 14.0;

impl ScrollState {
    pub fn new() -> Self {
        Self {
            offset: 0.0,
            max: 0.0,
            viewport: 0.0,
            content: 0.0,
            velocity: 0.0,
            target: None,
            last_input: None,
            gesture: false,
            snap_now: false,
            is_virtual: false,
            bar: Animated::new(0.0, Spring::new(0.3, 1.0)),
            bar_hover: false,
            bar_drag: false,
            peek: None,
            wide: Animated::new(0.0, Spring::new(0.18, 1.0)),
        }
    }

    /// Scrollleiste im Bereich `screen` (pt): (Leiste, Daumen) – `None`, wenn nichts zu scrollen ist.
    pub fn bar_rects(&self, screen: Rect, horizontal: bool) -> Option<(Rect, Rect)> {
        if self.max <= 0.5 {
            return None;
        }
        let len = if horizontal { screen.w } else { screen.h };
        let vh = self.viewport.max(1.0);
        let ch = self.content.max(vh);
        let mut thumb = (len * vh / ch).max(32.0).min(len - 4.0);
        // Gummiband: Daumen staucht sich beim Überziehen.
        let over = if self.offset < 0.0 {
            -self.offset
        } else if self.offset > self.max {
            self.offset - self.max
        } else {
            0.0
        } as f32;
        thumb = (thumb - over * 0.5).max(12.0);
        let travel = (len - 4.0 - thumb).max(0.0);
        let t = (self.offset / self.max).clamp(0.0, 1.0) as f32;
        let thick = BAR_THIN + (BAR_WIDE - BAR_THIN) * self.wide.value().clamp(0.0, 1.0);
        Some(if horizontal {
            let y = screen.bottom() - BAR_EDGE - thick;
            (Rect::new(screen.x + 2.0, y, len - 4.0, thick), Rect::new(screen.x + 2.0 + travel * t, y, thumb, thick))
        } else {
            let x = screen.right() - BAR_EDGE - thick;
            (Rect::new(x, screen.y + 2.0, thick, len - 4.0), Rect::new(x, screen.y + 2.0 + travel * t, thick, thumb))
        })
    }

    /// Daumen ziehen: Anfang des Daumens soll bei `start` (pt, entlang der Achse) liegen.
    pub fn drag_thumb_to(&mut self, start: f32, screen: Rect, horizontal: bool, now: Instant) {
        let Some((track, thumb)) = self.bar_rects(screen, horizontal) else { return };
        let (track_start, travel) =
            if horizontal { (track.x, track.w - thumb.w) } else { (track.y, track.h - thumb.h) };
        if travel <= 0.5 {
            return;
        }
        let t = ((start - track_start) / travel).clamp(0.0, 1.0) as f64;
        self.offset = t * self.max;
        self.target = None;
        self.velocity = 0.0;
        self.snap_now = false;
        self.last_input = Some(now);
    }

    /// `dy` > 0 = weiter nach unten scrollen.
    pub fn input(&mut self, dy: f32, precise: bool, phase: crate::input::ScrollPhase, now: Instant) {
        use crate::input::ScrollPhase;
        self.last_input = Some(now);
        match phase {
            ScrollPhase::Started | ScrollPhase::Moved => {
                self.gesture = precise;
                self.snap_now = false;
            }
            ScrollPhase::Ended => {
                self.gesture = false;
                if precise {
                    self.snap_now = true;
                }
            }
            ScrollPhase::None => {}
        }
        // Kein Überlauf (Inhalt passt in den Viewport) → niemals ins Leere scrollen.
        if self.max <= 0.5 {
            self.offset = 0.0;
            self.target = None;
            self.velocity = 0.0;
            self.snap_now = false;
            return;
        }
        if precise {
            self.target = None;
            self.velocity = 0.0;
            let delta = dy as f64;
            if delta == 0.0 {
                return;
            }
            let rubber = |offset: f64, d: f64, max: f64| -> f64 {
                let over = if offset <= 0.0 { -offset } else { (offset - max).max(0.0) };
                let remain = (1.0 - over.clamp(0.0, MAX_OVERSCROLL) / MAX_OVERSCROLL).clamp(0.0, 1.0);
                let factor = 0.22 * remain * remain;
                d * factor
            };
            if delta < 0.0 {
                if self.offset > 0.0 {
                    let next = self.offset + delta;
                    if next >= 0.0 {
                        self.offset = next;
                    } else {
                        // Grenze sauber aufteilen: erst auf 0.0, Rest nur gedämpft als Gummiband.
                        self.offset = 0.0;
                        self.offset += rubber(0.0, next, self.max);
                    }
                } else {
                    self.offset += rubber(self.offset, delta, self.max);
                }
            } else if self.offset < self.max {
                let next = self.offset + delta;
                if next <= self.max {
                    self.offset = next;
                } else {
                    let excess = next - self.max;
                    self.offset = self.max;
                    self.offset += rubber(self.max, excess, self.max);
                }
            } else {
                self.offset += rubber(self.offset, delta, self.max);
            }
            self.offset = self.offset.clamp(-MAX_OVERSCROLL, self.max + MAX_OVERSCROLL);
        } else {
            let base = self.target.unwrap_or_else(|| self.offset.clamp(0.0, self.max));
            self.target = Some((base + dy as f64).clamp(0.0, self.max));
        }
    }

    /// Ein Frame Physik. Rückgabe: läuft noch eine Animation?
    pub fn step(&mut self, dt: f32, now: Instant) -> bool {
        let mut anim = false;
        if let Some(t) = self.target {
            let x = (self.offset - t) as f32;
            let (nx, nv) = Spring::new(0.18, 1.0).step(x, self.velocity, dt);
            if nx.abs() < 0.1 && nv.abs() < 2.0 {
                self.offset = t;
                self.target = None;
                self.velocity = 0.0;
            } else {
                self.offset = t + nx as f64;
                self.velocity = nv;
                anim = true;
            }
        }
        let idle = self.last_input.is_none_or(|t| now.duration_since(t) >= SCROLL_IDLE);
        if !self.gesture && (self.snap_now || idle) && self.target.is_none() {
            let bound = self.offset.clamp(0.0, self.max.max(0.0));
            let x = (self.offset - bound) as f32;
            if x.abs() > 0.05 {
                let (nx, nv) = Spring::new(0.20, 1.0).step(x, self.velocity, dt);
                self.offset = bound + nx as f64;
                self.velocity = nv;
                anim = true;
            } else {
                self.offset = bound;
                self.velocity = 0.0;
                self.snap_now = false;
            }
        }
        let recent = |t: Option<Instant>| t.is_some_and(|t| now.duration_since(t) < SCROLLBAR_LINGER);
        let show = self.max > 0.5
            && (self.gesture || self.bar_hover || self.bar_drag || recent(self.last_input) || recent(self.peek));
        self.bar.set_target(if show { 1.0 } else { 0.0 });
        self.wide.set_target(if self.bar_hover || self.bar_drag { 1.0 } else { 0.0 });
        anim |= self.bar.step(dt);
        anim |= self.wide.step(dt);
        anim
    }
}

pub(crate) struct InputState {
    pub cursor: usize,
    pub anchor: usize,
    pub blink_start: Instant,
    pub scroll_x: f32,
    /// Mehrzeilig: vertikaler Versatz, damit der Cursor sichtbar bleibt.
    pub scroll_y: f32,
    /// Rückgängig/Wiederholen: (Text, Cursor) vor jeder Änderung.
    pub undo: Vec<(String, usize)>,
    pub redo: Vec<(String, usize)>,
    /// Zeitpunkt + Art der letzten Änderung (Tippen wird zu einem Schritt zusammengefasst).
    pub last_edit: Option<(Instant, u8)>,
    /// IME-Vorschautext (z. B. Japanisch, noch nicht bestätigt).
    pub preedit: String,
    /// Gewünschte x-Position beim Hoch/Runter-Wandern durch Zeilen.
    pub goal_x: Option<f32>,
}

/// Gemessene Zeilenhöhen einer variablen virtuellen Liste (`virtual_list_measured`).
/// Ein Fenwick-Baum hält nur die Abweichung von der Schätzung; ungemessene Zeilen kosten
/// nichts extra außer dem Baumfeld.
pub(crate) struct ListState {
    pub count: usize,
    pub estimate: f32,
    /// 1-basiert, Länge count+1; Einträge sind `Höhe - Schätzung`.
    tree: Vec<f64>,
}

impl Default for ListState {
    fn default() -> Self {
        Self { count: 0, estimate: 32.0, tree: Vec::new() }
    }
}

impl ListState {
    fn ensure(&mut self, count: usize, estimate: f32) {
        let estimate = estimate.max(1.0);
        if self.estimate != estimate {
            // Andere Schätzung: alle gespeicherten Abweichungen gelten nicht mehr.
            self.estimate = estimate;
            self.tree.clear();
            self.tree.resize(count + 1, 0.0);
        } else if self.count != count {
            // Anzahl geändert (Zeilen angehängt/entfernt): gemessene Zeilen behalten ihre Höhe.
            self.tree.resize(count + 1, 0.0);
        }
        self.count = count;
    }

    fn raw_prefix(&self, i: usize) -> f64 {
        let mut j = i.min(self.count);
        let mut s = 0.0;
        while j > 0 {
            s += self.tree[j];
            j &= j - 1;
        }
        s
    }

    /// Inhaltskoordinate (Summe der Höhen der Zeilen `0..i`).
    pub fn prefix(&self, i: usize) -> f64 {
        let i = i.min(self.count);
        i as f64 * self.estimate as f64 + self.raw_prefix(i)
    }

    pub fn total(&self) -> f64 {
        self.prefix(self.count)
    }

    fn delta_at(&self, i: usize) -> f64 {
        self.raw_prefix(i + 1) - self.raw_prefix(i)
    }

    pub fn height_at(&self, i: usize) -> f32 {
        if i >= self.count {
            return self.estimate;
        }
        (self.estimate as f64 + self.delta_at(i)).max(0.0) as f32
    }

    pub fn set_height(&mut self, i: usize, height: f32) {
        if i >= self.count {
            return;
        }
        let new_delta = height.max(0.0) as f64 - self.estimate as f64;
        let old_delta = self.delta_at(i);
        let diff = new_delta - old_delta;
        if diff.abs() < 1e-4 {
            return;
        }
        let mut j = i + 1;
        while j <= self.count {
            self.tree[j] += diff;
            j += j & (!j + 1);
        }
    }

    /// Index der Zeile, die Inhaltskoordinate `y` enthält (geklemmt auf `0..count`).
    pub fn index_at(&self, y: f64) -> usize {
        if self.count == 0 {
            return 0;
        }
        if y <= 0.0 {
            return 0;
        }
        let mut idx = 0usize;
        let mut acc = 0.0f64;
        let mut bit = 1usize << (usize::BITS - 1 - self.count.leading_zeros());
        while bit > 0 {
            let next = idx + bit;
            if next <= self.count {
                let block = bit as f64 * self.estimate as f64 + self.tree[next];
                if acc + block <= y {
                    acc += block;
                    idx = next;
                }
            }
            bit >>= 1;
        }
        idx.min(self.count - 1)
    }
}

#[derive(Default)]
pub(crate) struct ElementState {
    pub transition: Option<TransitionState>,
    pub scroll: Option<ScrollState>,
    pub input: Option<InputState>,
    pub list: Option<Box<ListState>>,
    pub last_frame: u64,
}

#[derive(Default)]
pub(crate) struct StateStore {
    map: FxHashMap<u64, ElementState>,
    pub frame: u64,
    /// Frame des letzten Layouts. Was es angefasst hat (jeder Scroll-Container des Baums), gehört
    /// zum aktuellen Baum und bleibt bis zum nächsten Layout – auch wenn bis dahin nur gezeichnet wird.
    pub layout_frame: u64,
}

impl StateStore {
    pub fn get(&mut self, id: u64) -> &mut ElementState {
        let frame = self.frame;
        let e = self.map.entry(id).or_default();
        e.last_frame = frame;
        e
    }

    pub fn peek(&self, id: u64) -> Option<&ElementState> {
        self.map.get(&id)
    }

    /// Wie `peek`, hält den Eintrag aber am Leben – für gezeichnete Scroll-Container, die das
    /// Layout nicht mehr anfasst (zwischengespeichert in einem `memo`).
    pub fn touch(&mut self, id: u64) -> Option<&ElementState> {
        let frame = self.frame;
        let e = self.map.get_mut(&id)?;
        e.last_frame = frame;
        Some(e)
    }

    pub fn scroll(&mut self, id: u64) -> &mut ScrollState {
        self.get(id).scroll.get_or_insert_with(ScrollState::new)
    }

    pub fn list(&mut self, id: u64, count: usize, estimate: f32) -> &mut ListState {
        let l = self.get(id).list.get_or_insert_with(|| Box::new(ListState::default()));
        l.ensure(count, estimate);
        l
    }

    pub fn input(&mut self, id: u64) -> &mut InputState {
        self.get(id).input.get_or_insert_with(|| InputState {
            cursor: usize::MAX,
            anchor: usize::MAX,
            blink_start: velt_core::clock::now(),
            scroll_x: 0.0,
            scroll_y: 0.0,
            undo: Vec::new(),
            redo: Vec::new(),
            last_edit: None,
            preedit: String::new(),
            goal_x: None,
        })
    }

    /// Scroll-Physik aller Scroll-Container.
    /// Rückgabe: `(any_anim, virtual_anim, next_wake)`.
    pub fn step_scrolls(&mut self, dt: f32, now: Instant) -> (bool, bool, Option<Instant>) {
        let mut anim = false;
        let mut virtual_anim = false;
        let mut wake: Option<Instant> = None;
        for e in self.map.values_mut() {
            if let Some(s) = &mut e.scroll {
                let prev = s.offset;
                let a = s.step(dt, now);
                anim |= a;
                if s.is_virtual && (a || (s.offset - prev).abs() > 1e-4) {
                    virtual_anim = true;
                }
                for t in [s.last_input, s.peek].into_iter().flatten() {
                    let hide_at = t + SCROLLBAR_LINGER;
                    if hide_at > now && s.bar.target() > 0.5 {
                        wake = Some(wake.map_or(hide_at, |w| w.min(hide_at)));
                    }
                }
                if let Some(t) = s.last_input {
                    let settle_at = t + SCROLL_IDLE;
                    if settle_at > now && (s.offset < 0.0 || s.offset > s.max) {
                        wake = Some(wake.map_or(settle_at, |w| w.min(settle_at)));
                    }
                }
            }
        }
        (anim, virtual_anim, wake)
    }

    /// Einträge entfernen, die länger nicht gezeichnet wurden und nicht zum aktuellen Baum gehören.
    pub fn gc(&mut self) {
        let (f, live) = (self.frame, self.layout_frame);
        if f.is_multiple_of(120) {
            self.map.retain(|_, e| e.last_frame >= live || f.saturating_sub(e.last_frame) < 240);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::ScrollPhase;

    #[test]
    fn scroll_state_of_current_tree_survives_paint_only_frames() {
        let mut store = StateStore::default();
        store.scroll(8).offset = 99.0;
        // Layout in Frame 1 fasst den Scroll-Container 7 an (8 gehört nicht mehr zum Baum).
        store.frame = 1;
        store.layout_frame = 1;
        store.scroll(7).offset = 420.0;
        // Danach lange nur gezeichnet (Scrollen, Hover, Animation): kein Layout fasst 7 mehr an.
        for _ in 0..600 {
            store.frame += 1;
            store.gc();
        }
        assert_eq!(store.peek(7).and_then(|e| e.scroll.as_ref()).map(|s| s.offset), Some(420.0));
        assert!(store.peek(8).is_none(), "Einträge außerhalb des Baums werden freigegeben");
        // Neues Layout ohne 7 (etwa in einem zwischengespeicherten `memo`): solange 7 gezeichnet
        // wird, bleibt er; danach wird sein Zustand freigegeben.
        store.layout_frame = store.frame;
        for _ in 0..600 {
            store.frame += 1;
            store.touch(7);
            store.gc();
        }
        assert_eq!(store.peek(7).and_then(|e| e.scroll.as_ref()).map(|s| s.offset), Some(420.0));
        // Nächster Frame mit Layout, 7 weder gelayoutet noch gezeichnet: weg.
        store.frame += 1;
        store.layout_frame = store.frame;
        for _ in 0..600 {
            store.frame += 1;
            store.gc();
        }
        assert!(store.peek(7).is_none());
    }

    #[test]
    fn measured_list_prefix_and_index_follow_heights() {
        let mut l = ListState::default();
        l.ensure(10, 20.0);
        assert_eq!(l.total(), 200.0);
        l.set_height(2, 50.0);
        assert_eq!(l.prefix(2), 40.0);
        assert_eq!(l.prefix(3), 90.0);
        assert_eq!(l.height_at(2), 50.0);
        assert_eq!(l.index_at(0.0), 0);
        assert_eq!(l.index_at(39.9), 1);
        assert_eq!(l.index_at(40.0), 2);
        assert_eq!(l.index_at(89.9), 2);
        assert_eq!(l.index_at(90.0), 3);
        assert_eq!(l.index_at(10_000.0), 9);
        // Höhe zurücksetzen: Baum bleibt konsistent.
        l.set_height(2, 20.0);
        assert_eq!(l.total(), 200.0);
        assert_eq!(l.prefix(3), 60.0);
        // Geänderte Anzahl bei gleicher Schätzung behält gemessene Zeilen.
        l.set_height(0, 80.0);
        l.ensure(4, 20.0);
        assert_eq!(l.height_at(0), 80.0);
        assert_eq!(l.total(), 140.0);
        assert_eq!(l.prefix(1), 80.0);
        // Andere Schätzung setzt den Baum zurück.
        l.ensure(4, 30.0);
        assert_eq!(l.total(), 120.0);
        assert_eq!(l.height_at(0), 30.0);
    }

    #[test]
    fn scroll_non_overflowing_never_overscrolls() {
        let mut st = ScrollState::new();
        st.max = 0.0;
        let now = Instant::now();
        for _ in 0..10 {
            st.input(-180.0, true, ScrollPhase::Moved, now);
            assert_eq!(st.offset, 0.0);
        }
        for _ in 0..10 {
            st.input(180.0, true, ScrollPhase::Moved, now);
            assert_eq!(st.offset, 0.0);
        }
    }

    #[test]
    fn scroll_upward_flick_is_strictly_bounded() {
        let mut st = ScrollState::new();
        st.max = 500.0;
        let now = Instant::now();
        for _ in 0..15 {
            st.input(-200.0, true, ScrollPhase::Moved, now);
            assert!(st.offset >= -MAX_OVERSCROLL, "offset={}", st.offset);
        }
        st.input(0.0, true, ScrollPhase::Ended, now);
        assert!(st.snap_now);
        for _ in 0..120 {
            st.step(1.0 / 120.0, now + Duration::from_millis(50));
        }
        assert!(st.offset.abs() < 0.1, "offset did not settle: {}", st.offset);
    }
}
