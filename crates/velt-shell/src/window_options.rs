//! Fenster-Optionen aus `velt::Window` (weitere Fenster) und `App` (Hauptfenster): Platz,
//! „immer oben“, Rahmen, Taskleiste, Symbol, Vollbild, `on_open`.
//!
//! Alles gilt, bevor das Fenster zum ersten Mal sichtbar wird – in drei Schritten:
//! 1. [`attributes`]: was winit nur beim Anlegen nimmt (Ebene, Rahmen, Symbol, Taskleiste;
//!    unter X11 auch die Position – ein späteres `set_outer_position` übergeht der Fenstermanager
//!    beim ersten Zeigen).
//! 2. [`created`]: das Fenster existiert, ist noch unsichtbar. Windows und macOS kennen jetzt die
//!    echte Rahmengröße, mittig heißt also wirklich mittig; randloses Vollbild (außer macOS).
//! 3. [`shown`]: nach dem ersten Zeigen – macOS-Vollbild, `on_open`.
//!
//! Symbole: `App::icon` gilt für alle Fenster ohne eigenes; ohne Angabe nimmt Windows das in die
//! `.exe` eingebettete (Ressource 1, so bettet `velt-build` es ein) – sonst zeigte die
//! Titelleiste das leere Standardsymbol. macOS: `App::icon` wird das Dock-Symbol.

use std::cell::RefCell;
use std::sync::Arc;

use velt_ui::{WindowHandle, WindowParts};
#[cfg(not(target_os = "macos"))]
use winit::window::Icon;
use winit::window::{Window, WindowAttributes, WindowLevel};

use crate::monitors::{self, Placement};

thread_local! {
    /// `App::icon` als PNG – Vorgabe für jedes Fenster ohne eigenes Symbol.
    static APP_ICON: RefCell<Option<Arc<[u8]>>> = const { RefCell::new(None) };
}

impl crate::App {
    /// Auf diesem Bildschirm öffnen: Index in [`os::monitors()`](crate::os::monitors) (0 = Hauptbildschirm).
    /// Ohne [`position`](Self::position) mittig in dessen Arbeitsbereich; ein Index hinter dem
    /// letzten Bildschirm meint den letzten. Ein gemerkter Fensterzustand
    /// (`remember_window_state`) geht vor – er gilt ab dem zweiten Start.
    pub fn monitor(mut self, index: usize) -> Self {
        self.window = self.window.monitor(index);
        self
    }

    /// Mittig im Arbeitsbereich öffnen (ohne Taskleiste, Dock, Menüleiste) – auf dem Bildschirm
    /// aus [`monitor`](Self::monitor), sonst dem Hauptbildschirm.
    pub fn centered(mut self) -> Self {
        self.window = self.window.centered();
        self
    }

    /// Linke obere Ecke des Fensters (samt Rahmen) in pt, ab der linken oberen Ecke des
    /// Bildschirms aus [`monitor`](Self::monitor) – sonst des Hauptbildschirms.
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.window = self.window.position(x, y);
        self
    }

    /// Hauptfenster über allen anderen Fenstern, auch denen anderer Apps. Zur Laufzeit:
    /// `WindowHandle::MAIN.set_always_on_top(..)`.
    pub fn always_on_top(mut self, on: bool) -> Self {
        velt_ui::set_main_always_on_top(on);
        self.window = self.window.always_on_top(on);
        self
    }

    /// Hauptfenster mit Titelleiste und Rahmen des Systems (Vorgabe `true`).
    pub fn decorations(mut self, on: bool) -> Self {
        self.window = self.window.decorations(on);
        self
    }

    /// Hauptfenster mit eigener Titelleiste: unter Windows ohne die des Systems, mit Schatten,
    /// runden Ecken und Größe ändern an den Kanten; die App zeichnet Leiste und Knöpfe selbst
    /// (siehe [`velt_ui::Window::custom_titlebar`]). macOS und Linux bleiben, wie sie sind.
    pub fn custom_titlebar(mut self, on: bool) -> Self {
        self.window = self.window.custom_titlebar(on);
        self
    }

    /// Windows: Hauptfenster ohne Eintrag in der Taskleiste (Tray-Apps). Andere Systeme ignorieren es.
    pub fn skip_taskbar(mut self, on: bool) -> Self {
        self.window = self.window.skip_taskbar(on);
        self
    }

    /// Hauptfenster als randloses Vollbild auf dem Bildschirm aus [`monitor`](Self::monitor).
    pub fn fullscreen(mut self, on: bool) -> Self {
        self.window = self.window.fullscreen(on);
        self
    }

    /// Symbol der App als PNG (oder JPEG), ideal 256 × 256 Pixel: Titelleiste, Taskleiste und
    /// Alt+Tab unter Windows, Fensterliste unter X11, das Dock-Symbol unter macOS (wichtig vor
    /// allem ohne `.app`-Bundle, etwa bei `cargo run`). Gilt für alle Fenster ohne eigenes
    /// `Window::icon`. Ohne Angabe nimmt Windows das in die `.exe` eingebettete Symbol
    /// (`velt bundle`, `velt-build`).
    pub fn icon(mut self, png: &[u8]) -> Self {
        self.window = self.window.icon(png);
        self
    }

    /// Läuft einmal, sobald das Hauptfenster offen ist (erster Frame gezeichnet, sichtbar – mit
    /// `start_hidden(true)` angelegt, aber versteckt). Ab hier liefert
    /// `WindowHandle::MAIN.raw_window_handle()` das native Fenster.
    pub fn on_open(mut self, f: impl Fn(WindowHandle) + 'static) -> Self {
        self.window = self.window.on_open(f);
        self
    }
}

/// Beim Start (Fenster-Modus): `App::icon` merken; macOS setzt es als Dock-Symbol.
pub(crate) fn launch(main: &velt_ui::Window) {
    let p = main.parts();
    let Some(png) = p.icon else { return };
    APP_ICON.with(|i| *i.borrow_mut() = Some(Arc::from(png)));
    #[cfg(target_os = "macos")]
    if let Err(e) = crate::macos::set_dock_icon(png) {
        eprintln!("velt: app icon not set ({e})");
    }
}

/// Schritt 1: Attribute vor dem Anlegen.
pub(crate) fn attributes(mut attrs: WindowAttributes, p: &WindowParts) -> WindowAttributes {
    if p.always_on_top {
        attrs = attrs.with_window_level(WindowLevel::AlwaysOnTop);
    }
    if !p.decorations {
        attrs = attrs.with_decorations(false);
    }
    #[cfg(windows)]
    {
        use winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
        if p.custom_titlebar {
            // Ohne Titelleiste, aber mit dem Schatten und den runden Ecken eines normalen
            // Fensters; die Kanten zum Ziehen bringt `created` an (`titlebar.rs`).
            attrs = attrs
                .with_decorations(false)
                .with_undecorated_shadow(true)
                .with_corner_preference(CornerPreference::Round);
        }
        attrs = attrs.with_skip_taskbar(p.skip_taskbar);
        let (small, big) = icons(p.icon);
        attrs = attrs.with_window_icon(small).with_taskbar_icon(big);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        attrs = attrs.with_window_icon(icons(p.icon).0);
    }
    attrs
}

/// Schritt 1, nur X11: Position als Attribut (geschätzt aus der Innengröße – den Rahmen kennt
/// erst der Fenstermanager). `size`: Innengröße in pt.
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn initial_position(
    attrs: WindowAttributes,
    p: &WindowParts,
    size: (f32, f32),
    el: &winit::event_loop::ActiveEventLoop,
) -> WindowAttributes {
    let placement = Placement::of(p);
    if !placement.is_set() {
        return attrs;
    }
    let screens = monitors::screens_of_loop(el);
    let Some(i) = monitors::pick(screens.len(), placement.monitor) else { return attrs };
    let unit = screens[i].unit;
    match monitors::place(&screens, placement, (size.0 as f64 * unit, size.1 as f64 * unit)) {
        Some((x, y)) => attrs.with_position(monitors::to_position(x, y)),
        None => attrs,
    }
}

/// Schritt 2: Das Fenster existiert und ist noch unsichtbar.
pub(crate) fn created(handle: WindowHandle, window: &Window, p: &WindowParts) {
    use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
    let raw = window.window_handle().ok().map(|w| w.as_raw()).zip(window.display_handle().ok().map(|d| d.as_raw()));
    velt_ui::set_raw_handles(handle, raw);
    let placement = Placement::of(p);
    #[cfg(any(windows, target_os = "macos"))]
    if placement.is_set() {
        let screens = monitors::screens_of(window);
        if let Some((x, y)) = monitors::place(&screens, placement, monitors::outer_size(window)) {
            window.set_outer_position(monitors::to_position(x, y));
        }
    }
    #[cfg(windows)]
    if p.custom_titlebar {
        crate::titlebar::install(window);
    }
    #[cfg(not(target_os = "macos"))]
    if p.fullscreen {
        window.set_fullscreen(Some(winit::window::Fullscreen::Borderless(fullscreen_monitor(window, placement))));
    }
    let _ = placement;
}

/// Schritt 3: Das Fenster ist (zum ersten Mal) sichtbar bzw. – mit `start_hidden` – fertig angelegt.
pub(crate) fn shown(handle: WindowHandle, window: &Window, p: &WindowParts) {
    #[cfg(target_os = "macos")]
    if p.fullscreen && window.is_visible() == Some(true) {
        let placement = Placement::of(p);
        window.set_fullscreen(Some(winit::window::Fullscreen::Borderless(fullscreen_monitor(window, placement))));
    }
    let _ = window;
    if let Some(f) = p.on_open.cloned() {
        crate::desktop::call("on_open", || velt_ui::in_window(handle, || f(handle)));
    }
}

/// Das Fenster ist zu: seinen nativen Griff vergessen.
pub(crate) fn closed(handle: WindowHandle) {
    velt_ui::set_raw_handles(handle, None);
}

/// `WindowHandle::set_always_on_top` zur Laufzeit.
pub(crate) fn set_always_on_top(window: &Window, on: bool) {
    window.set_window_level(if on { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal });
}

/// winits Bildschirm für randloses Vollbild (`None` = der, auf dem das Fenster liegt).
fn fullscreen_monitor(window: &Window, placement: Placement) -> Option<winit::monitor::MonitorHandle> {
    let screens = monitors::screens_of(window);
    let i = monitors::pick(screens.len(), placement.monitor)?;
    monitors::winit_monitor(window, &screens[i])
}

/// PNG des Fensters, sonst `App::icon` – als winit-Symbol. Kaputte Bilder: eine Zeile im Log.
#[cfg(not(target_os = "macos"))]
fn png_icon(own: Option<&[u8]>) -> Option<Icon> {
    let app = APP_ICON.with(|i| i.borrow().clone());
    let png = own.or(app.as_deref())?;
    let decoded = velt_ui::decode_image(png)
        .map_err(|e| e.to_string())
        .and_then(|img| Icon::from_rgba(img.rgba.to_vec(), img.width, img.height).map_err(|e| e.to_string()));
    match decoded {
        Ok(icon) => Some(icon),
        Err(e) => {
            eprintln!("velt: cannot read window icon ({e})");
            None
        }
    }
}

/// Linux: (Fenstersymbol, –).
#[cfg(all(unix, not(target_os = "macos")))]
fn icons(own: Option<&[u8]>) -> (Option<Icon>, Option<Icon>) {
    (png_icon(own), None)
}

/// Windows: (kleines Symbol für die Titelleiste, großes für Taskleiste und Alt+Tab). Ohne PNG das
/// in die `.exe` eingebettete Symbol, jeweils in der passenden Größe aus der `.ico` gewählt.
#[cfg(windows)]
fn icons(own: Option<&[u8]>) -> (Option<Icon>, Option<Icon>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXICON, SM_CXSMICON};
    use winit::platform::windows::IconExtWindows;
    if let Some(icon) = png_icon(own) {
        return (Some(icon.clone()), Some(icon));
    }
    /// Kennung der Symbolgruppe in der `.exe` (siehe `velt-build`).
    const EXE_ICON: u16 = 1;
    let load = |metric| {
        // SAFETY: reine Abfrage einer Systemgröße.
        let px = unsafe { GetSystemMetrics(metric) }.max(16) as u32;
        Icon::from_resource(EXE_ICON, Some(winit::dpi::PhysicalSize::new(px, px))).ok()
    };
    (load(SM_CXSMICON), load(SM_CXICON))
}
