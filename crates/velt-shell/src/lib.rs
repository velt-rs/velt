//! # velt-shell
//!
//! Natives Fenster + Event-Loop (winit) + GPU-Oberfläche (wgpu) + Frame-Pacing.
//! - Flackerfreier Start: Fenster wird erst nach dem ersten fertigen Frame gezeigt.
//! - Schriften, GPU-Device und alle Pipelines entstehen parallel zum AppKit/Fenster-Start; der
//!   erste Frame wird auf der CPU gezeichnet, bevor auf die GPU gewartet wird. Voller
//!   Schrift-Fallback kommt im Hintergrund. Messung und Phasen: `docs/perf.md`.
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

use velt_core::Point;
use velt_render::{Renderer, wgpu};
use velt_text::TextSystem;
use velt_text::cosmic_text::fontdb;
use velt_ui::{
    Cursor, Cx, Element, FrameStats, Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, Theme, WindowAction,
    WindowHandle,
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
mod gpu_sleep;
mod headless;
mod locale;
#[cfg(target_os = "macos")]
mod macos;
mod monitors;
#[cfg(feature = "notifications")]
mod notify;
pub mod os;
mod perf;
mod resize_bench;
#[cfg(feature = "secrets")]
pub mod secrets;
#[cfg(feature = "global-shortcut")]
mod shortcut;
#[cfg(feature = "single-instance")]
mod single_instance;
mod startup;
#[doc(hidden)]
pub mod test_support;
mod titlebar;
#[cfg(feature = "tray")]
mod tray;
#[cfg(feature = "tray")]
mod tray_image;
#[cfg(all(feature = "tray", windows))]
mod tray_win;
#[cfg(feature = "updater")]
pub mod updater;
#[cfg(test)]
mod wake_tests;
mod window_options;
#[cfg(feature = "window-state")]
mod window_state;
mod windows;
mod winsys;

use windows::{FirstFrame, Slot};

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
    /// Die Fallback-Schriften sind geladen (`about_to_wait` mischt sie ein).
    Fonts,
}

static PROXY: OnceLock<Mutex<Option<EventLoopProxy<UserEvent>>>> = OnceLock::new();

/// Weckt den UI-Thread aus beliebigen Threads und lässt die View neu bauen (z. B. nach einem
/// Download in `cloud::spawn_bg`). Wirkt im Fenster (Event-Loop-Proxy) wie headless: Scripts und
/// der Headless-Server holen den Weckruf im nächsten Frame ab. Vor `App::run` ohne Wirkung.
pub fn wake_ui() {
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
    let target = velt_core::wake::target();
    std::thread::spawn(move || {
        let _route = target.map(velt_core::wake::bind);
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
    #[cfg(feature = "updater")]
    updater_overrides: updater::Overrides,
    /// Desktop-Integration (Tray, Single-Instance, Deep Links …), siehe `desktop.rs`.
    desktop: desktop::Config,
    /// Platz, „immer oben“, Symbol & Co. des Hauptfensters (Titel und Größe stehen oben),
    /// siehe `window_options.rs`.
    window: velt_ui::Window,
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
            #[cfg(feature = "updater")]
            updater_overrides: updater::Overrides::default(),
            desktop: desktop::Config::default(),
            window: velt_ui::Window::default(),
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
            auto_update: false,
        });
        self
    }

    /// Legt fest, ob beim Start automatisch im Hintergrund auf Updates geprüft wird (Standard: `true`).
    /// Gilt auch für die von `velt bundle` eingebettete Konfiguration.
    #[cfg(feature = "updater")]
    pub fn auto_check_updates(mut self, enabled: bool) -> Self {
        self.updater_overrides.auto_check = Some(enabled);
        self
    }

    /// Lädt gefundene signierte Delta-Updates automatisch im Hintergrund (Standard: `false`).
    /// Gilt auch für die von `velt bundle` eingebettete Konfiguration.
    #[cfg(feature = "updater")]
    pub fn auto_download_updates(mut self, enabled: bool) -> Self {
        self.updater_overrides.auto_download = Some(enabled);
        self
    }

    /// Updates ohne eigenen Code: prüfen, im Hintergrund laden, beim Beenden installieren
    /// (Windows: Installer nach dem Beenden, macOS: neue Version beim nächsten Start) und mit einer
    /// Systemmitteilung Bescheid geben (Feature `notifications`) – außer die App zeigt den Stand
    /// selbst (`update_status()`). Dasselbe wie `auto = true` unter
    /// `[package.metadata.velt.updates]` (`velt updates init`).
    #[cfg(feature = "updater")]
    pub fn auto_update(mut self) -> Self {
        self.updater_overrides.auto_update = Some(true);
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
        // Laden des Programms, statische Initialisierung und `main` bis hierher.
        let before_run_ms = perf::since_process_start_ms();
        let clock = startup::StartClock::new(start);
        let mut t_mark = start;
        let mut t_step = |name: &'static str| t_mark = clock.phase(name, false, t_mark);
        // Dieser Thread ist der UI-Thread: Ziel von `wake_ui()` (Fenster und headless).
        velt_core::wake::set_main_thread();
        test_support::apply_start_theme(self.theme.as_ref());
        let headless_opts = if self.cli_flags { headless::Options::from_args() } else { headless::Options::from_env() };
        // Sprache: fest (App::locale / --locale) oder vom System – letzteres fragt das OS
        // (macOS ~15 ms beim ersten Zugriff), darum im Fenster-Modus parallel zum Start.
        let fixed_locale = headless_opts.as_ref().and_then(|o| o.locale.clone()).or(self.locale.take());
        if let Some(opts) = headless_opts {
            desktop::start_headless(&self);
            // Ohne Fenster: ein gedachter Bildschirm, damit `os::monitors()` nie leer ist.
            monitors::set_virtual(Some(vec![monitors::virtual_default(opts.scale)]));
            velt_ui::i18n::set_locale(&fixed_locale.unwrap_or_else(locale::system_locale));
            let on_open = self.window.parts().on_open.cloned();
            headless::run(self.view, opts, &self.title, self.size, on_open);
            return;
        }
        if let Some(ms) = before_run_ms {
            clock.record(velt_ui::StartupPhase {
                name: "before App::run",
                background: false,
                ms: ms as f32,
                end_ms: 0.0,
            });
        }
        // Links (`markdown`, `velt_ui::open_link`) im Browser/Mailprogramm öffnen – nur mit
        // Fenster: headless und in Tests öffnet ein Klick nichts.
        velt_ui::set_url_opener(|url| os::open_path(url));
        // Single-Instance (ein zweiter Start endet hier), Fensterzustand, Desktop-Handler.
        desktop::launch(&mut self);
        window_options::launch(&self.window);
        t_step("desktop::launch");
        let locale_probe: Option<JoinHandle<String>> = match fixed_locale {
            Some(tag) => {
                velt_ui::i18n::set_locale(&tag);
                None
            }
            None => Some(std::thread::spawn(locale::system_locale)),
        };
        #[cfg(feature = "updater")]
        {
            updater::configure_app(self.updater_cfg, self.updater_overrides);
            t_step("updater::configure");
        }
        // Schriften UND GPU-Device/Shader parallel zum AppKit/Fenster-Start initialisieren!
        let fonts: JoinHandle<TextSystem> = std::thread::spawn(move || {
            let t0 = Instant::now();
            let mut ts = TextSystem::new_fast();
            let t1 = clock.phase("load fonts", true, t0);
            // Schriften lesen, zerlegen und anschießen, solange der UI-Thread noch auf AppKit/winit wartet.
            ts.warm_up();
            clock.phase("prepare fonts", true, t1);
            ts
        });
        let pre_gpu: JoinHandle<Option<PreGpu>> = std::thread::spawn(move || PreGpu::init(clock));
        // Vor `EventLoop::build` und dem frühen macOS-Fenster: Zoomen (Doppelklick Titelleiste,
        // grüner Knopf) springt sofort auf die Zielgröße statt mit gestrecktem Schnappschuss zu
        // animieren. Muss hier stehen – `resumed` läuft beim frühen Fensterstart nicht mehr.
        #[cfg(target_os = "macos")]
        macos::tame_window_zoom_animation();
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
                "No display available ({e}). On Linux: is X11/Wayland running (DISPLAY or WAYLAND_DISPLAY)? \
                 Without a display, `--screenshot out.png` still renders the app."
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
        // Windows: „Standard-App-Modus“ aus den Einstellungen (Personalisierung → Farben).
        #[cfg(windows)]
        let system_dark = desktop::windows_system_dark();
        #[cfg(not(any(target_os = "macos", windows)))]
        let system_dark = true;
        t_step("system_is_dark");
        // Ein festes `App::theme` hat den Modus schon festgelegt; Rezepte und das
        // Standard-Theme folgen hier dem System.
        velt_ui::set_system_dark_instant(system_dark);
        // Windows/Linux: Tray-Symbol jetzt, nicht erst nach dem ersten Frame – Fenster, Surface und
        // Swapchain brauchen auf schwachen GPUs über eine Sekunde, und eine Tray-App ohne Fenster
        // zeigte so lange gar nichts. macOS erlaubt Status-Items erst nach `finishLaunching`.
        #[cfg(all(feature = "tray", not(target_os = "macos")))]
        tray::start();
        let mut runner = Runner {
            spec: self.window.size(self.size.0, self.size.1),
            title: self.title,
            size: self.size,
            min_size: self.min_size,
            view: Some(self.view),
            clock,
            loop_start: start,
            startup_done: false,
            fonts: Some(fonts),
            locale_probe,
            pre_gpu: Some(pre_gpu),
            full_fonts: None,
            gpu: None,
            gpu_sleep: Default::default(),
            windows: Vec::new(),
            modifiers: Modifiers::default(),
            system_dark,
            #[cfg(target_os = "macos")]
            menu_locale: None,
            #[cfg(all(feature = "a11y", not(target_os = "macos")))]
            main_a11y: None,
            last_focused: WindowHandle::MAIN,
            devtools_window: None,
            resize_bench: None,
            bench: Bench::from_env(),
        };
        // Auf macOS: Fenster + Metal-Surface + 1. Frame sofort nach `EventLoop::build` erzeugen,
        // ohne erst 30–45 ms auf `applicationDidFinishLaunching` + Menüleiste zu warten.
        #[cfg(target_os = "macos")]
        {
            let attrs = runner.window_attributes();
            #[allow(deprecated)]
            let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
            t_step("create_window (early)");
            runner.attach_window(window, t_mark);
        }
        runner.loop_start = Instant::now();
        event_loop.run_app(&mut runner).expect("event loop did not run");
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
    fn init(clock: startup::StartClock) -> Option<PreGpu> {
        let mut mark = Instant::now();
        let groups = backend_order();
        let mut picked = None;
        for (n, backends) in groups.iter().enumerate() {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: *backends,
                ..wgpu::InstanceDescriptor::new_without_display_handle()
            });
            mark = clock.phase(backend_phase(*backends, true), true, mark);
            let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: gpu_power_preference(),
                compatible_surface: None,
                ..Default::default()
            }))
            .ok();
            mark = clock.phase(backend_phase(*backends, false), true, mark);
            // Nur Software-Rendering (WARP, llvmpipe): erst die nächste Schnittstelle fragen.
            let software = adapter.as_ref().is_some_and(|a| a.get_info().device_type == wgpu::DeviceType::Cpu);
            match adapter {
                Some(a) if !software || n + 1 == groups.len() => {
                    picked = Some((instance, a));
                    break;
                }
                Some(a) if picked.is_none() => picked = Some((instance, a)),
                _ => {}
            }
        }
        let (instance, adapter) = picked?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("velt"),
            memory_hints: velt_render::memory_hints(),
            ..Default::default()
        }))
        .ok()?;
        mark = clock.phase("create GPU device", true, mark);
        // „fx“ und Blur kompiliert ein weiterer Thread parallel zu „ui“ (siehe `Renderer::new_warm`).
        let renderer = Renderer::new_warm(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
        clock.phase("compile shaders", true, mark);
        Some(PreGpu { instance, adapter, device, queue, renderer })
    }
}

/// Reihenfolge der Grafikschnittstellen für die im Hintergrund vorbereitete GPU.
///
/// Unter Windows erst Vulkan allein, dann DirectX 12: wgpu nimmt bei beiden ohnehin Vulkan zuerst,
/// aber eine gemeinsame Instanz legt zusätzlich für jede Karte ein DirectX-12-Device zur Probe an
/// (gemessen ~150 ms auf einer AMD-iGPU) und lädt beide Treiber. `WGPU_BACKEND` setzt die Auswahl
/// fest; ohne Vulkan-Treiber geht es mit DirectX 12 weiter, ohne beide mit OpenGL (`Gpu::new`).
/// Bewusster Preis: hat nur die dedizierte Karte einen Vulkan-Treiber (sehr alte Intel-Grafik im
/// Laptop), zeichnet sie statt der integrierten – das läuft, kostet nur etwas Akku. DirectX 12
/// zusätzlich zu fragen, sobald Vulkan eine dedizierte Karte liefert, würde den häufigsten Fall
/// (Desktop-PC mit einer Grafikkarte) wieder ausbremsen.
fn backend_order() -> Vec<wgpu::Backends> {
    if wgpu::Backends::from_env().is_some() {
        return vec![window_backends(wgpu::Backends::PRIMARY)];
    }
    if cfg!(windows) { vec![wgpu::Backends::VULKAN, wgpu::Backends::DX12] } else { vec![wgpu::Backends::PRIMARY] }
}

/// Name einer GPU-Phase samt Schnittstelle (`instance`: Instanz anlegen, sonst GPU wählen).
fn backend_phase(backends: wgpu::Backends, instance: bool) -> &'static str {
    let vulkan = backends == wgpu::Backends::VULKAN;
    let dx12 = backends == wgpu::Backends::DX12;
    match (instance, vulkan, dx12) {
        (true, true, _) => "wgpu instance (Vulkan)",
        (true, _, true) => "wgpu instance (DirectX 12)",
        (true, ..) => "wgpu instance",
        (false, true, _) => "pick GPU (Vulkan)",
        (false, _, true) => "pick GPU (DirectX 12)",
        (false, ..) => "pick GPU",
    }
}

/// Grafikschnittstellen fürs Fenster aus `group` (Metal/DX12/Vulkan bzw. OpenGL als Rückfall).
/// `WGPU_BACKEND=dx12` (oder `vulkan`, `metal`, `gl`, kommagetrennt) schränkt sie ein – zum Eingrenzen
/// von Treiberproblemen, z. B. DirectX 12 statt Vulkan unter Windows.
fn window_backends(group: wgpu::Backends) -> wgpu::Backends {
    wgpu::Backends::from_env().map_or(group, |wanted| wanted & group)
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
    // Aus dem Explorer gestartete GUI-Programme können den Fehler in einem nativen Dialog anzeigen.
    let _ = std::panic::catch_unwind(|| velt_ui::notify_error_hook(msg));
    std::process::exit(1);
}

fn fatal_gpu(detail: &str) -> ! {
    fatal(&format!(
        "No usable graphics API found (Metal/DirectX 12/Vulkan/OpenGL). \
         Update the graphics driver or don't start the app via Remote Desktop/VM. Details: {detail}"
    ))
}

/// GPU aller Fenster: Device, Queue und Renderer (Pipelines, Glyphen-Atlas) gibt es einmal je App.
struct Gpu {
    /// Bleibt für die Oberflächen weiterer Fenster.
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

/// Zeichenfläche (Swapchain) eines Fensters.
struct Surface {
    surface: Option<wgpu::Surface<'static>>,
    config: wgpu::SurfaceConfiguration,
}

impl Gpu {
    /// GPU für das Hauptfenster (meist schon im Hintergrund vorbereitet) samt dessen Oberfläche.
    fn new(window: Arc<Window>, pre: Option<PreGpu>, clock: startup::StartClock) -> (Gpu, Surface) {
        let mut mark = Instant::now();
        // Die vorbereitete GPU wurde ohne Fenster gewählt. Kann sie nicht in dieses Fenster zeichnen
        // (Laptops mit zwei GPUs, Remote-Desktop), wird neu gewählt – passend zur Oberfläche.
        let pre = pre.and_then(|p| {
            let surface = p.instance.create_surface(window.clone()).unwrap_or_else(|e| fatal_gpu(&e.to_string()));
            if p.adapter.is_surface_supported(&surface) {
                Some((p, surface))
            } else {
                eprintln!("velt: {} cannot draw into the window – picking the GPU again", p.adapter.get_info().name);
                None
            }
        });
        mark = clock.phase("create surface", false, mark);
        let (instance, surface, adapter, device, queue, mut renderer) = if let Some((p, surface)) = pre {
            (p.instance, surface, p.adapter, p.device, p.queue, Some(p.renderer))
        } else {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: window_backends(wgpu::Backends::PRIMARY),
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
                        backends: window_backends(wgpu::Backends::SECONDARY),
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
            let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("velt"),
                memory_hints: velt_render::memory_hints(),
                ..Default::default()
            }))
            .unwrap_or_else(|e| fatal_gpu(&e.to_string()));
            mark = clock.phase("pick GPU again (matching the window)", false, mark);
            (instance, surface, adapter, device, queue, None)
        };
        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let Some(&first) = caps.formats.first() else {
            fatal_gpu(&format!("{} offers no pixel format for this window", adapter.get_info().name))
        };
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .unwrap_or(first);
        let config = surface_config(&surface, &adapter, &caps, format, size.width, size.height);
        surface.configure(&device, &config);
        mark = clock.phase("create swapchain", false, mark);
        velt_ui::set_gpu_info(gpu_info(&adapter, format, Some((&caps, config.present_mode))));
        let renderer = match renderer.take() {
            Some(r) if r.format() == format => r,
            _ => {
                let r = Renderer::new_warm(&device, &queue, format);
                clock.phase("recompile shaders (different pixel format)", false, mark);
                r
            }
        };
        (Gpu { instance, adapter, device, queue, renderer }, Surface { surface: Some(surface), config })
    }

    /// Oberfläche für ein weiteres Fenster – im Format des gemeinsamen Renderers (dessen
    /// Pipelines sind für genau ein Format gebaut).
    fn surface_for(&self, window: Arc<Window>) -> Result<Surface, String> {
        let size = window.inner_size();
        let surface = self.instance.create_surface(window).map_err(|e| e.to_string())?;
        let caps = surface.get_capabilities(&self.adapter);
        let format = self.renderer.format();
        if !caps.formats.contains(&format) {
            return Err(format!("the surface cannot display {format:?}"));
        }
        let config = surface_config(&surface, &self.adapter, &caps, format, size.width, size.height);
        surface.configure(&self.device, &config);
        Ok(Surface { surface: Some(surface), config })
    }
}

/// Für [`velt_ui::gpu_info`]: Adapter und Zeichenfläche; `surface` = Fähigkeiten und gewünschter
/// Darstellungsmodus des Fensters (headless `None`).
pub(crate) fn gpu_info(
    adapter: &wgpu::Adapter,
    format: wgpu::TextureFormat,
    surface: Option<(&wgpu::SurfaceCapabilities, wgpu::PresentMode)>,
) -> velt_ui::GpuInfo {
    let info = adapter.get_info();
    let (present_mode, present_modes) = match surface {
        Some((caps, wanted)) => (
            format!("{:?}", resolve_present_mode(wanted, &caps.present_modes)),
            caps.present_modes.iter().map(|m| format!("{m:?}")).collect(),
        ),
        None => ("Offscreen".to_owned(), Vec::new()),
    };
    velt_ui::GpuInfo {
        adapter: info.name,
        backend: format!("{:?}", info.backend),
        device_type: format!("{:?}", info.device_type),
        driver: info.driver,
        driver_info: info.driver_info,
        vendor_id: info.vendor,
        device_id: info.device,
        present_mode,
        present_modes,
        surface_format: format!("{format:?}"),
    }
}

/// Wie wgpu `AutoVsync`/`AutoNoVsync` beim Konfigurieren auflöst (`wgpu-core`, `surface_config.rs`).
fn resolve_present_mode(wanted: wgpu::PresentMode, available: &[wgpu::PresentMode]) -> wgpu::PresentMode {
    use velt_render::wgpu::PresentMode::*;
    let fallbacks: &[wgpu::PresentMode] = match wanted {
        AutoVsync => &[FifoRelaxed, Fifo],
        AutoNoVsync => &[Immediate, Mailbox, Fifo],
        _ => return wanted,
    };
    fallbacks.iter().copied().find(|m| available.contains(m)).unwrap_or(Fifo)
}

fn surface_config(
    surface: &wgpu::Surface<'static>,
    adapter: &wgpu::Adapter,
    caps: &wgpu::SurfaceCapabilities,
    format: wgpu::TextureFormat,
    w: u32,
    h: u32,
) -> wgpu::SurfaceConfiguration {
    let mut config = surface.get_default_config(adapter, w.max(1), h.max(1)).expect("surface config");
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
    config
}

impl Surface {
    fn resize(&mut self, device: &wgpu::Device, w: u32, h: u32) {
        if w == 0 || h == 0 || (self.config.width == w && self.config.height == h) {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        if let Some(s) = &self.surface {
            s.configure(device, &self.config);
        }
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
            eprintln!("velt bench: too few frames");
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
            "{} frames in {:.2} s  →  {:.1} fps  (frame gap p50 {:.2} ms · p99 {:.2} ms){}",
            n,
            wall,
            (n - 1) as f32 / wall,
            gaps[gaps.len() / 2],
            gaps[((gaps.len() - 1) as f32 * 0.99) as usize],
            if self.rebuild { "  [rebuild every frame]" } else { "" }
        );
        eprintln!(
            "CPU per Frame: Ø {:.3} ms · p50 {:.3} · p95 {:.3} · p99 {:.3} · max {:.3}   (120 Hz budget 8.33 ms)",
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
            "  Median: build {} µs · layout {} µs · paint {} µs · GPU submit {} µs",
            med(|s| s.build_us),
            med(|s| s.layout_us),
            med(|s| s.paint_us),
            med(|s| s.render_us)
        );
        if self.gpu {
            let mut g = self.gpu_us.clone();
            g.sort_unstable();
            eprintln!(
                "  GPU execution: p50 {:.2} ms · p95 {:.2} ms · max {:.2} ms",
                g[g.len() / 2] as f32 / 1000.0,
                g[((g.len() - 1) as f32 * 0.95) as usize] as f32 / 1000.0,
                g[g.len() - 1] as f32 / 1000.0
            );
        }
        eprintln!(
            "  {} elements · {} GPU instances · {} draw calls · {} passes · cold start {:.0} ms",
            last.elements, last.instances, last.draw_calls, last.passes, last.startup_ms
        );
        let mut thread_cpu = self.cpu_us.clone();
        thread_cpu.sort_unstable();
        let tq = |p: f32| thread_cpu[((thread_cpu.len() - 1) as f32 * p) as usize];
        let clock = if perf::has_thread_clock() { "Thread CPU" } else { "Wall clock (no thread clock)" };
        eprintln!(
            "  {clock} per frame: p50 {:.3} ms · p95 {:.3} · p99 {:.3} · max {:.3}",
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
    bench: Option<Bench>,
    /// Optionen des Hauptfensters aus `App` (Platz, immer oben, Symbol, `on_open` …).
    spec: velt_ui::Window,
    title: String,
    size: (f32, f32),
    min_size: (f32, f32),
    /// View des Hauptfensters, bis es existiert (danach lebt sie in dessen [`Slot`]).
    view: Option<View>,
    /// Uhr des App-Starts (Phasen für `startup_phases()` und `VELT_TRACE`).
    clock: startup::StartClock,
    /// Ende von `App::run` vor der Ereignisschleife – Beginn der Phase bis `resumed()`.
    loop_start: Instant,
    /// Erster Frame des Hauptfensters ist gezeigt (danach misst `present` keine Startphasen mehr).
    startup_done: bool,
    fonts: Option<JoinHandle<TextSystem>>,
    locale_probe: Option<JoinHandle<String>>,
    pre_gpu: Option<JoinHandle<Option<PreGpu>>>,
    full_fonts: Option<Receiver<fontdb::Database>>,
    gpu: Option<Gpu>,
    /// GPU abgeben, solange alle Fenster versteckt sind (`gpu_sleep`).
    gpu_sleep: gpu_sleep::GpuSleep,
    /// Alle offenen Fenster; das Hauptfenster (sobald es existiert) an Stelle 0.
    windows: Vec<Slot>,
    modifiers: Modifiers,
    system_dark: bool,
    #[cfg(target_os = "macos")]
    menu_locale: Option<u64>,
    /// Screenreader-Brücke des Hauptfensters (Windows/Linux): entsteht in `resumed`, vor dem Fenster-Slot.
    #[cfg(all(feature = "a11y", not(target_os = "macos")))]
    main_a11y: Option<a11y::A11y>,
    /// Zuletzt fokussiertes Fenster – Vorgabe für Devtools-Befehle ohne `window`.
    last_focused: WindowHandle,
    /// Für den laufenden Devtools-Auftrag gewähltes Fenster (`None`: zuletzt fokussiertes).
    devtools_window: Option<WindowHandle>,
    /// `VELT_BENCH_RESIZE`: zieht das Hauptfenster selbst größer und kleiner und misst.
    resize_bench: Option<resize_bench::ResizeBench>,
}

impl Runner {
    fn window_attributes(&self) -> winit::window::WindowAttributes {
        let dark = velt_ui::target_theme().dark;
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(self.size.0, self.size.1))
            .with_min_inner_size(LogicalSize::new(self.min_size.0, self.min_size.1))
            .with_theme(window_theme(dark))
            .with_visible(false);
        #[cfg(target_os = "macos")]
        let attrs = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs.with_titlebar_transparent(true).with_fullsize_content_view(true).with_title_hidden(true)
        };
        window_options::attributes(attrs, &self.spec.parts())
    }

    fn attach_window(&mut self, window: Arc<Window>, mut mark: Instant) {
        let clock = self.clock;
        let mut step = |name: &'static str| mark = clock.phase(name, false, mark);
        let text = self.fonts.take().map(|h| h.join().expect("font thread")).unwrap_or_else(TextSystem::new_fast);
        step("wait for fonts");
        if let Some(tag) = self.locale_probe.take().and_then(|h| h.join().ok()) {
            velt_ui::i18n::set_locale(&tag);
        }
        let needs_full = !text.has_full_fonts();
        let mut view = self.view.take().unwrap_or_else(|| Box::new(|_| velt_ui::div()));
        // Erst der Platz aus dem Code, dann der gemerkte Fensterzustand (der geht vor).
        window_options::created(WindowHandle::MAIN, &window, &self.spec.parts());
        desktop::window_created(&window);
        #[cfg(target_os = "macos")]
        macos::sync_metal_layer_resize(&window);
        // Erst den ersten Frame auf der CPU (Build, Layout, Paint, Glyphen rastern), dann auf die GPU
        // warten: Device und Pipelines entstehen solange weiter im Hintergrund – unter Windows
        // übersetzt FXC/DXC die Shader, unter Linux startet der Vulkan-Treiber.
        let bench_cpu0 = if self.bench.is_some() { perf::thread_cpu_us() } else { 0 };
        let mut atlas = velt_render::GlyphAtlas::new();
        let first = FirstFrame::paint(&window, text, &mut view, &mut atlas, self.system_dark);
        step("first frame (CPU)");
        if clock.trace {
            let m = first.ui().window_metrics();
            eprintln!(
                "velt macos: traffic_lights=({:.1},{:.1} {:.1}x{:.1}) corner_radius={:.1} safe_top={:.1} titlebar={:.1} {}Hz dark={} reduce_motion={}",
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
        let pre = self.pre_gpu.take().and_then(|h| h.join().ok().flatten());
        step("wait for GPU");
        let (mut gpu, surface) = Gpu::new(window.clone(), pre, clock);
        // Der Atlas des ersten Frames gehört ab jetzt dem Renderer (dessen eigener ist noch leer);
        // `render` lädt seine Glyphen mit hoch.
        gpu.renderer.atlas = atlas;
        self.gpu = Some(gpu);
        self.windows.push(Slot::with_first_frame(self.title.clone(), window.clone(), surface, first, view));
        // `present` trägt beim ersten Frame seine Teile selbst ein (Bild holen, zeichnen, zeigen).
        self.present(0, bench_cpu0);
        mark = Instant::now();
        let mut step = |name: &'static str| mark = clock.phase(name, false, mark);
        // Screenreader-Brücke muss vor dem ersten Sichtbarwerden hängen (AccessKit-Vorgabe).
        #[cfg(all(feature = "a11y", target_os = "macos"))]
        {
            self.windows[0].a11y = a11y::A11y::new(&window);
            step("screen reader bridge");
        }
        #[cfg(all(feature = "a11y", not(target_os = "macos")))]
        {
            self.windows[0].a11y = self.main_a11y.take();
        }
        if desktop::show_at_start() {
            window.set_visible(true);
        }
        step("show window");
        window_options::shown(WindowHandle::MAIN, &window, &self.spec.parts());
        self.startup_done = true;
        let ms = clock.elapsed_ms();
        self.windows[0].ui.set_startup_ms(ms);
        // Startzeit melden: im Debug-Build (abschaltbar mit VELT_QUIET) oder mit VELT_TRACE – nie still im Release.
        if (cfg!(debug_assertions) && std::env::var_os("VELT_QUIET").is_none()) || clock.trace {
            match perf::since_process_start_ms() {
                Some(p) => eprintln!("velt: first frame after {ms:.0} ms ({p:.0} ms since process start)"),
                None => eprintln!("velt: first frame after {ms:.0} ms"),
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
            startup::print_phases();
            std::process::exit(0);
        }
        self.resize_bench = resize_bench::ResizeBench::from_env(&window, self.min_size);
        #[cfg(feature = "updater")]
        updater::mark_app_healthy();
        if let Some(gpu) = &mut self.gpu {
            gpu.renderer.spawn_fx_warmup();
        }
        if needs_full {
            self.full_fonts =
                Some(load_in_background(TextSystem::load_system_db, || send_user_event(UserEvent::Fonts)));
        }
    }

    /// Einen Frame des Fensters an Stelle `i` bauen, zeichnen und anzeigen.
    /// Zeichnen und anzeigen; `true`, wenn das Bild auf dem Bildschirm ist.
    fn render(&mut self, i: usize) -> bool {
        if self.skip_frame_while_asleep(i) {
            return false;
        }
        let Some(gpu) = &mut self.gpu else { return false };
        let Some(s) = self.windows.get_mut(i) else { return false };
        // Gemessen wird das Hauptfenster (`VELT_BENCH`).
        let cpu0 = if i == 0 && self.bench.is_some() { perf::thread_cpu_us() } else { 0 };
        #[cfg(feature = "a11y")]
        if s.a11y.as_ref().is_some_and(|a| a.apply_actions(&mut s.ui)) {
            velt_core::mark_dirty();
        }
        let atlas_cleared = windows::paint_frame(&mut s.ui, &mut s.view, &mut s.scene, &mut gpu.renderer.atlas);
        let shown = self.present(i, cpu0);
        if atlas_cleared {
            self.invalidate_others(i);
        }
        shown
    }

    /// Die gezeichnete Szene des Fensters an Stelle `i` auf die GPU bringen und anzeigen.
    /// `cpu0`: Thread-CPU-Zeit zu Beginn des Frames (`VELT_BENCH`).
    fn present(&mut self, i: usize, cpu0: u64) -> bool {
        let Some(gpu) = &mut self.gpu else { return false };
        let Some(s) = self.windows.get_mut(i) else { return false };
        let mut bench = if i == 0 { self.bench.as_mut() } else { None };
        // Erster Frame des Hauptfensters: Teile als Startphasen eintragen (Swapchain, GPU, Anzeige).
        let start_clock = (!self.startup_done && i == 0).then_some(self.clock);
        let t_acquire = Instant::now();
        let Some(surf) = &s.surface.surface else { return false };
        let acquired = surf.get_current_texture();
        s.last_acquire_us = t_acquire.elapsed().as_micros() as u32;
        if let Some(c) = start_clock {
            c.phase("acquire swapchain image", false, t_acquire);
        }
        let frame = match acquired {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => Some(f),
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                let size = s.window.inner_size();
                s.surface.resize(&gpu.device, size.width, size.height);
                s.window.request_redraw();
                None
            }
            // Verdeckt (macOS) oder keine Zeichenfläche frei: nachholen, sobald es sichtbar wird.
            other => {
                s.missed_frame = true;
                // Keine Zeichenfläche frei (kein Verdecken): gleich noch einmal versuchen.
                if matches!(other, wgpu::CurrentSurfaceTexture::Timeout) {
                    s.window.request_redraw();
                }
                None
            }
        };
        if let Some(frame) = frame {
            s.missed_frame = false;
            let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
            let (w, h) = (s.surface.config.width, s.surface.config.height);
            let t = Instant::now();
            let stats = match &mut s.target {
                Some(target) => gpu.renderer.render_to(target, &s.scene, &view, w, h),
                None => gpu.renderer.render(&s.scene, &view, w, h),
            };
            let submit_us = t.elapsed().as_micros() as u32;
            if let Some(c) = start_clock {
                c.phase("first frame (GPU commands)", false, t);
            }
            let gpu_us = if bench.as_ref().is_some_and(|b| b.gpu) {
                let t = Instant::now();
                let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
                t.elapsed().as_micros() as u32
            } else {
                0
            };
            let t_present = Instant::now();
            s.window.pre_present_notify();
            gpu.queue.present(frame);
            s.last_present_us = t_present.elapsed().as_micros() as u32;
            if let Some(c) = start_clock {
                c.phase("first frame (present)", false, t_present);
            }
            s.ui.report_render(stats, submit_us);
            if let Some(b) = &mut bench {
                b.record(*s.ui.stats(), gpu_us, perf::thread_cpu_us().saturating_sub(cpu0) as u32);
            }
            #[cfg(feature = "a11y")]
            if let Some(a) = &mut s.a11y {
                a.update(&mut s.ui, &s.title, s.window.scale_factor() as f32);
            }
            s.sync_appearance();
            return true;
        }
        false
    }
}

/// Arbeit in einem Hintergrund-Thread; ist das Ergebnis im Kanal, ruft der Thread `wake` – sonst
/// läge es dort, während die Ereignisschleife schon schläft (bis zum nächsten Ereignis).
fn load_in_background<T: Send + 'static>(
    load: impl FnOnce() -> T + Send + 'static,
    wake: impl FnOnce() + Send + 'static,
) -> Receiver<T> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if tx.send(load()).is_ok() {
            wake();
        }
    });
    rx
}

/// Ergebnis von [`load_in_background`] abholen, falls es da ist. Ist der Thread ohne Ergebnis weg
/// (Panic), wird der Kanal verworfen – nicht in jedem Durchlauf erneut gefragt.
fn take_loaded<T>(rx: &mut Option<Receiver<T>>) -> Option<T> {
    let got = match rx.as_ref()?.try_recv() {
        Ok(v) => Some(v),
        Err(mpsc::TryRecvError::Empty) => return None,
        Err(mpsc::TryRecvError::Disconnected) => None,
    };
    *rx = None;
    got
}

/// Bis wann die Ereignisschleife schlafen darf (`None`: bis zum nächsten Ereignis).
///
/// `windows`: je Fenster „zeichnet gleich“ (Redraw angefordert) und die Frist seiner Zeichnung
/// (Cursor-Blinken, Tooltip …). Timer und Devtools-Fristen bleiben immer gestellt, auch wenn ein
/// Fenster zeichnen will: Ein verdecktes oder verstecktes Fenster bekommt evtl. nie ein
/// `RedrawRequested` (Wayland, Windows), und Timer dürfen nicht daran hängen. Die Zeichen-Frist
/// eines Fensters, das ohnehin zeichnet, zählt nicht – der Frame stellt sie neu; käme er nie, liefe
/// die Schleife sonst mit einer abgelaufenen Frist im Kreis.
fn plan_wait(
    timer: Option<Instant>,
    devtools: Option<Instant>,
    windows: impl IntoIterator<Item = (bool, Option<Instant>)>,
) -> Option<Instant> {
    let paint = windows.into_iter().filter(|&(redraw, _)| !redraw).filter_map(|(_, t)| t);
    [timer, devtools].into_iter().flatten().chain(paint).min()
}

/// Theme für ein neues Fenster. Windows im Modus `System`: keins vorgeben – dann folgt winit dem
/// System und meldet Wechsel (`ThemeChanged`), sodass App, Titelleiste und Tray-Menü mitgehen.
/// Sonst fest hell oder dunkel wie die App.
pub(crate) fn window_theme(dark: bool) -> Option<winit::window::Theme> {
    if cfg!(windows) && velt_ui::theme_mode() == velt_ui::ThemeMode::System {
        return None;
    }
    Some(if dark { winit::window::Theme::Dark } else { winit::window::Theme::Light })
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
    // macOS: ⌥ verändert das Zeichen (⌥1 = „¡“, ⌥8 = „{“ auf deutscher Tastatur, ⌥E = toter Akzent).
    // Für Kurzbefehle wie ⌥1 zählt – wie bei ⌘ – die Taste selbst; was getippt wird, steht
    // weiter in `text`.
    #[cfg(target_os = "macos")]
    let key = if modifiers.alt && !modifiers.cmd && !modifiers.ctrl && matches!(key, Key::Char(_) | Key::Other) {
        use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
        match ev.key_without_modifiers() {
            WKey::Character(s) => Key::Char(s.to_string()),
            _ => key,
        }
    } else {
        key
    };
    KeyEvent { key, text: ev.text.as_ref().map(|t| t.to_string()), modifiers, repeat: ev.repeat }
}

impl ApplicationHandler<UserEvent> for Runner {
    fn exiting(&mut self, _el: &ActiveEventLoop) {
        desktop::exiting();
        #[cfg(feature = "updater")]
        updater::app_exiting();
    }

    fn user_event(&mut self, _el: &ActiveEventLoop, event: UserEvent) {
        if matches!(event, UserEvent::Devtools | UserEvent::Fonts) {
            return; // about_to_wait führt den Auftrag aus bzw. mischt die Schriften ein
        }
        // Weckruf (`wake_ui`, Hintergrund-Ergebnis): übernehmen; gezeichnet wird, wo sich etwas tat.
        #[cfg(feature = "updater")]
        updater::pump_ui();
        let Some(main) = self.windows.first_mut() else { return };
        main.ui.run_pending();
        for s in &self.windows {
            if s.ui.needs_frame() {
                s.window.request_redraw();
            }
        }
    }

    fn resumed(&mut self, el: &ActiveEventLoop) {
        if !self.windows.is_empty() {
            #[cfg(target_os = "macos")]
            if self.menu_locale.is_none() {
                self.menu_locale = Some(velt_ui::i18n::locale_rev());
                let t = Instant::now();
                macos::install_menu_bar(&desktop::app_name());
                // Nach AppKit-Start einmal nachmessen (Traffic-Light-Frames finalisieren bei Aktivierung).
                let system_dark = self.system_dark;
                self.windows[0].sync_metrics(system_dark);
                self.clock.phase("menu bar (after startup)", false, t);
            }
            return;
        }
        let mut mark = self.clock.phase("event loop until resumed()", false, self.loop_start);
        let attrs = self.window_attributes();
        #[cfg(all(unix, not(target_os = "macos")))]
        let attrs = window_options::initial_position(attrs, &self.spec.parts(), self.size, el);
        let attrs = desktop::window_attributes(attrs, el);
        let window = Arc::new(el.create_window(attrs).expect("create window"));
        mark = self.clock.phase("create window", false, mark);
        #[cfg(all(feature = "a11y", not(target_os = "macos")))]
        {
            self.main_a11y = a11y::A11y::new(el, &window);
            mark = self.clock.phase("screen reader bridge", false, mark);
        }
        self.attach_window(window, mark);
        #[cfg(target_os = "macos")]
        if self.menu_locale.is_none() {
            self.menu_locale = Some(velt_ui::i18n::locale_rev());
            macos::install_menu_bar(&desktop::app_name());
            let system_dark = self.system_dark;
            self.windows[0].sync_metrics(system_dark);
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(i) = self.windows.iter().position(|s| s.window.id() == id) else { return };
        let system_dark = self.system_dark;
        {
            let s = &mut self.windows[i];
            #[cfg(feature = "a11y")]
            if let Some(a) = &mut s.a11y {
                a.window_event(&s.window, &event);
            }
            if i == 0 {
                desktop::window_event(&event);
            } else {
                desktop::extra_window_event(&s.window, s.key.as_deref(), &event);
            }
        }
        let scale = self.windows[i].window.scale_factor();
        match event {
            WindowEvent::CloseRequested => self.request_close(el, i),
            WindowEvent::Resized(size) => {
                let now = Instant::now();
                let s = &mut self.windows[i];
                s.sync_live_resize(system_dark, size.width > 0 && size.height > 0);
                let t = Instant::now();
                if let Some(gpu) = &self.gpu {
                    s.surface.resize(&gpu.device, size.width, size.height);
                }
                let configure_us = t.elapsed().as_micros() as u32;
                let gap_us = s.last_resize.map_or(0, |l| now.duration_since(l).as_micros() as u32);
                // Kein AppKit-Overhead pro Resize-Pixel: nur Viewport neu setzen & sofort zeichnen.
                s.sync_viewport(system_dark, false);
                let t = Instant::now();
                let shown = self.render(i);
                let frame_us = t.elapsed().as_micros() as u32;
                let s = &mut self.windows[i];
                s.resize_presented = shown;
                // Minimieren (0 × 0) ist kein Schritt beim Ziehen.
                if size.width > 0 && size.height > 0 {
                    s.last_resize = Some(now);
                    velt_ui::record_resize(velt_ui::ResizeSample {
                        configure_us,
                        frame_us,
                        acquire_us: s.last_acquire_us,
                        present_us: s.last_present_us,
                        gap_us,
                    });
                    if i == 0
                        && let Some(b) = &mut self.resize_bench
                    {
                        b.resized();
                    }
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.windows[i].sync_viewport(system_dark, true);
                if let Some(gpu) = &mut self.gpu {
                    gpu.renderer.atlas.clear();
                }
                // Der Atlas gehört allen Fenstern.
                self.invalidate_others(i);
            }
            WindowEvent::Focused(f) => {
                let s = &mut self.windows[i];
                s.focused = f;
                if f {
                    self.last_focused = s.handle;
                } else {
                    // Das Ende einer laufenden Trackpad-Geste kommt evtl. nicht mehr an.
                    s.ui.end_scroll_gesture();
                }
                s.sync_metrics(system_dark);
            }
            WindowEvent::ThemeChanged(t) => {
                self.system_dark = matches!(t, winit::window::Theme::Dark);
                velt_ui::set_system_dark(self.system_dark);
                let system_dark = self.system_dark;
                for s in &mut self.windows {
                    s.sync_metrics(system_dark);
                    s.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                // Windows (und Wayland) fordern nach jeder Größenänderung ein Neuzeichnen an; das
                // Bild dieser Größe ist dann schon gezeigt. Ein zweites, gleiches Bild kostete ein
                // weiteres Swapchain-Bild samt Warten auf den Bildschirmtakt – beim Ziehen an der
                // Fensterecke halbierte das die Schritte. macOS zeichnet beim Ziehen eigens (Metal-
                // Ebene mit der Fenster-Transaktion) und bleibt, wie es ist.
                let s = &mut self.windows[i];
                let already = std::mem::take(&mut s.resize_presented);
                if cfg!(not(target_os = "macos")) && already && !s.ui.needs_frame() {
                    return;
                }
                self.render(i);
            }
            // Wieder sichtbar: was verdeckt gezeichnet wurde, kam nie an – jetzt nachholen.
            WindowEvent::Occluded(false) => {
                let s = &self.windows[i];
                if s.missed_frame {
                    s.window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(scale);
                self.windows[i].ui.pointer_move(Point::new(p.x, p.y));
            }
            WindowEvent::CursorLeft { .. } => self.windows[i].ui.pointer_leave(),
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    winit::event::MouseButton::Left => MouseButton::Left,
                    winit::event::MouseButton::Right => MouseButton::Right,
                    _ => MouseButton::Middle,
                };
                let ui = &mut self.windows[i].ui;
                match state {
                    ElementState::Pressed => ui.pointer_down(b),
                    ElementState::Released => ui.pointer_up(b),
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
                self.windows[i].ui.scroll(d, precise, if precise { ph } else { ScrollPhase::None });
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.modifiers =
                    Modifiers { shift: s.shift_key(), ctrl: s.control_key(), alt: s.alt_key(), cmd: s.super_key() };
                self.windows[i].ui.modifiers_changed(self.modifiers);
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } if event.state == ElementState::Pressed => {
                let ke = map_key(&event, self.modifiers);
                if self.modifiers.primary() && (ke.is_char("q") || ke.is_char("w")) {
                    if ke.is_char("w") {
                        // ⌘W bzw. Strg+W schließt das Fenster, in dem getippt wurde.
                        self.request_close(el, i);
                    } else {
                        el.exit()
                    }
                    return;
                }
                // ⌃⌘F (macOS); Windows/Linux: F11 in `Ui::key`, sofern die App die Taste nicht nutzt.
                #[cfg(target_os = "macos")]
                if self.modifiers.cmd && self.modifiers.ctrl && ke.is_char("f") {
                    macos::toggle_fullscreen(&self.windows[i].window);
                    return;
                }
                self.windows[i].ui.key(ke);
            }
            WindowEvent::Ime(winit::event::Ime::Commit(s)) => self.windows[i].ui.ime_commit(&s),
            WindowEvent::Ime(winit::event::Ime::Preedit(s, _)) => self.windows[i].ui.ime_preedit(&s),
            WindowEvent::Ime(winit::event::Ime::Disabled) => self.windows[i].ui.ime_preedit(""),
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
        self.before_wait(el);
        // Beenden aus `about_to_wait` (Devtools `quit`, `os::quit()` aus dem Tray, Ende von
        // `VELT_BENCH`): winit 0.30 ruft `about_to_wait` unter Windows direkt vor dem Warten auf die
        // nächste Nachricht auf und prüft `exit()` erst danach. Ohne `Poll` wartete die Schleife –
        // und der Prozess – auf irgendeine Nachricht: gemessen 78 s bis nie (verstecktes Fenster).
        if el.exiting() {
            el.set_control_flow(ControlFlow::Poll);
        }
    }
}

impl Runner {
    fn before_wait(&mut self, el: &ActiveEventLoop) {
        desktop::pump(el);
        #[cfg(target_os = "macos")]
        if self.menu_locale.is_some_and(|rev| rev != velt_ui::i18n::locale_rev()) {
            macos::install_menu_bar(&desktop::app_name());
            self.menu_locale = Some(velt_ui::i18n::locale_rev());
        }
        self.show_after_wake();
        if let Some(db) = take_loaded(&mut self.full_fonts) {
            let t = Instant::now();
            // In jedes Fenster dieselbe Datenbank in derselben Reihenfolge: gleiche Font-IDs, der
            // geteilte Glyphen-Atlas bleibt gültig.
            let n = self.windows.len();
            let mut db = Some(db);
            for (k, s) in self.windows.iter_mut().enumerate() {
                let d = if k + 1 == n { db.take() } else { db.clone() };
                if let Some(d) = d {
                    s.ui.merge_fonts(d);
                }
            }
            if self.clock.trace {
                eprintln!("velt trace: fallback fonts merged in {:.2} ms", t.elapsed().as_secs_f32() * 1000.0);
            }
        }
        let system_dark = self.system_dark;
        for s in &mut self.windows {
            if s.last_live_resize {
                s.sync_live_resize(system_dark, false);
            }
        }
        let devtools_wake = devtools::pump_windowed(self, el);
        let Some(main) = self.windows.first_mut() else { return };
        // Timer, Weckrufe und Hintergrund-Ergebnisse gelten der App – einmal für alle Fenster. Ein
        // verdecktes Fenster bekommt evtl. kein RedrawRequested, der Zustand läuft trotzdem weiter.
        main.ui.run_pending();
        // `open_window`, `WindowHandle::close` & Co. aus Handlern, Timern und vor dem Start.
        self.handle_window_requests(el);
        let mut close: Vec<usize> = Vec::new();
        for (i, s) in self.windows.iter_mut().enumerate() {
            for a in s.ui.take_actions() {
                match a {
                    WindowAction::Drag => {
                        let _ = s.window.drag_window();
                    }
                    WindowAction::ToggleMaximize => {
                        if s.window.is_resizable() {
                            s.window.set_maximized(!s.window.is_maximized());
                        }
                    }
                    WindowAction::ToggleFullscreen => {
                        #[cfg(target_os = "macos")]
                        macos::toggle_fullscreen(&s.window);
                        #[cfg(not(target_os = "macos"))]
                        s.window.set_fullscreen(if s.window.fullscreen().is_some() {
                            None
                        } else {
                            Some(winit::window::Fullscreen::Borderless(None))
                        });
                    }
                    WindowAction::Minimize => s.window.set_minimized(true),
                    WindowAction::Close => close.push(i),
                }
            }
            s.sync_input();
        }
        close.dedup();
        for i in close.into_iter().rev() {
            self.request_close(el, i);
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
            // Außerhalb jedes Fensters: gilt dem Hauptfenster, das gemessen wird.
            velt_ui::request_frame();
        }
        // Timer, die seit `run_pending` fällig wurden (langer Handler, neues Fenster), gleich
        // ausführen – nicht erst nach dem nächsten Frame oder Ereignis.
        let mut now = Instant::now();
        if velt_ui::next_timer().is_some_and(|t| t <= now)
            && let Some(main) = self.windows.first_mut()
        {
            main.ui.run_pending();
            // `focus()`/`set_title()` aus diesen Timern fordern keinen Frame an – gleich ausführen.
            self.handle_window_requests(el);
            now = Instant::now();
        }
        // Zeichnen, wo es ansteht; Timer- und Devtools-Fristen bleiben trotzdem gestellt.
        let mut redraw = false;
        // Versteckt bei schlafender GPU: weder zeichnen noch dafür aufwachen (Wecken zeichnet neu).
        let asleep = self.gpu_sleep.asleep;
        let gpu_sleep = self.plan_gpu_sleep(now);
        let wake = plan_wait(
            [velt_ui::next_timer(), gpu_sleep].into_iter().flatten().min(),
            devtools_wake,
            self.windows.iter().map(|s| {
                if asleep && s.window.is_visible() == Some(false) {
                    return (false, None);
                }
                let due = s.ui.frame_due(now);
                if due {
                    s.window.request_redraw();
                    redraw = true;
                }
                (due, s.ui.paint_wakeup())
            }),
        );
        // Ein wartender Devtools-Befehl braucht den nächsten Durchlauf (Frame des gewählten Fensters).
        if !redraw
            && devtools_wake.is_some_and(|t| t <= now)
            && let Some(s) = self.windows.get(self.devtools_index())
        {
            s.window.request_redraw();
        }
        // Während einer Größenänderung ausgefallene Bilder im Bildtakt nachholen – nicht erst nach
        // `RESIZE_SETTLE` oder wenn macOS `Occluded(false)` schickt (kommt beim Zoomen nicht immer).
        let mut retry = None;
        for s in &mut self.windows {
            if !(s.last_live_resize && s.missed_frame) {
                s.retry_frame_at = None;
                continue;
            }
            match s.retry_frame_at {
                Some(t) if t > now => retry = Some(retry.map_or(t, |r: Instant| r.min(t))),
                Some(_) => {
                    s.retry_frame_at = None;
                    s.window.request_redraw();
                }
                None => {
                    let t = now + windows::RESIZE_RETRY;
                    s.retry_frame_at = Some(t);
                    retry = Some(retry.map_or(t, |r: Instant| r.min(t)));
                }
            }
        }
        // Nach einer Zoom-Animation die Metal-Ebene wieder auf normales Zeigen stellen.
        let settle = self.windows.iter().filter(|s| s.last_live_resize).filter_map(|s| s.resize_settles_at()).min();
        let settle = match (settle, retry) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let wake = match (wake, settle) {
            (Some(w), Some(t)) => Some(w.min(t)),
            (w, t) => w.or(t),
        };
        el.set_control_flow(wake.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        if let Some(b) = &mut self.resize_bench
            && let Some(main) = self.windows.first()
        {
            match b.drive(&main.window) {
                resize_bench::Drive::WaitUntil(t) => {
                    let t = wake.map_or(t, |w| w.min(t));
                    el.set_control_flow(ControlFlow::WaitUntil(t));
                }
                resize_bench::Drive::Done => std::process::exit(0),
            }
        }
    }
}

#[cfg(test)]
mod gpu_info_tests {
    use super::resolve_present_mode;
    use velt_render::wgpu::PresentMode::*;

    #[test]
    fn present_mode_wird_wie_in_wgpu_aufgeloest() {
        assert_eq!(resolve_present_mode(AutoVsync, &[Fifo, FifoRelaxed, Immediate]), FifoRelaxed);
        assert_eq!(resolve_present_mode(AutoVsync, &[Fifo, Immediate, Mailbox]), Fifo);
        assert_eq!(resolve_present_mode(AutoNoVsync, &[Fifo, Mailbox]), Mailbox);
        assert_eq!(resolve_present_mode(AutoNoVsync, &[Fifo]), Fifo);
        assert_eq!(resolve_present_mode(Mailbox, &[Fifo]), Mailbox);
    }
}
