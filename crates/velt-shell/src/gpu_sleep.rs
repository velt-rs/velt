//! GPU abgeben, solange alle Fenster versteckt sind (Tray-Apps liegen so den größten Teil des Tages).
//!
//! Gemessen unter Windows (Ryzen-iGPU, Vulkan, Tray-App mit verstecktem Fenster): Device, Renderer
//! und Swapchains belegen ~30 MB privaten Speicher (größtenteils im Treiber) plus ~40 MB
//! GPU-Speicher; nur die Swapchains abzugeben bringt ~7 MB GPU-Speicher und 0 MB privat. Deshalb
//! geht nach [`SLEEP_AFTER`] (5 s) alles: Swapchains, Renderer (Pipelines, Atlas, Puffer), Device,
//! Adapter und Instanz. UI, Szenen, Schriften und Zustand der App bleiben.
//!
//! Aufgeweckt wird, bevor ein Fenster wieder sichtbar wird: `os::show_window()` (Tray, Single
//! Instance, Benachrichtigung) wartet dafür bis zum nächsten `before_wait` (siehe
//! `desktop::show`), dort entstehen GPU und erster Frame, dann erst wird das Fenster gezeigt – kein
//! leeres Fenster. Neue Fenster, `WindowHandle::focus` und Devtools-Screenshots wecken ebenso.
//!
//! Nur unter Windows: dort gemessen. macOS und Linux behalten die GPU (offen: dort messen).

use std::time::{Duration, Instant};

use crate::{Gpu, PreGpu, Runner, desktop, startup};

/// So lange müssen alle Fenster versteckt sein: schnelles Ein- und Ausblenden über das Tray
/// weckt nichts auf.
const SLEEP_AFTER: Duration = Duration::from_secs(5);

/// Nach wie vielen Sekunden mit nur versteckten Fenstern die GPU geht (`None`: nie). Nur unter
/// Windows; `VELT_GPU_SLEEP=0` schaltet ab, `VELT_GPU_SLEEP=<s>` setzt die Frist (Tests).
fn sleep_after() -> Option<Duration> {
    static AFTER: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *AFTER.get_or_init(|| if cfg!(windows) { parse_sleep_after(std::env::var("VELT_GPU_SLEEP").ok()) } else { None })
}

fn parse_sleep_after(var: Option<String>) -> Option<Duration> {
    match var.and_then(|v| v.trim().parse::<f32>().ok()) {
        Some(s) if s <= 0.0 || !s.is_finite() => None,
        Some(s) => Some(Duration::from_secs_f32(s)),
        None => Some(SLEEP_AFTER),
    }
}

/// Wann die GPU schlafen darf, solange alle Fenster versteckt bleiben (`None`: gar nicht).
#[derive(Default)]
pub(crate) struct GpuSleep {
    /// Alle Fenster versteckt seit …
    hidden_since: Option<Instant>,
    /// GPU abgegeben; `Runner::gpu` ist `None`, bis [`Runner::wake_gpu`] sie neu anlegt.
    pub(crate) asleep: bool,
}

impl Runner {
    /// Am Ende von `before_wait`: GPU abgeben, wenn alle Fenster lange genug versteckt sind.
    /// Gibt den Zeitpunkt zurück, zu dem die Schleife dafür wieder aufwachen muss.
    pub(crate) fn plan_gpu_sleep(&mut self, now: Instant) -> Option<Instant> {
        let after = sleep_after();
        let all_hidden = after.is_some()
            && self.gpu.is_some()
            && self.startup_done
            && self.bench.is_none()
            && !self.windows.is_empty()
            && self.windows.iter().all(|s| s.window.is_visible() == Some(false));
        if !all_hidden {
            self.gpu_sleep.hidden_since = None;
            return None;
        }
        let since = *self.gpu_sleep.hidden_since.get_or_insert(now);
        let due = since + after.unwrap_or(SLEEP_AFTER);
        if now < due {
            return Some(due);
        }
        self.sleep_gpu();
        None
    }

    fn sleep_gpu(&mut self) {
        let Some(gpu) = self.gpu.take() else { return };
        let t = Instant::now();
        // Erst die Oberflächen (sie halten die Instanz), dann Renderer und Device.
        for (i, s) in self.windows.iter_mut().enumerate() {
            s.surface.surface = None;
            if i > 0 {
                s.target = None;
            }
        }
        drop(gpu);
        self.gpu_sleep.asleep = true;
        self.gpu_sleep.hidden_since = None;
        desktop::set_gpu_asleep(true);
        if self.clock.trace {
            eprintln!("velt trace: GPU abgegeben (alle Fenster versteckt) in {:.1} ms", ms(t));
        }
    }

    /// GPU nach dem Schlaf neu anlegen: Device, Renderer, Oberflächen und Zeichenziele aller Fenster;
    /// jedes Fenster zeichnet danach komplett neu (neuer, leerer Glyphen-Atlas). `false`: es gab
    /// nichts zu wecken (GPU da oder noch nicht gestartet).
    pub(crate) fn wake_gpu(&mut self) -> bool {
        if !self.gpu_sleep.asleep || self.gpu.is_some() || self.windows.is_empty() {
            return false;
        }
        let t = Instant::now();
        // Nicht als Startphasen eintragen (`velt::startup_phases()` beschreibt nur den Start).
        let clock = startup::StartClock { start: t, trace: self.clock.trace, record: false };
        let pre = PreGpu::init(clock);
        let (gpu, surface) = Gpu::new(self.windows[0].window.clone(), pre, clock);
        self.windows[0].surface = surface;
        for s in self.windows.iter_mut().skip(1) {
            match gpu.surface_for(s.window.clone()) {
                Ok(surface) => s.surface = surface,
                Err(e) => eprintln!("velt: window \"{}\" cannot draw after the GPU woke up: {e}", s.title),
            }
            s.target = Some(gpu.renderer.new_target());
        }
        for s in &mut self.windows {
            s.ui.invalidate();
            s.window.request_redraw();
        }
        self.gpu = Some(gpu);
        self.gpu_sleep.asleep = false;
        desktop::set_gpu_asleep(false);
        if self.clock.trace {
            eprintln!("velt trace: GPU wieder angelegt in {:.1} ms", ms(t));
        }
        true
    }

    /// `os::show_window()` während des Schlafs: GPU wecken, ersten Frame zeichnen, dann zeigen.
    pub(crate) fn show_after_wake(&mut self) {
        if !desktop::take_deferred_show() {
            return;
        }
        if self.wake_gpu() {
            self.render(0);
        } else {
            // Nichts zu wecken: nicht noch einmal zurückstellen.
            desktop::set_gpu_asleep(false);
        }
        desktop::show_window();
    }

    /// Schläft die GPU und ist das Fenster versteckt, wird nicht gezeichnet (nichts zu sehen; beim
    /// Wecken zeichnet jedes Fenster neu). Ist es sichtbar, weckt der Frame die GPU.
    pub(crate) fn skip_frame_while_asleep(&mut self, i: usize) -> bool {
        if !self.gpu_sleep.asleep {
            return false;
        }
        let visible = self.windows.get(i).is_some_and(|s| s.window.is_visible() != Some(false));
        !(visible && self.wake_gpu())
    }
}

fn ms(t: Instant) -> f32 {
    t.elapsed().as_secs_f32() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frist_aus_der_umgebung() {
        assert_eq!(parse_sleep_after(None), Some(SLEEP_AFTER));
        assert_eq!(parse_sleep_after(Some("0".into())), None);
        assert_eq!(parse_sleep_after(Some(" 0.5 ".into())), Some(Duration::from_millis(500)));
        assert_eq!(parse_sleep_after(Some("-1".into())), None);
        assert_eq!(parse_sleep_after(Some("inf".into())), None);
        assert_eq!(parse_sleep_after(Some("aus".into())), Some(SLEEP_AFTER), "Unlesbares: Vorgabe");
    }
}
