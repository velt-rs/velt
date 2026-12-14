//! Physik statt Kurven: Federn mit analytischer Lösung.
//!
//! Analytisch heißt: jeder Schritt ist exakt, egal wie groß `dt` ist – kein Zittern
//! bei Framedrops, keine Explosion bei 240 Hz. Unterbrechbar: neues Ziel setzen,
//! die aktuelle Geschwindigkeit bleibt erhalten (wie bei iOS).

use crate::color::Color;
use crate::geom::{Point, Rect, Size};
use std::marker::PhantomData;

/// Feder im SwiftUI-Stil: `response` = Periodendauer (s), `damping` = Dämpfungsgrad
/// (1.0 = kritisch gedämpft/kein Überschwingen, < 1 federt nach).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub response: f32,
    pub damping: f32,
}

impl Spring {
    pub const fn new(response: f32, damping: f32) -> Self {
        Self { response, damping }
    }

    /// Schnell & knackig – Standard für Hover/Press/Toggle.
    pub const SNAPPY: Spring = Spring::new(0.26, 0.86);
    /// Weich, kein Überschwingen – Layout-Wechsel, Theme-Fades.
    pub const SMOOTH: Spring = Spring::new(0.42, 1.0);
    /// Verspielt mit sichtbarem Nachfedern.
    pub const BOUNCY: Spring = Spring::new(0.5, 0.6);
    /// Langsam & ruhig.
    pub const GENTLE: Spring = Spring::new(0.7, 0.92);
    /// Folgt dem Finger/der Maus fast direkt.
    pub const INTERACTIVE: Spring = Spring::new(0.14, 0.92);
    /// Ruhiges Erscheinen ohne Überschwingen (~180 ms): geladene Inhalte, geöffnete Seiten
    /// (mit `Enter::RISE`), Lade-Platzhalter.
    pub const REVEAL: Spring = Spring::new(0.18, 1.0);

    /// Ein Zeitschritt. `x` = Auslenkung (aktuell − Ziel), `v` = Geschwindigkeit.
    pub fn step(&self, x: f32, v: f32, dt: f32) -> (f32, f32) {
        let w0 = std::f32::consts::TAU / self.response.max(1e-4);
        let z = self.damping.max(0.0);
        if (z - 1.0).abs() < 1e-4 {
            // kritisch gedämpft
            let e = (-w0 * dt).exp();
            let b = v + w0 * x;
            (e * (x + b * dt), e * (v - w0 * b * dt))
        } else if z < 1.0 {
            // unterdämpft – schwingt
            let wd = w0 * (1.0 - z * z).sqrt();
            let a = z * w0;
            let e = (-a * dt).exp();
            let (s, c) = (wd * dt).sin_cos();
            let b = (v + a * x) / wd;
            let nx = e * (x * c + b * s);
            let nv = e * (v * c - ((a * v + w0 * w0 * x) / wd) * s);
            (nx, nv)
        } else {
            // überdämpft
            let sq = (z * z - 1.0).sqrt();
            let r1 = -w0 * (z - sq);
            let r2 = -w0 * (z + sq);
            let c2 = (v - r1 * x) / (r2 - r1);
            let c1 = x - c2;
            let (e1, e2) = ((r1 * dt).exp(), (r2 * dt).exp());
            (c1 * e1 + c2 * e2, c1 * r1 * e1 + c2 * r2 * e2)
        }
    }
}

impl Default for Spring {
    fn default() -> Self {
        Spring::SNAPPY
    }
}

/// Alles, was sich animieren lässt (bis zu 4 Komponenten).
pub trait Animatable: Copy + PartialEq {
    /// Ruheschwelle je Komponente.
    const EPSILON: f32;
    fn to_components(self) -> [f32; 4];
    fn from_components(c: [f32; 4]) -> Self;
}

impl Animatable for f32 {
    const EPSILON: f32 = 0.0008;
    fn to_components(self) -> [f32; 4] {
        [self, 0.0, 0.0, 0.0]
    }
    fn from_components(c: [f32; 4]) -> Self {
        c[0]
    }
}

impl Animatable for Point {
    const EPSILON: f32 = 0.02;
    fn to_components(self) -> [f32; 4] {
        [self.x, self.y, 0.0, 0.0]
    }
    fn from_components(c: [f32; 4]) -> Self {
        Point::new(c[0], c[1])
    }
}

impl Animatable for Size {
    const EPSILON: f32 = 0.02;
    fn to_components(self) -> [f32; 4] {
        [self.w, self.h, 0.0, 0.0]
    }
    fn from_components(c: [f32; 4]) -> Self {
        Size::new(c[0], c[1])
    }
}

impl Animatable for Rect {
    const EPSILON: f32 = 0.02;
    fn to_components(self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
    fn from_components(c: [f32; 4]) -> Self {
        Rect::new(c[0], c[1], c[2], c[3])
    }
}

/// Farben werden in vormultipliziertem OKLab animiert → saubere Übergänge.
impl Animatable for Color {
    const EPSILON: f32 = 0.0015;
    fn to_components(self) -> [f32; 4] {
        self.to_premul_oklab()
    }
    fn from_components(c: [f32; 4]) -> Self {
        Color::from_premul_oklab(c)
    }
}

/// Ein Wert, der per Feder seinem Ziel folgt.
#[derive(Clone, Copy, Debug)]
pub struct Animated<T: Animatable> {
    cur: [f32; 4],
    vel: [f32; 4],
    target: [f32; 4],
    pub spring: Spring,
    resting: bool,
    _t: PhantomData<T>,
}

impl<T: Animatable> Animated<T> {
    pub fn new(value: T, spring: Spring) -> Self {
        let c = value.to_components();
        Self { cur: c, vel: [0.0; 4], target: c, spring, resting: true, _t: PhantomData }
    }

    /// Neues Ziel – unterbricht laufende Animation mit erhaltener Geschwindigkeit.
    pub fn set_target(&mut self, t: T) {
        let c = t.to_components();
        if c != self.target {
            self.target = c;
            self.resting = false;
        }
    }

    /// Sofort auf einen Wert springen (ohne Animation).
    pub fn snap_to(&mut self, v: T) {
        let c = v.to_components();
        self.cur = c;
        self.target = c;
        self.vel = [0.0; 4];
        self.resting = true;
    }

    /// Schwung mitgeben (z. B. nach einem Flick).
    pub fn add_velocity(&mut self, v: T) {
        let c = v.to_components();
        for (vel, add) in self.vel.iter_mut().zip(c) {
            *vel += add;
        }
        self.resting = false;
    }

    /// Simuliert `dt` Sekunden. Gibt `true` zurück, solange noch Bewegung ist.
    pub fn step(&mut self, dt: f32) -> bool {
        if self.resting {
            return false;
        }
        let mut moving = false;
        for i in 0..4 {
            let x = self.cur[i] - self.target[i];
            let (nx, nv) = self.spring.step(x, self.vel[i], dt);
            if nx.abs() > T::EPSILON || nv.abs() > T::EPSILON * 12.0 {
                moving = true;
            }
            self.cur[i] = self.target[i] + nx;
            self.vel[i] = nv;
        }
        if !moving {
            self.cur = self.target;
            self.vel = [0.0; 4];
            self.resting = true;
        }
        moving
    }

    #[inline]
    pub fn value(&self) -> T {
        T::from_components(self.cur)
    }

    #[inline]
    pub fn target(&self) -> T {
        T::from_components(self.target)
    }

    #[inline]
    pub fn velocity(&self) -> T {
        T::from_components(self.vel)
    }

    #[inline]
    pub fn is_animating(&self) -> bool {
        !self.resting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles() {
        for spring in [Spring::SNAPPY, Spring::SMOOTH, Spring::BOUNCY, Spring::GENTLE] {
            let mut a = Animated::new(0.0f32, spring);
            a.set_target(100.0);
            let mut frames = 0;
            while a.step(1.0 / 120.0) {
                frames += 1;
                assert!(frames < 2000, "Feder kommt nicht zur Ruhe");
            }
            assert_eq!(a.value(), 100.0);
        }
    }

    #[test]
    fn spring_is_dt_independent() {
        // 1 großer Schritt == viele kleine (analytische Lösung).
        let s = Spring::BOUNCY;
        let (x1, v1) = s.step(1.0, 0.0, 0.2);
        let (mut x, mut v) = (1.0, 0.0);
        for _ in 0..200 {
            (x, v) = s.step(x, v, 0.001);
        }
        assert!((x - x1).abs() < 1e-3 && (v - v1).abs() < 1e-2);
    }
}
