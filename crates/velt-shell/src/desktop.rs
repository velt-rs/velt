//! Desktop-Integration: gemeinsamer Unterbau für Tray, Benachrichtigungen, Single-Instance,
//! Deep Links, globale Tastenkürzel, Fensterzustand und Dialoge.
//!
//! Betriebssystem-Rückrufe kommen auf beliebigen Threads an (D-Bus, Socket-Listener, WinRT,
//! AppKit). Sie landen als [`Event`] in einer Warteschlange, `wake_ui()` weckt die
//! Ereignisschleife, und [`pump`] ruft die Handler der App auf dem UI-Thread auf – dort, wo
//! Signale leben. Ohne Ereignis kostet `pump` zwei atomare Abfragen.
//!
//! Die Shell ruft nur wenige Haken auf: [`launch`] vor dem Fenster, [`event_loop_built`],
//! [`window_attributes`], [`window_created`], [`window_event`], [`close`], [`pump`] (in
//! `about_to_wait`) und [`exiting`].

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
#[cfg(any(feature = "single-instance", feature = "deep-link", feature = "global-shortcut"))]
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use velt_ui::WindowHandle;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};

/// Startkonfiguration aus dem `App`-Builder; [`launch`] verteilt sie auf die Module.
#[derive(Default)]
pub(crate) struct Config {
    pub(crate) app_id: Option<String>,
    pub(crate) hide_on_close: bool,
    pub(crate) start_hidden: bool,
    #[cfg(feature = "window-state")]
    pub(crate) remember_window_state: bool,
    #[cfg(feature = "single-instance")]
    pub(crate) on_second_instance: Option<Rc<dyn Fn(Vec<String>)>>,
    #[cfg(feature = "deep-link")]
    pub(crate) on_open_url: Option<Rc<dyn Fn(String)>>,
    #[cfg(feature = "global-shortcut")]
    pub(crate) shortcuts: Vec<(String, Rc<dyn Fn()>)>,
    #[cfg(feature = "tray")]
    pub(crate) tray: Option<crate::tray::Tray>,
}

/// Ereignis aus dem Betriebssystem, das auf dem UI-Thread verarbeitet wird.
pub(crate) enum Event {
    /// Fenster zeigen und nach vorn holen (z. B. aus einem anderen Thread).
    ShowWindow,
    /// Fenster verstecken (aus einem anderen Thread).
    HideWindow,
    #[cfg(feature = "tray")]
    Tray(crate::tray::TrayEvent),
    #[cfg(feature = "notifications")]
    Notification(crate::notify::Activation),
    #[cfg(feature = "single-instance")]
    SecondInstance(Vec<String>),
    #[cfg(feature = "deep-link")]
    OpenUrl(String),
    #[cfg(feature = "global-shortcut")]
    Shortcut(u32),
}

static QUEUE: Mutex<Vec<Event>> = Mutex::new(Vec::new());
static PENDING: AtomicBool = AtomicBool::new(false);
static QUIT: AtomicBool = AtomicBool::new(false);
static HEADLESS: AtomicBool = AtomicBool::new(false);
/// Gesetzt von `App::app_id` (sofort) und beim Start; davor gilt [`default_app_id`].
static APP_ID: Mutex<Option<String>> = Mutex::new(None);
/// Die Ersatz-ID, die `os::app_id()` schon herausgegeben hat, bevor die App ihre ID gesetzt hat.
static EARLY_APP_ID: Mutex<Option<String>> = Mutex::new(None);
static APP_TITLE: OnceLock<String> = OnceLock::new();
/// Gesetzt von `App::name` (sofort); sonst gilt der Titel des Hauptfensters.
static APP_NAME: Mutex<Option<String>> = Mutex::new(None);
static UI_THREAD: OnceLock<std::thread::ThreadId> = OnceLock::new();

thread_local! {
    static WINDOW: RefCell<Option<Arc<Window>>> = const { RefCell::new(None) };
    /// Weitere Fenster (`velt::open_window`) mit ihrer Kennung – für Dialoge (Elternfenster) und
    /// das Speichern des Fensterzustands beim Beenden.
    static EXTRA: RefCell<Vec<Extra>> = const { RefCell::new(Vec::new()) };
    static HIDE_ON_CLOSE: Cell<bool> = const { Cell::new(false) };
    /// `App::start_hidden`: Das Fenster wurde noch nie gezeigt (Maximieren wartet bis dahin).
    static START_HIDDEN: Cell<bool> = const { Cell::new(false) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
    /// Die GPU schläft (alle Fenster versteckt, siehe `gpu_sleep`): `show` wartet aufs Wecken.
    static GPU_ASLEEP: Cell<bool> = const { Cell::new(false) };
    /// `show` kam während des GPU-Schlafs – `Runner::show_after_wake` holt es nach.
    static SHOW_DEFERRED: Cell<bool> = const { Cell::new(false) };
    /// `os::on_exit`: Aufräumen der App, wenn sie endet.
    static ON_EXIT: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn set_gpu_asleep(asleep: bool) {
    GPU_ASLEEP.with(|a| a.set(asleep));
}

/// Wartet ein `show` auf die geweckte GPU? Setzt die Marke zurück.
pub(crate) fn take_deferred_show() -> bool {
    SHOW_DEFERRED.with(|d| d.replace(false))
}

/// Ereignis einreihen und die UI wecken – von jedem Thread aus.
#[cfg_attr(
    not(any(
        feature = "tray",
        feature = "notifications",
        feature = "single-instance",
        feature = "deep-link",
        feature = "global-shortcut"
    )),
    allow(dead_code)
)]
pub(crate) fn post(event: Event) {
    if let Ok(mut q) = QUEUE.lock() {
        q.push(event);
    }
    PENDING.store(true, Ordering::Release);
    crate::wake_ui();
}

/// Eingereihte Ereignisse für Tests abholen.
#[cfg(all(test, unix, feature = "single-instance"))]
pub(crate) fn take_events_for_test() -> Vec<Event> {
    PENDING.store(false, Ordering::Release);
    QUEUE.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}

/// Headless-Lauf (`--screenshot`, `--script` …): Dialoge und Benachrichtigungen bleiben stumm,
/// `os::app_id()` stimmt trotzdem mit dem Fenster-Modus überein.
pub(crate) fn start_headless(app: &crate::App) {
    set_headless();
    set_identity(app);
}

pub(crate) fn set_headless() {
    HEADLESS.store(true, Ordering::Relaxed);
}

/// App-ID und Titel festlegen: `App::app_id`, sonst die des Updaters, sonst [`default_app_id`].
fn set_identity(app: &crate::App) {
    #[cfg(feature = "updater")]
    let updater_id = app.updater_cfg.as_ref().map(|c| c.app_id.clone());
    #[cfg(not(feature = "updater"))]
    let updater_id: Option<String> = None;
    let id = app.desktop.app_id.clone().or(updater_id).unwrap_or_else(default_app_id);
    set_app_id(&id);
    let _ = APP_TITLE.set(app.title.clone());
}

/// App-ID festlegen. Haben `os`-Aufrufe vorher schon eine andere Ersatz-ID benutzt (Autostart-
/// Eintrag, URL-Schema unter dem Namen der ausführbaren Datei), steht einmal ein Hinweis im Log.
fn set_app_id(id: &str) {
    let id = sanitize_id(id);
    let early = EARLY_APP_ID.lock().ok().and_then(|e| e.clone());
    if let Some(early) = early.filter(|e| *e != id) {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            eprintln!(
                "velt: os calls before App::app_id(\"{id}\") ran under the fallback id \"{early}\" – \
                 set App::app_id right after App::new, before autostart, URL scheme and tray"
            );
        }
    }
    if let Ok(mut a) = APP_ID.lock() {
        *a = Some(id);
    }
}

#[cfg_attr(not(any(feature = "dialogs", feature = "notifications")), allow(dead_code))]
pub(crate) fn is_headless() -> bool {
    HEADLESS.load(Ordering::Relaxed)
}

// ====================================================================== App-Builder

impl crate::App {
    /// Stabile Kennung der App, z. B. `"com.example.notes"`. Sie benennt den Ordner für den
    /// Fensterzustand, die Single-Instance-Sperre, den Autostart-Eintrag und (Windows) den
    /// Absender von Benachrichtigungen. Ohne Angabe: die App-ID des Updaters, sonst die
    /// Bundle-ID (macOS-`.app`), sonst der Name der ausführbaren Datei.
    ///
    /// Gilt sofort, nicht erst ab `run()`: `os`-Aufrufe danach (Autostart, URL-Schema) benutzen
    /// sie schon. Deshalb direkt nach `App::new` setzen.
    pub fn app_id(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        set_app_id(&id);
        self.desktop.app_id = Some(id);
        self
    }

    /// Anzeigename der App, z. B. `"Breather"` – getrennt vom Fenstertitel (`App::title`, etwa
    /// „Breather – Einstellungen“). Ihn zeigen der Absender von Benachrichtigungen (Windows:
    /// eingetragen unter der App-ID), der Tooltip des Tray-Symbols, der Autostart-Eintrag, das
    /// URL-Schema und unter macOS das App-Menü. Ohne Angabe gilt der Fenstertitel.
    ///
    /// Gilt sofort (wie [`App::app_id`]); [`os::app_name`](crate::os::app_name) liefert ihn.
    pub fn name(self, name: impl Into<String>) -> Self {
        let name = name.into().replace(['\r', '\n'], " ").trim().to_string();
        if let Ok(mut n) = APP_NAME.lock() {
            *n = Some(name).filter(|n| !n.is_empty());
        }
        self
    }

    /// Schließen-Knopf, ⌘W und `WindowAction::Close` verstecken das Fenster nur, die App läuft
    /// weiter (Tray-Apps). Beenden dann über [`os::quit`](crate::os::quit) oder ⌘Q;
    /// zurück holt es [`os::show_window`](crate::os::show_window) – unter macOS auch ein Klick
    /// aufs Dock-Symbol.
    pub fn hide_on_close(mut self, on: bool) -> Self {
        self.desktop.hide_on_close = on;
        self
    }

    /// Startet mit verstecktem Fenster – für Tray-Apps und den Start beim Anmelden, etwa
    /// `.start_hidden(os::autostarted())`. Zeigen mit [`os::show_window`](crate::os::show_window)
    /// (Tray-Menü, zweiter Start, unter macOS auch Klick aufs Dock-Symbol). Wayland kann Fenster
    /// nicht verstecken: Dort startet es minimiert.
    pub fn start_hidden(mut self, on: bool) -> Self {
        self.desktop.start_hidden = on;
        self
    }
}

// ====================================================================== Haken der Shell

/// Vor dem Fenster (nur im Fenster-Modus): App-ID festlegen, Single-Instance prüfen (ein zweiter
/// Start endet hier), Fensterzustand laden, Handler auf den UI-Thread verteilen.
pub(crate) fn launch(app: &mut crate::App) {
    set_identity(app);
    let cfg = std::mem::take(&mut app.desktop);
    let _ = UI_THREAD.set(std::thread::current().id());
    HIDE_ON_CLOSE.with(|h| h.set(cfg.hide_on_close));
    START_HIDDEN.with(|h| h.set(cfg.start_hidden));

    #[cfg(feature = "deep-link")]
    let wants_urls = cfg.on_open_url.is_some();
    #[cfg(not(feature = "deep-link"))]
    let wants_urls = false;
    #[cfg(feature = "single-instance")]
    {
        // Windows/Linux liefern Deep Links als Argument eines neuen Prozesses – der muss sie an die
        // laufende Instanz weiterreichen. macOS schickt sie per Apple Event an die laufende App.
        let forward_urls = wants_urls && !cfg!(target_os = "macos");
        if cfg.on_second_instance.is_some() || forward_urls {
            crate::single_instance::claim(&app_id(), cfg.on_second_instance);
        }
    }
    #[cfg(feature = "deep-link")]
    if let Some(f) = cfg.on_open_url {
        crate::deep_link::start(f);
    }
    let _ = wants_urls;
    #[cfg(feature = "window-state")]
    if cfg.remember_window_state {
        crate::window_state::restore_size(&mut app.size, app.min_size);
    }
    #[cfg(feature = "global-shortcut")]
    crate::shortcut::queue_startup(cfg.shortcuts);
    #[cfg(feature = "tray")]
    if let Some(tray) = cfg.tray {
        crate::tray::queue_startup(tray);
    }
}

/// Direkt nach `EventLoop::build` auf dem Main-Thread: Nachrichtenfenster für Single-Instance
/// (Windows), Apple-Event-Handler (Deep Links), Benachrichtigungs-Delegate, Manager für globale
/// Tastenkürzel.
pub(crate) fn event_loop_built() {
    #[cfg(feature = "single-instance")]
    crate::single_instance::listen();
    #[cfg(all(feature = "deep-link", target_os = "macos"))]
    crate::deep_link::install_url_handler();
    #[cfg(feature = "notifications")]
    crate::notify::init();
    #[cfg(feature = "global-shortcut")]
    crate::shortcut::init();
}

/// Fensterattribute kurz vor dem Erzeugen (Windows/Linux): Unter X11 muss die gemerkte Position
/// hier hinein – ein späteres `set_outer_position` übergeht der Fenstermanager beim ersten Zeigen.
pub(crate) fn window_attributes(attrs: WindowAttributes, el: &ActiveEventLoop) -> WindowAttributes {
    #[cfg(all(feature = "window-state", unix, not(target_os = "macos")))]
    let attrs = crate::window_state::initial_position(attrs, el);
    let _ = el;
    attrs
}

/// Das Fenster existiert (noch unsichtbar): merken, gespeicherte Position anwenden.
pub(crate) fn window_created(window: &Arc<Window>) {
    WINDOW.with(|w| *w.borrow_mut() = Some(window.clone()));
    #[cfg(feature = "window-state")]
    crate::window_state::apply_position(window);
}

/// Zeigt die Shell das Fenster nach dem ersten Frame? Nicht mit `App::start_hidden(true)`.
pub(crate) fn show_at_start() -> bool {
    !START_HIDDEN.with(|h| h.get())
}

/// Jedes Fensterereignis (billig): Fensterzustand mitschreiben.
pub(crate) fn window_event(event: &WindowEvent) {
    // Windows: neue Skalierung oder neues Theme – das Tray-Symbol prüft, ob es neu rendern muss.
    #[cfg(all(windows, feature = "tray"))]
    if matches!(event, WindowEvent::ScaleFactorChanged { .. } | WindowEvent::ThemeChanged(_)) {
        crate::tray::display_changed();
    }
    #[cfg(feature = "window-state")]
    match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            with_window(crate::window_state::changed);
        }
        // Fokus heißt sichtbar – auch wenn der Nutzer das Fenster selbst zurückgeholt hat
        // (Wayland: minimiert statt versteckt).
        WindowEvent::Focused(true) => {
            with_window(crate::window_state::after_show);
        }
        _ => {}
    }
    let _ = event;
}

// ---------------------------------------------------------------------- weitere Fenster
//
// Tray, Dock, Single-Instance und `os::show_window()` meinen immer das Hauptfenster. Weitere
// Fenster merken sich ihren Zustand je `Window::id` (mit `App::remember_window_state()`).

/// Ein weiteres Fenster: Handle, Kennung (`Window::id`), winit-Fenster.
type Extra = (WindowHandle, Option<String>, Arc<Window>);

/// Weiteres Fenster kurz vor dem Erzeugen (X11: gemerkte Position als Attribut).
pub(crate) fn extra_window_attributes(
    key: Option<&str>,
    attrs: WindowAttributes,
    el: &ActiveEventLoop,
) -> WindowAttributes {
    #[cfg(all(feature = "window-state", unix, not(target_os = "macos")))]
    let attrs = match key {
        Some(k) => crate::window_state::initial_position_for(k, attrs, el),
        None => attrs,
    };
    let _ = (key, el);
    attrs
}

/// Weiteres Fenster existiert (noch unsichtbar): merken, gespeicherte Position anwenden.
pub(crate) fn extra_window_created(handle: WindowHandle, key: Option<&str>, window: &Arc<Window>) {
    EXTRA.with(|e| e.borrow_mut().push((handle, key.map(str::to_string), window.clone())));
    #[cfg(feature = "window-state")]
    if let Some(k) = key {
        crate::window_state::apply_position_for(k, window);
    }
}

/// Weiteres Fenster ist sichtbar: ab jetzt Zustand mitschreiben.
pub(crate) fn extra_window_shown(key: Option<&str>, window: &Window) {
    #[cfg(feature = "window-state")]
    if let Some(k) = key {
        crate::window_state::after_show_for(k, window);
    }
    let _ = (key, window);
}

/// Jedes Ereignis eines weiteren Fensters (billig): Fensterzustand mitschreiben.
pub(crate) fn extra_window_event(window: &Window, key: Option<&str>, event: &WindowEvent) {
    #[cfg(feature = "window-state")]
    if let Some(k) = key {
        match event {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => crate::window_state::changed_for(k, window),
            WindowEvent::Focused(true) => crate::window_state::after_show_for(k, window),
            _ => {}
        }
    }
    let _ = (window, key, event);
}

/// Weiteres Fenster wird abgebaut: Zustand sofort schreiben, vergessen.
pub(crate) fn extra_window_closed(handle: WindowHandle, key: Option<&str>, window: &Window) {
    EXTRA.with(|e| e.borrow_mut().retain(|(h, ..)| *h != handle));
    #[cfg(feature = "window-state")]
    if let Some(k) = key {
        crate::window_state::closing(k, window);
    }
    let _ = (key, window);
}

/// Weitere Fenster mit Kennung (Fensterzustand beim Beenden).
#[cfg_attr(not(feature = "window-state"), allow(dead_code))]
pub(crate) fn extra_windows_with_key() -> Vec<(String, Arc<Window>)> {
    EXTRA.with(|e| e.borrow().iter().filter_map(|(_, k, w)| Some((k.clone()?, w.clone()))).collect())
}

/// Schließen angefragt (Knopf, ⌘W, `WindowAction::Close`): beenden – oder mit
/// `App::hide_on_close(true)` nur verstecken.
pub(crate) fn close(el: &ActiveEventLoop) {
    if HIDE_ON_CLOSE.with(|h| h.get()) {
        hide_window();
    } else {
        el.exit();
    }
}

/// In jedem `about_to_wait`: einmalige Starts nach `StartCause::Init` (Tray), eingereihte
/// Ereignisse an die Handler, `os::quit()`.
pub(crate) fn pump(el: &ActiveEventLoop) {
    if !STARTED.with(|s| s.replace(true)) {
        started();
    }
    if PENDING.swap(false, Ordering::AcqRel) {
        let events = QUEUE.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        for event in events {
            dispatch(event);
        }
    }
    #[cfg(feature = "tray")]
    crate::tray::sync();
    if QUIT.load(Ordering::Acquire) {
        el.exit();
    }
}

/// Erst jetzt läuft die Ereignisschleife wirklich (macOS: nach `finishLaunching`).
fn started() {
    if START_HIDDEN.with(|h| h.get()) {
        // Unsichtbar ist es schon; `hide` erledigt den Rest (macOS: Dock, Wayland: minimieren).
        with_window(hide);
    } else {
        #[cfg(feature = "window-state")]
        with_window(crate::window_state::after_show);
    }
    #[cfg(feature = "tray")]
    crate::tray::start();
}

fn dispatch(event: Event) {
    match event {
        Event::ShowWindow => {
            with_window(show);
        }
        Event::HideWindow => {
            with_window(hide);
        }
        #[cfg(feature = "tray")]
        Event::Tray(e) => crate::tray::dispatch(e),
        #[cfg(feature = "notifications")]
        Event::Notification(a) => crate::notify::dispatch(a),
        #[cfg(feature = "single-instance")]
        Event::SecondInstance(args) => crate::single_instance::dispatch(args),
        #[cfg(feature = "deep-link")]
        Event::OpenUrl(url) => crate::deep_link::dispatch(url),
        #[cfg(feature = "global-shortcut")]
        Event::Shortcut(id) => crate::shortcut::dispatch(id),
    }
}

/// Die Ereignisschleife endet (auch bei ⌘Q über das App-Menü) oder der Updater startet neu:
/// Zustand sichern, aufräumen. Nur einmal je Prozess.
pub(crate) fn exiting() {
    static DONE: AtomicBool = AtomicBool::new(false);
    if !DONE.swap(true, Ordering::AcqRel) {
        run_exit_hooks();
        clean_up();
    }
}

/// `f` läuft einmal, wenn die App endet – auch bei ⌘Q über das App-Menü, nach dem `App::run()`
/// nicht mehr zurückkehrt (AppKit beendet den Prozess selbst), und vor dem Neustart durch den
/// Updater. Für Aufräumen, das nicht warten darf, z. B. Kindprozesse beenden. Auf dem UI-Thread
/// eintragen; die Haken laufen dort in ihrer Reihenfolge, vor dem Sichern des Fensterzustands.
pub fn on_exit(f: impl FnOnce() + 'static) {
    ON_EXIT.with_borrow_mut(|hooks| hooks.push(Box::new(f)));
}

fn run_exit_hooks() {
    for f in ON_EXIT.with_borrow_mut(std::mem::take) {
        call("Beenden", f);
    }
}

fn clean_up() {
    #[cfg(feature = "window-state")]
    crate::window_state::save();
    #[cfg(feature = "tray")]
    crate::tray::shutdown();
    #[cfg(feature = "single-instance")]
    crate::single_instance::release();
}

// ====================================================================== Hilfen für die Module

/// Ruft App-Code auf und fängt Panics ab (Fehlerhinweis statt Absturz, wie bei Klick-Handlern).
pub(crate) fn call(what: &str, f: impl FnOnce()) {
    if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        let msg = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown error".into());
        velt_ui::report_error(&format!("{what}: {msg}"));
    }
}

/// Läuft der Aufruf auf dem UI-Thread (vor dem Start: immer `true`)?
#[cfg_attr(not(any(feature = "tray", feature = "global-shortcut", feature = "notifications")), allow(dead_code))]
pub(crate) fn on_ui_thread() -> bool {
    UI_THREAD.get().is_none_or(|id| *id == std::thread::current().id())
}

/// Das Hauptfenster der App (nur auf dem UI-Thread und erst nach dem Erzeugen).
pub(crate) fn with_window<R>(f: impl FnOnce(&Window) -> R) -> Option<R> {
    let w = WINDOW.with(|w| w.borrow().clone())?;
    Some(f(&w))
}

/// Das Fenster, dessen Handler gerade läuft (`velt::current_window`) – sonst das Hauptfenster.
/// Elternfenster für Dialoge (Windows/Linux; macOS zeigt sie app-modal).
#[cfg_attr(any(not(feature = "dialogs"), target_os = "macos"), allow(dead_code))]
pub(crate) fn with_current_window<R>(f: impl FnOnce(&Window) -> R) -> Option<R> {
    let current = velt_ui::current_window();
    let extra = (!current.is_main())
        .then(|| EXTRA.with(|e| e.borrow().iter().find(|(h, ..)| *h == current).map(|(_, _, w)| w.clone())))
        .flatten();
    match extra {
        Some(w) => Some(f(&w)),
        None => with_window(f),
    }
}

/// Anzeigename: `App::name`, sonst der Titel aus `App::title` (ab dem Start), sonst die App-ID.
/// Für Benachrichtigungen, Tray-Tooltip, Autostart- und URL-Einträge, das macOS-App-Menü.
pub fn app_name() -> String {
    APP_NAME.lock().ok().and_then(|n| n.clone()).or_else(|| APP_TITLE.get().cloned()).unwrap_or_else(app_id)
}

/// Konfigurationsordner der App: `~/Library/Application Support/<id>` (macOS),
/// `%APPDATA%\<id>` (Windows), `$XDG_CONFIG_HOME/<id>` bzw. `~/.config/<id>` (Linux).
#[cfg_attr(not(feature = "window-state"), allow(dead_code))]
pub(crate) fn config_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os = "macos") {
        home()?.join("Library/Application Support")
    } else if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?)
    } else {
        match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
            Some(p) if p.is_absolute() => p,
            _ => home()?.join(".config"),
        }
    };
    Some(base.join(app_id()))
}

/// Datei ersetzen, ohne dass ein Absturz eine halbe Datei hinterlässt (temporäre Datei + rename).
#[cfg_attr(
    not(any(
        feature = "window-state",
        all(feature = "autostart", unix),
        all(feature = "deep-link", unix, not(target_os = "macos"))
    )),
    allow(dead_code)
)]
pub(crate) fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let write = || -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut tmp = path.as_os_str().to_owned();
        let nanos =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        tmp.push(format!(".tmp-{}-{nanos}", std::process::id()));
        let tmp = std::path::PathBuf::from(tmp);
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, path).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    };
    write().map_err(|e| format!("{}: {e}", path.display()))
}

/// Ein Argument für `Exec=` nach der Desktop-Entry-Spezifikation: harmlose Pfade bleiben, alles
/// andere in Anführungszeichen mit `\\"`, `\\$`, `` \\` `` und `\\\\`; `%` wird `%%`.
#[cfg(any(feature = "deep-link", feature = "autostart"))]
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
pub(crate) fn exec_quote(arg: &str) -> String {
    let plain = arg.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '+' | ','));
    if plain {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    for c in arg.chars() {
        match c {
            '"' | '`' | '$' => {
                out.push_str("\\\\");
                out.push(c);
            }
            '\\' => out.push_str("\\\\\\\\"),
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

/// Pfad, unter dem die App neu gestartet werden kann (AppImage: die `.AppImage`-Datei selbst).
#[cfg_attr(not(any(feature = "autostart", all(feature = "deep-link", not(target_os = "macos")))), allow(dead_code))]
pub(crate) fn launch_path() -> Result<PathBuf, String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(p) = std::env::var_os("APPIMAGE").filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(p));
    }
    std::env::current_exe().map_err(|e| format!("app path unknown: {e}"))
}

/// Läuft die App als macOS-`.app`-Bundle? Dann die Bundle-ID (sonst `None`: `cargo run`, `velt dev`).
#[cfg(target_os = "macos")]
pub(crate) fn macos_bundle_id() -> Option<String> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSString;
    // SAFETY: Klassenmethoden ohne Vorbedingungen; die zurückgegebenen Objekte gehören dem
    // Bundle (autoreleased) und werden nur gelesen.
    unsafe {
        let cls = AnyClass::get(c"NSBundle")?;
        let bundle: *mut AnyObject = msg_send![cls, mainBundle];
        if bundle.is_null() {
            return None;
        }
        let path: *const NSString = msg_send![bundle, bundlePath];
        let ident: *const NSString = msg_send![bundle, bundleIdentifier];
        if path.is_null() || ident.is_null() || !(*path).to_string().ends_with(".app") {
            return None;
        }
        Some((*ident).to_string())
    }
}

fn default_app_id() -> String {
    #[cfg(target_os = "macos")]
    if let Some(id) = macos_bundle_id() {
        return id;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "velt-app".into())
}

/// Nur `A-Z a-z 0-9 . - _` (Dateinamen, Registry, Mutex-Namen, AUMID), höchstens 96 Zeichen.
pub(crate) fn sanitize_id(id: &str) -> String {
    let s: String = id
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '-' })
        .take(96)
        .collect();
    let s = s.trim_matches(|c| c == '.' || c == '-').to_string();
    if s.is_empty() { "velt-app".into() } else { s }
}

/// macOS: Eine App mit verstecktem Fenster läuft weiter und reagiert aufs Dock.
///
/// AppKit beendet eine App ohne sichtbares Fenster sonst nach gut einer Sekunde selbst
/// (automatische Beendigung per Quit-Apple-Event) – beim ersten Verstecken wird das abgeschaltet.
/// Dazu kommt ein Handler für das Apple Event „reopen“ (Klick aufs Dock-Symbol, erneutes Öffnen im
/// Finder), der das Fenster wieder zeigt. AppKit setzt seinen eigenen in `finishLaunching`; ersetzt
/// wird er deshalb erst beim ersten Verstecken.
#[cfg(target_os = "macos")]
mod hidden {
    use std::cell::Cell;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, NSObject};
    use objc2::{AllocAnyThread, define_class, msg_send, sel};
    use objc2_foundation::NSString;

    const K_CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
    const K_AE_REOPEN_APPLICATION: u32 = u32::from_be_bytes(*b"rapp");

    thread_local! {
        static DONE: Cell<bool> = const { Cell::new(false) };
    }

    define_class!(
        // SAFETY: NSObject hat keine Anforderungen an Unterklassen; kein Drop, keine Ivars.
        #[unsafe(super(NSObject))]
        #[name = "VeltReopenHandler"]
        struct ReopenHandler;

        impl ReopenHandler {
            #[unsafe(method(handleReopenEvent:withReplyEvent:))]
            fn handle_reopen(&self, _event: *mut AnyObject, _reply: *mut AnyObject) {
                super::show_window();
            }
        }
    );

    /// Einmal je Prozess, auf dem Main-Thread, sobald das Fenster zum ersten Mal versteckt wird.
    pub(super) fn keep_running() {
        if DONE.with(|d| d.replace(true)) {
            return;
        }
        // SAFETY: Main-Thread; `processInfo` und `sharedAppleEventManager` sind Singletons. Der
        // Manager hält den Handler nicht, deshalb wird er absichtlich nie freigegeben.
        unsafe {
            if let Some(cls) = AnyClass::get(c"NSProcessInfo") {
                let info: *mut AnyObject = msg_send![cls, processInfo];
                if !info.is_null() {
                    let reason = NSString::from_str("Window hidden, the app keeps running");
                    let _: () = msg_send![info, disableAutomaticTermination: &*reason];
                }
            }
            let Some(cls) = AnyClass::get(c"NSAppleEventManager") else {
                return;
            };
            let manager: *mut AnyObject = msg_send![cls, sharedAppleEventManager];
            if manager.is_null() {
                return;
            }
            let handler: Retained<ReopenHandler> = msg_send![super(ReopenHandler::alloc().set_ivars(())), init];
            let _: () = msg_send![
                manager,
                setEventHandler: &*handler,
                andSelector: sel!(handleReopenEvent:withReplyEvent:),
                forEventClass: K_CORE_EVENT_CLASS,
                andEventID: K_AE_REOPEN_APPLICATION
            ];
            std::mem::forget(handler);
        }
    }
}

/// Kleine Registry-Hilfen für `HKEY_CURRENT_USER` (URL-Schemata, Autostart, Absender von
/// Benachrichtigungen) – nie Administratorrechte nötig.
#[cfg(windows)]
#[allow(dead_code)]
pub(crate) mod reg {
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_BINARY, REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE,
        RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW,
        RegDeleteTreeW, RegGetValueW, RegSetValueExW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn name_ptr(name: &Option<Vec<u16>>) -> *const u16 {
        name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr())
    }

    fn set(subkey: &str, name: Option<&str>, kind: REG_VALUE_TYPE, data: &[u8]) -> Result<(), String> {
        let key = wide(subkey);
        let name = name.map(wide);
        let mut hkey: HKEY = 0;
        // SAFETY: nullterminierte Zeichenketten; `hkey` wird nur bei Erfolg benutzt und geschlossen.
        unsafe {
            let rc = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut hkey,
                std::ptr::null_mut(),
            );
            if rc != ERROR_SUCCESS {
                return Err(format!("Registry HKCU\\{subkey}: error {rc}"));
            }
            let rc = RegSetValueExW(hkey, name_ptr(&name), 0, kind, data.as_ptr(), data.len() as u32);
            RegCloseKey(hkey);
            if rc != ERROR_SUCCESS {
                return Err(format!("Registry HKCU\\{subkey}: error {rc}"));
            }
        }
        Ok(())
    }

    /// Zeichenkette (`REG_SZ`) schreiben; `name: None` = Standardwert des Schlüssels.
    pub(crate) fn set_string(subkey: &str, name: Option<&str>, value: &str) -> Result<(), String> {
        let bytes: Vec<u8> = wide(value).iter().flat_map(|c| c.to_le_bytes()).collect();
        set(subkey, name, REG_SZ, &bytes)
    }

    pub(crate) fn set_binary(subkey: &str, name: &str, value: &[u8]) -> Result<(), String> {
        set(subkey, Some(name), REG_BINARY, value)
    }

    fn get(subkey: &str, name: Option<&str>, flags: u32) -> Option<Vec<u8>> {
        let key = wide(subkey);
        let name = name.map(wide);
        let mut len = 0u32;
        // SAFETY: erst Größe erfragen, dann in einen Puffer genau dieser Größe lesen.
        unsafe {
            let rc = RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name_ptr(&name),
                flags,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut len,
            );
            if rc != ERROR_SUCCESS {
                return None;
            }
            let mut buf = vec![0u8; len as usize];
            let rc = RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name_ptr(&name),
                flags,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            );
            if rc != ERROR_SUCCESS {
                return None;
            }
            buf.truncate(len as usize);
            Some(buf)
        }
    }

    pub(crate) fn get_string(subkey: &str, name: Option<&str>) -> Option<String> {
        let bytes = get(subkey, name, RRF_RT_REG_SZ)?;
        let wide: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
        Some(String::from_utf16_lossy(&wide[..end]))
    }

    pub(crate) fn get_dword(subkey: &str, name: &str) -> Option<u32> {
        let bytes = get(subkey, Some(name), RRF_RT_REG_DWORD)?;
        Some(u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?))
    }

    pub(crate) fn get_binary(subkey: &str, name: &str) -> Option<Vec<u8>> {
        get(subkey, Some(name), RRF_RT_REG_BINARY)
    }

    /// Wert löschen; fehlt er schon, ist das kein Fehler.
    pub(crate) fn delete_value(subkey: &str, name: &str) -> Result<(), String> {
        let (key, name) = (wide(subkey), wide(name));
        // SAFETY: nullterminierte Zeichenketten.
        let rc = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) };
        match rc {
            ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
            rc => Err(format!("Registry HKCU\\{subkey}: error {rc}")),
        }
    }

    /// Schlüssel samt Unterschlüsseln löschen; fehlt er schon, ist das kein Fehler.
    pub(crate) fn delete_tree(subkey: &str) -> Result<(), String> {
        let key = wide(subkey);
        // SAFETY: nullterminierte Zeichenkette.
        let rc = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) };
        match rc {
            ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
            rc => Err(format!("Registry HKCU\\{subkey}: error {rc}")),
        }
    }
}

/// Windows: Apps im dunklen Modus (`AppsUseLightTheme` = 0)? Vorgabe dunkel.
#[cfg(windows)]
pub(crate) fn windows_system_dark() -> bool {
    reg::get_dword("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme")
        .is_none_or(|v| v == 0)
}

// ====================================================================== Öffentliche API (`velt::os`)

/// Kennung der App (siehe `App::app_id`). Vor `App::app_id` bzw. vor dem Start die Ersatz-ID:
/// Bundle-ID (macOS-`.app`) oder Name der ausführbaren Datei.
pub fn app_id() -> String {
    if let Some(id) = APP_ID.lock().ok().and_then(|a| a.clone()) {
        return id;
    }
    let id = sanitize_id(&default_app_id());
    if let Ok(mut early) = EARLY_APP_ID.lock() {
        early.get_or_insert_with(|| id.clone());
    }
    id
}

/// Holt das Fenster nach vorn: sichtbar machen, aus dem Dock/der Taskleiste holen, fokussieren.
/// Aus jedem Thread aufrufbar. Unter Wayland erlaubt der Compositor kein Fokussieren.
pub fn show_window() {
    if with_window(show).is_none() {
        post(Event::ShowWindow);
    }
}

/// Versteckt das Fenster; die App läuft weiter (Tray, globale Tastenkürzel). Aus jedem Thread
/// aufrufbar. Unter macOS holt ein Klick aufs Dock-Symbol das Fenster zurück.
pub fn hide_window() {
    if with_window(hide).is_none() {
        post(Event::HideWindow);
    }
}

fn show(w: &Window) {
    // GPU schläft: erst wecken und zeichnen (im nächsten `before_wait`), sonst erschiene das
    // Fenster leer.
    if GPU_ASLEEP.with(|a| a.get()) {
        SHOW_DEFERRED.with(|d| d.set(true));
        crate::wake_ui();
        return;
    }
    w.set_visible(true);
    w.set_minimized(false);
    w.focus_window();
    if wayland(w) {
        // Wayland: Eine App darf sich nicht selbst nach vorn holen – der Compositor hebt sie hervor.
        w.request_user_attention(Some(winit::window::UserAttentionType::Informational));
    }
    // Fensterzustand: wieder mitschreiben; mit `App::start_hidden` erst jetzt maximieren.
    #[cfg(feature = "window-state")]
    crate::window_state::after_show(w);
}

fn hide(w: &Window) {
    #[cfg(feature = "window-state")]
    crate::window_state::before_hide(w);
    if wayland(w) {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            eprintln!("velt: Wayland does not let apps hide windows – the window is minimized instead");
        }
        w.set_minimized(true);
        return;
    }
    w.set_visible(false);
    #[cfg(target_os = "macos")]
    hidden::keep_running();
}

/// Läuft das Fenster unter Wayland? Dort gibt es weder Verstecken noch Nach-vorn-Holen.
#[cfg(all(unix, not(target_os = "macos")))]
fn wayland(w: &Window) -> bool {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    matches!(w.window_handle().map(|h| h.as_raw()), Ok(RawWindowHandle::Wayland(_)))
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
fn wayland(_: &Window) -> bool {
    false
}

/// Beendet die App ordentlich (Fensterzustand wird gespeichert, Tray entfernt). Aus jedem Thread.
pub fn quit() {
    QUIT.store(true, Ordering::Release);
    crate::wake_ui();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `on_exit`: jeder Haken einmal, in der Reihenfolge des Eintragens.
    #[test]
    fn exit_hooks_run_once_in_order() {
        let seen = std::rc::Rc::new(RefCell::new(Vec::new()));
        for i in 0..3 {
            let seen = seen.clone();
            on_exit(move || seen.borrow_mut().push(i));
        }
        run_exit_hooks();
        run_exit_hooks();
        assert_eq!(*seen.borrow(), vec![0, 1, 2]);
    }

    /// `os`-Aufrufe zwischen `App::app_id` und `run()` (Autostart, URL-Schema) sehen schon die ID.
    #[test]
    fn app_id_applies_before_run() {
        let _app = crate::App::new(|_cx| velt_ui::text("Notes")).app_id(" com.example.Notes! ");
        assert_eq!(app_id(), "com.example.Notes");
    }

    /// Der Anzeigename gilt sofort und ist vom Fenstertitel getrennt (Absender von Mitteilungen).
    #[test]
    fn app_name_is_separate_from_the_window_title() {
        let _app = crate::App::new(|_cx| velt_ui::text("Notes")).title("Breather – Einstellungen").name(" Breather\n");
        assert_eq!(app_name(), "Breather");
    }

    #[test]
    fn ids_are_safe_for_files_and_registry() {
        assert_eq!(sanitize_id("com.example.notes"), "com.example.notes");
        assert_eq!(sanitize_id(" My App! "), "My-App");
        assert_eq!(sanitize_id("../.."), "velt-app");
        assert_eq!(sanitize_id(""), "velt-app");
        assert_eq!(sanitize_id(&"x".repeat(300)).len(), 96);
    }

    #[cfg(any(feature = "deep-link", feature = "autostart"))]
    #[test]
    fn exec_arguments_follow_the_desktop_entry_spec() {
        assert_eq!(exec_quote("/opt/notes/bin/notes"), "/opt/notes/bin/notes");
        assert_eq!(exec_quote("/home/a b/100%/$x\"y"), "\"/home/a b/100%%/\\\\$x\\\\\"y\"");
        assert_eq!(exec_quote("/a\\b"), "\"/a\\\\\\\\b\"");
    }
}
