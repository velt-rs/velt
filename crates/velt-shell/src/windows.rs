//! Mehrere Fenster in der Shell: je Fenster ein [`Slot`] (winit-Fenster, Oberfläche, UI, Szene,
//! View); Device, Queue, Pipelines und Glyphen-Atlas teilen sich alle (siehe `Gpu`).
//!
//! - Das Hauptfenster (`App::new`) steht an Stelle 0. Schließen heißt dort wie bisher: die App
//!   endet – oder versteckt sich mit `App::hide_on_close(true)`. Tray, Dock, Single-Instance und
//!   `os::show_window()` meinen das Hauptfenster.
//! - Weitere Fenster entstehen mit `velt::open_window` und werden beim Schließen abgebaut (ihre
//!   Hook-Signals inklusive). Mit `Window::id` und `App::remember_window_state()` merkt sich die
//!   App die Position je Kennung, bei veränderbarer Größe auch die Größe.
//! - Gezeichnet wird je Fenster nur, was es braucht: Hover, Scrollen, Fokus, Animationen und
//!   Größenänderungen betreffen ein Fenster; eine Signal-Änderung baut jedes Fenster einmal neu.

use std::sync::Arc;
use std::time::{Duration, Instant};

use velt_render::{GlyphAtlas, RenderTarget, Scene};
use velt_text::TextSystem;
use velt_ui::{Cursor, Ui, WindowHandle, WindowMetrics, WindowRequest};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::devtools_exec::{CmdError, WindowInfo, pick_window};
use crate::{Runner, Surface, View, desktop, map_cursor};

/// Ein Fenster der App mit allem, was nur ihm gehört.
pub(crate) struct Slot {
    pub(crate) handle: WindowHandle,
    /// Feste Kennung aus `Window::id` (Fensterzustand, Devtools).
    pub(crate) key: Option<String>,
    pub(crate) title: String,
    pub(crate) window: Arc<Window>,
    pub(crate) surface: Surface,
    /// Zeichenziel im gemeinsamen Renderer; `None` = dessen eigenes (Hauptfenster).
    pub(crate) target: Option<RenderTarget>,
    pub(crate) ui: Ui,
    pub(crate) scene: Scene,
    pub(crate) view: View,
    cursor: Cursor,
    pub(crate) focused: bool,
    last_fullscreen: bool,
    /// Zuletzt gemeldeter Maximiert-Zustand (Änderung → Fenstermaße neu).
    last_maximized: bool,
    pub(crate) last_live_resize: bool,
    /// Letzte Größenänderung (Ziehen an der Kante, Zoom-/Kachel-Folge): solange gilt sie als
    /// laufend für Nachfassen und frische Bilder.
    pub(crate) last_resize_at: Option<std::time::Instant>,
    /// Ein gezeichneter Frame kam nicht auf den Bildschirm (Fenster verdeckt – macOS liefert dann
    /// keine Zeichenfläche). Wird das Fenster wieder sichtbar, zeichnet es neu, sonst bliebe der
    /// alte Inhalt stehen, bis sich zufällig etwas ändert.
    pub(crate) missed_frame: bool,
    /// Diese Größe ist im `Resized`-Zweig schon gezeichnet und gezeigt. Windows schickt danach noch
    /// WM_PAINT (→ `RedrawRequested`); ohne Neues wäre das ein zweites, gleiches Bild, das ein
    /// weiteres Swapchain-Bild kostet und auf den Bildschirmtakt warten kann.
    pub(crate) resize_presented: bool,
    /// Zeitpunkt der letzten Größenänderung (Abstand der Schritte beim Ziehen).
    pub(crate) last_resize: Option<Instant>,
    /// Vom letzten `present`: Warten auf das Swapchain-Bild und das Anzeigen selbst (µs).
    pub(crate) last_acquire_us: u32,
    pub(crate) last_present_us: u32,
    /// Nächster Versuch für ein während einer Größenänderung ausgefallenes Bild.
    pub(crate) retry_frame_at: Option<std::time::Instant>,
    #[cfg(target_os = "macos")]
    last_appearance: Option<(bool, velt_core::Color)>,
    /// IME (Chinesisch/Japanisch/Koreanisch …) ist nur aktiv, solange ein Textfeld Fokus hat.
    ime_allowed: bool,
    #[cfg(feature = "a11y")]
    pub(crate) a11y: Option<crate::a11y::A11y>,
}

/// So lange nach dem letzten `Resized` gilt eine Größenänderung noch als laufend. Die Schritte
/// einer Zoom- oder Kachel-Animation kommen alle 8–16 ms; 40 ms Ruhe (zwei bis drei Schritte)
/// heißt: sie ist vorbei.
const RESIZE_SETTLE: Duration = Duration::from_millis(40);

/// Im Takt eines Bildes nachfassen, wenn macOS während einer Größenänderung keine Zeichenfläche
/// gab (Fenster kurz als verdeckt gemeldet).
pub(crate) const RESIZE_RETRY: Duration = Duration::from_millis(16);

impl Slot {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        handle: WindowHandle,
        key: Option<String>,
        title: String,
        window: Arc<Window>,
        surface: Surface,
        target: Option<RenderTarget>,
        ui: Ui,
        view: View,
    ) -> Slot {
        Slot {
            handle,
            key,
            title,
            window,
            surface,
            target,
            ui,
            scene: Scene::new(),
            view,
            cursor: Cursor::Default,
            focused: true,
            last_fullscreen: false,
            last_maximized: false,
            last_live_resize: false,
            last_resize_at: None,
            missed_frame: false,
            resize_presented: false,
            last_resize: None,
            last_acquire_us: 0,
            last_present_us: 0,
            retry_frame_at: None,
            #[cfg(target_os = "macos")]
            last_appearance: None,
            ime_allowed: false,
            #[cfg(feature = "a11y")]
            a11y: None,
        }
    }

    /// Hauptfenster beim Start: übernimmt UI und Szene des vorab gezeichneten ersten Frames samt
    /// dem Stand von Erscheinungsbild und Vollbild, den [`FirstFrame::paint`] schon gesetzt hat.
    pub(crate) fn with_first_frame(
        title: String,
        window: Arc<Window>,
        surface: Surface,
        first: FirstFrame,
        view: View,
    ) -> Slot {
        let mut slot = Slot::new(WindowHandle::MAIN, None, title, window, surface, None, first.ui, view);
        slot.scene = first.scene;
        slot.last_fullscreen = first.fullscreen;
        slot.last_maximized = first.maximized;
        #[cfg(target_os = "macos")]
        {
            slot.last_appearance = first.appearance;
        }
        slot
    }

    pub(crate) fn sync_viewport(&mut self, system_dark: bool, remeasure_os: bool) {
        let (size, scale) = viewport_of(&self.window);
        self.ui.set_viewport(size, scale);
        let is_fs = self.window.fullscreen().is_some();
        let is_max = self.window.is_maximized();
        if remeasure_os || is_fs != self.last_fullscreen || is_max != self.last_maximized {
            self.last_fullscreen = is_fs;
            self.last_maximized = is_max;
            self.sync_metrics(system_dark);
        }
    }

    /// Größenänderung läuft: Ziehen an Ecke/Kante oder eine animierte Zoom-Folge (`resized`: gerade
    /// kam ein `Resized`). Die Metal-Ebenen sind oben links verankert, damit alte Bilder beschnitten
    /// statt gestreckt werden; jedes `Resized` zeichnet sofort neu und presentiert ohne Transaktion.
    pub(crate) fn sync_live_resize(&mut self, system_dark: bool, resized: bool) {
        #[cfg(target_os = "macos")]
        {
            if resized {
                self.last_resize_at = Some(std::time::Instant::now());
            }
            let recent = self.resize_settles_at().is_some_and(|t| std::time::Instant::now() < t);
            let live = recent || crate::macos::in_live_resize(&self.window);
            if live != self.last_live_resize {
                crate::macos::sync_metal_layer_resize(&self.window);
                self.last_live_resize = live;
                if !live {
                    // Am Ende immer ein frisches Bild zeigen: Während einer Zoom- oder
                    // Kachel-Animation meldet macOS das Fenster teils als verdeckt; ohne Redraw
                    // bliebe der letzte ausgefallene Frame stehen, bis zufällig etwas anderes zeichnet.
                    self.window.request_redraw();
                    self.sync_metrics(system_dark);
                }
            }
        }
        let _ = (system_dark, resized);
    }

    /// Bis wann eine Größenänderung als laufend gilt.
    pub(crate) fn resize_settles_at(&self) -> Option<std::time::Instant> {
        self.last_resize_at.map(|t| t + RESIZE_SETTLE)
    }

    pub(crate) fn sync_metrics(&mut self, system_dark: bool) {
        self.ui.set_window_metrics(metrics_of(&self.window, self.focused, system_dark));
    }

    pub(crate) fn sync_appearance(&mut self) {
        #[cfg(target_os = "macos")]
        sync_appearance_of(&self.window, &mut self.last_appearance);
    }

    /// IME nur bei fokussiertem Textfeld (Kandidatenfenster folgt dem Cursor); Mauszeiger.
    pub(crate) fn sync_input(&mut self) {
        let want_ime = self.ui.has_focus();
        if want_ime != self.ime_allowed {
            self.ime_allowed = want_ime;
            self.window.set_ime_allowed(want_ime);
        }
        if want_ime && let Some(r) = self.ui.ime_cursor_area() {
            self.window.set_ime_cursor_area(
                winit::dpi::LogicalPosition::new(r.x as f64, r.y as f64),
                LogicalSize::new(r.w.max(1.0) as f64, r.h.max(1.0) as f64),
            );
        }
        let c = self.ui.cursor();
        if c != self.cursor {
            self.cursor = c;
            self.window.set_cursor(map_cursor(c));
        }
    }

    pub(crate) fn info(&self, selected: bool) -> WindowInfo {
        let v = self.ui.viewport();
        WindowInfo {
            handle: self.handle.index(),
            id: self.key.clone(),
            title: self.title.clone(),
            focused: self.focused,
            visible: self.window.is_visible().unwrap_or(true),
            selected,
            size: (v.w, v.h),
            always_on_top: self.handle.is_always_on_top(),
        }
    }
}

/// Logische Größe und Skalierung des Fensters für [`Ui::set_viewport`].
fn viewport_of(window: &Window) -> (velt_core::Size, f32) {
    let s = window.inner_size();
    let scale = window.scale_factor() as f32;
    (velt_core::Size::new(s.width as f32 / scale, s.height as f32 / scale), scale)
}

/// Fenstermaße für [`Ui::set_window_metrics`]: macOS misst Ampeln, Titelleiste und Eckenradius.
fn metrics_of(window: &Window, focused: bool, system_dark: bool) -> WindowMetrics {
    #[cfg(target_os = "macos")]
    let metrics = crate::macos::measure_window(window, focused, system_dark);
    // Windows/Linux: native Titelleiste über dem Inhalt – nichts reservieren.
    #[cfg(not(target_os = "macos"))]
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut metrics = WindowMetrics {
        fullscreen: window.fullscreen().is_some(),
        maximized: window.fullscreen().is_none() && window.is_maximized(),
        focused,
        system_dark,
        refresh_rate_hz: window
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .filter(|&mhz| mhz > 0)
            .map_or(60, |mhz| mhz.div_ceil(1000)),
        ..WindowMetrics::default()
    };
    #[cfg(windows)]
    {
        metrics.reduce_motion = crate::winsys::reduce_motion();
        if let Some(accent) = crate::winsys::accent() {
            metrics.system_accent = accent;
        }
    }
    metrics
}

/// macOS: Erscheinungsbild (hell/dunkel) und Hintergrund des Fensters ans Ziel-Theme angleichen,
/// wenn es sich seit `last` geändert hat.
#[cfg(target_os = "macos")]
fn sync_appearance_of(window: &Window, last: &mut Option<(bool, velt_core::Color)>) {
    let th = velt_ui::target_theme();
    let key = (th.dark, th.background);
    if *last != Some(key) {
        crate::macos::sync_window_appearance(window, th.dark, th.background);
        *last = Some(key);
    }
}

/// UI-Teil eines Frames: Build, Layout und Paint in `scene`, neue Glyphen in den Atlas. Läuft
/// der Atlas über, wird er geleert und der Frame neu gezeichnet (passiert praktisch nie) – dann
/// `true`: andere Fenster zeigen auf verworfene Plätze und müssen neu zeichnen.
pub(crate) fn paint_frame(ui: &mut Ui, view: &mut View, scene: &mut Scene, atlas: &mut GlyphAtlas) -> bool {
    ui.frame(&mut **view, scene, atlas);
    if !atlas.take_overflow() {
        return false;
    }
    atlas.clear();
    ui.frame(&mut **view, scene, atlas);
    true
}

/// Der erste Frame des Hauptfensters, auf der CPU gezeichnet, bevor die GPU bereitsteht.
pub(crate) struct FirstFrame {
    ui: Ui,
    scene: Scene,
    fullscreen: bool,
    maximized: bool,
    #[cfg(target_os = "macos")]
    appearance: Option<(bool, velt_core::Color)>,
}

impl FirstFrame {
    /// UI anlegen, an Fenstergröße, -maße und Erscheinungsbild anpassen und den ersten Frame
    /// bauen, layouten und zeichnen – Glyphen landen im (noch GPU-losen) `atlas`. Braucht nur das
    /// Fenster und die Schriften: Device, Queue und Pipelines dürfen noch im Hintergrund entstehen.
    pub(crate) fn paint(
        window: &Window,
        text: TextSystem,
        view: &mut View,
        atlas: &mut GlyphAtlas,
        system_dark: bool,
    ) -> FirstFrame {
        #[cfg(target_os = "macos")]
        let mut appearance = None;
        #[cfg(target_os = "macos")]
        sync_appearance_of(window, &mut appearance);
        let mut ui = Ui::new(text);
        let (size, scale) = viewport_of(window);
        ui.set_viewport(size, scale);
        // Neue Fenster gelten als fokussiert (wie `Slot::new`).
        ui.set_window_metrics(metrics_of(window, true, system_dark));
        let mut scene = Scene::new();
        paint_frame(&mut ui, view, &mut scene, atlas);
        FirstFrame {
            ui,
            scene,
            fullscreen: window.fullscreen().is_some(),
            maximized: window.is_maximized(),
            #[cfg(target_os = "macos")]
            appearance,
        }
    }

    pub(crate) fn ui(&self) -> &Ui {
        &self.ui
    }
}

/// Fenster ließ sich nicht öffnen: melden (Fehlerhinweis, Log) und als geschlossen eintragen.
fn open_failed(handle: WindowHandle, title: &str, why: &str) {
    velt_ui::window_closed(handle);
    velt_ui::report_error(&format!("window \"{title}\" not opened: {why}"));
}

impl Runner {
    pub(crate) fn index_of(&self, h: WindowHandle) -> Option<usize> {
        self.windows.iter().position(|s| s.handle == h)
    }

    /// Alle anderen Fenster neu zeichnen (der geteilte Glyphen-Atlas wurde geleert).
    pub(crate) fn invalidate_others(&mut self, i: usize) {
        for (k, s) in self.windows.iter_mut().enumerate() {
            if k != i {
                s.ui.invalidate();
                s.window.request_redraw();
            }
        }
    }

    /// Schließen-Knopf, ⌘W, `WindowAction::Close`: das Hauptfenster wie bisher (beenden oder
    /// verstecken), jedes weitere wird abgebaut.
    pub(crate) fn request_close(&mut self, el: &ActiveEventLoop, i: usize) {
        if i == 0 {
            desktop::close(el);
        } else {
            self.close_window(i);
        }
    }

    pub(crate) fn close_window(&mut self, i: usize) {
        if i == 0 || i >= self.windows.len() {
            return;
        }
        #[cfg_attr(not(feature = "a11y"), allow(unused_mut))]
        let mut slot = self.windows.remove(i);
        // Screenreader-Brücke zuerst: sie hängt am View des Fensters.
        #[cfg(feature = "a11y")]
        drop(slot.a11y.take());
        crate::window_options::closed(slot.handle);
        velt_ui::window_closed(slot.handle);
        desktop::extra_window_closed(slot.handle, slot.key.as_deref(), &slot.window);
        if self.last_focused == slot.handle {
            self.last_focused = WindowHandle::MAIN;
        }
        if self.devtools_window == Some(slot.handle) {
            self.devtools_window = None;
        }
        // Fenster, Oberfläche, UI (samt Hook-Signals) und Zeichenziel gehen hier.
        drop(slot);
    }

    /// Wünsche aus `open_window`, `WindowHandle::{close, focus, set_title}` ausführen.
    pub(crate) fn handle_window_requests(&mut self, el: &ActiveEventLoop) {
        // Vor dem Start bleiben die Wünsche liegen; schläft die GPU, wecken Öffnen und Fokus sie.
        let asleep = self.gpu_sleep.asleep;
        if (self.gpu.is_none() && !asleep) || self.windows.is_empty() || !velt_ui::has_window_requests() {
            return;
        }
        for req in velt_ui::take_window_requests() {
            match req {
                WindowRequest::Open { handle, window, view } => {
                    self.wake_gpu();
                    self.open_window(el, handle, &window, view)
                }
                WindowRequest::Close(h) => {
                    if let Some(i) = self.index_of(h) {
                        self.request_close(el, i);
                    }
                }
                WindowRequest::Focus(h) => {
                    let Some(i) = self.index_of(h) else { continue };
                    if h.is_main() {
                        crate::os::show_window();
                    } else {
                        // Erst zeichnen, dann zeigen (wie beim Öffnen) – auch nach dem GPU-Schlaf.
                        if self.wake_gpu() {
                            self.render(i);
                        }
                        let w = &self.windows[i].window;
                        w.set_visible(true);
                        w.set_minimized(false);
                        w.focus_window();
                    }
                    // Nach vorn geholt = Ziel der Devtools (wie ein neu geöffnetes Fenster).
                    self.last_focused = h;
                    self.devtools_window = None;
                }
                WindowRequest::SetTitle(h, title) => {
                    if let Some(i) = self.index_of(h) {
                        let s = &mut self.windows[i];
                        s.window.set_title(&title);
                        s.title = title;
                    }
                }
                WindowRequest::SetAlwaysOnTop(h, on) => {
                    if let Some(i) = self.index_of(h) {
                        crate::window_options::set_always_on_top(&self.windows[i].window, on);
                    }
                }
            }
        }
    }

    /// Ein weiteres Fenster öffnen: unsichtbar anlegen, ersten Frame zeichnen, dann zeigen (wie
    /// das Hauptfenster – kein weißes Aufblitzen).
    fn open_window(&mut self, el: &ActiveEventLoop, handle: WindowHandle, spec: &velt_ui::Window, view: View) {
        let t0 = std::time::Instant::now();
        let p = spec.parts();
        let key = p.id.map(str::to_string);
        let min = p.min_size.unwrap_or((120.0, 80.0));
        // Gemerkte Größe (nur mit `Window::id` und `App::remember_window_state()`; eine feste
        // Größe bestimmt der Code). Die Position merkt sich jedes Fenster mit Kennung.
        #[cfg(feature = "window-state")]
        let size = {
            let mut size = p.size;
            if let Some(k) = &key {
                let mut restored = size;
                crate::window_state::restore_size_for(k, &mut restored, min);
                if p.resizable {
                    size = restored;
                }
            }
            size
        };
        #[cfg(not(feature = "window-state"))]
        let size = p.size;
        let dark = velt_ui::target_theme().dark;
        let mut attrs = Window::default_attributes()
            .with_title(p.title)
            .with_inner_size(LogicalSize::new(size.0, size.1))
            .with_min_inner_size(LogicalSize::new(min.0, min.1))
            .with_resizable(p.resizable)
            .with_theme(crate::window_theme(dark))
            .with_visible(false);
        if !p.resizable {
            attrs = attrs
                .with_enabled_buttons(winit::window::WindowButtons::CLOSE | winit::window::WindowButtons::MINIMIZE);
        }
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs = attrs.with_titlebar_transparent(true).with_fullsize_content_view(true).with_title_hidden(true);
        }
        // Platz, immer oben, Rahmen, Symbol – vor dem ersten Zeigen; der gemerkte Zustand geht vor.
        let attrs = crate::window_options::attributes(attrs, &p);
        #[cfg(all(unix, not(target_os = "macos")))]
        let attrs = crate::window_options::initial_position(attrs, &p, size, el);
        let attrs = desktop::extra_window_attributes(key.as_deref(), attrs, el);
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => return open_failed(handle, p.title, &e.to_string()),
        };
        // Platz und Vollbild vor der Oberfläche: die entsteht dann gleich in der endgültigen Größe
        // (ein Wechsel des Bildschirms kann auch die Skalierung ändern).
        crate::window_options::created(handle, &window, &p);
        let (surface, target, text) = match (&self.gpu, self.windows.first()) {
            (Some(gpu), Some(main)) => match gpu.surface_for(window.clone()) {
                Ok(surface) => (surface, gpu.renderer.new_target(), main.ui.text.fork()),
                Err(e) => return open_failed(handle, p.title, &e),
            },
            _ => return open_failed(handle, p.title, "no GPU yet"),
        };
        let mut slot = Slot::new(
            handle,
            key,
            p.title.to_string(),
            window.clone(),
            surface,
            Some(target),
            Ui::for_window(text, handle),
            view,
        );
        // Screenreader-Brücke vor dem ersten Sichtbarwerden (AccessKit-Vorgabe).
        #[cfg(all(feature = "a11y", not(target_os = "macos")))]
        {
            slot.a11y = crate::a11y::A11y::new(el, &window);
        }
        desktop::extra_window_created(handle, slot.key.as_deref(), &window);
        #[cfg(target_os = "macos")]
        crate::macos::sync_metal_layer_resize(&window);
        slot.sync_appearance();
        slot.sync_viewport(self.system_dark, true);
        self.windows.push(slot);
        let i = self.windows.len() - 1;
        self.render(i);
        #[cfg(all(feature = "a11y", target_os = "macos"))]
        {
            self.windows[i].a11y = crate::a11y::A11y::new(&window);
        }
        window.set_visible(true);
        window.focus_window();
        // Wie headless und `TestApp`: das neue Fenster ist ab jetzt das Ziel der Devtools, auch
        // nach einem Script-Schritt `window`. „Focused“ kommt nicht, solange die App im
        // Hintergrund ist (Terminal vorn) – darauf ist kein Verlass.
        self.last_focused = handle;
        self.devtools_window = None;
        desktop::extra_window_shown(self.windows[i].key.as_deref(), &window);
        crate::window_options::shown(handle, &window, &p);
        if self.clock.trace {
            eprintln!(
                "velt trace: window #{} \"{}\" open after {:.1} ms",
                handle.index(),
                p.title,
                t0.elapsed().as_secs_f32() * 1000.0
            );
        }
    }

    // ------------------------------------------------------------------ Devtools

    /// Fenster für Devtools-Befehle: gewählt, sonst das zuletzt fokussierte, sonst das Hauptfenster.
    pub(crate) fn devtools_index(&self) -> usize {
        self.devtools_window.and_then(|h| self.index_of(h)).or_else(|| self.index_of(self.last_focused)).unwrap_or(0)
    }

    pub(crate) fn window_infos(&self) -> Vec<WindowInfo> {
        let sel = self.devtools_index();
        self.windows.iter().enumerate().map(|(i, s)| s.info(i == sel)).collect()
    }

    pub(crate) fn select_devtools_window(&mut self, sel: Option<&str>) -> Result<(), CmdError> {
        self.devtools_window = match sel {
            None => None,
            Some(sel) => Some(WindowHandle::from_index(pick_window(&self.window_infos(), sel)?)),
        };
        Ok(())
    }
}
