//! Beobachtungen, die jeden Frame anfallen (Skalierung, Scrollen, Fenstergrößen) – ohne Signale,
//! damit das Mitschreiben keinen Neuaufbau auslöst.

use std::cell::RefCell;
use std::time::{Duration, Instant};
use velt::prelude::Size;

/// Höchstens so viele Frame-Abstände beim Scrollen behalten.
const MAX_SCROLL_SAMPLES: usize = 4000;

#[derive(Clone, Debug, Default)]
pub struct Probes {
    /// Pixel je pt (Windows-Skalierung 150 % = 1.5); 0, bis ein Frame gemalt wurde.
    pub scale: f32,
    /// Weiteste sichtbare Zeile der Testliste (1-basiert).
    pub scroll_max_row: usize,
    /// Frame-Abstände in ms, während sich die Liste bewegte.
    pub scroll_intervals: Vec<f64>,
    last_offset: f32,
    last_moving_paint: Option<Instant>,
    /// Verschiedene Fenstergrößen (pt), die vorkamen.
    pub sizes_seen: usize,
    pub min_size: Option<Size>,
    pub max_size: Option<Size>,
    last_size: Option<Size>,
    pub maximized_seen: bool,
    pub restored_after_max: bool,
    /// Vollbild (F11) kam vor.
    pub fullscreen_seen: bool,
}

thread_local! {
    static PROBES: RefCell<Probes> = RefCell::new(Probes::default());
}

pub fn get() -> Probes {
    PROBES.with(|p| p.borrow().clone())
}

/// Skalierung merken; `true`, wenn sie sich geändert hat.
pub fn note_scale(scale: f32) -> bool {
    PROBES.with(|p| {
        let mut p = p.borrow_mut();
        let changed = (p.scale - scale).abs() > f32::EPSILON;
        p.scale = scale;
        changed
    })
}

/// Stand der Testliste nach einem gemalten Frame.
pub fn note_scroll(offset: f32, viewport: f32, row_height: f32, rows: usize) {
    let now = Instant::now();
    PROBES.with(|p| {
        let mut p = p.borrow_mut();
        let last_row = (((offset + viewport) / row_height).floor() as usize).clamp(1, rows);
        p.scroll_max_row = p.scroll_max_row.max(last_row);
        let moving = (offset - p.last_offset).abs() > 0.01;
        p.last_offset = offset;
        if !moving {
            p.last_moving_paint = None;
            return;
        }
        if let Some(prev) = p.last_moving_paint {
            let gap = now.duration_since(prev);
            if gap < Duration::from_millis(250) && p.scroll_intervals.len() < MAX_SCROLL_SAMPLES {
                p.scroll_intervals.push(gap.as_secs_f64() * 1000.0);
            }
        }
        p.last_moving_paint = Some(now);
    });
}

/// Fenstergröße eines Builds; `maximized` nur, wenn es zählt (Schritt „Fenster“).
pub fn note_window(size: Size, maximized: Option<bool>, fullscreen: bool) {
    PROBES.with(|p| {
        let mut p = p.borrow_mut();
        p.fullscreen_seen |= fullscreen;
        if p.last_size != Some(size) {
            p.last_size = Some(size);
            p.sizes_seen += 1;
            p.min_size = Some(p.min_size.map_or(size, |m| Size::new(m.w.min(size.w), m.h.min(size.h))));
            p.max_size = Some(p.max_size.map_or(size, |m| Size::new(m.w.max(size.w), m.h.max(size.h))));
        }
        match maximized {
            Some(true) => p.maximized_seen = true,
            Some(false) if p.maximized_seen => p.restored_after_max = true,
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollen_zaehlt_nur_bewegte_frames() {
        PROBES.with(|p| *p.borrow_mut() = Probes::default());
        note_scroll(0.0, 240.0, 24.0, 10_000);
        assert_eq!(get().scroll_max_row, 10);
        note_scroll(48.0, 240.0, 24.0, 10_000);
        note_scroll(96.0, 240.0, 24.0, 10_000);
        note_scroll(96.0, 240.0, 24.0, 10_000);
        let p = get();
        assert_eq!(p.scroll_intervals.len(), 1);
        assert_eq!(p.scroll_max_row, 14);
        note_scroll(1e9, 240.0, 24.0, 10_000);
        assert_eq!(get().scroll_max_row, 10_000);
    }

    #[test]
    fn fenstergroessen_und_maximieren() {
        PROBES.with(|p| *p.borrow_mut() = Probes::default());
        note_window(Size::new(900.0, 600.0), Some(false), false);
        note_window(Size::new(900.0, 600.0), Some(false), false);
        note_window(Size::new(1900.0, 1000.0), Some(true), false);
        note_window(Size::new(700.0, 520.0), Some(false), false);
        let p = get();
        assert_eq!(p.sizes_seen, 3);
        assert_eq!(p.min_size, Some(Size::new(700.0, 520.0)));
        assert_eq!(p.max_size, Some(Size::new(1900.0, 1000.0)));
        assert!(p.maximized_seen && p.restored_after_max);
        assert!(!p.fullscreen_seen);
    }
}
