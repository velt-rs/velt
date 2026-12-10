//! Fenstergröße ziehen: Zusammenfassung der Schritte für den Bericht – live (die Testerin hat an
//! der Ecke gezogen) und automatisch (Neustart mit `VELT_BENCH_RESIZE=1`, siehe `relaunch.rs`).

use velt::prelude::ResizeSample;

/// Abstände über dieser Grenze trennen zwei Zieh-Vorgänge (Maus losgelassen, neu angesetzt).
pub const DRAG_GAP_US: u32 = 250_000;

/// p50, p95 und Maximum einer Reihe in Millisekunden.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread {
    pub p50: f32,
    pub p95: f32,
    pub max: f32,
}

impl Spread {
    pub fn of(mut us: Vec<u32>) -> Option<Spread> {
        if us.is_empty() {
            return None;
        }
        us.sort_unstable();
        let at = |q: f32| us[((us.len() - 1) as f32 * q).round() as usize] as f32 / 1000.0;
        Some(Spread { p50: at(0.5), p95: at(0.95), max: at(1.0) })
    }

    fn text(&self) -> String {
        format!("p50={:.1} p95={:.1} max={:.1}", self.p50, self.p95, self.max)
    }
}

/// Eine Zeile `step … | configure … | frame … | acquire … | present … ms`.
pub fn summary(samples: &[ResizeSample]) -> String {
    let col = |f: fn(&ResizeSample) -> u32| Spread::of(samples.iter().map(f).collect());
    // Abstand zum vorigen Schritt desselben Zieh-Vorgangs = wie oft das Bild beim Ziehen nachkommt.
    let steps = Spread::of(samples.iter().map(|s| s.gap_us).filter(|g| *g > 0 && *g < DRAG_GAP_US).collect());
    let mut parts = vec![format!("events={}", samples.len())];
    if let Some(s) = steps {
        let rate = if s.p50 > 0.0 { 1000.0 / s.p50 } else { 0.0 };
        parts.push(format!("step {} ms ({rate:.0} steps/s)", s.text()));
    }
    for (name, f) in [
        ("configure", (|s: &ResizeSample| s.configure_us) as fn(&ResizeSample) -> u32),
        ("frame", |s| s.frame_us),
        ("acquire", |s| s.acquire_us),
        ("present", |s| s.present_us),
    ] {
        if let Some(sp) = col(f) {
            parts.push(format!("{name} {} ms", sp.text()));
        }
    }
    parts.join(" | ")
}

/// Kurz für die Oberfläche: „37 Schritte · 12,4 ms je Bild“.
pub fn short(samples: &[ResizeSample]) -> Option<String> {
    let total = Spread::of(samples.iter().map(ResizeSample::total_us).collect())?;
    Some(format!("{} Schritte · {:.1} ms je Bild (langsamstes {:.0} ms)", samples.len(), total.p50, total.max))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(configure_us: u32, frame_us: u32, gap_us: u32) -> ResizeSample {
        ResizeSample { configure_us, frame_us, acquire_us: 100, present_us: 50, gap_us }
    }

    #[test]
    fn spread_und_zeile() {
        let sp = Spread::of(vec![3000, 1000, 2000]).expect("Werte");
        assert_eq!((sp.p50, sp.max), (2.0, 3.0));
        assert!(Spread::of(Vec::new()).is_none());
        // Der erste Schritt und der nach einer langen Pause zählen nicht als Abstand.
        let line = summary(&[s(40_000, 5_000, 0), s(42_000, 5_000, 50_000), s(1_000, 4_000, 900_000)]);
        assert!(line.starts_with("events=3 | step p50=50.0 p95=50.0 max=50.0 ms (20 steps/s)"), "{line}");
        assert!(line.contains(" | configure p50=40.0 p95=42.0 max=42.0 ms"), "{line}");
        assert!(line.contains(" | present p50=0.1 "), "{line}");
        assert_eq!(short(&[s(1000, 2000, 0)]).as_deref(), Some("1 Schritte · 3.0 ms je Bild (langsamstes 3 ms)"));
    }
}
