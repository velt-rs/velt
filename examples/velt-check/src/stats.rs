//! Kennzahlen für Messreihen: Median und Perzentile nach dem nächsten Rang, Maximum, Mittelwert.

/// Zusammenfassung einer Messreihe (gleiche Einheit wie die Werte).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub n: usize,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
    pub mean: f64,
}

impl Summary {
    /// `None` ohne (endliche) Werte.
    pub fn of(values: &[f64]) -> Option<Summary> {
        let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
        if sorted.is_empty() {
            return None;
        }
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len();
        Some(Summary {
            n,
            p50: nearest_rank(&sorted, 50.0),
            p95: nearest_rank(&sorted, 95.0),
            p99: nearest_rank(&sorted, 99.0),
            max: sorted[n - 1],
            mean: sorted.iter().sum::<f64>() / n as f64,
        })
    }

    /// Für den Bericht: `p50=1.23 p95=2.34 max=5.67`.
    pub fn compact(&self, digits: usize) -> String {
        format!("p50={:.d$} p95={:.d$} max={:.d$}", self.p50, self.p95, self.max, d = digits)
    }
}

/// Perzentil auf aufsteigend sortierten Werten, Methode „nächster Rang“ (ein echter Messwert, kein
/// Mittel zweier Werte). `sorted` darf nicht leer sein.
pub fn nearest_rank(sorted: &[f64], percent: f64) -> f64 {
    let rank = ((percent / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// Abstände zwischen aufeinanderfolgenden Zeitpunkten in Millisekunden.
pub fn intervals_ms(stamps: &[std::time::Instant]) -> Vec<f64> {
    stamps.windows(2).map(|w| w[1].duration_since(w[0]).as_secs_f64() * 1000.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perzentile_nach_naechstem_rang() {
        let values: Vec<f64> = (1..=60).rev().map(f64::from).collect();
        let s = Summary::of(&values).unwrap();
        assert_eq!((s.n, s.p50, s.p95, s.p99, s.max), (60, 30.0, 57.0, 60.0, 60.0));
        assert!((s.mean - 30.5).abs() < 1e-9);
    }

    #[test]
    fn ein_wert_und_ungueltige_werte() {
        let s = Summary::of(&[f64::NAN, 4.0, f64::INFINITY]).unwrap();
        assert_eq!((s.n, s.p50, s.p95, s.max), (1, 4.0, 4.0, 4.0));
        assert!(Summary::of(&[]).is_none());
        assert!(Summary::of(&[f64::NAN]).is_none());
    }

    #[test]
    fn kleine_reihen_nehmen_den_naechsten_rang() {
        let sorted = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(nearest_rank(&sorted, 50.0), 2.0);
        assert_eq!(nearest_rank(&sorted, 95.0), 4.0);
        assert_eq!(nearest_rank(&sorted, 0.0), 1.0);
    }

    #[test]
    fn kompakte_ausgabe() {
        let s = Summary::of(&[1.0, 2.0, 3.0]).unwrap();
        assert_eq!(s.compact(2), "p50=2.00 p95=3.00 max=3.00");
    }

    #[test]
    fn abstaende_zwischen_zeitpunkten() {
        let t = std::time::Instant::now();
        let stamps = [t, t + std::time::Duration::from_millis(16), t + std::time::Duration::from_millis(40)];
        let d = intervals_ms(&stamps);
        assert_eq!(d.len(), 2);
        assert!((d[0] - 16.0).abs() < 1e-6 && (d[1] - 24.0).abs() < 1e-6);
    }
}
