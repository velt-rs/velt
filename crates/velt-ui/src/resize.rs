//! Wie flüssig folgt der Inhalt, wenn jemand die Fenstergröße zieht? Die Shell trägt jede
//! Größenänderung ein: Swapchain anpassen, danach zeichnen und anzeigen.
//!
//! Immer an und billig: ein Ringpuffer der letzten 256 Schritte.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

/// Ein Schritt beim Ändern der Fenstergröße.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResizeSample {
    /// Swapchain an die neue Größe anpassen (`surface.configure`) in µs.
    pub configure_us: u32,
    /// Danach zeichnen und anzeigen (Build, Layout, Paint, Swapchain-Bild, GPU-Befehle, present) in µs.
    pub frame_us: u32,
    /// Davon: auf das nächste Swapchain-Bild warten.
    pub acquire_us: u32,
    /// Davon: `present`.
    pub present_us: u32,
    /// Abstand zur vorigen Größenänderung desselben Fensters in µs (0 beim ersten Schritt).
    pub gap_us: u32,
}

impl ResizeSample {
    /// Der ganze Schritt: anpassen, zeichnen, anzeigen.
    pub fn total_us(&self) -> u32 {
        self.configure_us.saturating_add(self.frame_us)
    }
}

/// Größenänderungen seit dem Start.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResizeStats {
    /// Alle Größenänderungen (auch Maximieren), auch die, die nicht mehr in `samples` stehen.
    pub events: u32,
    /// Die letzten Schritte, ältester zuerst.
    pub samples: Vec<ResizeSample>,
}

/// So viele Schritte merkt sich [`resize_stats`] (die letzten 256).
pub(crate) const MAX_SAMPLES: usize = 256;

struct Store {
    events: u32,
    samples: VecDeque<ResizeSample>,
}

static STORE: Mutex<Store> = Mutex::new(Store { events: 0, samples: VecDeque::new() });

/// Zeiten der letzten Größenänderungen aller Fenster – leer, solange niemand die Größe geändert hat
/// (headless gibt es keine).
///
/// ```ignore
/// let r = resize_stats();
/// let worst = r.samples.iter().map(|s| s.total_us()).max().unwrap_or(0);
/// println!("{} Größenänderungen, langsamste {:.1} ms", r.events, worst as f32 / 1000.0);
/// ```
pub fn resize_stats() -> ResizeStats {
    let s = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    ResizeStats { events: s.events, samples: s.samples.iter().copied().collect() }
}

/// Shell: eine Größenänderung eintragen.
#[doc(hidden)]
pub fn record_resize(sample: ResizeSample) {
    let mut s = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    s.events = s.events.saturating_add(1);
    if s.samples.len() == MAX_SAMPLES {
        s.samples.pop_front();
    }
    s.samples.push_back(sample);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schritte_landen_im_ringpuffer() {
        for i in 0..(MAX_SAMPLES as u32 + 6) {
            record_resize(ResizeSample { configure_us: i, frame_us: 10, ..ResizeSample::default() });
        }
        let r = resize_stats();
        assert!(r.events >= MAX_SAMPLES as u32 + 6);
        assert_eq!(r.samples.len(), MAX_SAMPLES);
        let last = r.samples.last().copied().unwrap_or_default();
        assert_eq!(last.configure_us, MAX_SAMPLES as u32 + 5);
        assert_eq!(last.total_us(), MAX_SAMPLES as u32 + 15);
    }
}
