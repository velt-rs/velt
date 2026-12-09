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
}

const SCROLL_IDLE: Duration = Duration::from_millis(32);
pub(crate) const SCROLLBAR_LINGER: Duration = Duration::from_millis(900);
pub(crate) const MAX_OVERSCROLL: f64 = 44.0;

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
        }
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
        let show = self.max > 0.5
            && (self.gesture || self.last_input.is_some_and(|t| now.duration_since(t) < SCROLLBAR_LINGER));
        self.bar.set_target(if show { 1.0 } else { 0.0 });
        anim |= self.bar.step(dt);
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

#[derive(Default)]
pub(crate) struct ElementState {
    pub transition: Option<TransitionState>,
    pub scroll: Option<ScrollState>,
    pub input: Option<InputState>,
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
                if let Some(t) = s.last_input {
                    let hide_at = t + SCROLLBAR_LINGER;
                    if hide_at > now && s.bar.target() > 0.5 {
                        wake = Some(wake.map_or(hide_at, |w| w.min(hide_at)));
                    }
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
