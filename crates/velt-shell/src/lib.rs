//! # velt-shell
//!
//! Natives Fenster + Event-Loop (winit) + GPU-Oberfläche (wgpu) + Frame-Pacing.
//! - Flackerfreier Start: Fenster wird erst nach dem ersten fertigen Frame gezeigt.
//! - Schriften laden parallel zum GPU-Start; voller Fallback kommt im Hintergrund.
//! - Kein Event, keine Animation → kein Frame (0 % CPU im Leerlauf).
//! - Headless-Modus für Screenshots & visuelle Tests: `--screenshot out.png`.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::Instant;

#[cfg(target_os = "macos")]
use velt_core::Color;
use velt_core::{Point, Size};
use velt_render::{Renderer, Scene, wgpu};
use velt_text::TextSystem;
use velt_text::cosmic_text::fontdb;
#[cfg(not(target_os = "macos"))]
use velt_ui::WindowMetrics;
use velt_ui::{
    Cursor, Cx, Element, FrameStats, Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, Theme, Ui, WindowAction,
};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as WKey, NamedKey};
use winit::window::{CursorIcon, Window, WindowId};

#[cfg(feature = "a11y")]
mod a11y;
#[cfg(feature = "autostart")]
mod autostart;
pub mod cloud;
#[cfg(feature = "deep-link")]
mod deep_link;
mod desktop;
mod devtools;
mod devtools_exec;
#[cfg(feature = "dialogs")]
mod dialogs;
mod headless;
mod locale;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(feature = "notifications")]
mod notify;
pub mod os;
mod perf;
#[cfg(feature = "secrets")]
pub mod secrets;
#[cfg(feature = "global-shortcut")]
mod shortcut;
#[cfg(feature = "single-instance")]
mod single_instance;
#[doc(hidden)]
pub mod test_support;
#[cfg(feature = "tray")]
mod tray;
#[cfg(feature = "updater")]
pub mod updater;
#[cfg(test)]
mod wake_tests;
#[cfg(feature = "window-state")]
mod window_state;

#[cfg(feature = "updater")]
pub use updater::{
    UpdateStatus, auto_download_enabled, check_for_updates, dismiss_update, install_update, relaunch_app,
    set_auto_download, update_configured, update_current_version, update_status,
};

#[derive(Debug, Clone, Copy)]
enum UserEvent {
    Wake,
    /// Devtools-Anfrage wartet (wird in `about_to_wait` ausgeführt).
    Devtools,
}

static PROXY: OnceLock<Mutex<Option<EventLoopProxy<UserEvent>>>> = OnceLock::new();

/// Weckt den UI-Thread aus beliebigen Threads und lässt die View neu bauen (z. B. nach einem
/// Download in `cloud::spawn_bg`). Wirkt im Fenster (Event-Loop-Proxy) wie headless: Scripts und
/// der Headless-Server holen den Weckruf im nächsten Frame ab. Vor `App::run` ohne Wirkung.
pub fn wake_ui() {
    test_support::note_wake();
    velt_core::wake::wake_main();
}

/// Fenster: Weckrufe für den UI-Thread kommen als `UserEvent::Wake` in der Event-Loop an.
fn send_user_event(event: UserEvent) {
    if let Some(m) = PROXY.get()
        && let Ok(g) = m.lock()
        && let Some(p) = g.as_ref()
    {
        let _ = p.send_event(event);
    }
}

/// Führt eine Arbeit im Hintergrund-Thread aus und weckt anschließend das UI-Fenster auf.
/// Braucht kein Feature (früher nur als `cloud::spawn_bg` erreichbar, dort weiter vorhanden).
pub fn spawn_bg(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        f();
        wake_ui();
    });
}

type View = Box<dyn FnMut(&mut Cx) -> Element>;

/// Eine Velt-App.
///
/// ```ignore
/// App::new(move |_cx| col().p(24.0).child(text("Hallo Velt")))
///     .title("Hallo")
///     .size(900.0, 600.0)
///     .run();
/// ```
pub struct App {
    title: String,
    size: (f32, f32),
    min_size: (f32, f32),
    theme: Option<test_support::StartTheme>,
    locale: Option<String>,
    cli_flags: bool,
    #[cfg(feature = "updater")]
    updater_cfg: Option<updater::UpdaterConfig>,
    /// Desktop-Integration (Tray, Single-Instance, Deep Links …), siehe `desktop.rs`.
    desktop: desktop::Config,
    view: View,
}

impl App {
    pub fn new(view: impl FnMut(&mut Cx) -> Element + 'static) -> Self {
        Self {
            title: "Velt".into(),
            size: (1100.0, 720.0),
            min_size: (480.0, 360.0),
            theme: None,
            locale: None,
            cli_flags: true,
            #[cfg(feature = "updater")]
            updater_cfg: None,
            desktop: desktop::Config::default(),
            view: Box::new(view),
        }
    }

    /// Aktiviert den eingebauten Ed25519 + bsdiff Delta-Updater inkl. Auto-Rollback beim Start
    /// und automatischem Hintergrund-Check kurz nach dem ersten Frame.
    #[cfg(feature = "updater")]
    pub fn updater(
        mut self,
        app_id: impl Into<String>,
        current_version: impl Into<String>,
        manifest_url: impl Into<String>,
        public_key_b64: impl Into<String>,
    ) -> Self {
        self.updater_cfg = Some(updater::UpdaterConfig {
            app_id: app_id.into(),
            current_version: current_version.into(),
            manifest_url: manifest_url.into(),
            public_key: public_key_b64.into(),
            auto_check: true,
            auto_download: false,
        });
        self
    }

    /// Legt fest, ob beim Start automatisch im Hintergrund auf Updates geprüft wird (Standard: `true`).
    #[cfg(feature = "updater")]
    pub fn auto_check_updates(mut self, enabled: bool) -> Self {
        if let Some(cfg) = &mut self.updater_cfg {
            cfg.auto_check = enabled;
        }
        self
    }

    /// Lädt gefundene signierte Delta-Updates automatisch im Hintergrund (Standard: `false`).
    #[cfg(feature = "updater")]
    pub fn auto_download_updates(mut self, enabled: bool) -> Self {
        if let Some(cfg) = &mut self.updater_cfg {
            cfg.auto_download = enabled;
        }
        self
    }

    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = t.into();
        self
    }

    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = (w, h);
        self
    }

    pub fn min_size(mut self, w: f32, h: f32) -> Self {
        self.min_size = (w, h);
        self
    }

    /// Startet mit genau diesem Theme. Sein `dark` legt hell/dunkel fest – das
    /// System-Erscheinungsbild schaltet nicht mehr um. Schaltet die App selbst um (`set_dark`,
    /// `set_theme_mode`), gilt im anderen Modus das Standard-Theme; ein eigenes Theme für beide
    /// Modi gibt [`App::theme_recipe`].
    pub fn theme(mut self, t: Theme) -> Self {
        self.theme = Some(test_support::StartTheme::fixed(t));
        self
    }

    /// Theme für hell **und** dunkel aus einer Funktion: folgt dem System-Erscheinungsbild und
    /// `set_dark`/`set_theme_mode` (wie [`velt_ui::set_theme_recipe`], nur schon vor Frame 1).
    ///
    /// ```ignore
    /// App::new(view).theme_recipe(|dark| Theme::zinc(dark).with_primary("blue")).run();
    /// ```
    pub fn theme_recipe(mut self, f: impl Fn(bool) -> Theme + 'static) -> Self {
        self.theme = Some(test_support::StartTheme::recipe(f));
        self
    }

    /// Velt-Startoptionen auf der Kommandozeile (`--screenshot`, `--script`, `--dump-tree`, `--size`,
    /// `--locale` …) ein- oder ausschalten. Standard: an – wie Qt/GTK ihre eigenen Optionen haben.
    /// Mit `false` gehören alle Argumente allein der App (z. B. wenn sie selbst `--script` kennt).
    pub fn cli_flags(mut self, on: bool) -> Self {
        self.cli_flags = on;
        self
    }

    /// Feste Sprache, z. B. `"de-DE"` oder `"en"`. Ohne Angabe gilt die Systemsprache;
    /// headless lässt sie sich mit `--locale <tag>` festnageln (reproduzierbare Screenshots).
    pub fn locale(mut self, tag: impl Into<String>) -> Self {
        self.locale = Some(tag.into());
        self
    }

    /// Startet die App. Mit `--screenshot <datei.png>` läuft sie headless (ohne Fenster).
    pub fn run(mut self) {
        // `velt::testing`: nur einsammeln – kein Fenster, keine Kommandozeile.
        if test_support::capturing() {
            test_support::store(self);
            return;
        }
        let start = Instant::now();
        let trace = std::env::var_os("VELT_TRACE").is_some();
        let mut t_mark = start;
        let mut t_step = |name: &str| {
            if trace {
                let now = Instant::now();
                eprintln!(
                    "velt trace: {name:<26} {:>7.1} ms   (gesamt {:>6.1} ms)",
                    now.duration_since(t_mark).as_secs_f32() * 1000.0,
                    now.duration_since(start).as_secs_f32() * 1000.0
                );
                t_mark = now;
            }
        };
        // Dieser Thread ist der UI-Thread: Ziel von `wake_ui()` (Fenster und headless).
        velt_core::wake::set_main_thread();
        test_support::apply_start_theme(self.theme.as_ref());
        let headless_opts = if self.cli_flags { headless::Options::from_args() } else { headless::Options::from_env() };
        // Sprache: fest (App::locale / --locale) oder vom System – letzteres fragt das OS
        // (macOS ~15 ms beim ersten Zugriff), darum im Fenster-Modus parallel zum Start.
        let fixed_locale = headless_opts.as_ref().and_then(|o| o.locale.clone()).or(self.locale.take());
        if let Some(opts) = headless_opts {
            desktop::start_headless(&self);
            velt_ui::i18n::set_locale(&fixed_locale.unwrap_or_else(locale::system_locale));
            headless::run(self.view, opts, &self.title, self.size);
            return;
        }
        // Single-Instance (ein zweiter Start endet hier), Fensterzustand, Desktop-Handler.
        desktop::launch(&mut self);
        let locale_probe: Option<JoinHandle<String>> = match fixed_locale {
            Some(tag) => {
                velt_ui::i18n::set_locale(&tag);
                None
            }
            None => Some(std::thread::spawn(locale::system_locale)),
        };
        #[cfg(feature = "updater")]
        {
            if let Some(ucfg) = self.updater_cfg {
                updater::configure(ucfg);
            } else {
                updater::configure_from_bundle_if_needed();
            }
            t_step("updater::configure");
        }
        // Schriften UND GPU-Device/Shader parallel zum AppKit/Fenster-Start initialisieren!
        let fonts: JoinHandle<TextSystem> = std::thread::spawn(move || {
            let t0 = Instant::now();
            let ts = TextSystem::new_fast();
            if trace {
                eprintln!(
                    "velt trace: [bg] TextSystem::new_fast  {:>7.1} ms   (gesamt {:>6.1} ms)",
                    t0.elapsed().as_secs_f32() * 1000.0,
                    start.elapsed().as_secs_f32() * 1000.0
                );
            }
            ts
        });
        let pre_gpu: JoinHandle<Option<PreGpu>> = std::thread::spawn(move || PreGpu::init(trace, start));
        let mut builder = EventLoop::<UserEvent>::with_user_event();
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_default_menu(false);
            // Versteckt gestartet (z. B. beim Anmelden): nicht vor andere Apps drängeln.
            builder.with_activate_ignoring_other_apps(desktop::show_at_start());
        }
        let event_loop = builder.build().unwrap_or_else(|e| {
            fatal(&format!(
                "Kein Bildschirm verfügbar ({e}). Unter Linux: läuft X11/Wayland (DISPLAY bzw. WAYLAND_DISPLAY)? \
                 Ohne Bildschirm rendert `--screenshot out.png` die App trotzdem."
            ))
        });
        t_step("EventLoop::build");
        let proxy = event_loop.create_proxy();
        let slot = PROXY.get_or_init(|| Mutex::new(None));
        if let Ok(mut g) = slot.lock() {
            *g = Some(proxy);
        }
        velt_core::wake::set_notify(Some(Arc::new(|| send_user_event(UserEvent::Wake))));
        devtools::start_windowed(&self.title);
        desktop::event_loop_built();
        // Hot-Patching (`velt dev`) nur in Debug-Builds – ausgelieferte Apps lassen sich so nicht umbiegen.
        if cfg!(debug_assertions)
            && let Ok(patch_file) = std::env::var("VELT_HOT_PATCH")
        {
            let path = std::path::PathBuf::from(patch_file);
            velt_core::hot::enable();
            let _ = velt_core::hot::load_patch_file(&path);
            let _ = std::thread::Builder::new().name("velt-hot-watch".into()).spawn(move || {
                let mut last_mod = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(35));
                    let cur_mod = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                    if cur_mod != last_mod && cur_mod.is_some() {
                        last_mod = cur_mod;
                        if velt_core::hot::load_patch_file(&path) {
                            wake_ui();
                        }
                    }
                }
            });
        }
        event_loop.set_control_flow(ControlFlow::Wait);
        #[cfg(target_os = "macos")]
        let system_dark = macos::system_is_dark();
        #[cfg(not(target_os = "macos"))]
        let system_dark = true;
        t_step("system_is_dark");
        // Ein festes `App::theme` hat den Modus schon festgelegt; Rezepte und das
        // Standard-Theme folgen hier dem System.
        velt_ui::set_system_dark_instant(system_dark);
        let mut runner = Runner {
            title: self.title,
            size: self.size,
            min_size: self.min_size,
            view: self.view,
            start,
            fonts: Some(fonts),
            locale_probe,
            pre_gpu: Some(pre_gpu),
            full_fonts: None,
            window: None,
            gpu: None,
            ui: None,
            scene: Scene::new(),
            modifiers: Modifiers::default(),
            cursor: Cursor::Default,
            focused: true,
            system_dark,
            last_fullscreen: false,
            last_live_resize: false,
            #[cfg(target_os = "macos")]
            last_appearance: None,
            #[cfg(target_os = "macos")]
            menu_installed: false,
            ime_allowed: false,
            #[cfg(feature = "a11y")]
            a11y: None,
            bench: Bench::from_env(),
            trace,
        };
        // Auf macOS: Fenster + Metal-Surface + 1. Frame sofort nach `EventLoop::build` erzeugen,
        // ohne erst 30–45 ms auf `applicationDidFinishLaunching` + Menüleiste zu warten.
        #[cfg(target_os = "macos")]
        {
            let attrs = runner.window_attributes();
            #[allow(deprecated)]
            let window = Arc::new(event_loop.create_window(attrs).expect("Fenster"));
            t_step("create_window (early)");
            runner.attach_window(window, t_mark);
        }
        event_loop.run_app(&mut runner).expect("Event-Loop lief nicht");
        devtools::shutdown();
    }
}

struct PreGpu {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

impl PreGpu {
    fn init(trace: bool, start: Instant) -> Option<PreGpu> {
        let mut mark = Instant::now();
        let mut bg_step = |name: &str| {
            if trace {
                let now = Instant::now();
                eprintln!(
                    "velt trace: {name:<26} {:>7.1} ms   (gesamt {:>6.1} ms)",
                    now.duration_since(mark).as_secs_f32() * 1000.0,
                    now.duration_since(start).as_secs_f32() * 1000.0
                );
                mark = now;
            }
        };
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        bg_step("[bg] wgpu::Instance");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: gpu_power_preference(),
            compatible_surface: None,
            ..Default::default()
        }))
        .ok()?;
        bg_step("[bg] request_adapter");
        let (device, queue) = pollster::block_on(
            adapter.request_device(&wgpu::DeviceDescriptor { label: Some("velt"), ..Default::default() }),
        )
        .ok()?;
        bg_step("[bg] request_device");
        let renderer = Renderer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
        bg_step("[bg] Renderer::new");
        Some(PreGpu { instance, adapter, device, queue, renderer })
    }
}

/// Integrierte GPU bevorzugen: ein UI braucht keine dedizierte Grafikkarte, und auf Macs mit zwei
/// GPUs kostet das Aufwecken der großen spürbar Akku. `VELT_GPU=high` erzwingt die schnelle.
fn gpu_power_preference() -> wgpu::PowerPreference {
    match std::env::var("VELT_GPU").as_deref() {
        Ok("high") => wgpu::PowerPreference::HighPerformance,
        _ => wgpu::PowerPreference::LowPower,
    }
}

/// Start unmöglich: verständliche Meldung statt Panic-Backtrace, Exit-Code 1.
fn fatal(msg: &str) -> ! {
    eprintln!("velt: {msg}");
    std::process::exit(1);
}

fn fatal_gpu(detail: &str) -> ! {
    fatal(&format!(
        "Keine nutzbare Grafikschnittstelle gefunden (Metal/DirectX 12/Vulkan/OpenGL). \
         Grafiktreiber aktualisieren oder die App nicht über Remote-Desktop/VM starten. Details: {detail}"
    ))
}

struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

impl Gpu {
    fn new(window: Arc<Window>, pre: Option<PreGpu>) -> Gpu {
        let (instance, surface, adapter, device, queue, mut renderer) = if let Some(p) = pre {
            let surface = p.instance.create_surface(window.clone()).unwrap_or_else(|e| fatal_gpu(&e.to_string()));
            (p.instance, surface, p.adapter, p.device, p.queue, Some(p.renderer))
        } else {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::PRIMARY,
                ..wgpu::InstanceDescriptor::new_without_display_handle()
            });
            let surface = instance.create_surface(window.clone()).unwrap_or_else(|e| fatal_gpu(&e.to_string()));
            let primary = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: gpu_power_preference(),
                compatible_surface: Some(&surface),
                ..Default::default()
            }));
            // Kein Metal/DX12/Vulkan (alte Treiber, VMs, Remote-Desktop): OpenGL als Rückfall.
            let (instance, surface, adapter) = match primary {
                Ok(a) => (instance, surface, a),
                Err(e) => {
                    let gl = wgpu::Instance::new(wgpu::InstanceDescriptor {
                        backends: wgpu::Backends::SECONDARY,
                        ..wgpu::InstanceDescriptor::new_without_display_handle()
                    });
                    let surface = gl.create_surface(window.clone()).unwrap_or_else(|_| fatal_gpu(&e.to_string()));
                    let adapter = pollster::block_on(gl.request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: gpu_power_preference(),
                        compatible_surface: Some(&surface),
                        ..Default::default()
                    }))
                    .unwrap_or_else(|_| fatal_gpu(&e.to_string()));
                    (gl, surface, adapter)
                }
            };
            let (device, queue) = pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor { label: Some("velt"), ..Default::default() }),
            )
            .unwrap_or_else(|e| fatal_gpu(&e.to_string()));
            (instance, surface, adapter, device, queue, None)
        };
        let _ = &instance;
        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .unwrap_or(caps.formats[0]);
        let mut config =
            surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).expect("Surface-Config");
        config.format = format;
        config.present_mode = if std::env::var_os("VELT_NO_VSYNC").is_some() {
            wgpu::PresentMode::AutoNoVsync
        } else {
            wgpu::PresentMode::AutoVsync
        };
        config.desired_maximum_frame_latency = 2;
        if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
            config.alpha_mode = wgpu::CompositeAlphaMode::Opaque;
        }
        surface.configure(&device, &config);
        let renderer = match renderer.take() {
            Some(r) if r.format() == format => r,
            _ => Renderer::new(&device, &queue, format),
        };
        Gpu { surface, device, queue, config, renderer }
    }

    fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 || (self.config.width == w && self.config.height == h) {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
    }
}

/// `VELT_BENCH=5` misst 5 s lang jeden Frame (nach 0,5 s Aufwärmen) und beendet die App.
/// `VELT_BENCH_REBUILD=1`: jeder Frame baut den kompletten View neu (Worst Case).
/// `VELT_NO_VSYNC=1`: ohne VSync – zeigt die maximal mögliche Bildrate.
/// Headless (`--script`, `--screenshot`): misst jeden Frame nach `VELT_BENCH_WARMUP` (Standard 10)
/// Aufwärm-Frames bis zum Ende des Scripts – deterministisch, ohne Fenster und ohne VSync.
/// Gemessen wird auch die Thread-CPU-Zeit (robust gegen parallele Last); die Zeile `velt-bench: …`
/// am Ende ist maschinenlesbar (`scripts/bench.sh`).
struct Bench {
    secs: f32,
    rebuild: bool,
    gpu: bool,
    /// Headless: Aufwärmen nach Frames statt nach Zeit.
    warmup_frames: Option<u32>,
    seen: u32,
    gpu_us: Vec<u32>,
    cpu_us: Vec<u32>,
    started: Option<Instant>,
    warmup_until: Option<Instant>,
    samples: Vec<FrameStats>,
    stamps: Vec<Instant>,
}

impl Bench {
    fn from_env() -> Option<Bench> {
        let secs = std::env::var("VELT_BENCH").ok()?.parse::<f32>().ok()?;
        Some(Bench {
            secs,
            rebuild: std::env::var_os("VELT_BENCH_REBUILD").is_some(),
            gpu: std::env::var_os("VELT_BENCH_GPU").is_some(),
            warmup_frames: None,
            seen: 0,
            gpu_us: Vec::new(),
            cpu_us: Vec::new(),
            started: None,
            warmup_until: None,
            samples: Vec::new(),
            stamps: Vec::new(),
        })
    }

    /// Headless-Variante: misst nach `VELT_BENCH_WARMUP` Frames (Standard 10) bis zum Scriptende.
    fn headless(mut self) -> Bench {
        let warm = std::env::var("VELT_BENCH_WARMUP").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
        self.warmup_frames = Some(warm);
        self
    }

    /// `cpu_us`: Thread-CPU-Zeit des ganzen Frames (Build bis GPU-Submit, ohne Warten auf VSync/GPU).
    fn record(&mut self, s: FrameStats, gpu_us: u32, cpu_us: u32) {
        let now = Instant::now();
        self.seen += 1;
        match self.warmup_frames {
            Some(n) if self.seen <= n => return,
            Some(_) => {}
            None => {
                let warm = *self.warmup_until.get_or_insert(now + std::time::Duration::from_millis(500));
                if now < warm {
                    return;
                }
            }
        }
        self.started.get_or_insert(now);
        self.samples.push(s);
        self.stamps.push(now);
        self.gpu_us.push(gpu_us);
        self.cpu_us.push(cpu_us);
    }

    fn done(&self) -> bool {
        self.started.is_some_and(|t| t.elapsed().as_secs_f32() >= self.secs)
    }

    fn report(&self) {
        let n = self.samples.len();
        if n < 2 {
            eprintln!("velt bench: zu wenige Frames");
            return;
        }
        let wall = self.stamps[n - 1].duration_since(self.stamps[0]).as_secs_f32();
        let mut cpu: Vec<f32> = self.samples.iter().map(|s| s.cpu_ms).collect();
        cpu.sort_by(|a, b| a.total_cmp(b));
        let pct = |p: f32| cpu[((n - 1) as f32 * p) as usize];
        let avg = |f: fn(&FrameStats) -> f32| self.samples.iter().map(f).sum::<f32>() / n as f32;
        let mut gaps: Vec<f32> =
            self.stamps.windows(2).map(|w| w[1].duration_since(w[0]).as_secs_f32() * 1000.0).collect();
        gaps.sort_by(|a, b| a.total_cmp(b));
        let last = self.samples[n - 1];
        eprintln!("──────── velt bench ────────────────────────────────────────");
        eprintln!(
            "{} Frames in {:.2} s  →  {:.1} fps  (Frame-Abstand p50 {:.2} ms · p99 {:.2} ms){}",
            n,
            wall,
            (n - 1) as f32 / wall,
            gaps[gaps.len() / 2],
            gaps[((gaps.len() - 1) as f32 * 0.99) as usize],
            if self.rebuild { "  [Rebuild jeden Frame]" } else { "" }
        );
        eprintln!(
            "CPU pro Frame: Ø {:.3} ms · p50 {:.3} · p95 {:.3} · p99 {:.3} · max {:.3}   (120-Hz-Budget 8,33 ms)",
            avg(|s| s.cpu_ms),
            pct(0.5),
            pct(0.95),
            pct(0.99),
            cpu[n - 1]
        );
        let med = |f: fn(&FrameStats) -> u32| {
            let mut v: Vec<u32> = self.samples.iter().map(f).collect();
            v.sort_unstable();
            v[v.len() / 2]
        };
        eprintln!(
            "  Median: Build {} µs · Layout {} µs · Paint {} µs · GPU-Submit {} µs",
            med(|s| s.build_us),
            med(|s| s.layout_us),
            med(|s| s.paint_us),
            med(|s| s.render_us)
        );
        if self.gpu {
            let mut g = self.gpu_us.clone();
            g.sort_unstable();
            eprintln!(
                "  GPU-Ausführung: p50 {:.2} ms · p95 {:.2} ms · max {:.2} ms",
                g[g.len() / 2] as f32 / 1000.0,
                g[((g.len() - 1) as f32 * 0.95) as usize] as f32 / 1000.0,
                g[g.len() - 1] as f32 / 1000.0
            );
        }
        eprintln!(
            "  {} Elemente · {} GPU-Instanzen · {} Draw-Calls · {} Passes · Kaltstart {:.0} ms",
            last.elements, last.instances, last.draw_calls, last.passes, last.startup_ms
        );
        let mut thread_cpu = self.cpu_us.clone();
        thread_cpu.sort_unstable();
        let tq = |p: f32| thread_cpu[((thread_cpu.len() - 1) as f32 * p) as usize];
        let clock = if perf::has_thread_clock() { "Thread-CPU" } else { "Wanduhr (keine Thread-Uhr)" };
        eprintln!(
            "  {clock} pro Frame: p50 {:.3} ms · p95 {:.3} · p99 {:.3} · max {:.3}",
            tq(0.5) as f32 / 1000.0,
            tq(0.95) as f32 / 1000.0,
            tq(0.99) as f32 / 1000.0,
            tq(1.0) as f32 / 1000.0
        );
        eprintln!("────────────────────────────────────────────────────────────");
        // Maschinenlesbar (scripts/bench.sh): eine Zeile, key=value.
        let us = |ms: f32| (ms * 1000.0).round() as u32;
        let mem = perf::memory().unwrap_or_default();
        let rebuilt = self.samples.iter().filter(|s| s.rebuilt).count();
        eprintln!(
            "velt-bench: frames={n} cpu_p50_us={} cpu_p95_us={} cpu_max_us={} wall_p50_us={} wall_p95_us={} \
             build_p50_us={} layout_p50_us={} paint_p50_us={} submit_p50_us={} rebuilt={rebuilt} elements={} \
             instances={} draw_calls={} rss_kb={} footprint_kb={}",
            tq(0.5),
            tq(0.95),
            tq(1.0),
            us(pct(0.5)),
            us(pct(0.95)),
            med(|s| s.build_us),
            med(|s| s.layout_us),
            med(|s| s.paint_us),
            med(|s| s.render_us),
            last.elements,
            last.instances,
            last.draw_calls,
            mem.rss_kb,
            mem.footprint_kb
        );
    }
}

struct Runner {
    trace: bool,
    bench: Option<Bench>,
    title: String,
    size: (f32, f32),
    min_size: (f32, f32),
    view: View,
    start: Instant,
    fonts: Option<JoinHandle<TextSystem>>,
    locale_probe: Option<JoinHandle<String>>,
    pre_gpu: Option<JoinHandle<Option<PreGpu>>>,
    full_fonts: Option<Receiver<fontdb::Database>>,
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    ui: Option<Ui>,
    scene: Scene,
    modifiers: Modifiers,
    cursor: Cursor,
    focused: bool,
    system_dark: bool,
    last_fullscreen: bool,
    last_live_resize: bool,
    #[cfg(target_os = "macos")]
    last_appearance: Option<(bool, Color)>,
    #[cfg(target_os = "macos")]
    menu_installed: bool,
    /// IME (Chinesisch/Japanisch/Koreanisch …) ist nur aktiv, solange ein Textfeld Fokus hat.
    ime_allowed: bool,
    #[cfg(feature = "a11y")]
    a11y: Option<a11y::A11y>,
}

impl Runner {
    fn window_attributes(&self) -> winit::window::WindowAttributes {
        let dark = velt_ui::target_theme().dark;
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(self.size.0, self.size.1))
            .with_min_inner_size(LogicalSize::new(self.min_size.0, self.min_size.1))
            .with_theme(Some(if dark { winit::window::Theme::Dark } else { winit::window::Theme::Light }))
            .with_visible(false);
        #[cfg(target_os = "macos")]
        let attrs = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs.with_titlebar_transparent(true).with_fullsize_content_view(true).with_title_hidden(true)
        };
        attrs
    }

    fn attach_window(&mut self, window: Arc<Window>, mut mark: Instant) {
        let trace = self.trace;
        let start = self.start;
        let mut step = |name: &str| {
            if trace {
                let now = Instant::now();
                eprintln!(
                    "velt trace: {name:<26} {:>7.1} ms   (gesamt {:>6.1} ms)",
                    now.duration_since(mark).as_secs_f32() * 1000.0,
                    now.duration_since(start).as_secs_f32() * 1000.0
                );
                mark = now;
            }
        };
        let pre = self.pre_gpu.take().and_then(|h| h.join().ok().flatten());
        step("pre_gpu.join");
        let gpu = Gpu::new(window.clone(), pre);
        step("Gpu::new (surface)");
        let text = self.fonts.take().map(|h| h.join().expect("Schriften")).unwrap_or_else(TextSystem::new_fast);
        step("fonts.join");
        if let Some(tag) = self.locale_probe.take().and_then(|h| h.join().ok()) {
            velt_ui::i18n::set_locale(&tag);
        }
        let needs_full = !text.has_full_fonts();
        self.ui = Some(Ui::new(text));
        self.gpu = Some(gpu);
        self.window = Some(window.clone());
        desktop::window_created(&window);
        #[cfg(target_os = "macos")]
        macos::sync_metal_layer_resize(&window, false);
        self.sync_appearance();
        self.sync_viewport(true);
        step("sync_appearance+viewport");
        if self.trace
            && let Some(ui) = &self.ui
        {
            let m = ui.window_metrics();
            eprintln!(
                "velt macos: ampeln=({:.1},{:.1} {:.1}x{:.1}) corner_radius={:.1} safe_top={:.1} titlebar={:.1} {}Hz dark={} reduce_motion={}",
                m.window_controls.x,
                m.window_controls.y,
                m.window_controls.w,
                m.window_controls.h,
                m.corner_radius,
                m.safe_area.top,
                m.titlebar_height,
                m.refresh_rate_hz,
                m.system_dark,
                m.reduce_motion
            );
        }
        self.render();
        step("erster Frame");
        // Screenreader-Brücke muss vor dem ersten Sichtbarwerden hängen (AccessKit-Vorgabe).
        #[cfg(all(feature = "a11y", target_os = "macos"))]
        {
            self.a11y = a11y::A11y::new(&window);
            step("a11y adapter");
        }
        if desktop::show_at_start() {
            window.set_visible(true);
        }
        step("window.set_visible");
        let ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if let Some(ui) = &mut self.ui {
            ui.set_startup_ms(ms);
        }
        // Startzeit melden: im Debug-Build (abschaltbar mit VELT_QUIET) oder mit VELT_TRACE – nie still im Release.
        if (cfg!(debug_assertions) && std::env::var_os("VELT_QUIET").is_none()) || self.trace {
            match perf::since_process_start_ms() {
                Some(p) => eprintln!("velt: erster Frame nach {ms:.0} ms (seit Prozessstart {p:.0} ms)"),
                None => eprintln!("velt: erster Frame nach {ms:.0} ms"),
            }
        }
        // `VELT_BENCH_STARTUP=1`: Kaltstart maschinenlesbar melden und sofort beenden (scripts/bench.sh).
        if std::env::var_os("VELT_BENCH_STARTUP").is_some() {
            let mem = perf::memory().unwrap_or_default();
            let process_ms = perf::since_process_start_ms().unwrap_or(-1.0);
            eprintln!(
                "velt-startup: run_ms={ms:.1} process_ms={process_ms:.1} rss_kb={} footprint_kb={}",
                mem.rss_kb, mem.footprint_kb
            );
            std::process::exit(0);
        }
        #[cfg(feature = "updater")]
        updater::mark_app_healthy();
        if let Some(gpu) = &mut self.gpu {
            gpu.renderer.spawn_fx_warmup();
        }
        if needs_full {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(TextSystem::load_system_db());
            });
            self.full_fonts = Some(rx);
        }
    }
    fn render(&mut self) {
        let (Some(gpu), Some(ui), Some(window)) = (&mut self.gpu, &mut self.ui, &self.window) else { return };
        let cpu0 = if self.bench.is_some() { perf::thread_cpu_us() } else { 0 };
        #[cfg(feature = "a11y")]
        if a11y::A11y::apply_actions(ui) {
            velt_core::mark_dirty();
        }
        ui.frame(&mut *self.view, &mut self.scene, &mut gpu.renderer.atlas);
        if gpu.renderer.atlas.take_overflow() {
            // Atlas voll: leeren und gleich nochmal (passiert praktisch nie).
            gpu.renderer.atlas.clear();
            ui.frame(&mut *self.view, &mut self.scene, &mut gpu.renderer.atlas);
        }
        let frame = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                let s = window.inner_size();
                gpu.resize(s.width, s.height);
                window.request_redraw();
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let t = Instant::now();
        let stats = gpu.renderer.render(&self.scene, &view, gpu.config.width, gpu.config.height);
        let submit_us = t.elapsed().as_micros() as u32;
        let gpu_us = if self.bench.as_ref().is_some_and(|b| b.gpu) {
            let t = Instant::now();
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            t.elapsed().as_micros() as u32
        } else {
            0
        };
        window.pre_present_notify();
        gpu.queue.present(frame);
        ui.report_render(stats, submit_us);
        if let Some(b) = &mut self.bench {
            b.record(*ui.stats(), gpu_us, perf::thread_cpu_us().saturating_sub(cpu0) as u32);
        }
        #[cfg(feature = "a11y")]
        if let Some(a) = &mut self.a11y {
            a.update(ui, &self.title, window.scale_factor() as f32);
        }
        self.sync_appearance();
    }

    fn sync_viewport(&mut self, remeasure_os: bool) {
        let (Some(ui), Some(window)) = (&mut self.ui, &self.window) else { return };
        let s = window.inner_size();
        let scale = window.scale_factor() as f32;
        ui.set_viewport(Size::new(s.width as f32 / scale, s.height as f32 / scale), scale);
        let is_fs = window.fullscreen().is_some();
        if remeasure_os || is_fs != self.last_fullscreen {
            self.last_fullscreen = is_fs;
            self.sync_metrics();
        }
    }

    fn sync_live_resize(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(window) = &self.window {
            let live = macos::in_live_resize(window);
            if live != self.last_live_resize {
                macos::sync_metal_layer_resize(window, live);
                self.last_live_resize = live;
                if !live {
                    self.sync_metrics();
                }
            }
        }
    }

    fn sync_metrics(&mut self) {
        let (Some(ui), Some(window)) = (&mut self.ui, &self.window) else { return };
        #[cfg(target_os = "macos")]
        let metrics = macos::measure_window(window, self.focused, self.system_dark);
        // Windows/Linux: native Titelleiste über dem Inhalt – nichts reservieren.
        #[cfg(not(target_os = "macos"))]
        let metrics = WindowMetrics {
            fullscreen: window.fullscreen().is_some(),
            focused: self.focused,
            system_dark: self.system_dark,
            refresh_rate_hz: window
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz())
                .filter(|&mhz| mhz > 0)
                .map_or(60, |mhz| mhz.div_ceil(1000)),
            ..WindowMetrics::default()
        };
        ui.set_window_metrics(metrics);
    }

    fn sync_appearance(&mut self) {
        #[cfg(target_os = "macos")]
        {
            let Some(window) = &self.window else { return };
            let th = velt_ui::target_theme();
            let key = (th.dark, th.background);
            if self.last_appearance != Some(key) {
                macos::sync_window_appearance(window, th.dark, th.background);
                self.last_appearance = Some(key);
            }
        }
    }
}

fn map_cursor(c: Cursor) -> CursorIcon {
    match c {
        Cursor::Default => CursorIcon::Default,
        Cursor::Pointer => CursorIcon::Pointer,
        Cursor::Text => CursorIcon::Text,
        Cursor::Grab => CursorIcon::Grab,
        Cursor::Grabbing => CursorIcon::Grabbing,
        Cursor::ResizeHorizontal => CursorIcon::EwResize,
        Cursor::ResizeVertical => CursorIcon::NsResize,
        Cursor::Move => CursorIcon::Move,
        Cursor::NotAllowed => CursorIcon::NotAllowed,
    }
}

fn map_key(ev: &winit::event::KeyEvent, modifiers: Modifiers) -> KeyEvent {
    let key = match &ev.logical_key {
        WKey::Named(n) => match n {
            NamedKey::Enter => Key::Enter,
            NamedKey::Escape => Key::Escape,
            NamedKey::Backspace => Key::Backspace,
            NamedKey::Delete => Key::Delete,
            NamedKey::Tab => Key::Tab,
            NamedKey::ArrowLeft => Key::Left,
            NamedKey::ArrowRight => Key::Right,
            NamedKey::ArrowUp => Key::Up,
            NamedKey::ArrowDown => Key::Down,
            NamedKey::Home => Key::Home,
            NamedKey::End => Key::End,
            NamedKey::PageUp => Key::PageUp,
            NamedKey::PageDown => Key::PageDown,
            NamedKey::Space => Key::Space,
            NamedKey::F1 => Key::F(1),
            NamedKey::F2 => Key::F(2),
            NamedKey::F3 => Key::F(3),
            NamedKey::F4 => Key::F(4),
            NamedKey::F5 => Key::F(5),
            NamedKey::F6 => Key::F(6),
            NamedKey::F7 => Key::F(7),
            NamedKey::F8 => Key::F(8),
            NamedKey::F9 => Key::F(9),
            NamedKey::F10 => Key::F(10),
            NamedKey::F11 => Key::F(11),
            NamedKey::F12 => Key::F(12),
            _ => Key::Other,
        },
        WKey::Character(s) => Key::Char(s.to_string()),
        _ => Key::Other,
    };
    KeyEvent { key, text: ev.text.as_ref().map(|t| t.to_string()), modifiers, repeat: ev.repeat }
}

impl ApplicationHandler<UserEvent> for Runner {
    fn exiting(&mut self, _el: &ActiveEventLoop) {
        desktop::exiting();
    }

    fn user_event(&mut self, _el: &ActiveEventLoop, event: UserEvent) {
        if matches!(event, UserEvent::Devtools) {
            return; // about_to_wait führt den Auftrag aus
        }
        // Weckruf (`wake_ui`, Hintergrund-Ergebnis): übernehmen; gezeichnet wird, wenn sich etwas tat.
        if let (Some(ui), Some(w)) = (&mut self.ui, &self.window) {
            ui.run_pending();
            if ui.needs_frame() {
                w.request_redraw();
            }
        }
    }

    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            #[cfg(target_os = "macos")]
            if !self.menu_installed {
                self.menu_installed = true;
                macos::install_menu_bar(&self.title);
                // Nach AppKit-Start einmal nachmessen (Traffic-Light-Frames finalisieren bei Aktivierung).
                self.sync_metrics();
                if self.trace {
                    eprintln!(
                        "velt trace: {:<26} (gesamt {:>6.1} ms)",
                        "resumed() + menu_bar",
                        self.start.elapsed().as_secs_f32() * 1000.0
                    );
                }
            }
            return;
        }
        let mark = Instant::now();
        if self.trace {
            eprintln!(
                "velt trace: {:<26} {:>7.1} ms   (gesamt {:>6.1} ms)",
                "bis resumed()",
                0.0,
                mark.duration_since(self.start).as_secs_f32() * 1000.0
            );
        }
        let attrs = desktop::window_attributes(self.window_attributes(), el);
        let window = Arc::new(el.create_window(attrs).expect("Fenster"));
        #[cfg(all(feature = "a11y", not(target_os = "macos")))]
        {
            self.a11y = a11y::A11y::new(el, &window);
        }
        self.attach_window(window, mark);
        #[cfg(target_os = "macos")]
        if !self.menu_installed {
            self.menu_installed = true;
            macos::install_menu_bar(&self.title);
            self.sync_metrics();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let scale = self.window.as_ref().map(|w| w.scale_factor()).unwrap_or(1.0);
        #[cfg(feature = "a11y")]
        if let (Some(a), Some(w)) = (&mut self.a11y, &self.window) {
            a.window_event(w, &event);
        }
        desktop::window_event(&event);
        match event {
            WindowEvent::CloseRequested => desktop::close(el),
            WindowEvent::Resized(size) => {
                self.sync_live_resize();
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
                // Kein AppKit-Overhead pro Resize-Pixel: nur Viewport neu setzen & sofort zeichnen.
                self.sync_viewport(false);
                self.render();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.sync_viewport(true);
                if let Some(gpu) = &mut self.gpu {
                    gpu.renderer.atlas.clear();
                }
            }
            WindowEvent::Focused(f) => {
                self.focused = f;
                self.sync_metrics();
            }
            WindowEvent::ThemeChanged(t) => {
                self.system_dark = matches!(t, winit::window::Theme::Dark);
                velt_ui::set_system_dark(self.system_dark);
                self.sync_metrics();
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.render(),
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(scale);
                if let Some(ui) = &mut self.ui {
                    ui.pointer_move(Point::new(p.x, p.y));
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if let Some(ui) = &mut self.ui {
                    ui.pointer_leave();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    winit::event::MouseButton::Left => MouseButton::Left,
                    winit::event::MouseButton::Right => MouseButton::Right,
                    _ => MouseButton::Middle,
                };
                if let Some(ui) = &mut self.ui {
                    match state {
                        ElementState::Pressed => ui.pointer_down(b),
                        ElementState::Released => ui.pointer_up(b),
                    }
                }
            }
            WindowEvent::MouseWheel { delta, phase, .. } => {
                let (d, precise) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (Point::new(x * 48.0, y * 48.0), false),
                    MouseScrollDelta::PixelDelta(p) => {
                        let l = p.to_logical::<f32>(scale);
                        (Point::new(l.x, l.y), true)
                    }
                };
                let ph = match phase {
                    TouchPhase::Started => ScrollPhase::Started,
                    TouchPhase::Moved => ScrollPhase::Moved,
                    TouchPhase::Ended | TouchPhase::Cancelled => ScrollPhase::Ended,
                };
                if let Some(ui) = &mut self.ui {
                    ui.scroll(d, precise, if precise { ph } else { ScrollPhase::None });
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.modifiers =
                    Modifiers { shift: s.shift_key(), ctrl: s.control_key(), alt: s.alt_key(), cmd: s.super_key() };
                if let Some(ui) = &mut self.ui {
                    ui.modifiers_changed(self.modifiers);
                }
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } if event.state == ElementState::Pressed => {
                let ke = map_key(&event, self.modifiers);
                if self.modifiers.primary() && (ke.is_char("q") || ke.is_char("w")) {
                    if ke.is_char("w") {
                        desktop::close(el)
                    } else {
                        el.exit()
                    }
                    return;
                }
                // ⌃⌘F (macOS); Windows/Linux: F11 in `Ui::key`, sofern die App die Taste nicht nutzt.
                #[cfg(target_os = "macos")]
                if self.modifiers.cmd && self.modifiers.ctrl && ke.is_char("f") {
                    if let Some(w) = &self.window {
                        macos::toggle_fullscreen(w);
                    }
                    return;
                }
                if let Some(ui) = &mut self.ui {
                    ui.key(ke);
                }
            }
            WindowEvent::Ime(winit::event::Ime::Commit(s)) => {
                if let Some(ui) = &mut self.ui {
                    ui.ime_commit(&s);
                }
            }
            WindowEvent::Ime(winit::event::Ime::Preedit(s, _)) => {
                if let Some(ui) = &mut self.ui {
                    ui.ime_preedit(&s);
                }
            }
            WindowEvent::Ime(winit::event::Ime::Disabled) => {
                if let Some(ui) = &mut self.ui {
                    ui.ime_preedit("");
                }
            }
            WindowEvent::HoveredFile(path) => {
                os::set_hovered_file(Some(path));
            }
            WindowEvent::HoveredFileCancelled => {
                os::set_hovered_file(None);
            }
            WindowEvent::DroppedFile(path) => {
                os::set_hovered_file(None);
                os::push_dropped_file(path);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        desktop::pump(el);
        if let (Some(rx), Some(ui)) = (&self.full_fonts, &mut self.ui)
            && let Ok(db) = rx.try_recv()
        {
            let t = Instant::now();
            ui.merge_fonts(db);
            self.full_fonts = None;
            if self.trace {
                eprintln!("velt trace: Fallback-Schriften eingemischt in {:.2} ms", t.elapsed().as_secs_f32() * 1000.0);
            }
        }
        if self.last_live_resize {
            self.sync_live_resize();
        }
        let devtools_wake = devtools::pump_windowed(self, el);
        let (Some(ui), Some(window)) = (&mut self.ui, &self.window) else { return };
        // Timer, Weckrufe und Hintergrund-Ergebnisse unabhängig vom Zeichnen: ein verdecktes Fenster
        // bekommt evtl. kein RedrawRequested, der Zustand läuft trotzdem weiter.
        ui.run_pending();
        for a in ui.take_actions() {
            match a {
                WindowAction::Drag => {
                    let _ = window.drag_window();
                }
                WindowAction::ToggleMaximize => window.set_maximized(!window.is_maximized()),
                WindowAction::ToggleFullscreen => {
                    #[cfg(target_os = "macos")]
                    macos::toggle_fullscreen(window);
                    #[cfg(not(target_os = "macos"))]
                    window.set_fullscreen(if window.fullscreen().is_some() {
                        None
                    } else {
                        Some(winit::window::Fullscreen::Borderless(None))
                    });
                }
                WindowAction::Minimize => window.set_minimized(true),
                WindowAction::Close => desktop::close(el),
            }
        }
        // IME nur bei fokussiertem Textfeld; Kandidatenfenster folgt dem Cursor.
        let want_ime = ui.has_focus();
        if want_ime != self.ime_allowed {
            self.ime_allowed = want_ime;
            window.set_ime_allowed(want_ime);
        }
        if want_ime && let Some(r) = ui.ime_cursor_area() {
            window.set_ime_cursor_area(
                winit::dpi::LogicalPosition::new(r.x as f64, r.y as f64),
                winit::dpi::LogicalSize::new(r.w.max(1.0) as f64, r.h.max(1.0) as f64),
            );
        }
        let c = ui.cursor();
        if c != self.cursor {
            self.cursor = c;
            window.set_cursor(map_cursor(c));
        }
        if self.bench.as_ref().is_some_and(|b| b.done()) {
            if let Some(b) = self.bench.take() {
                b.report();
            }
            el.exit();
            return;
        }
        if let Some(b) = &self.bench {
            if b.rebuild {
                velt_core::mark_dirty();
            }
            velt_ui::request_frame();
        }
        let now = Instant::now();
        let wake = [ui.next_wakeup(), devtools_wake].into_iter().flatten().min();
        if ui.needs_frame() || wake.is_some_and(|t| t <= now) {
            window.request_redraw();
            el.set_control_flow(ControlFlow::Wait);
        } else if let Some(t) = wake {
            el.set_control_flow(ControlFlow::WaitUntil(t));
        } else {
            el.set_control_flow(ControlFlow::Wait);
        }
    }
}
