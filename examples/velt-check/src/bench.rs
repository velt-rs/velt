//! Feste Szenen ohne Fenster messen: je Grafikschnittstelle (Windows: Vulkan und DirectX 12) auf
//! derselben GPU wie das Fenster, ohne VSync. Jeder Frame wartet auf die GPU – die Zeit umfasst
//! also Build, Layout, Paint, Übergabe und die Arbeit der Grafikkarte.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use velt::prelude::*;
use velt::render::{Renderer, Scene, wgpu};
use velt::text_engine::TextSystem;
use velt::ui::{ScrollPhase, Ui};

use crate::stats::Summary;

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 720;
pub const WARMUP: usize = 10;
pub const SAMPLES: usize = 90;
pub const TILES: usize = 96;
pub const ROWS: usize = 10_000;

/// Feste Testszenen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    /// Unveränderte Oberfläche: nur Paint und GPU.
    Static,
    /// Dieselbe Oberfläche, jeder Frame komplett neu gebaut.
    Rebuild,
    /// Viel umbrechender Text, jeder Frame neu gebaut.
    Text,
    /// Schatten, Verläufe, runde Ecken und Glas (Weichzeichner).
    Effects,
    /// Lange Liste, jeder Frame ein Stück weiter gescrollt (wie mit dem Touchpad).
    Scroll,
}

impl Scenario {
    pub const ALL: [Scenario; 5] =
        [Scenario::Static, Scenario::Rebuild, Scenario::Text, Scenario::Effects, Scenario::Scroll];

    pub fn key(self) -> &'static str {
        match self {
            Scenario::Static => "static",
            Scenario::Rebuild => "rebuild",
            Scenario::Text => "text",
            Scenario::Effects => "effects",
            Scenario::Scroll => "scroll",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Scenario::Static => "Ruhige Oberfläche",
            Scenario::Rebuild => "Neuaufbau je Bild",
            Scenario::Text => "Viel Text",
            Scenario::Effects => "Schatten und Glas",
            Scenario::Scroll => "Liste scrollen",
        }
    }

    fn rebuilds(self) -> bool {
        matches!(self, Scenario::Rebuild | Scenario::Text)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScenarioResult {
    pub scenario: Scenario,
    /// Ganzer Frame inklusive Warten auf die GPU, in ms.
    pub frame: Summary,
    /// Bis zur Übergabe an die GPU (CPU-Seite), Median in ms.
    pub submit_p50: f64,
    pub build_us: u32,
    pub layout_us: u32,
    pub paint_us: u32,
    pub render_us: u32,
    pub elements: u32,
    pub instances: u32,
    pub draw_calls: u32,
}

/// Messung auf einer Grafikschnittstelle.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub backend: String,
    pub adapter: String,
    pub device_type: String,
    pub driver: String,
    /// Dieselbe Schnittstelle wie das Fenster.
    pub window_backend: bool,
    pub device_ms: f64,
    pub renderer_ms: f64,
    pub text_ms: f64,
    pub scenarios: Vec<ScenarioResult>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Results {
    pub runs: Vec<Run>,
    /// Neustarts von Velt Check zum Messen der Startzeit (nach den Szenen).
    pub startup: Vec<crate::relaunch::Variant>,
    /// Neustarts, in denen Velt die Fenstergröße selbst zieht.
    pub resize: Vec<crate::relaunch::ResizeRun>,
    pub duration_ms: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Idle,
    Running,
    Ready(Box<Results>),
    Failed(String),
}

/// Fortschritt für die Anzeige: erledigte und geplante Szenen.
static DONE: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);

/// (erledigt, geplant)
pub fn progress() -> (usize, usize) {
    (DONE.load(Ordering::Relaxed), TOTAL.load(Ordering::Relaxed))
}

/// Messung im Hintergrund starten; das Ergebnis landet in `state`.
pub fn start(state: Signal<State>) {
    if state.with(|s| matches!(s, State::Running)) {
        return;
    }
    DONE.store(0, Ordering::Relaxed);
    TOTAL.store(0, Ordering::Relaxed);
    state.set(State::Running);
    let window = gpu_info();
    let delivery = velt::core::wake::deferred(move |result| state.set(result));
    let worker = std::thread::Builder::new().name("velt-check-messung".into()).spawn(move || {
        let result = match catch_unwind(AssertUnwindSafe(|| run(window.as_ref()))) {
            Ok(Ok(results)) => State::Ready(Box::new(results)),
            Ok(Err(message)) => State::Failed(message),
            Err(payload) => State::Failed(format!("Messung abgebrochen: {}", crate::diag::panic_message(&*payload))),
        };
        delivery.send(result);
    });
    if let Err(error) = worker {
        state.set(State::Failed(format!("Mess-Thread konnte nicht starten: {error}")));
    }
}

/// Ein Adapter je Schnittstelle, die es auf diesem System gibt.
struct Candidate {
    /// Hält die Instanz so lange am Leben wie den Adapter.
    _instance: wgpu::Instance,
    adapter: wgpu::Adapter,
}

const BACKENDS: [wgpu::Backends; 4] =
    [wgpu::Backends::VULKAN, wgpu::Backends::DX12, wgpu::Backends::METAL, wgpu::Backends::GL];

/// Alle Adapter aller Schnittstellen, für den Bericht: `Vulkan · NVIDIA … · DiscreteGpu · Treiber`.
pub fn list_adapters() -> Vec<String> {
    let mut out = Vec::new();
    for backends in BACKENDS {
        let instance = new_instance(backends);
        for adapter in pollster::block_on(instance.enumerate_adapters(backends)) {
            let info = adapter.get_info();
            if info.backend != wgpu::Backend::Noop {
                out.push(describe(&info));
            }
        }
    }
    out
}

fn new_instance(backends: wgpu::Backends) -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..wgpu::InstanceDescriptor::new_without_display_handle() })
}

fn describe(info: &wgpu::AdapterInfo) -> String {
    let driver = format!("{} {}", info.driver, info.driver_info);
    let driver = driver.trim();
    let mut s = format!("{:?} · {} · {:?}", info.backend, info.name, info.device_type);
    if !driver.is_empty() {
        s.push_str(" · ");
        s.push_str(driver);
    }
    s
}

/// Kann Velt auf dem Adapter zeichnen (wie `velt_render::offscreen_gpu` prüft)?
fn usable(adapter: &wgpu::Adapter) -> bool {
    let need = wgpu::DownlevelFlags::VERTEX_STORAGE | wgpu::DownlevelFlags::FRAGMENT_STORAGE;
    adapter.get_info().backend != wgpu::Backend::Noop
        && adapter.get_downlevel_capabilities().flags.contains(need)
        && target_format(adapter).is_some()
}

fn target_format(adapter: &wgpu::Adapter) -> Option<wgpu::TextureFormat> {
    [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm].into_iter().find(|f| {
        adapter.get_texture_format_features(*f).allowed_usages.contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
    })
}

/// Je Schnittstelle der Adapter des Fensters (gleiche PCI-Kennung bzw. gleicher Name), sonst der
/// erste echte. OpenGL nur, wenn es sonst nichts gibt. Die Schnittstelle des Fensters zuerst.
fn candidates(window: Option<&GpuInfo>) -> Vec<Candidate> {
    let same = |info: &wgpu::AdapterInfo| {
        window.is_some_and(|w| {
            (w.vendor_id != 0 && w.vendor_id == info.vendor && w.device_id == info.device) || w.adapter == info.name
        })
    };
    let rank = |t: wgpu::DeviceType| match t {
        wgpu::DeviceType::IntegratedGpu => 0,
        wgpu::DeviceType::DiscreteGpu => 1,
        wgpu::DeviceType::Other => 2,
        wgpu::DeviceType::VirtualGpu => 3,
        wgpu::DeviceType::Cpu => 4,
    };
    let mut out = Vec::new();
    for backends in BACKENDS {
        if backends == wgpu::Backends::GL && !out.is_empty() {
            break;
        }
        let instance = new_instance(backends);
        let mut adapters: Vec<wgpu::Adapter> =
            pollster::block_on(instance.enumerate_adapters(backends)).into_iter().filter(usable).collect();
        adapters.sort_by_key(|a| {
            let info = a.get_info();
            (!same(&info), rank(info.device_type))
        });
        if let Some(adapter) = adapters.into_iter().next() {
            out.push(Candidate { _instance: instance, adapter });
        }
    }
    let window_backend = window.map(|w| w.backend.clone()).unwrap_or_default();
    out.sort_by_key(|c| format!("{:?}", c.adapter.get_info().backend) != window_backend);
    out
}

fn run(window: Option<&GpuInfo>) -> Result<Results, String> {
    let t0 = Instant::now();
    let candidates = candidates(window);
    if candidates.is_empty() {
        return Err("Keine Grafikkarte für die Messung gefunden.".into());
    }
    TOTAL.store(candidates.len() * Scenario::ALL.len() + crate::relaunch::planned(), Ordering::Relaxed);
    let window_backend = window.map(|w| w.backend.clone()).unwrap_or_default();
    let mut runs = Vec::new();
    for candidate in candidates {
        let info = candidate.adapter.get_info();
        let mut run = Run {
            backend: format!("{:?}", info.backend),
            adapter: info.name.clone(),
            device_type: format!("{:?}", info.device_type),
            driver: format!("{} {}", info.driver, info.driver_info).trim().to_owned(),
            window_backend: format!("{:?}", info.backend) == window_backend,
            device_ms: 0.0,
            renderer_ms: 0.0,
            text_ms: 0.0,
            scenarios: Vec::new(),
            error: None,
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| measure_backend(&candidate, &mut run)));
        run.error = match outcome {
            Ok(Ok(())) => None,
            Ok(Err(message)) => Some(message),
            Err(payload) => Some(crate::diag::panic_message(&*payload)),
        };
        DONE.store(runs.len() * Scenario::ALL.len() + Scenario::ALL.len(), Ordering::Relaxed);
        velt::wake_ui();
        runs.push(run);
    }
    // Zum Schluss (die GPUs der Szenen sind schon freigegeben): Startzeit per Neustart.
    let tick = || {
        DONE.fetch_add(1, Ordering::Relaxed);
        velt::wake_ui();
    };
    let startup = crate::relaunch::measure(tick);
    let resize = crate::relaunch::measure_resize(tick);
    Ok(Results { runs, startup, resize, duration_ms: t0.elapsed().as_secs_f64() * 1000.0 })
}

fn measure_backend(candidate: &Candidate, run: &mut Run) -> Result<(), String> {
    let adapter = &candidate.adapter;
    let format = target_format(adapter).ok_or("kein 8-Bit-Renderziel")?;
    let t = Instant::now();
    let desc = wgpu::DeviceDescriptor {
        label: Some("velt-check"),
        required_limits: wgpu::Limits::default().or_worse_values_from(&adapter.limits()),
        ..Default::default()
    };
    let (device, queue) =
        pollster::block_on(adapter.request_device(&desc)).map_err(|e| format!("Device nicht erstellbar: {e}"))?;
    run.device_ms = ms(t);
    let t = Instant::now();
    let mut renderer = Renderer::new(&device, &queue, format);
    run.renderer_ms = ms(t);
    let t = Instant::now();
    let text = TextSystem::new_fast();
    run.text_ms = ms(t);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("velt-check"),
        size: wgpu::Extent3d { width: WIDTH, height: HEIGHT, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target = texture.create_view(&wgpu::TextureViewDescriptor::default());
    set_theme_instant(Theme::zinc(true));
    let mut ui = Ui::new(text);
    ui.set_viewport(Size::new(WIDTH as f32, HEIGHT as f32), 1.0);
    let mut scene = Scene::new();
    for scenario in Scenario::ALL {
        let result = measure(scenario, &device, &mut renderer, &mut ui, &mut scene, &target)?;
        run.scenarios.push(result);
        DONE.fetch_add(1, Ordering::Relaxed);
        velt::wake_ui();
    }
    Ok(())
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

struct Sample {
    frame_ms: f64,
    submit_ms: f64,
    stats: FrameStats,
}

fn measure(
    scenario: Scenario,
    device: &wgpu::Device,
    renderer: &mut Renderer,
    ui: &mut Ui,
    scene: &mut Scene,
    target: &wgpu::TextureView,
) -> Result<ScenarioResult, String> {
    let tick = Signal::new(0usize);
    let mut view = move |_: &mut Cx| workload(scenario, tick.get());
    // Neue Szene: der erste Frame baut sie auf (die Signale dieses Threads sind threadlokal).
    ui.invalidate();
    request_rebuild();
    let mut samples = Vec::with_capacity(SAMPLES);
    if scenario == Scenario::Scroll {
        // Zeiger über die Liste; jeder Frame scrollt wie eine Touchpad-Geste ein Stück weiter.
        ui.pointer_move(Point::new(WIDTH as f32 * 0.5, HEIGHT as f32 * 0.6));
    }
    for frame in 0..(WARMUP + SAMPLES) {
        let start = Instant::now();
        if scenario.rebuilds() {
            tick.set(frame);
        }
        if scenario == Scenario::Scroll {
            let phase = if frame == 0 { ScrollPhase::Started } else { ScrollPhase::Moved };
            ui.scroll(Point::new(0.0, -36.0), true, phase);
        }
        ui.frame(&mut view, scene, &mut renderer.atlas);
        if renderer.atlas.take_overflow() {
            renderer.atlas.clear();
            ui.frame(&mut view, scene, &mut renderer.atlas);
        }
        let t = Instant::now();
        let render = renderer.render(scene, target, WIDTH, HEIGHT);
        ui.report_render(render, t.elapsed().as_micros() as u32);
        let submit_ms = ms(start);
        device
            .poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(Duration::from_secs(5)) })
            .map_err(|error| format!("GPU hat den Frame nicht abgeschlossen: {error}"))?;
        if frame >= WARMUP {
            samples.push(Sample { frame_ms: ms(start), submit_ms, stats: *ui.stats() });
        }
    }
    if scenario == Scenario::Scroll {
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        ui.pointer_leave();
    }
    tick.dispose();
    let summary = |f: &dyn Fn(&Sample) -> f64| Summary::of(&samples.iter().map(f).collect::<Vec<_>>());
    let median_us = |f: &dyn Fn(&FrameStats) -> u32| summary(&|s| f64::from(f(&s.stats))).map_or(0, |s| s.p50 as u32);
    let last = samples.last().map(|s| s.stats).unwrap_or_default();
    Ok(ScenarioResult {
        scenario,
        frame: summary(&|s| s.frame_ms).unwrap_or_default(),
        submit_p50: summary(&|s| s.submit_ms).map_or(0.0, |s| s.p50),
        build_us: median_us(&|s| s.build_us),
        layout_us: median_us(&|s| s.layout_us),
        paint_us: median_us(&|s| s.paint_us),
        render_us: median_us(&|s| s.render_us),
        elements: last.elements,
        instances: last.instances,
        draw_calls: last.draw_calls,
    })
}

/// Die Szene eines Szenarios; `tick` ändert sich bei Szenarien mit Neuaufbau jeden Frame.
pub fn workload(scenario: Scenario, tick: usize) -> Element {
    match scenario {
        Scenario::Static | Scenario::Rebuild => dashboard(tick, 8),
        Scenario::Text => text_wall(tick),
        Scenario::Effects => effects(),
        Scenario::Scroll => long_list(),
    }
}

/// Kacheln mit Symbol und Text plus eine Liste – typische App-Oberfläche. `columns` passt die
/// Kacheln an die Breite an (8 bei 1280 pt).
pub fn dashboard(tick: usize, columns: u16) -> Element {
    let t = theme();
    col()
        .full()
        .p(20.0)
        .gap(12.0)
        .bg(t.background)
        .child(title(format!("Übersicht · Bild {tick:03}")))
        .child(grid(columns).gap(6.0).children((0..TILES).map(|i| {
            row()
                .h(34.0)
                .px(8.0)
                .gap(8.0)
                .items_center()
                .squircle(6.0)
                .bg(t.card)
                .hairline(t.border)
                .child(icon(Icon::Layers).icon_size(14.0).color(t.info))
                .child(text(format!("Element {:02}", (i + tick) % 100)).font_size(13.0).truncate().flex_1())
        })))
        .child(virtual_list(ROWS, 26.0, list_row).flex_1().squircle(8.0).bg(t.muted).clip())
}

const PARAGRAPH: &str = "Größere Übersichten, schöne Grüße und Straßennamen mit Umlauten: Velt setzt Text \
    mit cosmic-text, bricht ihn um und legt jede Glyphe einzeln in den Atlas der Grafikkarte.";

fn text_wall(tick: usize) -> Element {
    let t = theme();
    grid(3).full().p(16.0).gap(12.0).bg(t.background).children((0..36).map(|i| {
        col()
            .gap(4.0)
            .child(text(format!("Absatz {} · {}", i + 1, tick % 1000)).font_size(13.0).semibold())
            .child(text(PARAGRAPH).font_size(12.5).color(t.muted_foreground).line_height(1.4))
    }))
}

fn effects() -> Element {
    let t = theme();
    stack()
        .full()
        .gradient(135.0, t.chart[0].fade(0.35), t.chart[3].fade(0.35))
        .child(grid(8).full().p(24.0).gap(18.0).children((0..40).map(|i| {
            let color = t.chart[i % 5];
            col()
                .h(96.0)
                .p(12.0)
                .gap(8.0)
                .squircle(14.0)
                .gradient(160.0, color.fade(0.9), color.fade(0.55))
                .shadows(t.shadow_lg())
                .ring(1.0, Color::WHITE.fade(0.25))
                .child(div().size(28.0, 28.0).rounded_full().bg(Color::WHITE.fade(0.85)))
                .child(div().h(8.0).w_full().rounded_full().bg(Color::WHITE.fade(0.6)))
        })))
        .child(
            row()
                .absolute()
                .left(160.0)
                .top(200.0)
                .size(960.0, 320.0)
                .squircle(28.0)
                .glass(t.glass)
                .shadows(t.shadow_2xl()),
        )
}

fn long_list() -> Element {
    let t = theme();
    virtual_list(ROWS, 28.0, list_row).full().bg(t.background)
}

pub fn list_row(index: usize) -> Element {
    let t = theme();
    row()
        .h_full()
        .px(12.0)
        .gap(10.0)
        .items_center()
        .border_b(HAIRLINE, t.border)
        .child(text(format!("{:05}", index + 1)).font_size(12.0).mono().tabular().color(t.muted_foreground))
        .child(text(format!("Zeile {}", index + 1)).font_size(13.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn szenarien_haben_eindeutige_schluessel() {
        let mut keys: Vec<_> = Scenario::ALL.iter().map(|s| s.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), Scenario::ALL.len());
    }
}
