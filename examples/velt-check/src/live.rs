//! Messung im echten Fenster: Bild für Bild mit VSync, wie es auf dem Bildschirm ankommt.
//!
//! Während der Messung baut die View jeden Frame neu (`request_rebuild`) und notiert, wann sie
//! dran war, dazu die Zeiten des vorigen Frames aus `cx.stats()`. Zwei Phasen: eine leichte
//! Animation (zeigt die Bildtaktung von Treiber und Bildschirm) und die volle Testszene (zeigt,
//! ob Velt im Fenster mit dem Bildschirm Schritt hält).

use std::cell::RefCell;
use std::time::{Duration, Instant};
use velt::prelude::*;

use crate::stats::{Summary, intervals_ms};

/// Dauer je Phase; die ersten Frames jeder Phase zählen nicht (Aufwärmen).
const PHASE: [Duration; 2] = [Duration::from_millis(2000), Duration::from_millis(2500)];
const SKIP: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Light,
    Heavy,
}

impl Phase {
    pub fn key(self) -> &'static str {
        match self {
            Phase::Light => "light",
            Phase::Heavy => "heavy",
        }
    }
}

/// Ergebnis einer Phase.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseResult {
    pub frames: usize,
    /// Abstand der Frames in ms.
    pub interval: Summary,
    pub fps: f64,
    /// Frames, die länger als das 1,5-Fache des Bildschirmtakts brauchten.
    pub slow: usize,
    /// CPU-Zeit je Frame (Build + Layout + Paint + Übergabe an die GPU) in ms.
    pub cpu: Option<Summary>,
    pub build_us: u32,
    pub layout_us: u32,
    pub paint_us: u32,
    pub submit_us: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub refresh_hz: u32,
    pub light: Option<PhaseResult>,
    pub heavy: Option<PhaseResult>,
}

impl Outcome {
    /// Bildschirmtakt in ms.
    pub fn expected_ms(&self) -> f64 {
        1000.0 / f64::from(self.refresh_hz.max(1))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Idle,
    Running(Phase),
    Done(Box<Outcome>),
}

#[derive(Default)]
struct Recorder {
    started: Option<Instant>,
    stamps: Vec<Instant>,
    stats: Vec<FrameStats>,
    light: Option<PhaseResult>,
}

thread_local! {
    static REC: RefCell<Recorder> = RefCell::new(Recorder::default());
}

/// Messung beginnen (aus einem Handler).
pub fn start(state: Signal<State>) {
    REC.with(|r| *r.borrow_mut() = Recorder::default());
    state.set(State::Running(Phase::Light));
}

/// In jedem Build aufrufen. Liefert die laufende Phase (`None`, wenn keine Messung läuft) und
/// sagt, ob sie gerade fertig wurde.
pub fn frame(cx: &Cx, state: Signal<State>) -> Option<(Phase, f32)> {
    let State::Running(phase) = state.get() else { return None };
    let now = Instant::now();
    let refresh_hz = cx.window().refresh_rate_hz;
    let duration = PHASE[phase as usize];
    let (done, progress) = REC.with(|r| {
        let mut r = r.borrow_mut();
        let started = *r.started.get_or_insert(now);
        r.stamps.push(now);
        r.stats.push(*cx.stats());
        let elapsed = now.duration_since(started);
        (elapsed >= duration, (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.0))
    });
    if done {
        let result = REC.with(|r| {
            let mut r = r.borrow_mut();
            let result = summarize(&r.stamps, &r.stats, refresh_hz);
            r.started = None;
            r.stamps.clear();
            r.stats.clear();
            match phase {
                Phase::Light => {
                    r.light = result;
                    None
                }
                Phase::Heavy => Some(Outcome { refresh_hz, light: r.light.take(), heavy: result }),
            }
        });
        match result {
            None => state.set(State::Running(Phase::Heavy)),
            Some(outcome) => state.set(State::Done(Box::new(outcome))),
        }
    }
    request_rebuild();
    Some((phase, progress))
}

/// Phase auswerten. `stats[i]` gehört zum Frame vor `stamps[i]` (cx.stats() zeigt den vorigen).
fn summarize(stamps: &[Instant], stats: &[FrameStats], refresh_hz: u32) -> Option<PhaseResult> {
    if stamps.len() < SKIP + 3 {
        return None;
    }
    let stamps = &stamps[SKIP..];
    let intervals = intervals_ms(stamps);
    let interval = Summary::of(&intervals)?;
    let expected = 1000.0 / f64::from(refresh_hz.max(1));
    let slow = intervals.iter().filter(|ms| **ms > expected * 1.5).count();
    let span = stamps[stamps.len() - 1].duration_since(stamps[0]).as_secs_f64();
    // Werte der Frames, die in dieser Phase gebaut wurden (der erste gehört noch zur vorigen).
    let stats: Vec<&FrameStats> = stats[SKIP + 1..].iter().filter(|s| s.rebuilt).collect();
    let median = |f: &dyn Fn(&FrameStats) -> u32| {
        Summary::of(&stats.iter().map(|s| f64::from(f(s))).collect::<Vec<_>>()).map_or(0, |s| s.p50 as u32)
    };
    Some(PhaseResult {
        frames: intervals.len(),
        interval,
        fps: if span > 0.0 { intervals.len() as f64 / span } else { 0.0 },
        slow,
        cpu: Summary::of(&stats.iter().map(|s| f64::from(s.cpu_ms)).collect::<Vec<_>>()),
        build_us: median(&|s| s.build_us),
        layout_us: median(&|s| s.layout_us),
        paint_us: median(&|s| s.paint_us),
        submit_us: median(&|s| s.render_us),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_mit_gleichmaessigem_takt() {
        let t0 = Instant::now();
        let stamps: Vec<Instant> = (0..70).map(|i| t0 + Duration::from_micros(i * 16_667)).collect();
        let stats: Vec<FrameStats> =
            (0..70).map(|_| FrameStats { rebuilt: true, cpu_ms: 1.5, build_us: 400, ..Default::default() }).collect();
        let r = summarize(&stamps, &stats, 60).unwrap();
        assert_eq!(r.frames, 63);
        assert!((r.interval.p50 - 16.667).abs() < 0.01);
        assert!((r.fps - 60.0).abs() < 0.1);
        assert_eq!(r.slow, 0);
        assert_eq!(r.build_us, 400);
        assert!((r.cpu.unwrap().p50 - 1.5).abs() < 1e-6);
    }

    #[test]
    fn ausreisser_zaehlen_als_langsam() {
        let t0 = Instant::now();
        let mut at = Duration::ZERO;
        let stamps: Vec<Instant> = (0..40)
            .map(|i| {
                at += Duration::from_micros(if i == 20 { 50_000 } else { 16_667 });
                t0 + at
            })
            .collect();
        let stats = vec![FrameStats::default(); 40];
        let r = summarize(&stamps, &stats, 60).unwrap();
        assert_eq!(r.slow, 1);
        assert!((r.interval.max - 50.0).abs() < 0.01);
        assert!(r.cpu.is_none());
    }

    #[test]
    fn zu_wenige_frames_ergeben_nichts() {
        let t0 = Instant::now();
        assert!(summarize(&[t0, t0], &[FrameStats::default(); 2], 60).is_none());
    }
}
