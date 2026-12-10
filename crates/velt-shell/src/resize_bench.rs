//! `VELT_BENCH_RESIZE=1`: Nach dem ersten Frame zieht die Shell das Hauptfenster selbst in kleinen
//! Schritten kleiner und wieder größer, so als würde jemand an der Ecke ziehen. Sie meldet jeden
//! Schritt auf stderr und beendet sich danach. Gemeldet werden das Anpassen der Swapchain, das
//! Zeichnen, das Anzeigen und der Abstand zum nächsten Schritt. Velt Check vergleicht so die
//! Grafikschnittstellen (Vulkan, DirectX 12) auf dem PC, auf dem es läuft. Ein menschliches Ziehen
//! lässt sich nicht nachstellen, ohne dass jemand die Maus bewegt.

use std::time::{Duration, Instant};
use winit::dpi::PhysicalSize;
use winit::window::Window;

/// Schritte insgesamt: die Hälfte in die eine Richtung, die Hälfte zurück.
const STEPS: u32 = 40;
/// Schrittweite in Punkt (Breite; die Höhe ändert sich um zwei Drittel davon).
const STEP_PT: f64 = 8.0;
/// Kommt eine Größenänderung nicht an (Fenster am Bildschirmrand, Mindestgröße), geht es nach
/// dieser Zeit mit dem nächsten Schritt weiter.
const STEP_TIMEOUT: Duration = Duration::from_millis(400);

pub(crate) struct ResizeBench {
    base: PhysicalSize<u32>,
    /// Physische Pixel je Schritt (Breite, Höhe); negativ = kleiner werden.
    delta: (i64, i64),
    step: u32,
    /// Seit wann auf die Größenänderung des letzten Schritts gewartet wird.
    pending: Option<Instant>,
    /// Einträge in `velt_ui::resize_stats()` vor dem ersten Schritt.
    events_before: u32,
    missed: u32,
    started: Instant,
}

/// Was `about_to_wait` tun soll.
pub(crate) enum Drive {
    /// Spätestens dann wieder nachsehen.
    WaitUntil(Instant),
    /// Alles gemessen und gemeldet: beenden.
    Done,
}

impl ResizeBench {
    /// Nur mit `VELT_BENCH_RESIZE`. `min_size`: Mindestgröße des Fensters in Punkt.
    pub(crate) fn from_env(window: &Window, min_size: (f32, f32)) -> Option<Self> {
        std::env::var_os("VELT_BENCH_RESIZE")?;
        let base = window.inner_size();
        let scale = window.scale_factor();
        let travel = STEP_PT * f64::from(STEPS / 2);
        // Kleiner werden, wenn Platz bis zur Mindestgröße ist – sonst größer.
        let logical_w = f64::from(base.width) / scale;
        let logical_h = f64::from(base.height) / scale;
        let shrink =
            logical_w - travel >= f64::from(min_size.0) && logical_h - travel * 2.0 / 3.0 >= f64::from(min_size.1);
        let sign = if shrink { -1.0 } else { 1.0 };
        let delta = ((sign * STEP_PT * scale).round() as i64, (sign * STEP_PT * scale * 2.0 / 3.0).round() as i64);
        Some(ResizeBench {
            base,
            delta,
            step: 0,
            pending: None,
            events_before: velt_ui::resize_stats().events,
            missed: 0,
            started: Instant::now(),
        })
    }

    fn size_at(&self, step: u32) -> PhysicalSize<u32> {
        let k = i64::from(if step <= STEPS / 2 { step } else { STEPS - step });
        let dim = |base: u32, d: i64| (i64::from(base) + d * k).max(1) as u32;
        PhysicalSize::new(dim(self.base.width, self.delta.0), dim(self.base.height, self.delta.1))
    }

    /// Die Größenänderung ist angekommen und gezeichnet.
    pub(crate) fn resized(&mut self) {
        self.pending = None;
    }

    /// Nächsten Schritt anstoßen (aus `about_to_wait`).
    pub(crate) fn drive(&mut self, window: &Window) -> Drive {
        let now = Instant::now();
        if let Some(since) = self.pending {
            if now < since + STEP_TIMEOUT {
                return Drive::WaitUntil(since + STEP_TIMEOUT);
            }
            self.missed += 1;
            self.pending = None;
        }
        if self.step >= STEPS {
            self.report();
            return Drive::Done;
        }
        self.step += 1;
        let _ = window.request_inner_size(self.size_at(self.step));
        self.pending = Some(now);
        Drive::WaitUntil(now + STEP_TIMEOUT)
    }

    /// Maschinenlesbar auf stderr (Velt Check liest es, Format dort in `relaunch.rs`).
    fn report(&self) {
        let stats = velt_ui::resize_stats();
        let new = stats.events.saturating_sub(self.events_before) as usize;
        let samples = &stats.samples[stats.samples.len().saturating_sub(new)..];
        let backend = velt_ui::gpu_info().map(|g| g.backend).unwrap_or_default();
        eprintln!(
            "velt-resize: steps={} missed={} ms={:.1} backend={}",
            samples.len(),
            self.missed,
            self.started.elapsed().as_secs_f64() * 1000.0,
            backend.replace(' ', "_")
        );
        for s in samples {
            eprintln!(
                "velt-resize-step: configure_us={} frame_us={} acquire_us={} present_us={} gap_us={}",
                s.configure_us, s.frame_us, s.acquire_us, s.present_us, s.gap_us
            );
        }
    }
}
