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

use velt_render::{RenderTarget, Scene};
#[cfg(not(target_os = "macos"))]
use velt_ui::WindowMetrics;
use velt_ui::{Cursor, Ui, WindowHandle, WindowRequest};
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
    pub(crate) last_live_resize: bool,
    /// Ein gezeichneter Frame kam nicht auf den Bildschirm (Fenster verdeckt – macOS liefert dann
    /// keine Zeichenfläche). Wird das Fenster wieder sichtbar, zeichnet es neu, sonst bliebe der
    /// alte Inhalt stehen, bis sich zufällig etwas ändert.
    pub(crate) missed_frame: bool,
    #[cfg(target_os = "macos")]
    last_appearance: Option<(bool, velt_core::Color)>,
    /// IME (Chinesisch/Japanisch/Koreanisch …) ist nur aktiv, solange ein Textfeld Fokus hat.
    ime_allowed: bool,
    #[cfg(feature = "a11y")]
    pub(crate) a11y: Option<crate::a11y::A11y>,
}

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
            last_live_resize: false,
            missed_frame: false,
            #[cfg(target_os = "macos")]
            last_appearance: None,
            ime_allowed: false,
            #[cfg(feature = "a11y")]
            a11y: None,
        }
    }

    pub(crate) fn sync_viewport(&mut self, system_dark: bool, remeasure_os: bool) {
        let s = self.window.inner_size();
        let scale = self.window.scale_factor() as f32;
        self.ui.set_viewport(velt_core::Size::new(s.width as f32 / scale, s.height as f32 / scale), scale);
        let is_fs = self.window.fullscreen().is_some();
        if remeasure_os || is_fs != self.last_fullscreen {
            self.last_fullscreen = is_fs;
            self.sync_metrics(system_dark);
        }
    }

    pub(crate) fn sync_live_resize(&mut self, system_dark: bool) {
        #[cfg(target_os = "macos")]
        {
            let live = crate::macos::in_live_resize(&self.window);
            if live != self.last_live_resize {
                crate::macos::sync_metal_layer_resize(&self.window, live);
                self.last_live_resize = live;
                if !live {
                    self.sync_metrics(system_dark);
                }
            }
        }
        let _ = system_dark;
    }

    pub(crate) fn sync_metrics(&mut self, system_dark: bool) {
        #[cfg(target_os = "macos")]
        let metrics = crate::macos::measure_window(&self.window, self.focused, system_dark);
        // Windows/Linux: native Titelleiste über dem Inhalt – nichts reservieren.
        #[cfg(not(target_os = "macos"))]
        let metrics = WindowMetrics {
            fullscreen: self.window.fullscreen().is_some(),
            focused: self.focused,
            system_dark,
            refresh_rate_hz: self
                .window
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz())
                .filter(|&mhz| mhz > 0)
                .map_or(60, |mhz| mhz.div_ceil(1000)),
            ..WindowMetrics::default()
        };
        self.ui.set_window_metrics(metrics);
    }

    pub(crate) fn sync_appearance(&mut self) {
        #[cfg(target_os = "macos")]
        {
            let th = velt_ui::target_theme();
            let key = (th.dark, th.background);
            if self.last_appearance != Some(key) {
                crate::macos::sync_window_appearance(&self.window, th.dark, th.background);
                self.last_appearance = Some(key);
            }
        }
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
        }
    }
}

/// Fenster ließ sich nicht öffnen: melden (Fehlerhinweis, Log) und als geschlossen eintragen.
fn open_failed(handle: WindowHandle, title: &str, why: &str) {
    velt_ui::window_closed(handle);
    velt_ui::report_error(&format!("Fenster „{title}“ nicht geöffnet: {why}"));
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
        if self.gpu.is_none() || self.windows.is_empty() || !velt_ui::has_window_requests() {
            return;
        }
        for req in velt_ui::take_window_requests() {
            match req {
                WindowRequest::Open { handle, window, view } => self.open_window(el, handle, &window, view),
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
            .with_theme(Some(if dark { winit::window::Theme::Dark } else { winit::window::Theme::Light }))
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
        let attrs = desktop::extra_window_attributes(key.as_deref(), attrs, el);
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => return open_failed(handle, p.title, &e.to_string()),
        };
        let (surface, target, text) = match (&self.gpu, self.windows.first()) {
            (Some(gpu), Some(main)) => match gpu.surface_for(window.clone()) {
                Ok(surface) => (surface, gpu.renderer.new_target(), main.ui.text.fork()),
                Err(e) => return open_failed(handle, p.title, &e),
            },
            _ => return open_failed(handle, p.title, "noch keine GPU"),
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
        crate::macos::sync_metal_layer_resize(&window, false);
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
        if self.trace {
            eprintln!(
                "velt trace: Fenster #{} „{}“ offen nach {:.1} ms",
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
