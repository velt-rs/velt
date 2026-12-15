//! Die UI-Laufzeit: baut (nur wenn nötig) neu, layoutet, zeichnet und verteilt Events.
//!
//! Frame-Pipeline:  Timer → Theme/Scroll-Physik → Build (nur bei Änderung) → Layout →
//! Paint (Federn, Hit-Regionen) → Hover-Abgleich. Kein Event + keine Animation = kein Frame.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};
use velt_core::{Edges, FxHashMap, Point, Rect, Size};
use velt_render::{GlyphAtlas, RenderStats, Scene};
use velt_text::TextSystem;

use crate::clipboard;
use crate::component;
use crate::element::{Element, Kind, resolve_text};
use crate::input::*;
use crate::inspector;
use crate::layout::{LayoutCx, PortalRef, arrange, layout_root, measure_free, reuse_layout_resolved_exits};
use crate::overlay::{Anchor, place_portal};
use crate::paint::{Ctx, PaintCx, paint};
use crate::state::{BAR_HIT, StateStore};
use crate::style::{Cursor, TextProps};
use crate::theme::{self, Theme};
use crate::window::{self, WindowHandle};

#[path = "devtools/ui_impl.rs"]
mod devtools_impl;

// Beim Aufruf ist das Signal bereits aktuell und frei für weitere Änderungen.
fn commit_input(info: &InputInfo, text: String) {
    if let Some(f) = &info.on_change {
        info.value.set(text.clone());
        guard("on_change", || f(&text));
    } else {
        info.value.set(text);
    }
}

const ROOT_ID: u64 = 0x5645_4c54; // "VELT"
const OVERLAY_ID: u64 = 0x494e_5350; // "INSP"

/// Zahlen für den Inspector (und für eigene Anzeigen).
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub fps: f32,
    /// CPU-Zeit des letzten Frames: Build + Layout + Paint + GPU-Submit.
    pub cpu_ms: f32,
    pub build_us: u32,
    pub layout_us: u32,
    /// Im Hauptbaum neu erzeugte virtuelle Zeilen dieses Frames.
    pub rows_built: u32,
    pub paint_us: u32,
    /// In diesem Frame aus dem Paint-Cache wiederholte Teilbäume.
    pub paint_replays: u32,
    pub render_us: u32,
    pub rebuilt: bool,
    pub elements: u32,
    pub regions: u32,
    pub instances: u32,
    pub draw_calls: u32,
    pub passes: u32,
    pub atlas_glyphs: u32,
    pub text_cached: u32,
    pub fonts: u32,
    pub font_ms: f32,
    pub startup_ms: f32,
    pub frame: u64,
    pub idle: bool,
}

/// Kontext für die View-Funktion.
pub struct Cx<'a> {
    stats: &'a FrameStats,
    viewport: Size,
    window: WindowMetrics,
    time: f32,
}

impl Cx<'_> {
    pub fn stats(&self) -> &FrameStats {
        self.stats
    }
    pub fn viewport(&self) -> Size {
        self.viewport
    }
    /// Echtzeit-Geometrie & Status des nativen Fensters (SafeArea, Traffic-Lights, Eckenradius …).
    pub fn window(&self) -> WindowMetrics {
        self.window
    }
    /// Sichere Ränder (Titelleiste/Ampeln, Notch, OS-Insets).
    pub fn safe_area(&self) -> Edges {
        self.window.safe_area
    }
    /// Exakte Position & Größe der Fenster-Buttons (macOS: Rot/Gelb/Grün).
    pub fn window_controls(&self) -> Rect {
        self.window.window_controls
    }
    /// Nativer Fenster-Eckenradius in pt (0 im Vollbild).
    pub fn corner_radius(&self) -> f32 {
        self.window.corner_radius
    }
    pub fn is_fullscreen(&self) -> bool {
        self.window.fullscreen
    }
    pub fn is_focused(&self) -> bool {
        self.window.focused
    }
    pub fn system_dark(&self) -> bool {
        self.window.system_dark
    }
    /// Sekunden seit Start.
    pub fn time(&self) -> f32 {
        self.time
    }
    pub fn theme(&self) -> Theme {
        theme::theme()
    }
}

/// Ein gestellter Timer.
struct TimerEntry {
    at: Instant,
    /// Fenster, in dessen Kontext er gestellt wurde.
    window: u32,
    /// Komponenten-Timer ([`crate::Timer`]) und Nummer dieses Laufs; 0 bei `set_timeout`.
    owner: u64,
    run: u64,
    /// Nummer des [`TimerHandle`] von `set_timeout`/`set_interval`; 0 bei Komponenten-Timern.
    handle: u64,
    f: Box<dyn FnOnce()>,
}

thread_local! {
    static TIMERS: RefCell<Vec<TimerEntry>> = const { RefCell::new(Vec::new()) };
    /// Komponenten-Timer (`use_timer`): Besitzer → Nummer des gestellten Laufs (0 = keiner). Nur
    /// dieser Lauf darf feuern; fehlt der Besitzer, ist er mit seiner Komponente verschwunden.
    static OWNED_TIMERS: RefCell<FxHashMap<u64, u64>> = RefCell::new(FxHashMap::default());
    static NEXT_TIMER_ID: Cell<u64> = const { Cell::new(1) };
    /// Laufende `set_interval`-Timer (Handle-Nummern); `cancel` nimmt sie heraus.
    static LIVE_INTERVALS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    /// Ein Bit je Fenster (Nummer modulo 64): dieses Fenster will den nächsten Frame. Teilen sich
    /// zwei offene Fenster ein Bit, zeichnet eines schlimmstenfalls einen Frame zu viel.
    static WANT_FRAME: Cell<u64> = const { Cell::new(0) };
    /// Fenster-Aktionen mit dem Fenster, für das sie gedacht sind.
    static ACTIONS: RefCell<Vec<(u32, WindowAction)>> = const { RefCell::new(Vec::new()) };
    /// Inspector umschalten – in diesem Fenster.
    static TOGGLE_INSPECTOR: Cell<Option<u32>> = const { Cell::new(None) };
    static WINDOW_METRICS: Cell<WindowMetrics> = Cell::new(WindowMetrics::default());
    /// Gehaltene Modifier-Tasten ([`held_modifiers`]).
    static HELD: velt_core::Signal<Modifiers> = velt_core::Signal::new(Modifiers::default());
    static FOCUS_REQUEST: RefCell<Option<String>> = const { RefCell::new(None) };
    /// `focus_end`: Schreibmarke ans Ende des Textfelds setzen.
    static FOCUS_END: Cell<bool> = const { Cell::new(false) };
    /// Aus `on_paste` gesetzt (`paste_instead`): diesen Text statt der Zwischenablage einfügen.
    static PASTE_INSTEAD: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Ebenen über jeder App (`add_root_layer`).
    static ROOT_LAYERS: RefCell<Vec<(&'static str, LayerFn)>> = const { RefCell::new(Vec::new()) };
}

#[inline]
fn frame_bit(handle: u32) -> u64 {
    1u64 << (handle & 63)
}

/// Aktuelle Fenster-Metriken (SafeArea, Traffic-Lights, Eckenradius, Fokus, Vollbild) – im Build
/// und in Handlern die des Fensters, um das es gerade geht.
pub fn window_metrics() -> WindowMetrics {
    WINDOW_METRICS.with(|m| m.get())
}

/// Gerade gehaltene Modifier-Tasten (⌘, ⇧, ⌥, Strg) – reaktiv: was das im Build liest, baut sich
/// beim Drücken und Loslassen neu. Für Hinweise, die nur bei gehaltener Taste erscheinen, etwa
/// Ziffern an Listenzeilen, solange ⌘ gedrückt ist.
pub fn held_modifiers() -> Modifiers {
    HELD.with(|h| h.get())
}

/// Für [`window::Scope`]: Metriken des betretenen Fensters setzen; liefert die vorigen, falls sie
/// sich unterscheiden (sonst bleibt alles, wie es ist).
pub(crate) fn swap_window_metrics(m: WindowMetrics) -> Option<WindowMetrics> {
    WINDOW_METRICS.with(|w| {
        let prev = w.get();
        if prev == m {
            None
        } else {
            w.set(m);
            Some(prev)
        }
    })
}

/// Inspector ein-/ausblenden (wie ⇧⌘I bzw. Strg+Umschalt+I oder F12) – im aktuellen Fenster.
pub fn toggle_inspector() {
    TOGGLE_INSPECTOR.with(|t| t.set(Some(window::current_raw())));
    request_frame();
}

/// Funktion nach `after` auf dem UI-Thread ausführen. Ändert sie ein Signal, baut der nächste Frame
/// neu; die Shell wacht zur Fälligkeit auf (Fenster und headless), auch ohne Eingabe. Läuft im
/// Kontext des Fensters, in dem sie gestellt wurde ([`crate::current_window`]).
///
/// Der Timer gehört der App: Er läuft auch, wenn die Komponente, die ihn gestellt hat, schon
/// verschwunden ist (Schreiben auf ihren freigegebenen Zustand bleibt dann wirkungslos). Was mit
/// einer Komponente verfallen oder sich abbrechen lassen soll, stellt [`crate::use_timer`].
///
/// Das Ergebnis ist ein [`TimerHandle`]: `cancel()` nimmt den Timer zurück. Wer es verwirft,
/// bricht nichts ab – der Timer läuft trotzdem.
pub fn set_timeout(after: Duration, f: impl FnOnce() + 'static) -> TimerHandle {
    let id = next_timer_id();
    push_entry(velt_core::clock::now() + after, 0, 0, id, Box::new(f));
    TimerHandle::new(id)
}

/// `f` alle `every` auf dem UI-Thread ausführen, bis [`TimerHandle::cancel`] – erster Lauf nach
/// `every`. Läuft im Kontext des Fensters, in dem es gestellt wurde, und folgt der virtuellen Uhr
/// in Tests. Höchstens ein Lauf je Frame; war die App länger blockiert (Ruhezustand), wird nicht
/// nachgeholt, sondern ab jetzt weitergezählt. `every` unter 1 ms gilt als 1 ms.
///
/// Wie bei [`set_timeout`] gehört das Intervall der App: Verwerfen des Handles bricht es nicht
/// ab. Für ein Intervall, das mit einer Komponente enden soll, das Handle in ihrem Zustand halten
/// und beim Abbau abbrechen – oder `use_timer()` in jedem Lauf neu stellen.
pub fn set_interval(every: Duration, f: impl FnMut() + 'static) -> TimerHandle {
    let id = next_timer_id();
    let every = every.max(Duration::from_millis(1));
    let _ = LIVE_INTERVALS.try_with(|l| l.borrow_mut().push(id));
    arm_interval(id, velt_core::clock::now() + every, every, Rc::new(RefCell::new(f)));
    TimerHandle::new(id)
}

/// Nächsten Lauf eines Intervalls stellen. Der Folgelauf wird vor `f` gestellt: `cancel()` in
/// `f` nimmt ihn wieder zurück, und eine Panik in `f` beendet das Intervall nicht.
fn arm_interval(id: u64, at: Instant, every: Duration, f: Rc<RefCell<dyn FnMut()>>) {
    let run = move || {
        if !interval_live(id) {
            return;
        }
        let now = velt_core::clock::now();
        let next = if at + every > now { at + every } else { now + every };
        arm_interval(id, next, every, f.clone());
        if let Ok(mut f) = f.try_borrow_mut() {
            f();
        }
    };
    push_entry(at, 0, 0, id, Box::new(run));
}

fn interval_live(id: u64) -> bool {
    LIVE_INTERVALS.try_with(|l| l.borrow().contains(&id)).unwrap_or(false)
}

/// Griff auf einen Timer aus [`set_timeout`] oder [`set_interval`].
///
/// `Copy` und an den UI-Thread gebunden, wie ein Signal: in Signale oder Closures legen und von
/// dort abbrechen. **Verwerfen bricht nichts ab** – ein Timer, dessen Handle niemand hält, läuft
/// wie bisher. Für Timer, die mit einer Komponente enden sollen: [`crate::use_timer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimerHandle {
    id: u64,
    _ui_thread: std::marker::PhantomData<Rc<()>>,
}

impl TimerHandle {
    fn new(id: u64) -> Self {
        TimerHandle { id, _ui_thread: std::marker::PhantomData }
    }

    /// Timer zurücknehmen: ein `set_timeout` läuft nicht mehr, ein `set_interval` hört auf –
    /// auch aus seinem eigenen Lauf heraus. Schon gelaufen oder abgebrochen: nichts.
    pub fn cancel(&self) {
        let id = self.id;
        let _ = LIVE_INTERVALS.try_with(|l| l.borrow_mut().retain(|&i| i != id));
        // Erst nach dem Herausnehmen fallen lassen: ein `Drop` der Captures darf neue Timer stellen.
        let gone: Vec<TimerEntry> =
            TIMERS.try_with(|t| t.borrow_mut().extract_if(.., |e| e.handle == id).collect()).unwrap_or_default();
        drop(gone);
    }

    /// Steht noch ein Lauf aus? `set_timeout`: bis er gelaufen oder abgebrochen ist;
    /// `set_interval`: bis zum Abbruch.
    pub fn is_pending(&self) -> bool {
        let id = self.id;
        interval_live(id) || TIMERS.try_with(|t| t.borrow().iter().any(|e| e.handle == id)).unwrap_or(false)
    }
}

fn push_entry(at: Instant, owner: u64, run: u64, handle: u64, f: Box<dyn FnOnce()>) {
    let window = window::current_raw();
    let _ = TIMERS.try_with(|t| t.borrow_mut().push(TimerEntry { at, window, owner, run, handle, f }));
}

fn next_timer_id() -> u64 {
    NEXT_TIMER_ID.with(|n| {
        let id = n.get();
        n.set(id + 1);
        id
    })
}

/// Neuer Komponenten-Timer (`use_timer`), noch ohne gestellten Lauf.
pub(crate) fn new_timer_owner() -> u64 {
    let id = next_timer_id();
    OWNED_TIMERS.with(|o| o.borrow_mut().insert(id, 0));
    id
}

/// Lauf eines Komponenten-Timers stellen; ein schon gestellter verfällt. Ist der Besitzer schon
/// abgeräumt (Komponente weg), passiert nichts.
pub(crate) fn start_owned_timer(owner: u64, after: Duration, f: Box<dyn FnOnce()>) {
    let run = next_timer_id();
    let live = OWNED_TIMERS.try_with(|o| o.borrow_mut().get_mut(&owner).map(|r| *r = run).is_some()).unwrap_or(false);
    if live {
        let replaced = take_timers_of(owner);
        push_entry(velt_core::clock::now() + after, owner, run, 0, f);
        // Ein `Drop` der alten Captures kann den neuen Lauf erneut ändern.
        drop(replaced);
    }
}

/// Gestellten Lauf eines Komponenten-Timers zurücknehmen.
pub(crate) fn cancel_owned_timer(owner: u64) {
    let _ = OWNED_TIMERS.try_with(|o| {
        if let Some(r) = o.borrow_mut().get_mut(&owner) {
            *r = 0;
        }
    });
    drop(take_timers_of(owner));
}

/// Ist ein Lauf dieses Komponenten-Timers gestellt (und noch nicht gelaufen)?
pub(crate) fn owned_timer_pending(owner: u64) -> bool {
    OWNED_TIMERS.try_with(|o| o.borrow().get(&owner).is_some_and(|r| *r != 0)).unwrap_or(false)
}

/// Komponente weg: ihr Timer verfällt für immer, späteres `start` stellt nichts mehr.
pub(crate) fn retire_timer_owner(owner: u64) {
    let _ = OWNED_TIMERS.try_with(|o| o.borrow_mut().remove(&owner));
    drop(take_timers_of(owner));
}

/// Einträge dieses Besitzers aus der Liste nehmen (ohne Allokation, wenn keiner da ist).
fn take_timers_of(owner: u64) -> Vec<TimerEntry> {
    TIMERS.try_with(|t| t.borrow_mut().extract_if(.., |e| e.owner == owner).collect()).unwrap_or_default()
}

/// Frühester gestellter Timer (aller Fenster). Timer gehören der App, nicht einem Frame: Die Shell
/// hält diese Frist auch dann gestellt, wenn ein Fenster gerade zeichnen will – ein verdecktes
/// Fenster bekommt evtl. nie ein `RedrawRequested`.
#[doc(hidden)]
pub fn next_timer() -> Option<Instant> {
    TIMERS.with(|t| t.borrow().iter().map(|e| e.at).min())
}

/// Nächsten Frame anfordern (ohne Rebuild) – für das aktuelle Fenster.
pub fn request_frame() {
    let bit = frame_bit(window::current_raw());
    WANT_FRAME.with(|w| w.set(w.get() | bit));
}

/// Tastaturfokus auf das Element mit dieser `.test_id(..)` legen – im nächsten Frame, also auch
/// aus einem Handler heraus: `button("Umbenennen").on_click(|_| focus("name"))`. Ist das Element
/// selbst nicht fokussierbar, bekommt das erste fokussierbare darin den Fokus (das Textfeld in
/// `search_input(..)`). Gibt es keins, steht eine Warnung im Log. Beim Erscheinen: `.autofocus()`.
pub fn focus(test_id: &str) {
    FOCUS_REQUEST.with(|f| *f.borrow_mut() = Some(test_id.to_string()));
    request_frame();
}

/// Wie [`focus`], setzt bei einem Textfeld aber zusätzlich die Schreibmarke ans Ende – auch wenn
/// es den Fokus schon hat. Für Text, den die App selbst einsetzt (Vervollständigen, Vorlagen).
pub fn focus_end(test_id: &str) {
    FOCUS_END.with(|f| f.set(true));
    focus(test_id);
}

/// Aus einem `on_paste`-Handler heraus: statt der Zwischenablage `text` einfügen – an der
/// Schreibmarke, eine Auswahl ersetzend, mit Rückgängig, wie getippt. Etwa einen Platzhalter
/// „[Bild 1.png]“ für ein Bild, das die App selbst anhängt. Gilt nur, wenn der Handler `true`
/// zurückgibt; außerhalb von `on_paste` bewirkt es nichts.
pub fn paste_instead(text: &str) {
    PASTE_INSTEAD.with(|p| *p.borrow_mut() = Some(text.to_string()));
}

/// Baut eine Ebene über der App (`add_root_layer`).
type LayerFn = fn() -> Option<Element>;

/// Eine Ebene über jeder App, ohne dass die App sie einhängt – so erscheint der Toast-Stapel aus
/// velt-kit. `build` läuft nach jedem Aufbau der View; ihr Element hängt als letztes Kind an der
/// Wurzel (ein Portal oder versteckt, damit es dort keinen Platz einnimmt). `None` = gerade
/// nichts. Je `key` einmal; weitere Aufrufe ändern nichts.
pub fn add_root_layer(key: &'static str, build: fn() -> Option<Element>) {
    let added = ROOT_LAYERS.with(|l| {
        let mut l = l.borrow_mut();
        let new = !l.iter().any(|(k, _)| *k == key);
        if new {
            l.push((key, build));
        }
        new
    });
    if added {
        request_rebuild();
    }
}

/// Angemeldete Ebenen an die frisch gebaute Wurzel hängen (ohne Allokation, wenn keine da sind).
fn append_root_layers(root: &mut Element) {
    let n = ROOT_LAYERS.with(|l| l.borrow().len());
    for i in 0..n {
        let Some((key, build)) = ROOT_LAYERS.with(|l| l.borrow().get(i).copied()) else { break };
        if let Some(layer) = build() {
            root.children.push(layer.key(key));
        }
    }
}

/// View im nächsten Frame neu bauen (für Dauer-Animationen, die vom Build abhängen).
pub fn request_rebuild() {
    velt_core::mark_dirty();
}

/// Fenster-Aktion auslösen (z. B. aus einem Button) – für das Fenster, in dem der Handler läuft
/// (außerhalb jedes Fensters: das Hauptfenster).
pub fn window_action(a: WindowAction) {
    push_window_action(window::current_raw(), a);
}

pub(crate) fn push_window_action(handle: u32, a: WindowAction) {
    ACTIONS.with(|q| q.borrow_mut().push((handle, a)));
}

// ------------------------------------------------------------------ Absturzsicherheit

type ErrorHook = Rc<dyn Fn(&str)>;

thread_local! {
    static ERRORS: RefCell<Vec<(String, Instant)>> = const { RefCell::new(Vec::new()) };
    static ERROR_HOOK: RefCell<Option<ErrorHook>> = const { RefCell::new(None) };
}

static PANIC_HOOK: std::sync::Once = std::sync::Once::new();
static LAST_PANIC_AT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Diagnosen aus `velt-core` (Signal nach `dispose` gesetzt, `Signal::new` im View) ins Log.
fn signal_diagnostic(level: velt_core::signal::Diag, msg: &str) {
    let level = match level {
        velt_core::signal::Diag::Debug => crate::devtools::Level::Debug,
        velt_core::signal::Diag::Warn => crate::devtools::Level::Warn,
    };
    crate::devtools::log::log(level, "state", msg);
}

fn install_panic_hook() {
    PANIC_HOOK.call_once(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if let Some(loc) = info.location()
                && let Ok(mut g) = LAST_PANIC_AT.lock()
            {
                *g = Some(format!("{}:{}", loc.file(), loc.line()));
            }
            if devtools_impl::on_panic(info) {
                prev(info);
            }
        }));
    });
}

/// Führt App-Code (Handler, Timer, View) aus und fängt Panics ab: statt die ganze App
/// zu beenden, erscheint unten ein Fehlerhinweis und das Fenster bleibt bedienbar.
/// Wirkt mit `panic = "unwind"` (Velt-Standard); mit `panic = "abort"` beendet Rust sofort.
pub(crate) fn guard<R>(what: &str, f: impl FnOnce() -> R) -> Option<R> {
    let target = crate::devtools::take_target(what);
    crate::devtools::enter_guard();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    crate::devtools::leave_guard();
    match result {
        Ok(r) => Some(r),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown error".into());
            let at = LAST_PANIC_AT.lock().ok().and_then(|mut g| g.take());
            let text = match &at {
                Some(at) => format!("{what}: {msg} ({at})"),
                None => format!("{what}: {msg}"),
            };
            devtools_impl::caught(what, msg, at, text, target);
            None
        }
    }
}

/// Fehler melden: erscheint als Hinweis im Fenster und geht an den eigenen Fehler-Hook.
pub fn report_error(msg: &str) {
    crate::devtools::log::log(crate::devtools::Level::Error, "error", msg);
    ERRORS.with(|e| {
        let mut e = e.borrow_mut();
        e.push((msg.to_string(), velt_core::clock::now()));
        let n = e.len();
        if n > 3 {
            e.drain(..n - 3);
        }
    });
    notify_error_hook(msg);
    request_frame();
}

/// Eigene Fehlerbehandlung für gemeldete Fehler, abgefangene Panics und fatale Startfehler.
pub fn set_error_hook(f: impl Fn(&str) + 'static) {
    ERROR_HOOK.with(|h| *h.borrow_mut() = Some(Rc::new(f)));
}

/// Shell: Startfehler an die App melden, auch wenn noch kein Fenster gezeichnet werden kann.
#[doc(hidden)]
pub fn notify_error_hook(msg: &str) {
    if let Some(h) = ERROR_HOOK.with(|h| h.borrow().clone()) {
        h(msg);
    }
}

const ERROR_SHOW: Duration = Duration::from_secs(8);

fn error_banner(msgs: &[String], t: Theme) -> Element {
    use crate::element::{col, row, text};
    col()
        .w(420.0)
        .p(12.0)
        .gap(4.0)
        .squircle(t.radius_lg())
        .bg(t.popover)
        .hairline(t.destructive.fade(0.55))
        .shadows(t.shadow_lg())
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(crate::icons::icon(crate::icons::Icon::Info).icon_size(14.0).color(t.destructive))
                .child(
                    text(crate::i18n::tr_or("error.caught", "Fehler abgefangen – die App läuft weiter"))
                        .font_size(12.5)
                        .semibold()
                        .color(t.popover_foreground),
                ),
        )
        .children(msgs.iter().map(|m| text(m.as_str()).font_size(11.5).color(t.muted_foreground)))
}

struct Pressed {
    id: u64,
    region: HitRegion,
    start: Point,
    last: Point,
    clicks: u32,
}

/// Verschwundenes Element mit `.exit(..)`: bleibt als „Geist“ liegen und blendet aus.
struct Ghost {
    el: Element,
    ctx: Ctx,
    opacity: velt_core::Animated<f32>,
    scale: velt_core::Animated<f32>,
    offset: velt_core::Animated<Point>,
    alive: bool,
}

impl Ghost {
    fn new(mut el: Element, ctx: Ctx, exit: crate::element::Exit, salt: u64) -> Self {
        salt_ids(&mut el, salt | 1);
        let spring = exit.spring;
        let mut opacity = velt_core::Animated::new(1.0, spring);
        let mut scale = velt_core::Animated::new(1.0, spring);
        let mut offset = velt_core::Animated::new(Point::ZERO, spring);
        opacity.set_target(exit.to.opacity);
        scale.set_target(exit.to.scale);
        offset.set_target(exit.to.offset);
        Self { el, ctx, opacity, scale, offset, alive: true }
    }

    fn step(&mut self, dt: f32) -> bool {
        let mut moving = self.opacity.step(dt);
        moving |= self.scale.step(dt);
        moving |= self.offset.step(dt);
        self.alive = moving;
        moving
    }

    fn visual(&self) -> (f32, f32, Point) {
        (self.opacity.value(), self.scale.value(), self.offset.value())
    }
}

/// Eigene Ids für Geister, damit sie nicht mit neu erschienenen Elementen an derselben Stelle
/// (gleiche Pfad-Id) um Zustand (Federn, Eingabe) kollidieren.
fn salt_ids(el: &mut Element, salt: u64) {
    el.id = velt_core::combine(el.id, salt);
    for c in &mut el.children {
        salt_ids(c, salt);
    }
}

/// Scrollbereich einer laufenden Trackpad-Geste – mit allem, was ihr Ende braucht, auch wenn der
/// Bereich inzwischen nicht mehr gezeichnet wird.
#[derive(Clone, Copy)]
struct ScrollTarget {
    id: u64,
    horizontal: bool,
    virtual_list: bool,
    /// Nur vorläufig (Geste ohne Bewegung): das erste Delta wählt den Bereich nach seiner Achse.
    provisional: bool,
}

pub struct Ui {
    pub text: TextSystem,
    store: StateStore,
    root: Option<Element>,
    overlay: Option<Element>,
    portals: Vec<PortalRef>,
    /// Alle in diesem Frame gezeichneten Portale inkl. verschachtelter (Combobox im Dialog …),
    /// in Zeichenreihenfolge – für den Screenreader-Baum.
    painted_portals: Vec<PortalRef>,
    portal_anchors: FxHashMap<u64, Rect>,
    painted: FxHashMap<u64, Rect>,
    /// Screenreader aktiv: alle gezeichneten Rechtecke für den Semantik-Baum mitschreiben.
    a11y_active: bool,
    regions: Vec<HitRegion>,
    /// Index der ersten Hit-Region des obersten modalen Portals (Dialog, Sheet, Palette):
    /// Tab/Enter bleiben darin gefangen.
    modal_start: Option<usize>,
    /// Inhalts-ID des offenen Modals und der Fokus von vorher (wird beim Schließen zurückgegeben).
    modal_id: Option<u64>,
    modal_focus_pending: bool,
    focus_before_modal: Option<u64>,
    key_handlers: Vec<crate::element::KeyFn>,
    hovered: Vec<u64>,
    /// Wiederverwendete Puffer für Hit-Kette und Hover-IDs (keine Allokation je Frame).
    hover_chain: Vec<usize>,
    hover_ids: Vec<u64>,
    hover_tip: Option<(u64, Rc<str>, Rect, Instant)>,
    pointer: Option<Point>,
    pressed: Option<Pressed>,
    /// Ein gelungener Build wartet aufs Abräumen des Zustands, den er nicht mehr abgefragt hat.
    /// Solange die Maus gedrückt ist, wartet es weiter: Die Drag-Handler der gedrückten Region
    /// stammen evtl. aus dem alten Baum und lesen dessen Zustand bis zum Loslassen.
    sweep_due: bool,
    focused: Option<u64>,
    /// Textfeld mit `on_blur`, das zuletzt den Fokus hatte (für `on_blur` beim Verlassen).
    blur_watch: Option<(u64, crate::element::SubmitFn, velt_core::Signal<String>)>,
    /// Zuletzt an `on_focus` gemeldeter Fokus – mit dem Handler, der das `false` bekommt.
    focus_seen: Option<(u64, Option<crate::element::HoverFn>)>,
    /// Scrollbereich der laufenden Trackpad-Geste.
    scroll_latch: Option<ScrollTarget>,
    /// Wann die Finger zuletzt eine Trackpad-Geste beendet haben (für die Schwung-Erkennung).
    scroll_lifted: Option<Instant>,
    /// Das System liefert gerade Schwung nach (Finger sind weg).
    scroll_momentum: bool,
    /// Die laufende Fingergeste hat bewegt (nur dann kann Schwung folgen).
    scroll_moved: bool,
    /// Gezogener Daumen einer Scrollleiste: Bereich und Griffpunkt im Daumen (pt entlang der Achse).
    scroll_drag: Option<(ScrollTarget, f32)>,
    /// Scrollbereich, über dessen Leiste der Zeiger steht.
    bar_hover: Option<u64>,
    /// `.autofocus()`-Elemente dieses und des letzten Frames (nur neu erschienene bekommen Fokus).
    autofocus_now: Vec<(u64, Option<u64>)>,
    autofocus_prev: Vec<u64>,
    modifiers: Modifiers,
    cursor: Cursor,
    viewport: Size,
    scale: f32,
    window: WindowMetrics,
    last_frame: Option<Instant>,
    animating: bool,
    needs_paint: bool,
    needs_layout: bool,
    resized: bool,
    wakeup: Option<Instant>,
    start: Instant,
    /// Inspector-Overlay (⇧⌘I bzw. Strg+Umschalt+I / F12).
    pub inspector: bool,
    /// Layout-Rahmen aller Elemente (⇧⌘B bzw. Strg+Umschalt+B).
    pub debug_bounds: bool,
    /// Feste Zeitschritte (Headless/Tests: deterministische Animationen).
    pub fixed_dt: Option<f32>,
    stats: FrameStats,
    history: VecDeque<f32>,
    stamps: VecDeque<Instant>,
    last_click: Option<(Instant, u64, u32)>,
    actions: Vec<WindowAction>,
    hot_gen: u64,
    /// Welches Fenster diese UI ist (Hauptfenster: [`WindowHandle::MAIN`]).
    handle: WindowHandle,
    /// `velt_core::dirty_epoch()` beim letzten Build: jede Änderung danach baut neu.
    seen_epoch: u64,
    seen_broadcast: u64,
    window_reads: Option<Vec<(u32, u64)>>,
    checked_epoch: Cell<u64>,
    /// Theme-Stand beim letzten Build (ein anderes Fenster kann die Überblendung treiben).
    theme_rev: u64,
    /// Fensterbezogener Grund zum Neubau (Größe, Metriken) – betrifft andere Fenster nicht.
    force_rebuild: bool,
    /// Hook-Zustand eines weiteren Fensters; das Hauptfenster nutzt den des Threads.
    hooks: Option<component::Parked>,
    /// Exit-Animationen: Kontext der Elemente mit `.exit(..)` beim letzten Zeichnen.
    exit_env: FxHashMap<u64, Ctx>,
    /// Laufende Exit-Geister (werden nach dem Baum gezeichnet).
    ghosts: Vec<Ghost>,
    ghost_seq: u64,
    /// Automatische Paint-Replay-Grenzen.
    paint_cache: crate::paint_cache::PaintCache,
    /// Der Baum enthielt schon einmal `.exit(..)` – beim Übernehmen Geister sammeln.
    tree_may_have_exits: bool,
}

/// Füllt die Eltern-Kette einer Hit-Region von oben nach unten in einen wiederverwendeten Puffer.
fn chain_into(regions: &[HitRegion], top: Option<usize>, out: &mut Vec<usize>) {
    let mut c = top;
    while let Some(i) = c {
        out.push(i);
        c = regions[i].parent;
    }
}

impl Ui {
    pub fn new(text: TextSystem) -> Self {
        install_panic_hook();
        velt_core::signal::set_diagnostics(Some(signal_diagnostic));
        let mut stats = FrameStats { fonts: text.font_count() as u32, font_ms: text.load_ms, ..Default::default() };
        stats.idle = true;
        Self {
            text,
            store: StateStore::default(),
            root: None,
            overlay: None,
            portals: Vec::new(),
            painted_portals: Vec::new(),
            portal_anchors: FxHashMap::default(),
            painted: FxHashMap::default(),
            a11y_active: false,
            regions: Vec::new(),
            modal_start: None,
            modal_id: None,
            modal_focus_pending: false,
            focus_before_modal: None,
            key_handlers: Vec::new(),
            hovered: Vec::new(),
            hover_chain: Vec::new(),
            hover_ids: Vec::new(),
            hover_tip: None,
            pointer: None,
            pressed: None,
            focused: None,
            blur_watch: None,
            focus_seen: None,
            sweep_due: false,
            scroll_latch: None,
            scroll_lifted: None,
            scroll_momentum: false,
            scroll_moved: false,
            scroll_drag: None,
            bar_hover: None,
            autofocus_now: Vec::new(),
            autofocus_prev: Vec::new(),
            modifiers: Modifiers::default(),
            cursor: Cursor::Default,
            viewport: Size::new(800.0, 600.0),
            scale: 1.0,
            window: WindowMetrics::default(),
            last_frame: None,
            animating: false,
            needs_paint: true,
            needs_layout: true,
            resized: false,
            wakeup: None,
            start: velt_core::clock::now(),
            inspector: false,
            debug_bounds: false,
            fixed_dt: None,
            stats,
            history: VecDeque::with_capacity(160),
            stamps: VecDeque::with_capacity(256),
            last_click: None,
            actions: Vec::new(),
            hot_gen: velt_core::hot::generation(),
            handle: WindowHandle::MAIN,
            seen_epoch: 0,
            seen_broadcast: 0,
            window_reads: None,
            checked_epoch: Cell::new(0),
            theme_rev: 0,
            force_rebuild: false,
            hooks: None,
            exit_env: FxHashMap::default(),
            ghosts: Vec::new(),
            ghost_seq: 0,
            paint_cache: crate::paint_cache::PaintCache::default(),
            tree_may_have_exits: false,
        }
    }

    /// UI für ein weiteres Fenster (von der Shell bzw. dem Test-Werkzeug): eigener Hook-Zustand
    /// und eigene Element-IDs, damit sich gleich gebaute Fenster nichts teilen.
    pub fn for_window(text: TextSystem, handle: WindowHandle) -> Self {
        let mut ui = Self::new(text);
        if !handle.is_main() {
            ui.handle = handle;
            ui.hooks = Some(component::Parked::new(velt_core::combine(ROOT_ID, handle.index() as u64)));
        }
        ui
    }

    /// Welches Fenster diese UI ist.
    pub fn window_handle(&self) -> WindowHandle {
        self.handle
    }

    /// Kontext dieses Fensters für Handler, View und Timer ([`crate::current_window`]).
    fn scope(&self) -> window::Scope {
        window::Scope::enter(self.handle, self.window)
    }

    /// IDs fester Wurzeln (Baum, Inspector, Tooltip, Fehlerhinweis): im Hauptfenster fest
    /// (Golden-Files, gemerkte IDs), in weiteren Fenstern davon abgeleitet – gleiche Bäume in zwei
    /// Fenstern bekommen verschiedene IDs.
    fn id_base(&self, id: u64) -> u64 {
        if self.handle.is_main() { id } else { velt_core::combine(id, self.handle.index() as u64) }
    }

    // ------------------------------------------------------------------ Zustand

    pub fn set_viewport(&mut self, size: Size, scale: f32) {
        if size != self.viewport || scale != self.scale {
            self.resized = true;
            self.needs_paint = true;
            self.needs_layout = true;
            self.force_rebuild = true;
        }
        self.viewport = size;
        self.scale = scale;
    }

    /// Aktualisiert Echtzeit-Fenstermetriken (SafeArea, Traffic-Lights, Eckenradius, Fokus, Vollbild).
    pub fn set_window_metrics(&mut self, m: WindowMetrics) {
        if m != self.window {
            self.window = m;
            // Global nur, wenn gerade dieses Fenster dran ist (bzw. es das Hauptfenster ist).
            if window::current_raw() == self.handle.index() {
                WINDOW_METRICS.with(|w| w.set(m));
            }
            self.needs_layout = true;
            self.needs_paint = true;
            self.force_rebuild = true;
        }
    }

    pub fn window_metrics(&self) -> WindowMetrics {
        self.window
    }

    pub fn viewport(&self) -> Size {
        self.viewport
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    fn state_changed(&self) -> bool {
        let epoch = velt_core::dirty_epoch();
        if epoch == self.seen_epoch || epoch == self.checked_epoch.get() {
            return false;
        }
        if self.seen_broadcast != velt_core::signal::broadcast_epoch()
            || self.window_reads.as_ref().is_none_or(|deps| velt_core::deps_changed(deps))
        {
            return true;
        }
        // Unbeteiligtes Fenster: auch spätere Abfragen im Leerlauf sind wieder O(1).
        self.checked_epoch.set(epoch);
        false
    }

    /// Muss ein Frame gezeichnet werden?
    pub fn needs_frame(&self) -> bool {
        let me = self.handle.index();
        self.needs_paint
            || self.animating
            || self.root.is_none()
            || self.force_rebuild
            || self.state_changed()
            || theme::revision() != self.theme_rev
            || velt_core::wake::rebuild_pending()
            || velt_core::hot::generation() != self.hot_gen
            || WANT_FRAME.with(|w| w.get() & frame_bit(me) != 0)
            || ACTIONS.with(|a| a.borrow().iter().any(|(h, _)| *h == me))
    }

    /// Muss dieses Fenster jetzt zeichnen? [`Self::needs_frame`] oder ein fälliger Weckzeitpunkt
    /// (Cursor-Blinken, Tooltip, eigener Timer). Die Timer anderer Fenster zählen nicht.
    pub fn frame_due(&self, now: Instant) -> bool {
        let me = self.handle.index();
        self.needs_frame()
            || self.wakeup.is_some_and(|t| t <= now)
            || TIMERS.with(|t| t.borrow().iter().any(|e| e.window == me && e.at <= now))
    }

    /// Wann soll die Shell spätestens wieder aufwachen (Cursor-Blinken, Timer, Scrollbar)?
    pub fn next_wakeup(&self) -> Option<Instant> {
        match (self.wakeup, next_timer()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Wann will dieses Fenster spätestens wieder zeichnen (Cursor-Blinken, Tooltip, Scrollbar,
    /// Theme-Datei)? Ohne Timer – die gelten der ganzen App ([`next_timer`]).
    pub fn paint_wakeup(&self) -> Option<Instant> {
        self.wakeup
    }

    /// Was außerhalb von Ereignissen ansteht, jetzt erledigen: Weckrufe aus anderen Threads
    /// (`wake_ui`), angekommene Hintergrund-Ergebnisse (`use_resource`) und fällige Timer. Die
    /// Shell ruft das vor dem Schlafengehen – so ändert sich Zustand auch, wenn gerade nicht
    /// gezeichnet wird (verdecktes Fenster). Was sich ändert, macht [`Self::needs_frame`] wahr;
    /// [`Self::frame`] erledigt dasselbe noch einmal zu Beginn.
    pub fn run_pending(&mut self) {
        self.pump(velt_core::clock::now());
    }

    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    pub fn stats(&self) -> &FrameStats {
        &self.stats
    }

    /// Fenster-Aktionen dieses Fensters abholen (die anderer Fenster bleiben liegen).
    pub fn take_actions(&mut self) -> Vec<WindowAction> {
        let mut out = std::mem::take(&mut self.actions);
        let me = self.handle.index();
        ACTIONS.with(|q| {
            let mut q = q.borrow_mut();
            if q.iter().any(|(h, _)| *h == me) {
                out.extend(q.extract_if(.., |(h, _)| *h == me).map(|(_, a)| a));
            }
        });
        out
    }

    /// Alles neu zeichnen (z. B. nachdem der geteilte Glyphen-Atlas geleert wurde).
    pub fn invalidate(&mut self) {
        self.needs_paint = true;
        self.needs_layout = true;
        self.paint_cache.clear();
    }

    pub fn set_startup_ms(&mut self, ms: f32) {
        self.stats.startup_ms = ms;
    }

    /// Fallback-Schriften aus dem Hintergrund-Thread einmischen (Atlas bleibt gültig).
    pub fn merge_fonts(&mut self, db: velt_text::cosmic_text::fontdb::Database) {
        self.text.merge_fonts(db);
        self.stats.fonts = self.text.font_count() as u32;
        if let Some(root) = &mut self.root {
            clear_text(root);
        }
        self.needs_layout = true;
        self.needs_paint = true;
        self.paint_cache.clear();
    }

    // ------------------------------------------------------------------ Frame

    /// Ein kompletter Frame in `scene`.
    pub fn frame(&mut self, view: &mut dyn FnMut(&mut Cx) -> Element, scene: &mut Scene, atlas: &mut GlyphAtlas) {
        let now = velt_core::clock::now();
        let dt = match (self.fixed_dt, self.last_frame) {
            (Some(dt), _) => dt,
            (None, Some(t)) if self.animating => now.duration_since(t).as_secs_f32().clamp(1.0 / 500.0, 1.0 / 24.0),
            _ => 1.0 / 120.0,
        };
        self.last_frame = Some(now);
        self.needs_paint = false;
        let _scope = self.scope();
        devtools_impl::before_frame(self);
        // Headless/Tests: Bilder synchron dekodieren – der erste Screenshot zeigt sie schon.
        crate::image_cache::set_sync(self.fixed_dt.is_some());
        let bit = frame_bit(self.handle.index());
        WANT_FRAME.with(|w| w.set(w.get() & !bit));
        if TOGGLE_INSPECTOR.with(|t| t.get()) == Some(self.handle.index()) {
            TOGGLE_INSPECTOR.with(|t| t.set(None));
            self.inspector = !self.inspector;
        }
        self.pump(now);
        self.fire_blur();
        self.notify_focus();

        let theme_wake = theme::poll_theme_file(now);
        let theme_anim = theme::step_theme(dt, self.handle.index(), now);
        let (scroll_anim, virtual_scroll_anim, scroll_wake) = self.store.step_scrolls(dt, now);
        // Wer auf die Position hört (`on_scroll`), setzt seine Signale vor dem Aufbau dieses Frames.
        crate::scroll_handle::notify();
        let time = now.duration_since(self.start).as_secs_f32();

        // 1) Build – nur wenn sich Zustand, Theme oder Live-Hot-Patch geändert hat.
        let cur_hot_gen = velt_core::hot::generation();
        let hot_changed = cur_hot_gen != self.hot_gen;
        self.hot_gen = cur_hot_gen;
        // Jede Änderung seit dem letzten eigenen Build zählt – auch wenn ein anderes Fenster sie
        // schon gesehen hat. `take_dirty` hält nur das alte globale Flag aktuell.
        let epoch = velt_core::dirty_epoch();
        let _ = velt_core::take_dirty();
        let theme_rev = theme::revision();
        let forced = std::mem::take(&mut self.force_rebuild);
        let rebuild =
            self.state_changed() || self.root.is_none() || theme_rev != self.theme_rev || hot_changed || forced;
        self.seen_epoch = epoch;
        self.seen_broadcast = velt_core::signal::broadcast_epoch();
        self.theme_rev = theme_rev;
        self.stats.rebuilt = rebuild;
        // Weitere Fenster bauen und layouten mit ihrem eigenen Hook-Zustand (Zeilen einer
        // `virtual_list` holen ihre Hooks erst im Layout).
        let hooks = self.hooks.as_ref().map(component::Parked::enter);
        let mut committed = false;
        let track_window = rebuild && window::multiple();
        if rebuild {
            let t = velt_core::clock::now();
            let exit_mark = crate::element::exit_call_count();
            component::begin_build();
            if track_window {
                velt_core::begin_track();
            }
            WINDOW_METRICS.with(|w| w.set(self.window));
            let mut cx = Cx { stats: &self.stats, viewport: self.viewport, window: self.window, time };
            // Eine panische View lässt den letzten guten Baum stehen – die App läuft weiter.
            let built = guard("View", || {
                velt_core::signal::build_scope(|| {
                    let mut root = view(&mut cx);
                    append_root_layers(&mut root);
                    root
                })
            });
            committed = built.is_some();
            // Neue Hook-Slots eines abgebrochenen Builds gehen gleich wieder, der stehende Baum
            // behält seine.
            component::finish_view(committed);
            if crate::element::exit_call_count() != exit_mark {
                self.tree_may_have_exits = true;
            }
            if let Some(mut el) = built {
                // Text-Stile auflösen; unveränderte Teilbäume behalten dabei ihre Messungen – das
                // Layout misst nur Geändertes. Verschwundene Elemente mit `.exit(..)` werden als
                // Geister eingesammelt (nur wenn der Baum je Exit-Animationen benutzt hat – der
                // schnelle Pfad bleibt schlank).
                let mut removed: Vec<Element> = Vec::new();
                if let Some(mut old) = self.root.take() {
                    if self.tree_may_have_exits {
                        reuse_layout_resolved_exits(&mut el, &mut old, &mut removed);
                    } else {
                        crate::layout::reuse_layout_resolved(&mut el, &mut old);
                    }
                } else {
                    resolve_text(&mut el, &TextProps::default());
                }
                if !removed.is_empty() && !self.window.reduce_motion {
                    for gone in removed {
                        let id = gone.id;
                        let Some(ctx) = self.exit_env.get(&id).copied() else { continue };
                        let Some(exit) = gone.rare().exit else { continue };
                        self.ghost_seq = self.ghost_seq.wrapping_add(1);
                        let salt = velt_core::hash_of(&("velt-ghost", self.ghost_seq));
                        self.ghosts.push(Ghost::new(gone, Ctx { parent_region: None, ..ctx }, exit, salt));
                    }
                }
                self.root = Some(el);
            } else if self.root.is_none() {
                self.root = Some(crate::element::col());
            }
            self.stats.build_us = velt_core::clock::now().duration_since(t).as_micros() as u32;
        } else {
            self.stats.build_us = 0;
        }

        // 2) Layout – nur wenn Baum neu gebaut, Größe geändert oder eine virtuelle Liste scrollt.
        let t = velt_core::clock::now();
        self.store.frame += 1;
        let run_layout = rebuild || self.resized || virtual_scroll_anim || self.needs_layout;
        let (root_id, overlay_id) = (self.id_base(ROOT_ID), self.id_base(OVERLAY_ID));
        let (tip_id, banner_id) = (self.id_base(0x5449_5000), self.id_base(0x4552_5200));
        self.needs_layout = false;
        if run_layout {
            self.store.layout_frame = self.store.frame;
        }
        let mut lcx = LayoutCx::new(&mut self.text, &mut self.store);
        lcx.keep_rows = !rebuild && !self.resized;
        if run_layout {
            if let Some(root) = &mut self.root {
                layout_root(root, self.viewport, root_id, &mut lcx);
            }
            self.portals = std::mem::take(&mut lcx.portals);
            self.stats.elements = lcx.count as u32;
        }
        // Neue Inhaltshöhen: `on_scroll` hört davon (seine Signale bauen den nächsten Frame).
        if run_layout {
            crate::scroll_handle::notify();
        }
        self.overlay = if self.inspector {
            let mut o = inspector::view(&self.stats, &self.history, self.window);
            resolve_text(&mut o, &TextProps::default());
            layout_root(&mut o, self.viewport, overlay_id, &mut lcx);
            Some(o)
        } else {
            None
        };
        self.stats.rows_built = lcx.rows_built;
        self.stats.layout_us =
            if run_layout || self.inspector { velt_core::clock::now().duration_since(t).as_micros() as u32 } else { 0 };
        if (rebuild || run_layout)
            && let Some(root) = &mut self.root
        {
            self.paint_cache.prepare(root);
        }

        // Exit-Geister weitersimulieren (nur Bild, kein Layout).
        let mut ghosts_anim = false;
        if self.window.reduce_motion {
            self.ghosts.clear();
        } else if !self.ghosts.is_empty() {
            self.ghosts.retain_mut(|g| {
                let moving = g.step(dt);
                ghosts_anim |= moving;
                moving
            });
        }

        // 3) Paint
        let t = velt_core::clock::now();
        let th = theme::theme();
        scene.reset(th.background);
        self.regions.clear();
        self.key_handlers.clear();
        self.portal_anchors.clear();
        self.painted.clear();
        self.autofocus_now.clear();
        self.exit_env.clear();
        self.paint_cache.hits = 0;
        let mut modal: Option<(usize, u64)> = None;
        let mut pcx = PaintCx {
            scene,
            atlas,
            text: &mut self.text,
            store: &mut self.store,
            regions: &mut self.regions,
            key_handlers: &mut self.key_handlers,
            portal_anchors: &mut self.portal_anchors,
            painted: &mut self.painted,
            capture_all: self.a11y_active,
            hovered: &self.hovered,
            pressed: self.pressed.as_ref().map(|p| p.id),
            focused: self.focused,
            scale: self.scale,
            dt,
            snap_layout: self.resized,
            animating: false,
            wakeup: None,
            now,
            time,
            debug_bounds: self.debug_bounds,
            theme: th,
            autofocus: &mut self.autofocus_now,
            ghost: false,
            ghost_visual: None,
            exit_env: &mut self.exit_env,
            cache: &mut self.paint_cache,
        };
        if let Some(root) = &self.root {
            paint(root, &mut pcx, Ctx::root(th.foreground));
        }
        let mut paint_anim = pcx.animating || ghosts_anim;
        let mut paint_wake = pcx.wakeup;

        // 3a) Exit-Geister über den Baum, aber unter Portale/Dialoge zeichnen.
        for gi in 0..self.ghosts.len() {
            let (el, ctx, vis) = {
                let g = &self.ghosts[gi];
                (&g.el, g.ctx, g.visual())
            };
            let mut gpcx = PaintCx {
                scene,
                atlas,
                text: &mut self.text,
                store: &mut self.store,
                regions: &mut self.regions,
                key_handlers: &mut self.key_handlers,
                portal_anchors: &mut self.portal_anchors,
                painted: &mut self.painted,
                capture_all: false,
                hovered: &[],
                pressed: None,
                focused: None,
                scale: self.scale,
                dt,
                snap_layout: true,
                animating: false,
                wakeup: None,
                now,
                time,
                debug_bounds: false,
                theme: th,
                autofocus: &mut self.autofocus_now,
                ghost: true,
                ghost_visual: Some(vis),
                exit_env: &mut self.exit_env,
                cache: &mut self.paint_cache,
            };
            paint(el, &mut gpcx, ctx);
        }

        // 3b) Portale (Popover, Dropdown, Dialog, Command-Palette) oben drüber layouten & zeichnen.
        self.painted_portals.clear();
        if !self.portals.is_empty()
            && let Some(mut root_el) = self.root.take()
        {
            let portals = std::mem::take(&mut self.portals);
            // Arbeitsliste: Portale in Portalen (Dropdown im Dialog) werden direkt nach ihrem
            // Eltern-Portal gelayoutet & gezeichnet – also darüber.
            let mut work = portals.clone();
            let mut wi = 0;
            while wi < work.len() {
                let pref = work[wi].clone();
                let mut nested: Vec<PortalRef> = Vec::new();
                let anchor_rect = self.portal_anchors.get(&pref.anchor).copied().unwrap_or(Rect::ZERO);
                with_path_mut(&mut root_el, &pref.path, &mut |portal_el| {
                    let spec = match &portal_el.kind {
                        Kind::Portal(s) => **s,
                        _ => return,
                    };
                    if let Some(content) = portal_el.children.first_mut() {
                        content.id = pref.id;
                        let mut plcx = LayoutCx::new(&mut self.text, &mut self.store);
                        let avail = match spec.anchor {
                            Anchor::Viewport => self.viewport,
                            _ => Size::new(self.viewport.w - 16.0, self.viewport.h - 16.0),
                        };
                        let measured = match spec.anchor {
                            Anchor::Viewport => self.viewport,
                            _ => measure_free(content, avail, &mut plcx),
                        };
                        let placed = place_portal(&spec, anchor_rect, measured, self.viewport);
                        arrange(content, placed, &mut plcx);
                        for n in plcx.portals.drain(..) {
                            let mut path = pref.path.clone();
                            path.push(0);
                            path.extend(n.path);
                            nested.push(PortalRef { path, id: n.id, anchor: n.anchor });
                        }
                    }
                    if spec.modal {
                        modal = Some((self.regions.len(), pref.id));
                    }
                    if let Some(content) = portal_el.children.first() {
                        let mut ppcx = PaintCx {
                            scene,
                            atlas,
                            text: &mut self.text,
                            store: &mut self.store,
                            regions: &mut self.regions,
                            key_handlers: &mut self.key_handlers,
                            portal_anchors: &mut self.portal_anchors,
                            painted: &mut self.painted,
                            capture_all: self.a11y_active,
                            hovered: &self.hovered,
                            pressed: self.pressed.as_ref().map(|p| p.id),
                            focused: self.focused,
                            scale: self.scale,
                            dt,
                            snap_layout: self.resized,
                            animating: false,
                            wakeup: None,
                            now,
                            time,
                            debug_bounds: self.debug_bounds,
                            theme: th,
                            autofocus: &mut self.autofocus_now,
                            ghost: false,
                            ghost_visual: None,
                            exit_env: &mut self.exit_env,
                            cache: &mut self.paint_cache,
                        };
                        paint(content, &mut ppcx, Ctx::root(th.foreground));
                        paint_anim |= ppcx.animating;
                        if let Some(w) = ppcx.wakeup {
                            paint_wake = Some(paint_wake.map_or(w, |a| a.min(w)));
                        }
                    }
                });
                // Schutz gegen entartete Bäume: höchstens 64 Portale pro Frame.
                if work.len() < 64 {
                    work.splice(wi + 1..wi + 1, nested);
                }
                wi += 1;
            }
            self.portals = portals;
            self.painted_portals = work;
            self.root = Some(root_el);
        }

        drop(hooks);
        self.update_modal_focus(modal);
        self.apply_focus_requests();

        // 3c) Tooltip bei kurzem Hover-Stillstand.
        if let Some((_, ref tip_text, anchor, since)) = self.hover_tip {
            let show_at = since + Duration::from_millis(420);
            if now >= show_at {
                let mut tip = tooltip_element(tip_text, th);
                resolve_text(&mut tip, &TextProps::default());
                let mut tlcx = LayoutCx::new(&mut self.text, &mut self.store);
                let sz = measure_free(&mut tip, Size::new(280.0, 120.0), &mut tlcx);
                let placed = place_portal(
                    &crate::overlay::PortalSpec {
                        anchor: Anchor::Parent,
                        placement: crate::overlay::Placement::TopCenter,
                        offset: 6.0,
                        modal: false,
                    },
                    anchor,
                    sz,
                    self.viewport,
                );
                tip.id = tip_id;
                arrange(&mut tip, placed, &mut tlcx);
                let mut tpcx = PaintCx {
                    scene,
                    atlas,
                    text: &mut self.text,
                    store: &mut self.store,
                    regions: &mut self.regions,
                    key_handlers: &mut self.key_handlers,
                    portal_anchors: &mut self.portal_anchors,
                    painted: &mut self.painted,
                    capture_all: self.a11y_active,
                    hovered: &self.hovered,
                    pressed: None,
                    focused: None,
                    scale: self.scale,
                    dt,
                    snap_layout: true,
                    animating: false,
                    wakeup: None,
                    now,
                    time,
                    debug_bounds: false,
                    theme: th,
                    autofocus: &mut self.autofocus_now,
                    ghost: false,
                    ghost_visual: None,
                    exit_env: &mut self.exit_env,
                    cache: &mut self.paint_cache,
                };
                paint(&tip, &mut tpcx, Ctx::root(th.foreground));
            } else {
                paint_wake = Some(paint_wake.map_or(show_at, |a| a.min(show_at)));
            }
        }

        // 3d) Abgefangene Fehler kurz unten links anzeigen.
        let errs: Vec<String> = ERRORS.with(|e| {
            let mut e = e.borrow_mut();
            e.retain(|(_, at)| now.duration_since(*at) < ERROR_SHOW);
            e.iter().map(|(m, _)| m.clone()).collect()
        });
        if !errs.is_empty() {
            let oldest = ERRORS.with(|e| e.borrow().iter().map(|(_, at)| *at).min());
            if let Some(at) = oldest {
                let hide = at + ERROR_SHOW;
                paint_wake = Some(paint_wake.map_or(hide, |w| w.min(hide)));
            }
            let mut banner = error_banner(&errs, th);
            resolve_text(&mut banner, &TextProps::default());
            let mut blcx = LayoutCx::new(&mut self.text, &mut self.store);
            let sz = measure_free(&mut banner, Size::new(420.0, self.viewport.h), &mut blcx);
            banner.id = banner_id;
            arrange(&mut banner, Rect::new(16.0, (self.viewport.h - sz.h - 16.0).max(0.0), sz.w, sz.h), &mut blcx);
            let mut bpcx = PaintCx {
                scene,
                atlas,
                text: &mut self.text,
                store: &mut self.store,
                regions: &mut self.regions,
                key_handlers: &mut self.key_handlers,
                portal_anchors: &mut self.portal_anchors,
                painted: &mut self.painted,
                capture_all: false,
                hovered: &self.hovered,
                pressed: None,
                focused: None,
                scale: self.scale,
                dt,
                snap_layout: true,
                animating: false,
                wakeup: None,
                now,
                time,
                debug_bounds: false,
                theme: th,
                autofocus: &mut self.autofocus_now,
                ghost: false,
                ghost_visual: None,
                exit_env: &mut self.exit_env,
                cache: &mut self.paint_cache,
            };
            paint(&banner, &mut bpcx, Ctx::root(th.foreground));
        }

        if let Some(o) = &self.overlay {
            let mut opcx = PaintCx {
                scene,
                atlas,
                text: &mut self.text,
                store: &mut self.store,
                regions: &mut self.regions,
                key_handlers: &mut self.key_handlers,
                portal_anchors: &mut self.portal_anchors,
                painted: &mut self.painted,
                capture_all: self.a11y_active,
                hovered: &self.hovered,
                pressed: self.pressed.as_ref().map(|p| p.id),
                focused: self.focused,
                scale: self.scale,
                dt,
                snap_layout: self.resized,
                animating: false,
                wakeup: None,
                now,
                time,
                debug_bounds: self.debug_bounds,
                theme: th,
                autofocus: &mut self.autofocus_now,
                ghost: false,
                ghost_visual: None,
                exit_env: &mut self.exit_env,
                cache: &mut self.paint_cache,
            };
            paint(o, &mut opcx, Ctx::root(th.foreground));
            paint_anim |= opcx.animating;
            if let Some(w) = opcx.wakeup {
                paint_wake = Some(paint_wake.map_or(w, |a| a.min(w)));
            }
        }
        if rebuild {
            self.window_reads = (track_window && committed).then(velt_core::end_track);
        } else if run_layout {
            // Nach Scrollen können neue Zeilen Signale lesen, die im letzten
            // Build fehlten. Beim nächsten Schreiben einmal vollständig erfassen.
            self.window_reads = None;
        }
        self.stats.paint_us = velt_core::clock::now().duration_since(t).as_micros() as u32;
        self.stats.paint_replays = self.paint_cache.hits;
        self.stats.regions = self.regions.len() as u32;
        self.resized = false;

        // 4) Hover mit den neuen Regionen abgleichen (Inhalt kann unter der Maus wegscrollen).
        let hover_changed = self.update_hover();
        // Zustand verschwundener Komponenten gleich mit diesem Build freigeben – auch virtuelle
        // Zeilen in Portalen sind jetzt gebaut. Eine ruhende App baut evtl. lange nicht mehr.
        self.sweep_due |= committed;
        if self.sweep_due {
            let t = velt_core::clock::now();
            self.sweep_hooks();
            self.stats.build_us += velt_core::clock::now().duration_since(t).as_micros() as u32;
        }

        self.store.gc();
        self.text.end_frame();
        self.stats.text_cached = self.text.stats.cached as u32;
        self.stats.atlas_glyphs = atlas_count(atlas);

        let want = WANT_FRAME.with(|w| {
            let v = w.get();
            w.set(v & !bit);
            v & bit != 0
        });
        self.animating = theme_anim || scroll_anim || paint_anim || want || hover_changed;
        self.wakeup = [paint_wake, scroll_wake, theme_wake].into_iter().flatten().min();
        if self.inspector {
            let refresh = now + Duration::from_millis(500);
            self.wakeup = Some(self.wakeup.map_or(refresh, |w| w.min(refresh)));
        }

        // FPS über die letzte Sekunde.
        self.stamps.push_back(now);
        while self.stamps.front().is_some_and(|t| now.duration_since(*t) > Duration::from_secs(1)) {
            self.stamps.pop_front();
        }
        self.stats.fps = self.stamps.len() as f32;
        self.stats.frame += 1;
        self.stats.idle = false;
        crate::devtools::count_frame(rebuild, run_layout);
    }

    /// Von der Shell nach dem GPU-Submit gemeldet.
    pub fn report_render(&mut self, r: RenderStats, render_us: u32) {
        self.stats.render_us = render_us;
        self.stats.instances = r.instances;
        self.stats.draw_calls = r.draw_calls;
        self.stats.passes = r.passes;
        let s = &self.stats;
        let cpu = (s.build_us + s.layout_us + s.paint_us + s.render_us) as f32 / 1000.0;
        self.stats.cpu_ms = cpu;
        if self.history.len() >= 150 {
            self.history.pop_front();
        }
        self.history.push_back(cpu);
    }

    /// Weckrufe übernehmen, Hintergrund-Ergebnisse ausliefern, fällige Timer ausführen.
    fn pump(&mut self, now: Instant) {
        if velt_core::wake::take_rebuild() {
            velt_core::mark_dirty();
        }
        velt_core::wake::deliver_pending(|then| {
            guard("Background result", then);
        });
        self.run_timers(now);
    }

    /// `on_blur` des Textfelds rufen, das den Fokus seit dem letzten Frame verloren hat; danach
    /// das jetzt fokussierte Feld merken (Handler und Signal aus dem letzten Paint).
    fn fire_blur(&mut self) {
        if self.blur_watch.as_ref().is_some_and(|w| Some(w.0) != self.focused)
            && let Some((_, f, value)) = self.blur_watch.take()
            && let Some(text) = value.try_get()
        {
            guard("on_blur", || f(&text));
        }
        let focused = self.focused.and_then(|id| self.region_by_id(id)).and_then(|r| {
            let i = r.input.as_ref()?;
            Some((r.id, i.on_blur.clone()?, i.value))
        });
        if focused.is_some() {
            self.blur_watch = focused;
        }
    }

    fn run_timers(&mut self, now: Instant) {
        // Nur fällige Timer herausnehmen: ohne fälligen Timer wird nichts umkopiert oder alloziert.
        let mut due: Vec<TimerEntry> = TIMERS.with(|t| t.borrow_mut().extract_if(.., |e| e.at <= now).collect());
        due.sort_by_key(|e| e.at);
        for e in due {
            // Komponenten-Timer: nur der zuletzt gestellte Lauf eines lebenden Besitzers – ein
            // früherer Timer dieser Runde kann ihn abgebrochen, neu gestellt oder abgeräumt haben.
            if e.owner != 0 {
                let current = OWNED_TIMERS.with(|o| match o.borrow_mut().get_mut(&e.owner) {
                    Some(r) if *r == e.run => {
                        *r = 0;
                        true
                    }
                    _ => false,
                });
                if !current {
                    continue;
                }
            }
            // Im Kontext des Fensters, in dem der Timer gestellt wurde (`current_window`, Aktionen).
            let _scope = window::Scope::handle_only(e.window);
            guard("Timer", e.f);
        }
    }

    /// Fokus-Falle für Modals: beim Öffnen wandert der Fokus ins Modal (erstes Textfeld),
    /// beim Schließen zurück zum vorherigen Element.
    fn update_modal_focus(&mut self, modal: Option<(usize, u64)>) {
        self.modal_start = modal.map(|m| m.0);
        let id = modal.map(|m| m.1);
        if id == self.modal_id && !self.modal_focus_pending {
            return;
        }
        let changed = id != self.modal_id;
        let was_open = self.modal_id.is_some();
        self.modal_id = id;
        // Beim Einblenden kann der erste Paint noch keine fokussierbaren Regionen
        // liefern. Den Erstfokus dann beim ersten sichtbaren Inhalt nachholen.
        let has_focusable = modal.is_some_and(|(start, _)| self.regions[start..].iter().any(|r| r.focusable));
        let pending_now = modal.is_some() && !has_focusable;
        let pending_resolved = self.modal_focus_pending && !pending_now;
        self.modal_focus_pending = pending_now;
        if !changed && !pending_resolved {
            // Modal unverändert und weiterhin nichts fokussierbar: kein Repaint anfordern,
            // sonst rendert ein status-/ladeartiges Modal dauerhaft mit 100 % (Endlosschleife).
            return;
        }
        match modal {
            Some((start, _)) => {
                if !was_open {
                    self.focus_before_modal = self.focused;
                }
                let inside = |f: u64| self.regions[start..].iter().any(|r| r.id == f);
                if !self.focused.is_some_and(inside) {
                    // Erstes Textfeld im Modal, sonst nichts (Enter darf nichts dahinter auslösen).
                    self.focused =
                        self.regions[start..].iter().find(|r| r.focusable && r.input.is_some()).map(|r| r.id);
                    if let Some(f) = self.focused {
                        self.store.input(f).blink_start = velt_core::clock::now();
                    }
                }
            }
            None => {
                let back = self.focus_before_modal.take();
                self.focused = back.filter(|f| self.regions.iter().any(|r| r.id == *f && r.focusable));
            }
        }
        self.needs_paint = true;
    }

    /// `on_focus`-Handler über einen Fokuswechsel seit dem letzten Frame informieren – vor dem
    /// Neuaufbau, damit er ihn schon sieht.
    fn notify_focus(&mut self) {
        let now = self.focused;
        if self.focus_seen.as_ref().map(|f| f.0) == now {
            return;
        }
        let handler = now.and_then(|id| self.region_by_id(id)).and_then(|r| r.handlers.focus.clone());
        let old = std::mem::replace(&mut self.focus_seen, now.map(|id| (id, handler.clone())));
        // Das `false` bekommt der neueste Handler des alten Elements – ist es verschwunden, der
        // gemerkte.
        if let Some((id, kept)) = old
            && let Some(f) = self.region_by_id(id).and_then(|r| r.handlers.focus.clone()).or(kept)
        {
            guard("Fokus-Handler", || f(false));
        }
        if let Some(f) = handler {
            guard("Fokus-Handler", || f(true));
        }
    }

    /// `.autofocus()` (neu erschienene Elemente) und `focus(test_id)` anwenden – nach dem Zeichnen,
    /// wenn die Regionen feststehen.
    fn apply_focus_requests(&mut self) {
        let mut target = None;
        for &(id, cand) in &self.autofocus_now {
            if cand.is_some() && !self.autofocus_prev.contains(&id) {
                target = cand;
            }
        }
        self.autofocus_prev.clear();
        self.autofocus_prev.extend(self.autofocus_now.iter().map(|&(id, _)| id));
        let to_end = FOCUS_END.with(|f| f.replace(false));
        if let Some(tid) = FOCUS_REQUEST.with(|f| f.borrow_mut().take()) {
            target = self.focus_target(&tid);
            if to_end
                && let Some(t) = target
                && let Some(len) =
                    self.region_by_id(t).and_then(|r| r.input.as_ref()).map(|i| i.value.with(|v| v.len()))
            {
                let st = self.store.input(t);
                st.anchor = len;
                st.cursor = len;
                st.blink_start = velt_core::clock::now();
                self.needs_paint = true;
            }
            if target.is_none() {
                crate::devtools::log::log_with(
                    crate::devtools::Level::Warn,
                    "focus",
                    &format!("focus(\"{tid}\"): no visible, focusable element with this test_id"),
                    vec![(
                        "hint".to_string(),
                        crate::devtools::Json::from(
                            "The element needs `.test_id(..)` and must be visible right now; focusable are \
                             input fields and everything with `on_click`.",
                        ),
                    )],
                );
            }
        }
        if let Some(t) = target
            && self.in_focus_scope(t)
            && self.focused != Some(t)
        {
            self.focused = Some(t);
            if self.region_by_id(t).is_some_and(|r| r.input.is_some()) {
                self.store.input(t).blink_start = velt_core::clock::now();
            }
            self.needs_paint = true;
        }
    }

    /// Erstes fokussierbare Element (es selbst oder darin) mit dieser `test_id`.
    fn focus_target(&self, tid: &str) -> Option<u64> {
        let root = self.root.as_ref()?;
        let mut found = None;
        visit_visible(root, &mut |el| {
            if el.extra.as_deref().and_then(|e| e.test_id.as_deref()) == Some(tid) {
                let mut first = None;
                visit_visible(el, &mut |e| {
                    if first.is_none() && self.region_by_id(e.id).is_some_and(|r| r.focusable || r.input.is_some()) {
                        first = Some(e.id);
                    }
                });
                if first.is_some() {
                    found = first;
                }
            }
        });
        found
    }

    /// Fokussierbare Regionen in Tab-Reihenfolge – bei offenem Modal nur die darin.
    fn focus_order(&self) -> Vec<u64> {
        let from = self.modal_start.unwrap_or(0).min(self.regions.len());
        let mut out: Vec<u64> = Vec::new();
        for r in &self.regions[from..] {
            if r.focusable && !out.contains(&r.id) {
                out.push(r.id);
            }
        }
        out
    }

    /// Liegt `id` im aktiven Fokusbereich (ganzes Fenster bzw. oberstes Modal)?
    fn in_focus_scope(&self, id: u64) -> bool {
        let from = self.modal_start.unwrap_or(0).min(self.regions.len());
        self.regions[from..].iter().any(|r| r.id == id)
    }

    // ------------------------------------------------------------------ Hit-Test

    fn hit(&self, p: Point) -> Option<usize> {
        self.regions.iter().rposition(|r| r.rect.contains(p) && r.clip.contains(p))
    }

    fn chain(&self, top: Option<usize>) -> Vec<usize> {
        let mut v = Vec::with_capacity(8);
        chain_into(&self.regions, top, &mut v);
        v
    }

    fn region_by_id(&self, id: u64) -> Option<&HitRegion> {
        self.regions.iter().rev().find(|r| r.id == id)
    }

    fn update_hover(&mut self) -> bool {
        let top = self.pointer.and_then(|p| self.hit(p));
        self.update_hover_at(top)
    }

    fn update_hover_at(&mut self, top: Option<usize>) -> bool {
        let mut chain = std::mem::take(&mut self.hover_chain);
        let mut ids = std::mem::take(&mut self.hover_ids);
        chain.clear();
        ids.clear();
        chain_into(&self.regions, top, &mut chain);
        ids.extend(chain.iter().map(|&i| self.regions[i].id));
        // Hover-Gruppen (`.hover_group(..)`) hinten anhängen: die erste ID bleibt das Element unter dem Zeiger.
        ids.extend(chain.iter().filter_map(|&i| self.regions[i].hover_group));
        self.cursor = chain.iter().find_map(|&i| self.regions[i].cursor).unwrap_or(Cursor::Default);
        // Über einer klickbaren Markierung im Textfeld die Hand statt des Textcursors.
        if let (Some(p), Some(&top)) = (self.pointer, chain.first())
            && let Some(info) = self.regions[top].input.as_ref()
            && info.on_mark_click.is_some()
            && info.marks.iter().any(|(_, r)| r.contains(p))
        {
            self.cursor = Cursor::Pointer;
        }
        // Über der Scrollleiste der normale Pfeil, auch über Textfeldern und Links darunter.
        if self.bar_hover.is_some() || self.scroll_drag.is_some() {
            self.cursor = Cursor::Default;
        }
        if let Some(p) = &self.pressed
            && p.region.handlers.drag.is_some()
        {
            self.cursor = p.region.cursor.unwrap_or(self.cursor);
        }
        let tip_hit = chain.iter().find_map(|&i| {
            let r = &self.regions[i];
            r.tooltip.as_ref().map(|t| (r.id, t.clone(), r.rect))
        });
        match (&self.hover_tip, tip_hit) {
            (Some((old_id, _, _, _)), Some((new_id, txt, rect))) if *old_id == new_id => {
                if let Some(ht) = &mut self.hover_tip {
                    ht.1 = txt;
                    ht.2 = rect;
                }
            }
            (_, Some((new_id, txt, rect))) => {
                self.hover_tip = Some((new_id, txt, rect, velt_core::clock::now()));
            }
            (_, None) => {
                self.hover_tip = None;
            }
        }
        if ids == self.hovered {
            self.hover_chain = chain;
            self.hover_ids = ids;
            return false;
        }
        let mut calls: Vec<(crate::element::HoverFn, bool)> = Vec::new();
        for id in &self.hovered {
            if !ids.contains(id)
                && let Some(h) = self.region_by_id(*id).and_then(|r| r.handlers.hover.clone())
            {
                calls.push((h, false));
            }
        }
        for &i in &chain {
            let r = &self.regions[i];
            if !self.hovered.contains(&r.id)
                && let Some(h) = r.handlers.hover.clone()
            {
                calls.push((h, true));
            }
        }
        // `ids` wird zu den neuen `hovered`; der alte Puffer bleibt als Scratch für den nächsten Frame.
        std::mem::swap(&mut self.hovered, &mut ids);
        self.hover_chain = chain;
        self.hover_ids = ids;
        for (h, on) in calls {
            guard("Hover handler", || h(on));
        }
        true
    }

    /// Zustand freigeben, den der letzte gelungene Build nicht mehr abgefragt hat – sobald keine
    /// Maustaste mehr gedrückt ist (siehe `sweep_due`).
    fn sweep_hooks(&mut self) {
        if !self.sweep_due || self.pressed.is_some() {
            return;
        }
        self.sweep_due = false;
        let _hooks = self.hooks.as_ref().map(component::Parked::enter);
        component::sweep();
    }

    fn event(
        &self,
        region: &HitRegion,
        pos: Point,
        delta: Point,
        total: Point,
        phase: DragPhase,
        clicks: u32,
    ) -> EventCx {
        crate::devtools::note_target(region.id);
        EventCx {
            pos,
            local: Point::new(pos.x - region.rect.x, pos.y - region.rect.y),
            rect: region.rect,
            delta,
            total,
            phase,
            modifiers: self.modifiers,
            click_count: clicks,
        }
    }

    // ------------------------------------------------------------------ Events

    pub fn modifiers_changed(&mut self, m: Modifiers) {
        self.modifiers = m;
        let _scope = self.scope();
        HELD.with(|h| {
            if h.get() != m {
                h.set(m);
            }
        });
    }

    pub fn pointer_move(&mut self, p: Point) {
        let _scope = self.scope();
        self.pointer = Some(p);
        if let Some((target, grab)) = self.scroll_drag {
            self.drag_scrollbar(target, grab, p);
            return;
        }
        // Einmal suchen; Leiste, Hover und `on_pointer_move` teilen sich das Ergebnis.
        let top = self.hit(p);
        self.hover_scrollbar(p, top);
        if let Some(pr) = &self.pressed {
            let region = pr.region.clone();
            let (start, last, clicks, id) = (pr.start, pr.last, pr.clicks, pr.id);
            if let Some(info) = &region.input {
                let idx = info.hit(p);
                let st = self.store.input(id);
                st.cursor = idx;
                st.blink_start = velt_core::clock::now();
            }
            if let Some(d) = region.handlers.drag.clone() {
                let ev = self.event(&region, p, p - last, p - start, DragPhase::Move, clicks);
                guard("Drag handler", || d(&ev));
            }
            if let Some(pr) = &mut self.pressed {
                pr.last = p;
            }
            self.needs_paint = true;
        }
        if self.update_hover_at(top) {
            self.needs_paint = true;
        }
        // Mausbewegung an Regionen mit `on_pointer_move` zustellen (z. B. interaktives Chart-Scrubbing).
        let mut chain = std::mem::take(&mut self.hover_chain);
        chain.clear();
        chain_into(&self.regions, top, &mut chain);
        for &i in &chain {
            let r = &self.regions[i];
            if let Some(f) = r.handlers.pointer_move.clone() {
                let ev = self.event(r, p, Point::ZERO, Point::ZERO, DragPhase::Move, 0);
                guard("Pointer handler", || f(&ev));
                self.needs_paint = true;
                break;
            }
            if r.opaque {
                break;
            }
        }
        self.hover_chain = chain;
    }

    pub fn pointer_leave(&mut self) {
        let _scope = self.scope();
        if self.pressed.is_none() && self.scroll_drag.is_none() {
            self.pointer = None;
            if self.bar_hover.is_some() {
                self.set_bar_hover(None);
            }
            if self.update_hover() {
                self.needs_paint = true;
            }
        }
    }

    pub fn pointer_down(&mut self, button: MouseButton) {
        let _scope = self.scope();
        let Some(p) = self.pointer else { return };
        self.hover_tip = None;
        if button == MouseButton::Right {
            let chain = self.chain(self.hit(p));
            for &i in &chain {
                let r = &self.regions[i];
                if let Some(f) = r.handlers.context.clone() {
                    let ev = self.event(r, p, Point::ZERO, Point::ZERO, DragPhase::Start, 1);
                    guard("Context menu handler", || f(&ev));
                    self.needs_paint = true;
                    return;
                }
                if r.opaque {
                    return;
                }
            }
            return;
        }
        if button != MouseButton::Left {
            return;
        }
        let top = self.hit(p);
        // Scrollleisten liegen über dem Inhalt: Daumen ziehen oder in die Leiste klicken.
        if let Some((target, thumb)) = self.scrollbar_at(p, top) {
            self.press_scrollbar(target, thumb, p);
            return;
        }
        let chain = self.chain(top);
        let mut target = None;
        for &i in &chain {
            let r = &self.regions[i];
            if r.clickable() || r.handlers.raw_key.is_some() {
                target = Some(i);
                break;
            }
            if r.opaque {
                break;
            }
        }
        // Textfelder und eigene Editoren (`on_raw_key`) nehmen den Fokus beim Klick.
        let new_focus = target
            .filter(|&i| self.regions[i].input.is_some() || self.regions[i].handlers.raw_key.is_some())
            .map(|i| self.regions[i].id);
        if new_focus != self.focused {
            self.focused = new_focus;
        }
        self.needs_paint = true;
        let Some(i) = target else { return };
        let region = self.regions[i].clone();
        let now = velt_core::clock::now();
        let clicks = match self.last_click {
            Some((t, id, n)) if id == region.id && now.duration_since(t) < Duration::from_millis(400) => n + 1,
            _ => 1,
        };
        self.last_click = Some((now, region.id, clicks));
        if region.drag_window {
            self.actions.push(if clicks == 2 { WindowAction::ToggleMaximize } else { WindowAction::Drag });
            return;
        }
        if let Some(info) = &region.input {
            let len = info.value.with(|v| v.len());
            let idx = info.hit(p);
            let shift = self.modifiers.shift;
            let st = self.store.input(region.id);
            if clicks == 2 && !info.secure && len != 0 {
                use unicode_segmentation::UnicodeSegmentation;
                (st.anchor, st.cursor) = info.value.with(|s| {
                    let pos = idx.min(len - 1);
                    s.split_word_bound_indices()
                        .find(|(i, part)| i + part.len() > pos)
                        .map_or((idx, idx), |(i, part)| (i, i + part.len()))
                });
            } else if clicks >= 2 {
                st.anchor = 0;
                st.cursor = len;
            } else {
                st.cursor = idx;
                if !shift {
                    st.anchor = idx;
                }
            }
            st.blink_start = now;
        }
        let ev = self.event(&region, p, Point::ZERO, Point::ZERO, DragPhase::Start, clicks);
        if let Some(f) = region.handlers.press.clone() {
            guard("Press handler", || f(&ev));
        }
        if let Some(f) = region.handlers.drag.clone() {
            guard("Drag handler", || f(&ev));
        }
        self.pressed = Some(Pressed { id: region.id, region, start: p, last: p, clicks });
    }

    pub fn pointer_up(&mut self, button: MouseButton) {
        let _scope = self.scope();
        if button != MouseButton::Left {
            return;
        }
        if let Some((target, _)) = self.scroll_drag.take() {
            let st = self.store.scroll(target.id);
            st.bar_drag = false;
            st.last_input = Some(velt_core::clock::now());
            self.needs_paint = true;
            if let Some(p) = self.pointer {
                let top = self.hit(p);
                self.hover_scrollbar(p, top);
                self.update_hover_at(top);
            }
            return;
        }
        let Some(pr) = self.pressed.take() else { return };
        let p = self.pointer.unwrap_or(pr.last);
        let ev = self.event(&pr.region, p, p - pr.last, p - pr.start, DragPhase::End, pr.clicks);
        if let Some(f) = pr.region.handlers.drag.clone() {
            guard("Drag handler", || f(&ev));
        }
        let inside = self.region_by_id(pr.id).is_some_and(|r| r.rect.contains(p) && r.clip.contains(p));
        if inside && let Some(f) = pr.region.handlers.click.clone() {
            guard("Click handler", || f(&ev));
        }
        // Klick (ohne Ziehen) auf eine Markierung im Textfeld.
        let still = (p.x - pr.start.x).hypot(p.y - pr.start.y) < 4.0;
        if inside
            && still
            && let Some(info) = pr.region.input.as_ref()
            && let Some(f) = info.on_mark_click.clone()
            && let Some(&(i, _)) = info.marks.iter().find(|(_, r)| r.contains(p) && r.contains(pr.start))
        {
            guard("Markierungs-Handler", || f(i));
        }
        drop(pr);
        // Die Handler des alten Baums sind gelaufen: jetzt darf sein Zustand gehen.
        self.sweep_hooks();
        self.needs_paint = true;
        self.update_hover();
    }

    /// `delta` wie vom System geliefert (positiv = Inhalt nach unten/rechts).
    ///
    /// Eine Trackpad-Geste (`precise`, `Started` … `Ended`) gehört dem Bereich, in dem sie anfing –
    /// auch wenn der Finger schräg weiterzieht, der Zeiger das Fenster verlässt oder der Bereich
    /// unter ihm verschwindet. Sonst bliebe er in der Geste hängen: kein Zurückfedern aus dem
    /// Überscrollen, die Scrollleiste bleibt stehen.
    pub fn scroll(&mut self, delta: Point, precise: bool, phase: ScrollPhase) {
        let _scope = self.scope();
        let now = velt_core::clock::now();
        let phase = if precise { self.momentum_phase(phase, delta, now) } else { phase };
        // Gemerkt nach einem `Started` ohne Bewegung: welcher Bereich die Geste bekommt (Achse),
        // entscheidet erst das erste Delta.
        let mut provisional = None;
        if precise && let Some(target) = self.scroll_latch {
            let d = if target.horizontal { delta.x } else { delta.y };
            match phase {
                ScrollPhase::Started => {
                    // Das System hat die vorige Geste nicht beendet.
                    self.scroll_latch = None;
                    self.send_scroll(target, 0.0, true, ScrollPhase::Ended, now);
                }
                ScrollPhase::Ended => {
                    self.scroll_latch = None;
                    self.send_scroll(target, d, true, phase, now);
                    return;
                }
                ScrollPhase::Moved | ScrollPhase::Momentum if !target.provisional || delta == Point::ZERO => {
                    self.send_scroll(target, d, true, phase, now);
                    return;
                }
                ScrollPhase::Moved | ScrollPhase::Momentum => {
                    self.scroll_latch = None;
                    provisional = Some(target);
                }
                ScrollPhase::None => {}
            }
        }
        // Eigene Mausrad-Behandlung (`on_wheel`, z. B. ein Terminal) unter dem Zeiger.
        if let Some(p) = self.pointer
            && let Some(i) = self.wheel_region(p)
        {
            if let Some(old) = provisional {
                self.send_scroll(old, 0.0, true, ScrollPhase::Ended, now);
            }
            let r = self.regions[i].clone();
            if delta != Point::ZERO
                && let Some(f) = r.handlers.wheel.clone()
            {
                let ev = self.event(&r, p, delta, Point::ZERO, DragPhase::Move, 1);
                guard("Mausrad-Handler", || f(&ev));
            }
            self.needs_paint = true;
            return;
        }
        // Mehrzeiliges Feld mit mehr Text, als hineinpasst: das Mausrad verschiebt den Text. Steht
        // er schon am Anfang bzw. Ende, geht es an den Bereich dahinter weiter.
        if let Some(p) = self.pointer
            && let Some(id) = self.text_scroll_at(p, delta.y)
        {
            if let Some(old) = provisional {
                self.send_scroll(old, 0.0, true, ScrollPhase::Ended, now);
            }
            let st = self.store.input(id);
            st.scroll_y = (st.scroll_y - delta.y).clamp(0.0, st.scroll_max);
            self.needs_paint = true;
            return;
        }
        // Shift+Mausrad scrollt waagerecht (macOS liefert das schon so, Windows/Linux nicht).
        let delta = if self.modifiers.shift && !precise && delta.x == 0.0 { Point::new(delta.y, 0.0) } else { delta };
        let found = match self.pointer {
            Some(p) if precise || delta != Point::ZERO => {
                self.scroll_target(p, delta, precise).or_else(|| self.page_scroll_target(p, delta, precise))
            }
            // Zeiger schon weg: die Geste bleibt bei dem Bereich, auf dem sie anfing.
            None => provisional.map(|t| (t, if t.horizontal { delta.x } else { delta.y })),
            Some(_) => None,
        };
        if let Some(old) = provisional
            && found.is_none_or(|(t, _)| t.id != old.id)
        {
            self.send_scroll(old, 0.0, true, ScrollPhase::Ended, now);
        }
        let Some((target, d)) = found else { return };
        if precise && matches!(phase, ScrollPhase::Started | ScrollPhase::Moved | ScrollPhase::Momentum) {
            self.scroll_latch = Some(ScrollTarget { provisional: delta == Point::ZERO, ..target });
        }
        self.send_scroll(target, d, precise, phase, now);
    }

    /// Schwung erkennen: macOS liefert nach dem Loslassen eine zweite Folge `Started` … `Ended`
    /// (winit verschweigt, dass es Schwung ist). Sie beginnt sofort nach dem `Ended` der Finger;
    /// eine neue Berührung kommt frühestens deutlich später – oder mitten im Schwung, der dann
    /// nie ein zweites `Started` hat. Und nur eine Geste, die bewegt hat, hat Schwung (Auflegen
    /// und Abheben ohne Bewegung nicht). Ohne diese Unterscheidung hielte der Schwung das
    /// Überdehnen am Ende fest, als lägen die Finger noch auf dem Trackpad.
    fn momentum_phase(&mut self, phase: ScrollPhase, delta: Point, now: Instant) -> ScrollPhase {
        const MOMENTUM_GAP: Duration = Duration::from_millis(80);
        let phase = match phase {
            ScrollPhase::Started => {
                let lifted = self.scroll_lifted.take().is_some_and(|t| now.duration_since(t) <= MOMENTUM_GAP);
                if lifted && !self.scroll_momentum {
                    self.scroll_momentum = true;
                    ScrollPhase::Momentum
                } else {
                    self.scroll_momentum = false;
                    ScrollPhase::Started
                }
            }
            ScrollPhase::Moved if self.scroll_momentum => ScrollPhase::Momentum,
            ScrollPhase::Ended => {
                let moved = std::mem::take(&mut self.scroll_moved);
                if std::mem::take(&mut self.scroll_momentum) || !moved {
                    self.scroll_lifted = None;
                } else {
                    self.scroll_lifted = Some(now);
                }
                ScrollPhase::Ended
            }
            p => p,
        };
        if matches!(phase, ScrollPhase::Started | ScrollPhase::Moved) && delta != Point::ZERO {
            self.scroll_moved = true;
        }
        phase
    }

    /// Eine laufende Trackpad-Geste beenden – z. B. wenn das Fenster den Fokus verliert und ihr
    /// Ende evtl. nicht mehr bekommt.
    pub fn end_scroll_gesture(&mut self) {
        let _scope = self.scope();
        (self.scroll_lifted, self.scroll_momentum, self.scroll_moved) = (None, false, false);
        if let Some(target) = self.scroll_latch.take() {
            self.send_scroll(target, 0.0, true, ScrollPhase::Ended, velt_core::clock::now());
        }
    }

    /// Scrollleiste unter `p`: Bereich und Daumen (pt). Der innerste Bereich mit Leiste gewinnt;
    /// über einem undurchlässigen Element (Dialog, Menü) gibt es keine.
    fn scrollbar_at(&self, p: Point, top: Option<usize>) -> Option<(ScrollTarget, Rect)> {
        let mut c = top;
        while let Some(i) = c {
            let r = &self.regions[i];
            if r.scroll {
                let horizontal = r.scroll_x;
                let zone = if horizontal {
                    Rect::new(r.rect.x, r.rect.bottom() - BAR_HIT, r.rect.w, BAR_HIT)
                } else {
                    Rect::new(r.rect.right() - BAR_HIT, r.rect.y, BAR_HIT, r.rect.h)
                };
                if zone.contains(p)
                    && let Some((_, thumb)) = self
                        .store
                        .peek(r.id)
                        .and_then(|e| e.scroll.as_ref())
                        .and_then(|s| s.bar_rects(r.rect, horizontal))
                {
                    let target =
                        ScrollTarget { id: r.id, horizontal, virtual_list: r.scroll_virtual, provisional: false };
                    return Some((target, thumb));
                }
            }
            if r.opaque {
                return None;
            }
            c = r.parent;
        }
        None
    }

    /// Mehrzeiliges Feld unter `p`, dessen Text sich um `dy` verschieben lässt (`dy` > 0: nach
    /// oben, zum Anfang). Ein Scrollbereich oder Dialog näher am Zeiger hat Vorrang.
    fn text_scroll_at(&self, p: Point, dy: f32) -> Option<u64> {
        for i in self.chain(self.hit(p)) {
            let r = &self.regions[i];
            if r.input.as_ref().is_some_and(|f| f.multiline) {
                let st = self.store.peek(r.id)?.input.as_ref()?;
                let room = if dy > 0.0 { st.scroll_y } else { st.scroll_max - st.scroll_y };
                return (dy != 0.0 && room > 0.5).then_some(r.id);
            }
            if r.scroll || r.opaque {
                return None;
            }
        }
        None
    }

    /// Region mit `on_wheel` unter `p` – außer ein Scrollbereich in ihr liegt näher am Zeiger.
    fn wheel_region(&self, p: Point) -> Option<usize> {
        for i in self.chain(self.hit(p)) {
            let r = &self.regions[i];
            if r.handlers.wheel.is_some() {
                return Some(i);
            }
            if r.scroll || r.opaque {
                return None;
            }
        }
        None
    }

    /// Maustaste auf einer Scrollleiste: auf dem Daumen beginnt das Ziehen, daneben blättert
    /// es eine Seite in diese Richtung (wie unter Windows und Linux).
    fn press_scrollbar(&mut self, target: ScrollTarget, thumb: Rect, p: Point) {
        let now = velt_core::clock::now();
        let (at, from, to) =
            if target.horizontal { (p.x, thumb.x, thumb.right()) } else { (p.y, thumb.y, thumb.bottom()) };
        let st = self.store.scroll(target.id);
        if (from..=to).contains(&at) {
            st.bar_drag = true;
            st.target = None;
            st.velocity = 0.0;
            st.last_input = Some(now);
            self.scroll_drag = Some((target, at - from));
        } else {
            let page = (st.viewport * 0.9).max(1.0);
            st.input(if at < from { -page } else { page }, false, ScrollPhase::None, now);
            self.store.publish_scroll(target.id);
        }
        self.needs_layout |= target.virtual_list;
        self.needs_paint = true;
    }

    /// Gezogenen Daumen der Maus nachführen.
    fn drag_scrollbar(&mut self, target: ScrollTarget, grab: f32, p: Point) {
        let Some(rect) = self.region_by_id(target.id).map(|r| r.rect) else { return };
        let start = if target.horizontal { p.x } else { p.y } - grab;
        self.store.scroll(target.id).drag_thumb_to(start, rect, target.horizontal, velt_core::clock::now());
        self.store.publish_scroll(target.id);
        self.needs_layout |= target.virtual_list;
        self.needs_paint = true;
    }

    /// Zeiger bewegt: Leiste darunter hervorheben; unter Windows/Linux zeigt ein Scrollbereich
    /// seine Leiste kurz, sobald sich der Zeiger über ihm bewegt (macOS: nur beim Scrollen).
    fn hover_scrollbar(&mut self, p: Point, top: Option<usize>) {
        let over = self.scrollbar_at(p, top).map(|(t, _)| t.id);
        if over != self.bar_hover {
            self.set_bar_hover(over);
        }
        if KeyScheme::current() != KeyScheme::Pc {
            return;
        }
        let mut area = None;
        let mut c = top;
        while let Some(i) = c {
            let r = &self.regions[i];
            if r.scroll {
                area = Some(r.id);
                break;
            }
            if r.opaque {
                break;
            }
            c = r.parent;
        }
        if let Some(id) = area
            && self.store.peek(id).and_then(|e| e.scroll.as_ref()).is_some_and(|s| s.max > 0.5)
        {
            let st = self.store.scroll(id);
            let hidden = st.bar.target() < 0.5;
            st.peek = Some(velt_core::clock::now());
            self.needs_paint |= hidden;
        }
    }

    fn set_bar_hover(&mut self, over: Option<u64>) {
        if let Some(old) = self.bar_hover
            && self.store.peek(old).is_some_and(|e| e.scroll.is_some())
        {
            self.store.scroll(old).bar_hover = false;
        }
        if let Some(new) = over {
            self.store.scroll(new).bar_hover = true;
        }
        self.bar_hover = over;
        self.needs_paint = true;
    }

    /// Der Scrollbereich unter `p`, der dieses Delta bekommt, und das Delta entlang seiner Achse.
    /// Ohne Bewegung (nur Gestenphase): der innerste.
    fn scroll_target(&self, p: Point, delta: Point, precise: bool) -> Option<(ScrollTarget, f32)> {
        let phase_only = delta == Point::ZERO;
        let sideways = delta.x.abs() > delta.y.abs();
        let chain = self.chain(self.hit(p));
        for (n, &i) in chain.iter().enumerate() {
            let r = &self.regions[i];
            if r.scroll {
                let horizontal = r.scroll_x;
                let d = if phase_only || horizontal == sideways {
                    if horizontal { delta.x } else { delta.y }
                } else if chain[n + 1..]
                    .iter()
                    .any(|&j| self.regions[j].scroll && self.regions[j].scroll_x != horizontal)
                {
                    // Quer zu diesem Bereich: ein äußerer Bereich der anderen Achse scrollt.
                    continue;
                } else if horizontal && !precise {
                    // Mausrad über einer waagerechten Leiste, außen scrollt nichts senkrecht.
                    delta.y
                } else if horizontal {
                    delta.x
                } else {
                    delta.y
                };
                let target = ScrollTarget { id: r.id, horizontal, virtual_list: r.scroll_virtual, provisional: false };
                return Some((target, d));
            }
            if r.opaque {
                return None;
            }
        }
        None
    }

    /// Kein Scrollbereich unter dem Zeiger (Seitenleiste, Titelleiste, fester Kopf, Kartenrand):
    /// dann scrollt senkrecht die größte sichtbare senkrechte Scroll-Fläche der Seite – wie im
    /// Browser, wo das Mausrad über festen Flächen die Seite mitnimmt. Über einem Modal oder
    /// einer undurchlässigen Fläche bleibt es aus, und eine waagerechte Geste scrollt nichts an.
    fn page_scroll_target(&self, p: Point, delta: Point, _precise: bool) -> Option<(ScrollTarget, f32)> {
        let dy = delta.y;
        if self.modal_id.is_some() || dy == 0.0 {
            return None;
        }
        if self.chain(self.hit(p)).iter().any(|&i| self.regions[i].opaque) {
            return None;
        }
        let viewport = Rect::new(0.0, 0.0, self.viewport.w, self.viewport.h);
        let mut best: Option<(f32, ScrollTarget)> = None;
        for r in &self.regions {
            if !r.scroll || r.scroll_x {
                continue;
            }
            let visible = r.rect.intersect(&viewport);
            let area = visible.w.max(0.0) * visible.h.max(0.0);
            if area <= 1.0 || best.is_some_and(|(a, _)| area <= a) {
                continue;
            }
            let scrollable = self.store.peek(r.id).and_then(|e| e.scroll.as_ref()).is_some_and(|s| s.max > 0.5);
            if !scrollable {
                continue;
            }
            best = Some((
                area,
                ScrollTarget { id: r.id, horizontal: false, virtual_list: r.scroll_virtual, provisional: false },
            ));
        }
        best.map(|(_, target)| (target, dy))
    }

    fn send_scroll(&mut self, target: ScrollTarget, delta: f32, precise: bool, phase: ScrollPhase, now: Instant) {
        self.store.scroll(target.id).input(-delta, precise, phase, now);
        self.store.publish_scroll(target.id);
        self.needs_layout |= target.virtual_list;
        self.needs_paint = true;
    }

    /// Tastatur. Rückgabe: verarbeitet?
    pub fn key(&mut self, ev: KeyEvent) -> bool {
        let _scope = self.scope();
        let m = ev.modifiers;
        if (m.primary() && m.shift && ev.is_char("i")) || ev.key == Key::F(12) {
            self.inspector = !self.inspector;
            self.needs_paint = true;
            return true;
        }
        if m.primary() && m.shift && ev.is_char("b") {
            self.debug_bounds = !self.debug_bounds;
            self.needs_paint = true;
            return true;
        }
        // Fokus hinter einem offenen Modal zählt nicht (Fokus-Falle).
        if let Some(fid) = self.focused
            && !self.in_focus_scope(fid)
        {
            self.focused = None;
        }
        let focus_before = self.focused;
        // Eigene Editoren und Terminals (`on_raw_key`) bekommen jede Taste zuerst, auch Tab und Enter.
        if let Some(h) = self.focused.and_then(|f| self.region_by_id(f)).and_then(|r| r.handlers.raw_key.clone())
            && guard("Tasten-Handler", || h(&ev)).unwrap_or(false)
        {
            self.needs_paint = true;
            return true;
        }
        // Das eigene `on_key` des fokussierten Feldes kommt vor dessen eingebautem Bearbeiten (wie
        // `keydown` im DOM vor der Standardaktion): ↑/↓ für Listen, Enter/⇧Enter für Weiter/Zurück.
        let own = self
            .focused
            .and_then(|fid| self.region_by_id(fid).filter(|r| r.input.is_some()).and_then(|r| r.handlers.key.clone()));
        if let Some(h) = &own
            && guard("Tasten-Handler", || h(&ev)).unwrap_or(false)
        {
            self.needs_paint = true;
            return true;
        }
        if let Some(fid) = self.focused {
            if let Some(h) = self.region_by_id(fid).and_then(|r| r.custom_input.clone()) {
                if guard("Eingabe", || h.borrow_mut().key(&ev)).unwrap_or(false) {
                    self.needs_paint = true;
                    return true;
                }
            } else if self.edit_input(fid, &ev) {
                return true;
            }
        }
        if let Some(adjust) = self.focused.and_then(|id| self.region_by_id(id)).and_then(|r| r.handlers.adjust.clone())
        {
            let one = if m.shift { 10 } else { 1 };
            let steps = match ev.key {
                Key::Left | Key::Down => -one,
                Key::Right | Key::Up => one,
                Key::PageDown => -10,
                Key::PageUp => 10,
                _ => 0,
            };
            if steps != 0 {
                guard("Regler", || adjust(steps));
                self.needs_paint = true;
                return true;
            }
        }
        // Benannte Actions aus der Keymap – nach der Textbearbeitung (Tippen gehört ins Feld),
        // vor eingebauter Enter/Leertaste-Auslösung und freien `on_key`-Handlern.
        if self.dispatch_action(&ev, focus_before) {
            return true;
        }
        if ev.key == Key::Tab {
            let focusables = self.focus_order();
            if !focusables.is_empty() {
                let next = match self.focused.and_then(|f| focusables.iter().position(|id| *id == f)) {
                    Some(i) if m.shift => focusables[(i + focusables.len() - 1) % focusables.len()],
                    Some(i) => focusables[(i + 1) % focusables.len()],
                    None if m.shift => *focusables.last().unwrap(),
                    None => focusables[0],
                };
                self.focused = Some(next);
                // Wie in nativen Apps: per Tab betretenes Textfeld markiert seinen ganzen Inhalt.
                if let Some(len) =
                    self.region_by_id(next).and_then(|r| r.input.as_ref()).map(|i| i.value.with(|v| v.len()))
                {
                    let st = self.store.input(next);
                    st.anchor = 0;
                    st.cursor = len;
                    st.blink_start = velt_core::clock::now();
                }
                self.needs_paint = true;
                return true;
            }
        }
        if matches!(ev.key, Key::Enter | Key::Space)
            && let Some(fid) = self.focused
            && let Some(r) = self.region_by_id(fid).cloned()
            && r.input.is_none()
            && let Some(click) = r.handlers.click.clone()
        {
            let ev_cx = self.event(&r, r.rect.center(), Point::ZERO, Point::ZERO, DragPhase::End, 1);
            guard("Click handler", || click(&ev_cx));
            self.needs_paint = true;
            return true;
        }
        let handlers = self.key_handlers.clone();
        for h in handlers.iter().rev() {
            // Das eigene `on_key` des Feldes hatte seine Chance schon.
            if own.as_ref().is_some_and(|o| std::rc::Rc::ptr_eq(o, h)) {
                continue;
            }
            if guard("Key handler", || h(&ev)).unwrap_or(false) {
                self.needs_paint = true;
                return true;
            }
        }
        // Windows/Linux: F11 schaltet Vollbild um, wenn die App die Taste nicht selbst nutzt
        // (macOS: ⌃⌘F in der Shell).
        if KeyScheme::current() == KeyScheme::Pc && ev.key == Key::F(11) && m == Modifiers::default() {
            window_action(WindowAction::ToggleFullscreen);
            return true;
        }
        false
    }

    /// Keymap-Action zustellen: Kontextkette des Fokus sammeln, Bindung auflösen, Handler vom
    /// fokussierten Element nach außen suchen und ausführen.
    fn dispatch_action(&mut self, ev: &KeyEvent, focus: Option<u64>) -> bool {
        let focus_idx = focus.and_then(|fid| self.regions.iter().rposition(|r| r.id == fid));
        let mut contexts: Vec<Rc<str>> = Vec::new();
        if let Some(mut idx) = focus_idx {
            while let Some(r) = self.regions.get(idx) {
                if let Some(c) = &r.key_context {
                    contexts.push(c.clone());
                }
                match r.parent {
                    Some(p) => idx = p,
                    None => break,
                }
            }
        } else {
            // Ohne Fokus gelten die Kontexte der Wurzelbereiche (z. B. `.key_context` am Root).
            for r in &self.regions {
                if let Some(c) = &r.key_context
                    && !contexts.iter().any(|x| x == c)
                {
                    contexts.push(c.clone());
                }
            }
        }
        let Some(action) = crate::actions::resolve(ev, &contexts) else { return false };
        let find = |r: &HitRegion| -> Option<crate::actions::ActionFn> {
            let list = r.handlers.actions.as_ref()?;
            list.iter().find(|(name, _)| name.as_ref() == action.as_ref()).map(|(_, f)| f.clone())
        };
        let handler = if let Some(idx) = focus_idx {
            let mut cur = Some(idx);
            let mut found = None;
            while let Some(i) = cur {
                let r = &self.regions[i];
                if let Some(f) = find(r) {
                    found = Some(f);
                    break;
                }
                cur = r.parent;
            }
            found
        } else {
            let mut found = None;
            for r in self.regions.iter().rev() {
                if r.parent.is_none()
                    && let Some(f) = find(r)
                {
                    found = Some(f);
                    break;
                }
            }
            found
        };
        let Some(h) = handler else { return false };
        let ae = crate::actions::ActionEvent { action, key: ev.clone() };
        guard("Action", || h(&ae));
        self.needs_paint = true;
        true
    }

    fn edit_input(&mut self, id: u64, ev: &KeyEvent) -> bool {
        let Some(region) = self.region_by_id(id) else {
            // Fokussiertes Element ist verschwunden.
            self.focused = None;
            return false;
        };
        // Kein Textfeld (Button, Schalter …): Taste weiterreichen – Enter/Leertaste lösen ihn aus.
        let Some(info) = region.input.clone() else { return false };
        // Zahlenfeld & Co.: Pfeile hoch/runter gehören den Tasten-Handlern (`pass_arrow_keys`).
        if info.pass_arrows
            && !info.multiline
            && matches!(ev.key, Key::Up | Key::Down | Key::PageUp | Key::PageDown)
            && !ev.modifiers.shift
        {
            return false;
        }
        let m = ev.modifiers;
        // macOS: ⌘←/⌘→/⌘⌫ wirken auf die Zeile, ⌥ auf Wörter. Windows/Linux: Strg auf Wörter,
        // Zeilen über Pos1/Ende; Alt+←/→ gehört der App (Zurück/Vor im Router).
        let mac = KeyScheme::current() == KeyScheme::Mac;
        let line_mod = mac && m.cmd;
        let word_mod = m.word();
        let ml = info.multiline;
        let original = info.value.get();
        let mut text = original.clone();
        let len = text.len();
        let st = self.store.input(id);
        let mut cur = grapheme_floor(&text, st.cursor);
        let mut anc = grapheme_floor(&text, st.anchor);
        let orig_cur = cur;
        let (a, b) = (cur.min(anc), cur.max(anc));
        let has_sel = a != b;
        // Passwortfelder verraten keine Wortgrenzen: Wortsprünge gehen an Anfang/Ende.
        let secure = info.secure;
        let word_start = |s: &str, i: usize| {
            if secure {
                return 0;
            }
            let t = s[..i].trim_end();
            t.char_indices().rev().find(|(_, c)| c.is_whitespace()).map(|(j, c)| j + c.len_utf8()).unwrap_or(0)
        };
        let word_end = |s: &str, i: usize| {
            if secure {
                return s.len();
            }
            let rest = &s[i..];
            let skip = rest.len() - rest.trim_start().len();
            rest[skip..].find(|c: char| c.is_whitespace()).map(|j| i + skip + j).unwrap_or(s.len())
        };
        // Logische Zeile (Absatz) – bei einzeiligen Feldern das ganze Feld.
        let line_start = |s: &str, i: usize| if ml { s[..i].rfind('\n').map(|j| j + 1).unwrap_or(0) } else { 0 };
        let line_end =
            |s: &str, i: usize| if ml { s[i..].find('\n').map(|j| i + j).unwrap_or(s.len()) } else { s.len() };
        let mut changed = false;
        let mut handled = true;
        let mut history = false;
        let mut keep_goal = false;
        // Art der Änderung: 1 = Tippen, 2 = Löschen, 3 = Sonstiges (nur 1/2 werden zusammengefasst).
        let mut kind = 3u8;
        let redo_key = (m.primary() && m.shift && ev.is_char("z")) || (m.primary() && !m.shift && ev.is_char("y"));
        let undo_key = m.primary() && !m.shift && ev.is_char("z");
        if undo_key || redo_key {
            let (from, to) = if undo_key { (&mut st.undo, &mut st.redo) } else { (&mut st.redo, &mut st.undo) };
            if let Some((t, c)) = from.pop() {
                to.push((text.clone(), cur));
                text = t;
                cur = c.min(text.len());
                anc = cur;
                changed = true;
                history = true;
            }
        } else {
            match &ev.key {
                Key::Escape => {
                    // Fokus abgeben und weiterreichen: ein Dialog/Sheet schließt mit einem einzigen Esc.
                    self.focused = None;
                    self.needs_paint = true;
                    return false;
                }
                Key::Enter if ml && !m.primary() && (!info.submit_on_enter || m.shift) => {
                    text.replace_range(a..b, "\n");
                    cur = a + 1;
                    anc = cur;
                    changed = true;
                }
                Key::Enter => {
                    if let Some(f) = &info.on_submit {
                        guard("on_submit", || f(&text));
                    }
                    return true;
                }
                Key::Tab => return false,
                Key::Backspace => {
                    if has_sel {
                        text.replace_range(a..b, "");
                        cur = a;
                    } else if line_mod {
                        let ls = line_start(&text, cur);
                        let from = if ls == cur && cur > 0 { prev_grapheme(&text, cur) } else { ls };
                        text.replace_range(from..cur, "");
                        cur = from;
                    } else if word_mod {
                        let w = word_start(&text, cur);
                        text.replace_range(w..cur, "");
                        cur = w;
                    } else if cur > 0 {
                        let p = prev_grapheme(&text, cur);
                        text.replace_range(p..cur, "");
                        cur = p;
                    }
                    anc = cur;
                    changed = text != original;
                    kind = 2;
                }
                Key::Delete => {
                    if has_sel {
                        // Windows/Linux: Umschalt+Entf schneidet aus.
                        if !mac && m.shift && !m.ctrl && !info.secure {
                            clipboard::set(&text[a..b]);
                        }
                        text.replace_range(a..b, "");
                        cur = a;
                    } else if word_mod {
                        let e = word_end(&text, cur);
                        text.replace_range(cur..e, "");
                    } else if cur < len {
                        let n = next_grapheme(&text, cur);
                        text.replace_range(cur..n, "");
                    }
                    anc = cur;
                    changed = text != original;
                    kind = 2;
                }
                Key::Left | Key::Right if !mac && m.alt && !m.ctrl => handled = false,
                Key::Left => {
                    cur = if has_sel && !m.shift {
                        a
                    } else if line_mod {
                        line_start(&text, cur)
                    } else if word_mod {
                        word_start(&text, cur)
                    } else {
                        prev_grapheme(&text, cur)
                    };
                    if !m.shift {
                        anc = cur;
                    }
                }
                Key::Right => {
                    cur = if has_sel && !m.shift {
                        b
                    } else if line_mod {
                        line_end(&text, cur)
                    } else if word_mod {
                        word_end(&text, cur)
                    } else {
                        next_grapheme(&text, cur)
                    };
                    if !m.shift {
                        anc = cur;
                    }
                }
                // ⌥⌘↑/↓ (Strg+Alt): keine Textbewegung – gehört der App (z. B. vorheriger/nächster Eintrag).
                Key::Up | Key::Down if m.alt && m.primary() => handled = false,
                Key::Up | Key::Down if ml && !m.primary() => {
                    // Sichtbare Zeile hoch/runter, Spalte (x) bleibt erhalten.
                    let lay = &info.layout;
                    let li = lay.line_of(cur);
                    let gx = st.goal_x.unwrap_or_else(|| lay.caret(cur).0);
                    cur = match ev.key {
                        Key::Up if li == 0 => 0,
                        Key::Up => lay.hit_in_line(li - 1, gx),
                        _ if li + 1 >= lay.lines.len() => text.len(),
                        _ => lay.hit_in_line(li + 1, gx),
                    }
                    .min(text.len());
                    while !text.is_char_boundary(cur) {
                        cur -= 1;
                    }
                    st.goal_x = Some(gx);
                    keep_goal = true;
                    if !m.shift {
                        anc = cur;
                    }
                }
                // Pos1/Ende: Zeile; mit ⌘ bzw. Strg (und ⌘↑/⌘↓) der ganze Text.
                Key::Home | Key::Up => {
                    cur = if ml && ev.key == Key::Home && !m.primary() { line_start(&text, cur) } else { 0 };
                    if !m.shift {
                        anc = cur;
                    }
                }
                Key::End | Key::Down => {
                    cur = if ml && ev.key == Key::End && !m.primary() { line_end(&text, cur) } else { text.len() };
                    if !m.shift {
                        anc = cur;
                    }
                }
                Key::Char(c) if m.primary() => match c.to_lowercase().as_str() {
                    "a" => {
                        anc = 0;
                        cur = len;
                    }
                    // Passwortfelder: nie in die Zwischenablage kopieren/ausschneiden.
                    "c" => {
                        if has_sel && !info.secure {
                            clipboard::set(&text[a..b]);
                        }
                    }
                    "x" => {
                        if has_sel && !info.secure {
                            clipboard::set(&text[a..b]);
                            text.replace_range(a..b, "");
                            cur = a;
                            anc = a;
                            changed = true;
                        }
                    }
                    "v" => {
                        // Erst die App fragen (Dateien/Bild anhängen), sonst Text einfügen.
                        PASTE_INSTEAD.with(|p| p.borrow_mut().take());
                        let taken = info.on_paste.as_ref().is_some_and(|f| guard("on_paste", || f()).unwrap_or(false));
                        let instead = PASTE_INSTEAD.with(|p| p.borrow_mut().take());
                        let pasted = if taken { instead } else { clipboard::get() };
                        if let Some(p) = pasted {
                            let p = if ml {
                                p.replace("\r\n", "\n").replace('\r', "\n")
                            } else {
                                p.replace(['\n', '\r'], " ")
                            };
                            text.replace_range(a..b, &p);
                            cur = a + p.len();
                            anc = cur;
                            changed = true;
                        }
                    }
                    _ => handled = false,
                },
                _ => match &ev.text {
                    Some(t) if !t.is_empty() && m.types_text() && t.chars().all(|c| !c.is_control()) => {
                        text.replace_range(a..b, t);
                        cur = a + t.len();
                        anc = cur;
                        changed = true;
                        kind = if has_sel { 3 } else { 1 };
                    }
                    _ => handled = false,
                },
            }
        }
        if !keep_goal {
            st.goal_x = None;
        }
        st.cursor = grapheme_floor(&text, cur);
        st.anchor = grapheme_floor(&text, anc);
        st.blink_start = velt_core::clock::now();
        if changed && !history {
            // Rückgängig: zusammenhängendes Tippen/Löschen ist ein Schritt.
            let now = velt_core::clock::now();
            let merge = kind != 3
                && st.last_edit.is_some_and(|(t, k)| k == kind && now.duration_since(t) < Duration::from_millis(1200));
            if !merge {
                st.undo.push((original, orig_cur));
                if st.undo.len() > 200 {
                    st.undo.remove(0);
                }
            }
            st.redo.clear();
            st.last_edit = Some((now, kind));
        } else if history {
            st.last_edit = None;
        }
        if changed {
            commit_input(&info, text);
        }
        self.needs_paint = true;
        handled
    }

    /// Wird ein Eingabefeld bearbeitet (Textfeld, eigener Editor mit `InputHandler` oder
    /// `on_raw_key`)? (Die Shell aktiviert dann IME.)
    pub fn has_focus(&self) -> bool {
        self.focused
            .and_then(|f| self.region_by_id(f))
            .is_some_and(|r| r.input.is_some() || r.custom_input.is_some() || r.handlers.raw_key.is_some())
    }

    /// IME-Vorschau (z. B. Japanisch/Chinesisch, noch nicht bestätigt) am Cursor zeigen.
    pub fn ime_preedit(&mut self, s: &str) {
        let _scope = self.scope();
        let Some(id) = self.focused else { return };
        if let Some(h) = self.region_by_id(id).and_then(|r| r.custom_input.clone()) {
            guard("Eingabe", || h.borrow_mut().ime_preedit(s));
            self.needs_paint = true;
        } else if self.region_by_id(id).is_some_and(|r| r.input.is_some()) {
            self.store.input(id).preedit = s.to_string();
            self.needs_paint = true;
        }
    }

    /// Wo das IME-Kandidatenfenster erscheinen soll (Cursor-Rechteck des fokussierten Feldes, pt).
    pub fn ime_cursor_area(&mut self) -> Option<Rect> {
        let id = self.focused?;
        let region = self.region_by_id(id)?;
        if let Some(h) = region.custom_input.clone() {
            let rect = region.rect;
            return h.borrow().ime_cursor_area(rect);
        }
        if region.input.is_none() && region.handlers.raw_key.is_some() {
            // Eigener Editor: seine Fläche (den Cursor darin kennt nur er).
            return Some(region.rect);
        }
        let info = region.input.clone()?;
        let st = self.store.input(id);
        let cur = st.cursor.min(info.value.with(|v| v.len()));
        let (x, top, h) = if info.empty {
            (0.0, 0.0, info.layout.size.h)
        } else if info.multiline {
            info.layout.caret(cur)
        } else {
            (info.layout.caret_x(cur), 0.0, info.layout.size.h)
        };
        let y0 = if info.multiline { info.text_origin_y } else { self.region_by_id(id)?.rect.y };
        let h = if info.multiline { h } else { self.region_by_id(id)?.rect.h };
        Some(Rect::new(info.text_origin_x + x, y0 + top, 2.0, h))
    }

    /// Text aus der IME (z. B. Japanisch) einfügen.
    pub fn ime_commit(&mut self, s: &str) {
        let _scope = self.scope();
        let Some(id) = self.focused else { return };
        let ev =
            KeyEvent { key: Key::Other, text: Some(s.to_string()), modifiers: Modifiers::default(), repeat: false };
        if let Some(h) = self.region_by_id(id).and_then(|r| r.custom_input.clone()) {
            guard("Eingabe", || h.borrow_mut().ime_commit(s));
            self.needs_paint = true;
            return;
        }
        if let Some(h) = self.region_by_id(id).and_then(|r| r.handlers.raw_key.clone()) {
            guard("Tasten-Handler", || h(&ev));
            self.needs_paint = true;
            return;
        }
        if self.region_by_id(id).is_some_and(|r| r.input.is_some()) {
            self.store.input(id).preedit.clear();
            self.edit_input(id, &ev);
        }
    }

    /// Deterministischer JSON-Dump des gesamten sichtbaren UI-Baums (inkl. offener Portale/Modals)
    /// für KI-Agents & automatisierte Tests (`--dump-tree`).
    pub fn dump_tree_json(&self) -> String {
        let mut out = String::from("{\"viewport\":[");
        out.push_str(&format!("{:.1},{:.1}],\"focused\":", self.viewport.w, self.viewport.h));
        match self.focused {
            Some(id) => out.push_str(&id.to_string()),
            None => out.push_str("null"),
        }
        out.push_str(",\"root\":");
        match &self.root {
            Some(root) => dump_node_json(self, root, self.focused, &mut out),
            None => out.push_str("null"),
        }
        out.push('}');
        out
    }

    // ------------------------------------------------------------------ Barrierefreiheit

    /// Screenreader an/aus (von der Shell gemeldet). Solange aktiv, merkt sich der Painter
    /// das Bildschirm-Rechteck jedes Elements für den Semantik-Baum.
    pub fn set_a11y_active(&mut self, on: bool) {
        let on = on || crate::devtools::capture();
        if on != self.a11y_active {
            self.a11y_active = on;
            self.needs_paint = true;
        }
    }

    pub fn a11y_active(&self) -> bool {
        self.a11y_active
    }

    /// Semantik-Baum des aktuellen Frames (Rollen, Namen, Werte, Zustände, Rechtecke in pt).
    /// Bei offenem Dialog enthält er – wie `aria-modal` – nur den Dialog.
    pub fn a11y_tree(&self, title: &str) -> crate::a11y::A11yTree {
        use crate::a11y::{A11yNode, A11yTree, BuildCx, Role, WINDOW_NODE, walk};
        let mut cx =
            BuildCx { painted: &self.painted, regions: &self.regions, nodes: Vec::new(), seen: FxHashMap::default() };
        let mut top = Vec::new();
        if let Some(root) = &self.root {
            let modal = self.modal_id;
            if modal.is_none() {
                walk(root, &mut cx, &mut top);
            }
            // Bei offenem Modal: das Modal und alles, was darüber liegt (Popover im Dialog).
            let first = modal.and_then(|m| self.painted_portals.iter().position(|p| p.id == m)).unwrap_or(0);
            for pref in &self.painted_portals[first..] {
                with_path(root, &pref.path, &mut |portal_el| {
                    if let Some(content) = portal_el.children.first() {
                        walk(content, &mut cx, &mut top);
                    }
                });
            }
        }
        let mut nodes = cx.nodes;
        let focus = self.focused.filter(|f| nodes.iter().any(|n| n.id == *f)).unwrap_or(WINDOW_NODE);
        let mut win = A11yNode {
            id: WINDOW_NODE,
            role: Role::Window,
            label: title.to_string(),
            description: None,
            value: None,
            placeholder: None,
            bounds: Rect::new(0.0, 0.0, self.viewport.w, self.viewport.h),
            children: top,
            clickable: false,
            focusable: false,
            checked: None,
            selected: None,
            expanded: None,
            disabled: false,
            range: None,
            adjustable: false,
            modal: false,
        };
        win.children.dedup();
        nodes.push(win);
        A11yTree { root: WINDOW_NODE, focus, nodes }
    }

    /// Aktion einer Hilfstechnologie ausführen (VoiceOver „Drücken“, Fokus, Wert setzen).
    pub fn a11y_action(&mut self, id: u64, action: crate::a11y::A11yAction) -> bool {
        let _scope = self.scope();
        use crate::a11y::A11yAction;
        let Some(r) = self.region_by_id(id).cloned() else { return false };
        if !self.in_focus_scope(id) && action != A11yAction::Blur {
            return false;
        }
        match action {
            A11yAction::Increment | A11yAction::Decrement => {
                let Some(adjust) = r.handlers.adjust else { return false };
                guard("Regler", || adjust(if action == A11yAction::Increment { 1 } else { -1 }));
            }
            A11yAction::Click => {
                if r.input.is_some() {
                    self.focused = Some(id);
                } else if let Some(f) = r.handlers.click.clone().or_else(|| r.handlers.press.clone()) {
                    let ev = self.event(&r, r.rect.center(), Point::ZERO, Point::ZERO, DragPhase::End, 1);
                    guard("Click handler", || f(&ev));
                } else {
                    return false;
                }
            }
            A11yAction::Focus => {
                if !r.focusable || !self.in_focus_scope(id) {
                    return false;
                }
                self.focused = Some(id);
            }
            A11yAction::Blur => {
                if self.focused == Some(id) {
                    self.focused = None;
                }
            }
            A11yAction::SetValue(v) => {
                let Some(info) = r.input else { return false };
                commit_input(&info, v);
            }
        }
        self.needs_paint = true;
        true
    }

    /// Findet das oberste sichtbare Element mit passender `.test_id("…")` und liefert sein Bildschirm-Rechteck (pt).
    ///
    /// Maßgeblich ist das zuletzt **gezeichnete** Rechteck (inkl. Scroll-Offset, Transform und Clip):
    /// weggescrollte oder abgeschnittene Elemente gelten als unsichtbar.
    pub fn find_by_test_id(&self, tid: &str) -> Option<Rect> {
        let root = self.root.as_ref()?;
        let mut found = None;
        visit_visible(root, &mut |el| {
            if el.extra.as_deref().and_then(|e| e.test_id.as_deref()) == Some(tid)
                && let Some(r) = self.painted.get(&el.id)
                && !r.is_empty()
            {
                found = Some(*r);
            }
        });
        found
    }

    /// Bildschirm-Rechteck eines Elements, so wie es zuletzt gezeichnet wurde.
    fn screen_rect(&self, el: &Element) -> Rect {
        if let Some(r) = self.painted.get(&el.id) {
            return *r;
        }
        if let Some(r) = self.region_by_id(el.id) {
            return if r.clip == Rect::EVERYTHING { r.rect } else { r.rect.intersect(&r.clip) };
        }
        el.rect
    }

    /// Findet das oberste sichtbare Element, dessen Text (oder Placeholder) `needle` enthält.
    pub fn find_by_text(&self, needle: &str) -> Option<Rect> {
        let root = self.root.as_ref()?;
        let mut found = None;
        visit_visible(root, &mut |el| {
            let matches = match &el.kind {
                Kind::Text(s) => s.text.contains(needle),
                Kind::TextInput(s) => {
                    (!s.secure && s.value.with(|v| v.contains(needle))) || s.placeholder.contains(needle)
                }
                _ => false,
            };
            if matches && !el.rect.is_empty() {
                found = Some(el.rect);
            }
        });
        found
    }
}

fn visit_visible(el: &Element, f: &mut impl FnMut(&Element)) {
    if el.layout.hidden {
        return;
    }
    if let Kind::Memo(cell) = &el.kind {
        visit_visible(&cell.borrow().child, f);
    } else {
        f(el);
    }
    for c in &el.children {
        visit_visible(c, f);
    }
}

fn json_escape(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn dump_node_json(ui: &Ui, el: &Element, focused: Option<u64>, out: &mut String) {
    if let Kind::Memo(cell) = &el.kind {
        dump_node_json(ui, &cell.borrow().child, focused, out);
        return;
    }
    let rect = ui.screen_rect(el);
    let kind = match &el.kind {
        Kind::Container => "container",
        Kind::Text(_) => "text",
        Kind::Scroll { .. } => "scroll",
        Kind::VirtualList { .. } => "virtual_list",
        Kind::TextInput(_) => "input",
        Kind::Canvas(_) => "canvas",
        Kind::Portal(_) => "portal",
        Kind::Icon(_) => "icon",
        Kind::Image(_) => "image",
        Kind::Memo(_) => "memo",
    };
    let tid = el.extra.as_deref().and_then(|e| e.test_id.as_deref());
    let clickable = el.extra.as_deref().is_some_and(|e| e.handlers.click.is_some() || e.handlers.drag.is_some());
    out.push_str(&format!(
        "{{\"id\":{},\"kind\":\"{kind}\",\"rect\":[{:.1},{:.1},{:.1},{:.1}],\"clickable\":{clickable},\"focused\":{}",
        el.id,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        focused == Some(el.id)
    ));
    if let Some(t) = tid {
        out.push_str(",\"test_id\":");
        json_escape(t, out);
    }
    if let Some(n) = el.extra.as_deref().and_then(|e| e.name) {
        out.push_str(",\"name\":");
        json_escape(n, out);
    }
    if let Some(a) = el.extra.as_deref().and_then(|e| e.a11y.as_deref()) {
        if let Some(r) = a.role {
            out.push_str(&format!(",\"role\":\"{}\"", r.as_str()));
        }
        if let Some(l) = &a.label {
            out.push_str(",\"aria_label\":");
            json_escape(l, out);
        }
        if let Some(c) = a.checked {
            out.push_str(&format!(",\"checked\":{c}"));
        }
        if let Some(c) = a.selected {
            out.push_str(&format!(",\"selected\":{c}"));
        }
    }
    match &el.kind {
        Kind::Text(s) => {
            out.push_str(",\"text\":");
            json_escape(&s.text, out);
        }
        Kind::TextInput(s) => {
            if s.secure {
                // Geheimnisse verlassen nie den Prozess: weder Wert noch Länge.
                out.push_str(",\"secure\":true,\"placeholder\":");
                json_escape(&s.placeholder, out);
                out.push_str(&format!(",\"filled\":{}", s.value.with(|v| !v.is_empty())));
            } else {
                out.push_str(",\"text\":");
                s.value.with(|v| json_escape(if v.is_empty() { &s.placeholder } else { v }, out));
                out.push_str(",\"placeholder\":");
                json_escape(&s.placeholder, out);
            }
        }
        _ => {}
    }
    let vis_children: Vec<&Element> = el.children.iter().filter(|c| !c.layout.hidden).collect();
    if !vis_children.is_empty() {
        out.push_str(",\"children\":[");
        for (i, c) in vis_children.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            dump_node_json(ui, c, focused, out);
        }
        out.push(']');
    }
    out.push('}');
}

fn with_path(el: &Element, path: &[u32], f: &mut dyn FnMut(&Element)) {
    let Some((&first, rest)) = path.split_first() else {
        f(el);
        return;
    };
    if let Kind::Memo(cell) = &el.kind
        && first == 0
    {
        with_path(&cell.borrow().child, rest, f);
        return;
    }
    if let Some(child) = el.children.get(first as usize) {
        with_path(child, rest, f);
    }
}

fn with_path_mut(el: &mut Element, path: &[u32], f: &mut dyn FnMut(&mut Element)) {
    let Some((&first, rest)) = path.split_first() else {
        f(el);
        return;
    };
    if let Kind::Memo(cell) = &el.kind
        && first == 0
    {
        with_path_mut(&mut cell.borrow_mut().child, rest, f);
        return;
    }
    if let Some(child) = el.children.get_mut(first as usize) {
        with_path_mut(child, rest, f);
    }
}

fn tooltip_element(msg: &str, t: Theme) -> Element {
    crate::element::row()
        .px(10.0)
        .py(5.0)
        .squircle(t.radius_sm().max(6.0))
        .bg(t.primary)
        .color(t.primary_foreground)
        .shadows(t.shadow_md())
        .child(crate::element::text(msg).font_size(12.0).medium().nowrap())
}

fn clear_text(el: &mut Element) {
    el.text_layout = None;
    if let Some(c) = &mut el.measure_cache {
        c.clear();
    }
    el.reused = false;
    if let Kind::Memo(cell) = &el.kind {
        let mut c = cell.borrow_mut();
        c.resolved = false;
        c.last_avail = None;
        c.last_rect = None;
        clear_text(&mut c.child);
    }
    for c in &mut el.children {
        clear_text(c);
    }
}

fn atlas_count(atlas: &GlyphAtlas) -> u32 {
    atlas.glyph_count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{memo, use_state};
    use crate::element::{col, div, grid, row, scroll, text};
    use crate::overlay::anchored_portal;
    use crate::scroll_handle::ScrollHandle;
    use crate::widgets::{Dialog, button_ghost, button_outline, button_primary, input, progress};
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::Mutex;
    use std::time::Instant;
    use velt_core::{Signal, hot};

    static HOT_TEST_LOCK: Mutex<()> = Mutex::new(());

    struct TestEditor {
        text: Signal<String>,
        preedit: Signal<String>,
        committed: Signal<String>,
    }

    impl crate::input_protocol::InputHandler for TestEditor {
        fn key(&mut self, ev: &KeyEvent) -> bool {
            match &ev.key {
                Key::Char(c) if !ev.modifiers.primary() => {
                    self.text.update(|t| t.push_str(c));
                    true
                }
                Key::Backspace => {
                    self.text.update(|t| {
                        t.pop();
                    });
                    true
                }
                _ => false,
            }
        }
        fn ime_preedit(&mut self, text: &str) {
            self.preedit.set(text.to_string());
        }
        fn ime_commit(&mut self, text: &str) {
            self.preedit.set(String::new());
            self.committed.update(|c| c.push_str(text));
            self.text.update(|t| t.push_str(text));
        }
        fn ime_cursor_area(&self, rect: Rect) -> Option<Rect> {
            Some(Rect::new(rect.x + 4.0, rect.y + 2.0, 2.0, rect.h - 4.0))
        }
    }

    #[test]
    fn ergonomic_macros_and_signal_helpers() {
        let n = Signal::new(10i32);
        let open = Signal::new(false);
        assert_eq!(format!("{n}"), "10");

        let dummy_ev = EventCx {
            pos: Point::ZERO,
            local: Point::ZERO,
            rect: Rect::ZERO,
            delta: Point::ZERO,
            total: Point::ZERO,
            phase: crate::input::DragPhase::End,
            modifiers: Modifiers::default(),
            click_count: 1,
        };
        (n.inc())(&dummy_ev);
        assert_eq!(n.get(), 11);
        (n.dec())(&dummy_ev);
        assert_eq!(n.get(), 10);
        (n.add(5))(&dummy_ev);
        assert_eq!(n.get(), 15);
        (n.set_to(0))(&dummy_ev);
        assert_eq!(n.get(), 0);
        (open.toggler())(&dummy_ev);
        assert!(open.get());

        let tree = crate::vstack![
            crate::hstack![text(n), button_primary("OK")],
            crate::zstack![div().size(20.0, 20.0)],
            crate::card_box![text("Card")],
        ];
        assert_eq!(tree.children.len(), 3);
    }

    #[test]
    fn hot_patch_dialog_preserves_open_state_input_and_focus() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        hot::clear_patches();
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(900.0, 700.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();

        let dialog_open = Signal::new(true);
        let name = Signal::new(String::new());
        let email = Signal::new(String::from("ada@velt.rs"));

        let gap_line_cell = Rc::new(Cell::new(0u32));
        let btn_line_cell = Rc::new(Cell::new(0u32));
        let gap_l = gap_line_cell.clone();
        let btn_l = btn_line_cell.clone();

        let mut view = move |_cx: &mut Cx| {
            gap_l.set(line!() + 2);
            let footer_row =
                row().gap(8.0).w_full().justify_end().child(button_outline("Abbrechen").test_id("btn-cancel")).child({
                    btn_l.set(line!() + 1);
                    button_primary("Speichern").test_id("btn-save")
                });
            col().full().child(
                Dialog::new(dialog_open)
                    .title("Test-Dialog")
                    .description("Beschreibung")
                    .child(
                        col()
                            .gap(8.0)
                            .child(input(name, "Name eingeben").test_id("dlg-name"))
                            .child(input(email, "E-Mail").test_id("dlg-email")),
                    )
                    .footer(footer_row),
            )
        };

        for _ in 0..8 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }

        // Fokus ins erste Textfeld setzen & Text tippen
        let inp_rect = ui.find_by_test_id("dlg-name").expect("dlg-name sichtbar");
        ui.pointer_move(inp_rect.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let focused_before = ui.focused.expect("Textfeld fokussiert");

        for ch in "Hallo Velt".chars() {
            let s = ch.to_string();
            ui.key(KeyEvent {
                key: Key::Char(s.clone()),
                text: Some(s),
                modifiers: Modifiers::default(),
                repeat: false,
            });
        }
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(name.get(), "Hallo Velt");

        let c_before = ui.find_by_test_id("btn-cancel").expect("btn-cancel");
        let s_before = ui.find_by_test_id("btn-save").expect("btn-save");
        let gap_before = s_before.x - c_before.right();
        assert!((gap_before - 8.0).abs() < 1.0, "erwartete Gap ~8pt, war {gap_before}");

        // Echten Quelltext-Diff auf die echten Zeilen anwenden (wie `velt dev` beim Speichern):
        let gap_line = gap_line_cell.get();
        let btn_line = btn_line_cell.get();
        let prefix = "\n".repeat((gap_line - 1) as usize);
        let mid = "\n".repeat((btn_line - gap_line) as usize);
        let base_src = format!("{prefix}.gap(8.0){mid}button_primary(\"Speichern\")");
        let edit_src = format!("{prefix}.gap(28.0){mid}button_primary(\"Jetzt sichern\")");

        let hot_t0 = Instant::now();
        let diff = hot::diff_file(file!(), &base_src, &edit_src);
        let hot::DiffResult::Patched(entries) = diff else {
            panic!("erwartete Zero-Compile-Patch, bekam: {diff:?}");
        };
        hot::apply_patches(entries);

        // Nächster Frame mit aktivem Live-Patch (ohne Neustart!)
        ui.frame(&mut view, &mut scene, &mut atlas);
        let hot_ms = hot_t0.elapsed().as_secs_f32() * 1000.0;
        eprintln!("Hot-Patch Test: UI aktualisiert in {hot_ms:.2} ms bei offenem Dialog + Fokus");

        assert!(dialog_open.get(), "Dialog muss offen bleiben");
        assert_eq!(name.get(), "Hallo Velt", "Eingabe im Textfeld darf nicht verloren gehen");
        assert_eq!(ui.focused, Some(focused_before), "Tastaturfokus muss exakt erhalten bleiben");
        assert!(ui.find_by_text("Jetzt sichern").is_some(), "Button-Label muss live gepatcht sein");

        let c_after = ui.find_by_test_id("btn-cancel").expect("btn-cancel nach Patch");
        let s_after = ui.find_by_test_id("btn-save").expect("btn-save nach Patch");
        let gap_after = s_after.x - c_after.right();
        assert!((gap_after - 28.0).abs() < 1.0, "Abstand muss von 8 auf 28pt gesprungen sein (war {gap_after})");

        hot::clear_patches();
    }

    fn key(ui: &mut Ui, k: Key, shift: bool) {
        let text = match &k {
            Key::Char(c) => Some(c.clone()),
            _ => None,
        };
        ui.key(KeyEvent { key: k, text, modifiers: Modifiers { shift, ..Default::default() }, repeat: false });
    }

    fn typ(ui: &mut Ui, s: &str) {
        for ch in s.chars() {
            key(ui, Key::Char(ch.to_string()), false);
        }
    }

    /// Taste mit Modifiern wie von winit: Zeichentasten liefern ihren Text auch mit Strg/⌘.
    fn press(ui: &mut Ui, k: Key, modifiers: Modifiers) -> bool {
        let text = match &k {
            Key::Char(c) => Some(c.clone()),
            Key::Space => Some(" ".into()),
            _ => None,
        };
        ui.key(KeyEvent { key: k, text, modifiers, repeat: false })
    }

    /// Tastatur-Konventionen für diesen Test-Thread; danach wieder die des Systems.
    struct KeySchemeGuard;

    impl KeySchemeGuard {
        fn set(scheme: KeyScheme) -> Self {
            KeyScheme::set_for_thread(Some(scheme));
            KeySchemeGuard
        }
    }

    impl Drop for KeySchemeGuard {
        fn drop(&mut self) {
            KeyScheme::set_for_thread(None);
        }
    }

    #[test]
    fn text_editing_follows_mac_and_pc_conventions() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        clipboard::test_board::enable();
        let none = Modifiers::default();
        let shift = Modifiers { shift: true, ..none };
        let (cmd, ctrl, alt) =
            (Modifiers { cmd: true, ..none }, Modifiers { ctrl: true, ..none }, Modifiers { alt: true, ..none });
        let altgr = Modifiers { ctrl: true, alt: true, ..none };
        for scheme in [KeyScheme::Mac, KeyScheme::Pc] {
            let _keys = KeySchemeGuard::set(scheme);
            let mac = scheme == KeyScheme::Mac;
            // Kurzbefehl-, Wort- und Zeilentaste des jeweiligen Systems.
            let primary = if mac { cmd } else { ctrl };
            let word = if mac { alt } else { ctrl };
            let mut ui = Ui::new(TextSystem::new_fast());
            ui.fixed_dt = Some(1.0 / 60.0);
            ui.set_viewport(Size::new(600.0, 400.0), 2.0);
            let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
            let line = Signal::new(String::new());
            let note = Signal::new(String::new());
            let mut view = move |_cx: &mut Cx| {
                col()
                    .full()
                    .p(20.0)
                    .gap(10.0)
                    .child(input(line, "Zeile").test_id("line"))
                    .child(crate::widgets::textarea(note, "Notiz").test_id("note"))
            };
            ui.frame(&mut view, &mut scene, &mut atlas);
            let r = ui.find_by_test_id("line").unwrap();
            ui.pointer_move(r.center());
            ui.pointer_down(MouseButton::Left);
            ui.pointer_up(MouseButton::Left);
            typ(&mut ui, "eins zwei drei");
            let cursor = |ui: &mut Ui| ui.store.input(ui.focused.unwrap()).cursor;

            // Wort zurück (⌥← bzw. Strg+←) – unter Windows/Linux nicht etwa an den Zeilenanfang.
            press(&mut ui, Key::Left, word);
            assert_eq!(cursor(&mut ui), "eins zwei ".len(), "{scheme:?}: Wort zurück");
            // Wortweise löschen (⌥⌫ bzw. Strg+⌫) und vorwärts (⌥⌦ bzw. Strg+Entf).
            press(&mut ui, Key::Backspace, word);
            assert_eq!(line.get(), "eins drei", "{scheme:?}: Wort löschen");
            press(&mut ui, Key::Delete, word);
            assert_eq!(line.get(), "eins ", "{scheme:?}: Wort vorwärts löschen");
            // Zeilenanfang: ⌘← (macOS) bzw. Pos1 (Windows/Linux).
            if mac {
                press(&mut ui, Key::Left, cmd);
            } else {
                press(&mut ui, Key::Home, none);
            }
            assert_eq!(cursor(&mut ui), 0, "{scheme:?}: Zeilenanfang");
            // Alles markieren, kopieren, am Ende einfügen; Rückgängig und Wiederholen.
            press(&mut ui, Key::Char("a".into()), primary);
            press(&mut ui, Key::Char("c".into()), primary);
            assert_eq!(clipboard::get().as_deref(), Some("eins "), "{scheme:?}: kopieren");
            press(&mut ui, Key::End, none);
            press(&mut ui, Key::Char("v".into()), primary);
            assert_eq!(line.get(), "eins eins ", "{scheme:?}: einfügen");
            press(&mut ui, Key::Char("z".into()), primary);
            assert_eq!(line.get(), "eins ", "{scheme:?}: rückgängig");
            if mac {
                press(&mut ui, Key::Char("Z".into()), Modifiers { shift: true, ..cmd });
            } else {
                press(&mut ui, Key::Char("y".into()), ctrl);
            }
            assert_eq!(line.get(), "eins eins ", "{scheme:?}: wiederholen");
            // Text mit Option (macOS) bzw. AltGr (= Strg+Alt unter Windows): `@`, `ż` – kein Kurzbefehl.
            press(&mut ui, Key::Char("@".into()), if mac { alt } else { altgr });
            press(&mut ui, Key::Char("ż".into()), if mac { alt } else { altgr });
            assert_eq!(line.get(), "eins eins @ż", "{scheme:?}: Zeichen über Option/AltGr");
            // Mit der Kurzbefehl-Taste wird nie getippt.
            press(&mut ui, Key::Char("q".into()), primary);
            assert_eq!(line.get(), "eins eins @ż");

            if !mac {
                // Umschalt+Entf schneidet die Markierung aus.
                press(&mut ui, Key::Left, shift);
                press(&mut ui, Key::Delete, shift);
                assert_eq!((line.get().as_str(), clipboard::get().as_deref()), ("eins eins @", Some("ż")));
                // Alt+←/→ gehört der App (Zurück im Router), nicht dem Textfeld.
                let at = cursor(&mut ui);
                assert!(!press(&mut ui, Key::Left, alt), "Alt+← an die App weiterreichen");
                assert_eq!(cursor(&mut ui), at);
            }

            // Mehrzeilig: Pos1/Ende wirken auf die Zeile, mit ⌘/Strg auf den ganzen Text.
            ui.frame(&mut view, &mut scene, &mut atlas);
            let r = ui.find_by_test_id("note").unwrap();
            ui.pointer_move(r.center());
            ui.pointer_down(MouseButton::Left);
            ui.pointer_up(MouseButton::Left);
            typ(&mut ui, "oben");
            key(&mut ui, Key::Enter, false);
            typ(&mut ui, "unten");
            press(&mut ui, Key::Home, none);
            assert_eq!(cursor(&mut ui), "oben\n".len(), "{scheme:?}: Pos1 = Zeilenanfang");
            press(&mut ui, Key::Home, primary);
            assert_eq!(cursor(&mut ui), 0, "{scheme:?}: Text-Anfang");
            press(&mut ui, Key::End, primary);
            assert_eq!(cursor(&mut ui), "oben\nunten".len(), "{scheme:?}: Text-Ende");

            // F11 schaltet unter Windows/Linux Vollbild um (macOS: ⌃⌘F in der Shell).
            ui.focused = None;
            ui.take_actions();
            press(&mut ui, Key::F(11), none);
            assert_eq!(ui.take_actions().contains(&WindowAction::ToggleFullscreen), !mac, "{scheme:?}: F11");
        }
    }

    #[test]
    fn modifiers_follow_the_key_scheme() {
        let ctrl = Modifiers { ctrl: true, ..Default::default() };
        let cmd = Modifiers { cmd: true, ..Default::default() };
        let altgr = Modifiers { ctrl: true, alt: true, ..Default::default() };
        {
            let _keys = KeySchemeGuard::set(KeyScheme::Mac);
            assert!(cmd.primary() && !ctrl.primary() && !ctrl.types_text() && !cmd.types_text());
            assert!(Modifiers { alt: true, ..Default::default() }.word());
            assert_eq!(KeyScheme::current().shortcut_label(true, "I"), "⇧⌘I");
        }
        {
            let _keys = KeySchemeGuard::set(KeyScheme::Pc);
            assert!(ctrl.primary() && ctrl.word() && !cmd.primary() && !ctrl.types_text());
            assert!(!altgr.primary() && !altgr.word() && altgr.types_text(), "AltGr tippt Text");
            assert_eq!(KeyScheme::current().shortcut_label(false, "K"), "Ctrl+K");
        }
        let native = if cfg!(target_os = "macos") { KeyScheme::Mac } else { KeyScheme::Pc };
        assert_eq!(KeyScheme::current(), native, "Guard stellt das System wieder her");
    }

    #[test]
    fn virtuelles_scrollen_baut_nur_neue_zeilen() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(500., 320.), 1.);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = |_: &mut Cx| crate::virtual_list(1000, 32., |i| crate::text(format!("Zeile {i}"))).full();
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(ui.stats.rows_built, 12);
        ui.pointer_move(Point::new(20., 20.));
        for (i, (dy, built, first)) in [(-1., 1, 0), (-1., 0, 0), (-96., 3, 1), (32., 1, 0)].into_iter().enumerate() {
            ui.scroll(Point::new(0., dy), true, if i == 0 { ScrollPhase::Started } else { ScrollPhase::Moved });
            ui.frame(&mut view, &mut scene, &mut atlas);
            assert_eq!(ui.stats.rows_built, built);
            for (j, c) in ui.root.as_ref().unwrap().children.iter().enumerate() {
                assert_eq!(c.key, Some(first + j as u64));
            }
        }
        velt_core::mark_dirty();
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.stats.rows_built >= 12);
    }

    #[test]
    fn keymap_actions_bubbeln_und_achten_auf_den_key_context() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        crate::actions::clear_keymap();
        crate::actions::set_keymap(
            crate::Keymap::new()
                .bind("mod-s", "file.save")
                .bind_in("editor", "mod-k", "editor.kill")
                .bind("mod-shift-u", "nobody.handles"),
        );
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(500.0, 300.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let value = Signal::new(String::new());
        let log: Rc<std::cell::RefCell<Vec<String>>> = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
        let mut view = move |_: &mut Cx| {
            let l1 = l1.clone();
            let l2 = l2.clone();
            let l3 = l3.clone();
            crate::element::col()
                .full()
                .on_action("file.save", move |_| l1.borrow_mut().push("save".into()))
                .on_action("editor.kill", move |_| l2.borrow_mut().push("kill".into()))
                .on_action("file.save", move |_| l3.borrow_mut().push("save2".into()))
                .child(crate::element::col().key_context("editor").child(input(value, "Name").test_id("a").autofocus()))
                .child(
                    // Fokus außerhalb des Editors, gleicher Handler auf Wurzel.
                    crate::element::raw_input(Signal::new(String::new()), "außen".to_string()).test_id("b"),
                )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.focused.is_some(), "Textfeld A autofokussiert");
        let primary = if KeyScheme::current() == KeyScheme::Mac {
            Modifiers { cmd: true, ..Default::default() }
        } else {
            Modifiers { ctrl: true, ..Default::default() }
        };
        let ev = |key: Key, modifiers: Modifiers| KeyEvent { key, text: None, modifiers, repeat: false };
        // ⌘S tippt nicht ins Feld, sondern läuft zur Action; das erste passende Element (Editor)
        // verbraucht sie.
        assert!(ui.key(ev(Key::Char("s".into()), primary)));
        assert_eq!(*log.borrow(), vec!["save".to_string()]);
        assert_eq!(value.get(), "");
        // Kontextgebundene Bindung greift nur im Editor.
        assert!(ui.key(ev(Key::Char("k".into()), primary)));
        assert_eq!(log.borrow().last().unwrap(), "kill");
        // Bindung ohne Handler wird nicht verbraucht.
        let unused = Modifiers { shift: true, ..primary };
        assert!(!ui.key(ev(Key::Char("u".into()), unused)));
        // Fokus nach außen (Klick auf Feld B): Editor-Kontext ist nicht mehr aktiv.
        let b = ui.find_by_test_id("b").unwrap();
        ui.pointer_move(b.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(!ui.key(ev(Key::Char("k".into()), primary)), "editor.kill gilt nur im Editor");
        assert_eq!(log.borrow().last().unwrap(), "kill");
        // Globale Bindung gilt weiterhin, auch von außerhalb.
        assert!(ui.key(ev(Key::Char("s".into()), primary)));
        assert!(log.borrow().len() >= 2);
        crate::actions::clear_keymap();
    }

    #[test]
    fn eigenes_eingabefeld_bekommt_tasten_ime_und_fokus() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(400.0, 200.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let text = Signal::new(String::new());
        let preedit = Signal::new(String::new());
        let committed = Signal::new(String::new());
        let handler = crate::shared_input(TestEditor { text, preedit, committed });
        let v = text;
        let mut view = move |_: &mut Cx| {
            crate::element::col()
                .size(320.0, 80.0)
                .p(8.0)
                .child(crate::canvas(|_| {}).size(200.0, 40.0).autofocus().input_handler(handler.clone()))
                .child(crate::widgets::button_primary("OK").focusable())
                .child(text_of(v))
        };
        fn text_of(v: Signal<String>) -> Element {
            crate::element::text(v)
        }
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.has_focus(), "eigenes Eingabefeld hat Fokus");
        let ev = |key: Key, text: Option<&str>| KeyEvent {
            key,
            text: text.map(|s| s.to_string()),
            modifiers: Modifiers::default(),
            repeat: false,
        };
        assert!(ui.key(ev(Key::Char("a".into()), Some("a"))));
        assert!(ui.key(ev(Key::Char("b".into()), Some("b"))));
        assert!(ui.key(ev(Key::Backspace, None)));
        assert_eq!(text.get(), "a");
        assert!(!ui.key(ev(Key::Escape, None)), "unbehandelte Taste geht weiter");
        ui.ime_preedit("にほ");
        assert_eq!(preedit.get(), "にほ");
        let area = ui.ime_cursor_area().expect("IME-Position");
        assert!(area.x > 0.0 && area.h > 0.0);
        ui.ime_commit("日本");
        assert_eq!(committed.get(), "日本");
        assert_eq!(preedit.get(), "");
        assert_eq!(text.get(), "a日本");
        // Tab wechselt den Fokus weg: kein Eingabefeld mehr.
        assert!(ui.key(ev(Key::Tab, None)));
        assert!(!ui.has_focus());
    }

    #[test]
    fn paint_replay_wiederholt_unveraenderte_teilbaeume_und_invalidiert_bei_aenderung() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(400.0, 200.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let tint = Signal::new(velt_core::Color::rgba(0.9, 0.1, 0.1, 1.0));
        let mut view = move |_: &mut Cx| {
            crate::element::col().full().child(crate::element::col().size(200.0, 80.0).bg(tint.get()).children(
                (0..8).map(|i| {
                    if i == 0 {
                        crate::element::text("Unverändert")
                    } else {
                        crate::element::text(format!("Zeile {i}"))
                    }
                }),
            ))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let first: Vec<_> = scene.instances.iter().map(|i| i.color).collect();
        assert!(!first.is_empty());
        assert_eq!(ui.stats.paint_replays, 0, "erster Frame baut und merkt sich den Teilbaum");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(ui.stats.paint_replays, 1, "zweiter Frame wiederholt den rein darstellenden Baum");
        let second: Vec<_> = scene.instances.iter().map(|i| i.color).collect();
        assert_eq!(first, second, "wiederholte Szene ist identisch");

        // Nur die Farbe ändert sich (Layout bleibt gleich): Hash/Key müssen den Cache verwerfen.
        tint.set(velt_core::Color::rgba(0.1, 0.2, 0.9, 1.0));
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(ui.stats.paint_replays, 0, "geänderte Farbe wird neu gezeichnet");
        let changed: Vec<_> = scene.instances.iter().map(|i| i.color).collect();
        assert_ne!(first, changed, "neue Farbe steht in der Szene");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(ui.stats.paint_replays, 1, "danach wieder Cache-Treffer");
        let again: Vec<_> = scene.instances.iter().map(|i| i.color).collect();
        assert_eq!(changed, again);

        // `invalidate` (z. B. Atlas geleert) leert den Cache.
        ui.invalidate();
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(ui.stats.paint_replays, 0);
        let after: Vec<_> = scene.instances.iter().map(|i| i.color).collect();
        assert_eq!(changed, after);
    }

    #[test]
    fn paint_replay_ueberspringt_interaktive_nachbarn() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(400.0, 200.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let clicks = Signal::new(0u32);
        let mut view = move |_: &mut Cx| {
            crate::element::row()
                .full()
                .gap(8.0)
                .child(
                    crate::widgets::button_primary("Klick")
                        .test_id("btn")
                        .on_click(move |_| clicks.update(|c| *c += 1)),
                )
                .child(
                    crate::element::col()
                        .gap(2.0)
                        .children((0..8).map(|i| crate::element::text(format!("Statische Zeile {i}")))),
                )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.stats.paint_replays >= 1, "statischer Textblock wird wiederholt");
        let btn = ui.find_by_test_id("btn").expect("Button");
        ui.pointer_move(btn.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(clicks.get(), 1, "Button bleibt interaktiv");
        assert!(ui.stats.paint_replays >= 1, "Text daneben kommt weiter aus dem Cache");
    }

    #[test]
    fn exit_animation_zeichnet_geist_und_raeumt_ihn_auf() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(300.0, 200.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let show = Signal::new(true);
        let mut view = move |_: &mut Cx| {
            let panel = show.get().then(|| {
                div()
                    .size(100.0, 50.0)
                    .bg(velt_core::Color::rgba(0.9, 0.2, 0.2, 1.0))
                    .test_id("panel")
                    .exit(velt_core::Spring::new(0.18, 1.0))
            });
            crate::element::col().full().child_opt(panel).child(crate::element::text("Rest"))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.find_by_test_id("panel").is_some());
        let with_panel = scene.len();
        show.set(false);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.find_by_test_id("panel").is_none(), "Element ist aus dem Baum");
        assert!(scene.len() >= with_panel, "Geist wird noch gezeichnet: {} vs {with_panel}", scene.len());
        assert!(ui.regions.iter().all(|r| r.id != 0), "Geist erzeugt keine neuen Regionen");
        // Nach genug Frames ist der Geist ausgeblendet und verschwindet.
        for _ in 0..90 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!(ui.ghosts.is_empty(), "Geist blendet aus und wird abgeräumt");
        let rest = scene.len();
        assert!(rest < with_panel, "Panel-Geist ist weg: {rest} vs {with_panel}");
        for _ in 0..10 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert_eq!(scene.len(), rest, "nur noch der Rest-Text");
    }

    #[test]
    fn variable_liste_misst_zeilen_und_haelt_den_scroll_anker() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(500., 300.), 1.);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let grow = Signal::new(false);
        let mut view = move |_: &mut Cx| {
            let big = grow.get();
            crate::virtual_list_measured(50, 32.0, move |i| {
                let h = if i == 2 && big {
                    100.0
                } else if i % 3 == 0 {
                    60.0
                } else {
                    24.0
                };
                crate::col().h(h).w_full().child(crate::text(format!("Zeile {i}")))
            })
            .full()
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let root = ui.root.as_ref().unwrap();
        assert!(root.children.len() >= 6, "sichtbare Zeilen gebaut: {}", root.children.len());
        assert_eq!(root.children[0].rect.h, 60.0);
        assert_eq!(root.children[1].rect.h, 24.0);
        assert_eq!(root.children[0].rect.y, 0.0);
        assert_eq!(root.children[1].rect.y, 60.0);
        assert_eq!(root.children[2].rect.y, 84.0);
        // Scrollen: Zeile 4 wird oberste sichtbare Zeile (60+24+24+60 = 168).
        ui.pointer_move(Point::new(20., 20.));
        ui.scroll(Point::new(0., -180.), true, ScrollPhase::Started);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let anchor_y = |ui: &Ui, key: u64| {
            ui.root.as_ref().unwrap().children.iter().find(|c| c.key == Some(key)).map(|c| c.rect.y)
        };
        let before = anchor_y(&ui, 4).expect("Zeile 4 sichtbar");
        assert!(before < 0.0 && before > -40.0, "y4={before}");
        // Zeile 2 (oberhalb des Ankers, im Overscan gebaut) wächst: Anker bleibt an seiner Stelle.
        grow.set(true);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let after = anchor_y(&ui, 4).expect("Zeile 4 sichtbar");
        assert!((after - before).abs() < 0.01, "Anker verschoben: {before} -> {after}");
        // Näher ans Ende scrollen: die letzten Zeilen erscheinen, nichts läuft über.
        ui.scroll(Point::new(0., -5000.), true, ScrollPhase::Moved);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let root = ui.root.as_ref().unwrap();
        assert_eq!(root.children.last().unwrap().key, Some(49));
        assert!(root.children.last().unwrap().rect.bottom() <= 300.01);
    }

    #[test]
    fn regler_reagiert_auf_fokus_und_screenreader() {
        use crate::a11y::A11yAction;
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(500., 320.), 1.);
        ui.set_a11y_active(true);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let value = Signal::new(0.5);
        let mut view = |_: &mut Cx| crate::widgets::slider(value);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let tree = ui.a11y_tree("Regler");
        let id = tree.nodes.iter().find(|n| n.adjustable).unwrap().id;
        assert!(ui.a11y_action(id, A11yAction::Increment));
        assert_eq!(value.get(), 0.51);
        assert!(ui.a11y_action(id, A11yAction::Decrement));
        assert_eq!(value.get(), 0.5);
        key(&mut ui, Key::Tab, false);
        key(&mut ui, Key::Right, true);
        assert_eq!(value.get(), 0.6);
    }

    #[test]
    fn eingabe_meldet_neuen_wert_und_loescht_ganze_grapheme() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(500.0, 300.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let value = Signal::new(String::new());
        let seen = Signal::new(Vec::new());
        let mut view = move |_: &mut Cx| {
            input(value, "Name").autofocus().on_change(move |v| {
                seen.update(|log| log.push((v.to_owned(), value.get())));
                if v == "abc" {
                    value.set("ABC".into());
                }
            })
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        for g in ["👍🏽", "e\u{301}", "🇩🇪", "👩‍👩‍👧‍👦"] {
            ui.ime_commit(g);
            key(&mut ui, Key::Left, false);
            assert_eq!(ui.store.input(ui.focused.unwrap()).cursor, 0);
            key(&mut ui, Key::Right, false);
            key(&mut ui, Key::Backspace, false);
            assert_eq!(value.get(), "");
        }
        ui.ime_commit("abc");
        assert_eq!(value.get(), "ABC");
        assert_eq!(seen.get().len(), 9);
        assert!(seen.get().iter().all(|(v, s)| v == s));
        value.set("🙂".into());
        key(&mut ui, Key::Delete, false);
        assert_eq!(value.get(), "");
    }

    #[test]
    fn dialog_traps_tab_focus_and_restores_it_on_close() {
        for hz in [20., 60., 120., 144.] {
            dialog_focus_at(hz);
        }
    }

    fn dialog_focus_at(hz: f32) {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / hz);
        ui.set_viewport(Size::new(900.0, 700.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let open = Signal::new(false);
        let behind_clicks = Signal::new(0);
        let name = Signal::new(String::new());
        let mail = Signal::new(String::new());
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .child(
                    button_outline("Zurücksetzen")
                        .test_id("behind")
                        .on_click(move |_| behind_clicks.update(|n| *n += 1)),
                )
                .child(
                    Dialog::new(open)
                        .title("Dialog")
                        .child(
                            col().child(input(name, "Name").test_id("name")).child(input(mail, "Mail").test_id("mail")),
                        )
                        .footer(row().child(button_primary("OK").test_id("ok"))),
                )
        };
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        // Ohne Dialog: Tab fokussiert den Button im Hintergrund.
        key(&mut ui, Key::Tab, false);
        let behind = ui.focused.expect("Button fokussiert");
        open.set(true);
        for _ in 0..20 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        // Beim Öffnen springt der Fokus ins erste Textfeld des Dialogs.
        let name_rect = ui.find_by_test_id("name").unwrap();
        let focused_rect = ui.regions.iter().find(|r| Some(r.id) == ui.focused).map(|r| r.rect).unwrap();
        assert_eq!(focused_rect.center(), name_rect.center(), "Fokus muss im ersten Dialogfeld liegen");
        // Tab zirkuliert nur innerhalb des Dialogs – nie auf „Zurücksetzen“ dahinter.
        for _ in 0..12 {
            key(&mut ui, Key::Tab, false);
            assert_ne!(ui.focused, Some(behind), "Tab darf das Modal nicht verlassen");
            let fr = ui.regions.iter().find(|r| Some(r.id) == ui.focused).map(|r| r.rect).unwrap();
            assert!(fr.w < 800.0, "Tab darf nicht auf der Abdunkel-Fläche landen: {fr:?}");
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        key(&mut ui, Key::Tab, true);
        assert_ne!(ui.focused, Some(behind));
        // Enter/Leertaste lösen nie etwas hinter dem Dialog aus.
        ui.focused = Some(behind);
        key(&mut ui, Key::Enter, false);
        assert_eq!(behind_clicks.get(), 0);
        // Schließen gibt den Fokus an das vorherige Element zurück.
        open.set(false);
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert_eq!(ui.focused, Some(behind), "Fokus kehrt nach dem Schließen zurück");
    }

    /// Tastatur-Bedienung ohne Maus: Tab auf einen Button, dann Enter bzw. Leertaste lösen ihn aus;
    /// ein einziges Esc im Textfeld eines Dialogs schließt den Dialog.
    #[test]
    fn keyboard_activates_buttons_and_single_escape_closes_dialog() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(900.0, 700.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let clicks = Signal::new(0i32);
        let open = Signal::new(false);
        let name = Signal::new(String::new());
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .child(button_primary("Zählen").test_id("count").on_click(move |_| clicks.update(|n| *n += 1)))
                .child(Dialog::new(open).title("Dialog").child(col().child(input(name, "Name"))))
        };
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        key(&mut ui, Key::Tab, false);
        assert!(ui.focused.is_some(), "Tab fokussiert den Button");
        key(&mut ui, Key::Enter, false);
        ui.frame(&mut view, &mut scene, &mut atlas);
        key(&mut ui, Key::Space, false);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(clicks.get(), 2, "Enter und Leertaste lösen den fokussierten Button aus");
        assert!(ui.focused.is_some(), "Fokus bleibt nach dem Auslösen auf dem Button");

        open.set(true);
        for _ in 0..4 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!(ui.has_focus(), "Textfeld im Dialog hat den Fokus");
        typ(&mut ui, "Ada");
        key(&mut ui, Key::Escape, false);
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!(!open.get(), "ein einziges Esc schließt den Dialog");
        assert_eq!(name.get(), "Ada");
    }

    fn click_at(ui: &mut Ui, view: &mut impl FnMut(&mut Cx) -> Element, p: Point) {
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        ui.pointer_move(p);
        ui.frame(view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        for _ in 0..3 {
            ui.frame(view, &mut scene, &mut atlas);
        }
    }

    /// Handler dürfen etwas zurückgeben (`.on_click(|_| toast(..))`); ein verworfenes `Result`
    /// meldet der Debug-Build mit Aufrufstelle.
    #[test]
    fn handler_mit_rueckgabewert() {
        use crate::devtools::{Level, log};
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(300.0, 200.0), 1.0);
        let clicks = Signal::new(0);
        let mut view = move |_cx: &mut Cx| {
            col().full().child(div().size(80.0, 40.0).on_click(move |_| {
                clicks.update(|n| *n += 1);
                7_u64
            }))
        };
        click_at(&mut ui, &mut view, Point::new(40.0, 20.0));
        assert_eq!(clicks.get(), 1);

        let (_, before, _) = log::entries_since(u64::MAX, 0, Level::Warn);
        let _ = div().on_click(|_| "1".parse::<i32>());
        let _ = div().on_hover(|_| ());
        let (entries, _, _) = log::entries_since(before, 500, Level::Warn);
        let warned: Vec<_> = entries.iter().filter(|e| e.msg.contains("`Result`")).collect();
        assert_eq!(warned.len(), 1, "nur das Result meldet sich");
        assert!(warned[0].msg.contains("ui.rs"), "{}", warned[0].msg);
    }

    /// `on_submit`, `on_change` und `secure` an einem Wrapper (`search_input`) gehen an das
    /// Textfeld darin; ohne Textfeld steht eine Warnung im Log.
    #[test]
    fn textfeld_handler_am_wrapper_gehen_ans_feld() {
        use crate::devtools::{Level, log};
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(600.0, 400.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let query = Signal::new(String::new());
        let submitted = Signal::new(String::new());
        let changes = Signal::new(0);
        let mut view = move |_cx: &mut Cx| {
            col().full().p(20.0).child(
                crate::widgets::search_input(query, "Suchen")
                    .test_id("search")
                    .on_change(move |_| changes.update(|n| *n += 1))
                    .on_submit(move |t| submitted.set(t.to_string()))
                    .secure(),
            )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        focus("search");
        ui.frame(&mut view, &mut scene, &mut atlas);
        typ(&mut ui, "abc");
        key(&mut ui, Key::Enter, false);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(query.get(), "abc");
        assert_eq!(changes.get(), 3, "on_change je Tastendruck");
        assert_eq!(submitted.get(), "abc", "on_submit am Wrapper");
        assert!(ui.find_by_text("abc").is_none(), "secure am Wrapper: Punkte statt Text");

        let (_, before, _) = log::entries_since(u64::MAX, 0, Level::Warn);
        let _ = div().on_submit(|_| {});
        let (entries, _, _) = log::entries_since(before, 500, Level::Warn);
        assert!(
            entries
                .iter()
                .any(|e| e.target == "element" && e.msg.contains(".on_submit(..)") && e.msg.contains("ui.rs")),
            "Warnung mit Aufrufstelle"
        );
    }

    /// `on_paste` kommt vor dem Text: übernimmt es (`true`), fügt das Feld nichts ein, sonst den
    /// Text wie immer – mit ⌘V wie mit Strg+V, auch am Wrapper (`textarea`).
    /// `paste_instead` aus `on_paste`: der Platzhalter landet an der Schreibmarke (ersetzt die
    /// Auswahl), der Text der Zwischenablage nicht.
    #[test]
    fn paste_instead_fuegt_den_platzhalter_an_der_schreibmarke_ein() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        clipboard::test_board::enable();
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(600.0, 400.0), 1.0);
        let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
        let draft = Signal::new("Vorher  nachher".to_string());
        let mut view = move |_cx: &mut Cx| {
            col().full().p(20.0).child(crate::widgets::textarea(draft, "Nachricht").test_id("draft").on_paste(|| {
                paste_instead("[Bild 1.png]");
                true
            }))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        focus("draft");
        ui.frame(&mut view, &mut scene, &mut atlas);
        let id = ui.focused.expect("Feld fokussiert");
        let st = ui.store.input(id);
        (st.cursor, st.anchor) = (7, 7);
        clipboard::set("Text aus der Zwischenablage");
        let primary = Modifiers { cmd: true, ..Modifiers::default() };
        let _keys = KeySchemeGuard::set(KeyScheme::Mac);
        assert!(press(&mut ui, Key::Char("v".into()), primary));
        assert_eq!(draft.get(), "Vorher [Bild 1.png] nachher");
        assert_eq!(ui.store.input(id).cursor, 7 + "[Bild 1.png]".len(), "Schreibmarke hinter dem Platzhalter");
        // Rückgängig nimmt ihn wie getippten Text wieder heraus.
        assert!(press(&mut ui, Key::Char("z".into()), primary));
        assert_eq!(draft.get(), "Vorher  nachher");
    }

    /// Markierungen im Textfeld: gezeichnet hinter dem Text, ein Klick darauf meldet ihren Index,
    /// darüber zeigt der Zeiger eine Hand; ein Klick daneben meldet nichts.
    #[test]
    fn markierung_im_textfeld_ist_klickbar() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(600.0, 400.0), 1.0);
        let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
        let text = "Schau mal [Bild 1.png] und sag was";
        let draft = Signal::new(text.to_string());
        let clicked = Signal::new(Vec::<usize>::new());
        let start = text.find('[').unwrap();
        let end = text.find(']').unwrap() + 1;
        let mut view = move |_cx: &mut Cx| {
            col().full().p(20.0).child(
                crate::widgets::textarea(draft, "Nachricht")
                    .test_id("draft")
                    .marks(vec![
                        (start..end, velt_core::Color::hex(0x3366e6)),
                        (500..600, velt_core::Color::hex(0xff0000)),
                    ])
                    .on_mark_click(move |i| clicked.update(|c| c.push(i))),
            )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let field = ui.find_by_test_id("draft").unwrap();
        let info = ui.regions.iter().rev().find_map(|r| r.input.as_ref()).expect("Feld gezeichnet");
        assert_eq!(info.marks.len(), 1, "ein Bereich außerhalb des Textes fällt weg");
        let mark = info.marks[0].1;
        assert!(mark.w > 20.0 && field.contains(mark.center()), "Markierung im Feld: {mark:?}");
        let click = |ui: &mut Ui, view: &mut dyn FnMut(&mut Cx) -> Element, p: Point| {
            ui.pointer_move(p);
            ui.pointer_down(MouseButton::Left);
            ui.pointer_up(MouseButton::Left);
            ui.frame(view, &mut Scene::new(), &mut GlyphAtlas::new());
        };
        ui.pointer_move(mark.center());
        assert_eq!(ui.cursor(), Cursor::Pointer, "Hand über der Markierung");
        click(&mut ui, &mut view, mark.center());
        assert_eq!(clicked.get(), vec![0]);
        click(&mut ui, &mut view, Point::new(mark.right() + 60.0, mark.center().y));
        assert_eq!(clicked.get(), vec![0], "daneben: kein Klick auf die Markierung");
        assert_eq!(ui.cursor(), Cursor::Text);
    }

    /// Eine Markierung als Chip: Symbol statt „[“, Name halbfett, „]“ unsichtbar. Das Feld setzt den
    /// Text mit Platz für das Symbol, zeichnet die Klammern nicht, und Klicks treffen weiter.
    #[test]
    fn markierung_als_chip_mit_symbol_und_fettem_namen() {
        use crate::element::{MARK_ICON_EM, Mark};
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(600.0, 400.0), 1.0);
        let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
        let text = "Schau mal [Bild 1.png] und sag was";
        let draft = Signal::new(text.to_string());
        let chip = Signal::new(false);
        let clicked = Signal::new(Vec::<usize>::new());
        let start = text.find('[').unwrap();
        let end = text.find(']').unwrap() + 1;
        let mut view = move |_cx: &mut Cx| {
            let m = Mark::new(start..end, velt_core::Color::hex(0x3366e6));
            let m = if chip.get() { m.bold().icon(crate::icons::Icon::Layers).hide_end() } else { m };
            col().full().p(20.0).child(
                crate::widgets::textarea(draft, "Nachricht")
                    .test_id("draft")
                    .marks([m])
                    .on_mark_click(move |i| clicked.update(|c| c.push(i))),
            )
        };
        let info = |ui: &Ui| ui.regions.iter().rev().find_map(|r| r.input.clone()).expect("Feld gezeichnet");
        let hidden = |ui: &Ui| {
            let l = info(ui).layout;
            (0..l.glyphs.len()).filter(|&i| l.is_hidden(i)).map(|i| l.glyphs[i].glyph.start).collect::<Vec<_>>()
        };
        let x = |ui: &Ui, i: usize| info(ui).layout.caret(i).0;
        ui.frame(&mut view, &mut scene, &mut atlas);
        let plain_slot = x(&ui, start + 1) - x(&ui, start);
        assert!(hidden(&ui).is_empty(), "schlicht: alle Zeichen sichtbar");

        chip.set(true);
        ui.frame(&mut view, &mut scene, &mut atlas);
        // Schrift des Feldes: mindestens 11 pt, also mindestens 11 · MARK_ICON_EM mehr Platz.
        assert!(
            x(&ui, start + 1) - x(&ui, start) >= plain_slot + 11.0 * MARK_ICON_EM,
            "Platz für das Symbol hinter „[“"
        );
        // Halbfett gesetzt (wie breit das wird, hängt an der Schrift: nicht jede hat 600).
        let l = info(&ui).layout;
        let weight = |i: usize| l.glyphs.iter().find(|g| g.glyph.start == i).map(|g| g.glyph.font_weight.0);
        assert_eq!((weight(start + 1), weight(end - 2), weight(end + 1)), (Some(600), Some(600), Some(400)));
        assert_eq!(hidden(&ui), vec![start, end - 1], "„[“ und „]“ werden nicht gezeichnet");

        let mark = info(&ui).marks[0].1;
        assert!(mark.x < x(&ui, start) + info(&ui).text_origin_x, "Fläche beginnt vor dem Symbol");
        ui.pointer_move(mark.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut Scene::new(), &mut GlyphAtlas::new());
        assert_eq!(clicked.get(), vec![0]);
    }

    #[test]
    fn on_paste_kann_das_einfuegen_uebernehmen() {
        use std::path::PathBuf;
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        clipboard::test_board::enable();
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(600.0, 400.0), 1.0);
        let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
        let draft = Signal::new(String::new());
        let attached = Signal::new(Vec::<PathBuf>::new());
        let mut view = move |_cx: &mut Cx| {
            col().full().p(20.0).child(crate::widgets::textarea(draft, "Nachricht").test_id("draft").on_paste(
                move || {
                    let files = clipboard::files();
                    if files.is_empty() {
                        return false;
                    }
                    attached.update(|a| a.extend(files));
                    true
                },
            ))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        focus("draft");
        ui.frame(&mut view, &mut scene, &mut atlas);
        let none = Modifiers::default();
        for (scheme, primary) in
            [(KeyScheme::Mac, Modifiers { cmd: true, ..none }), (KeyScheme::Pc, Modifiers { ctrl: true, ..none })]
        {
            let _keys = KeySchemeGuard::set(scheme);
            draft.set(String::new());
            attached.set(Vec::new());
            clipboard::set_files(&[PathBuf::from("/tmp/bericht.pdf")]);
            assert!(press(&mut ui, Key::Char("v".into()), primary));
            assert_eq!(draft.get(), "", "{scheme:?}: Dateien statt ihres Namens");
            assert_eq!(attached.get(), vec![PathBuf::from("/tmp/bericht.pdf")], "{scheme:?}");
            clipboard::set("Hallo");
            assert!(press(&mut ui, Key::Char("v".into()), primary));
            assert_eq!(draft.get(), "Hallo", "{scheme:?}: Text wie immer");
            assert_eq!(attached.get().len(), 1, "{scheme:?}: nichts Neues angehängt");
        }
        let entries = |since| crate::devtools::log::entries_since(since, 500, crate::devtools::Level::Warn).0;
        let (_, before, _) = crate::devtools::log::entries_since(u64::MAX, 0, crate::devtools::Level::Warn);
        let _ = div().on_paste(|| true);
        assert!(entries(before).iter().any(|e| e.msg.contains(".on_paste(..)")), "ohne Textfeld: Warnung");
    }

    /// `.autofocus()` greift beim Erscheinen, danach nicht mehr; `focus(test_id)` setzt den Fokus
    /// aus Code, auch in das Feld eines Wrappers (`search_input`).
    #[test]
    fn autofocus_und_focus_per_test_id() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(600.0, 400.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let show = Signal::new(false);
        let name = Signal::new(String::new());
        let mail = Signal::new(String::new());
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .p(20.0)
                .gap(12.0)
                .child(crate::widgets::search_input(mail, "Mail").test_id("mail"))
                .child_if(show.get(), || input(name, "Name").autofocus().test_id("name"))
                .child(button_outline("Leer").test_id("blank"))
        };
        let mut frames = |ui: &mut Ui, n: usize| {
            for _ in 0..n {
                ui.frame(&mut view, &mut scene, &mut atlas);
            }
        };
        frames(&mut ui, 2);
        assert_eq!(ui.focused, None);
        show.set(true);
        frames(&mut ui, 2);
        typ(&mut ui, "Ada");
        assert_eq!(name.get(), "Ada", "neu erschienenes Feld hat den Fokus");

        // Der Nutzer klickt woanders hin: das Feld holt sich den Fokus nicht zurück.
        let blank = ui.find_by_test_id("blank").unwrap();
        ui.pointer_move(blank.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        frames(&mut ui, 3);
        typ(&mut ui, "x");
        assert_eq!(name.get(), "Ada");

        focus("mail");
        frames(&mut ui, 1);
        typ(&mut ui, "a@b");
        assert_eq!(mail.get(), "a@b", "focus(test_id) setzt den Fokus ins Textfeld des Wrappers");

        let before = ui.focused;
        focus("gibt-es-nicht");
        frames(&mut ui, 1);
        assert_eq!(ui.focused, before, "unbekannte test_id ändert nichts");

        // Verschwinden und wiederkommen: wieder Fokus
        show.set(false);
        frames(&mut ui, 2);
        show.set(true);
        frames(&mut ui, 2);
        typ(&mut ui, "!");
        assert_eq!(name.get(), "Ada!");

        // Text von der App eingesetzt: `focus_end` stellt die Schreibmarke ans Ende, auch wenn das
        // Feld den Fokus schon hat (`focus` allein ließe sie mitten im neuen Text stehen).
        focus("mail");
        frames(&mut ui, 1);
        mail.set("/review ".into());
        focus_end("mail");
        frames(&mut ui, 1);
        typ(&mut ui, "x");
        assert_eq!(mail.get(), "/review x");
    }

    /// `popover`: der Auslöser schaltet selbst um (auch wenn er es schon selbst tut – dann nur
    /// einmal), ein Klick daneben und Escape schließen.
    #[test]
    fn popover_schaltet_um_und_schliesst_bei_klick_daneben_und_escape() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(700.0, 500.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let a = Signal::new(false);
        let b = Signal::new(false);
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .p(20.0)
                .gap(20.0)
                .child(crate::widgets::popover(
                    a,
                    button_outline("Ohne Handler").test_id("a"),
                    crate::overlay::Placement::BottomStart,
                    text("Inhalt A").test_id("in-a"),
                ))
                .child(crate::widgets::popover(
                    b,
                    button_outline("Mit Handler").test_id("b").on_click(move |_| b.toggle()),
                    crate::overlay::Placement::BottomStart,
                    text("Inhalt B"),
                ))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let ra = ui.find_by_test_id("a").expect("a");
        let rb = ui.find_by_test_id("b").expect("b");

        click_at(&mut ui, &mut view, ra.center());
        assert!(a.get(), "Klick auf den Auslöser öffnet");
        assert!(ui.find_by_test_id("in-a").is_some());
        click_at(&mut ui, &mut view, Point::new(650.0, 450.0));
        assert!(!a.get(), "Klick daneben schließt");

        click_at(&mut ui, &mut view, rb.center());
        assert!(b.get(), "eigener Umschalter + Popover = einmal umgeschaltet");
        click_at(&mut ui, &mut view, rb.center());
        assert!(!b.get(), "erneuter Klick auf den Auslöser schließt");

        click_at(&mut ui, &mut view, ra.center());
        assert!(a.get());
        key(&mut ui, Key::Escape, false);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(!a.get(), "Escape schließt");
    }

    /// Ein Popover in einem Dialog (Combobox, Datepicker, Dropdown) wird gezeichnet, ist
    /// klickbar und taucht im Screenreader-Baum auf.
    #[test]
    fn nested_portal_inside_dialog_is_painted_and_clickable() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(900.0, 700.0), 2.0);
        ui.set_a11y_active(true);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let open = Signal::new(true);
        let picked = Signal::new(0i32);
        let mut view = move |_cx: &mut Cx| {
            let trigger = col().child(button_outline("Auswählen").test_id("trigger")).child(anchored_portal(
                crate::overlay::Placement::BottomStart,
                4.0,
                col().p(6.0).child(button_ghost("Option B").test_id("opt-b").on_click(move |_| picked.set(2))),
            ));
            col().full().child(Dialog::new(open).title("Dialog").child(trigger))
        };
        for _ in 0..4 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let trig = ui.find_by_test_id("trigger").expect("Auslöser im Dialog");
        let opt = ui.find_by_test_id("opt-b").expect("verschachteltes Popover muss gezeichnet werden");
        assert!(opt.y >= trig.bottom() - 1.0, "Popover hängt unter seinem Auslöser: {opt:?} / {trig:?}");
        ui.pointer_move(opt.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(picked.get(), 2, "Klick im verschachtelten Popover kommt an");
        let tree = ui.a11y_tree("Test");
        assert!(tree.find(crate::a11y::Role::Button, "Option B").is_some(), "Popover-Inhalt im a11y-Baum");
    }

    #[test]
    fn secure_input_never_leaks_and_caret_maps_to_mask() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(600.0, 300.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let key_sig = Signal::new(String::new());
        let mut view =
            move |_cx: &mut Cx| col().full().p(20.0).child(input(key_sig, "API-Key").secure().test_id("key"));
        ui.frame(&mut view, &mut scene, &mut atlas);
        let r = ui.find_by_test_id("key").unwrap();
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        typ(&mut ui, "sk-geheim-äöü");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(key_sig.get(), "sk-geheim-äöü");
        let dump = ui.dump_tree_json();
        assert!(!dump.contains("geheim"), "Klartext im Dump: {dump}");
        assert!(dump.contains("\"secure\":true"));
        assert!(ui.find_by_text("geheim").is_none());
        // Cursor am Ende → Wortsprung (⌥← bzw. Strg+←) geht bei Passwortfeldern an den Anfang.
        for (scheme, word) in [
            (KeyScheme::Mac, Modifiers { alt: true, ..Default::default() }),
            (KeyScheme::Pc, Modifiers { ctrl: true, ..Default::default() }),
        ] {
            let _keys = KeySchemeGuard::set(scheme);
            press(&mut ui, Key::End, Modifiers::default());
            press(&mut ui, Key::Left, word);
            assert_eq!(ui.store.input(ui.focused.unwrap()).cursor, 0, "{scheme:?}");
        }
        // Maske ↔ Klartext: Indizes bleiben auf Zeichengrenzen.
        let v = "aä€b";
        for (i, _) in v.char_indices() {
            assert_eq!(crate::input::mask_to_value(v, crate::input::value_to_mask(v, i)), i);
        }
    }

    #[test]
    fn wheel_scrolls_a_full_multiline_field_and_typing_brings_the_caret_back() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(500.0, 400.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let lines: Vec<String> = (0..12).map(|i| format!("Zeile {i}")).collect();
        let value = Signal::new(lines.join("\n"));
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .child(crate::element::raw_input(value, String::new()).multiline(1).w(300.0).h(80.0).test_id("feld"))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let field = ui.find_by_test_id("feld").unwrap();
        focus_end("feld");
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_move(field.center());
        let id = ui.focused.expect("Feld fokussiert");
        let st = |ui: &mut Ui| {
            let s = ui.store.input(id);
            (s.scroll_y, s.scroll_max)
        };
        // Cursor am Ende: ganz unten.
        let (y, max) = st(&mut ui);
        assert!(max > 100.0, "Text muss höher als das Feld sein: {max}");
        assert_eq!(y, max);
        // Mausrad nach oben verschiebt den Text – und das nächste Bild schiebt nicht zurück.
        ui.scroll(Point::new(0.0, 40.0), true, ScrollPhase::Moved);
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(st(&mut ui).0, max - 40.0);
        // Ganz nach oben, nicht darüber hinaus.
        ui.scroll(Point::new(0.0, 4000.0), true, ScrollPhase::Moved);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(st(&mut ui).0, 0.0);
        // Tippen holt den Cursor wieder ins Bild.
        ui.key(KeyEvent {
            key: Key::Char("x".into()),
            text: Some("x".into()),
            modifiers: Modifiers::default(),
            repeat: false,
        });
        ui.frame(&mut view, &mut scene, &mut atlas);
        let (y, max) = st(&mut ui);
        assert_eq!(y, max, "nach dem Tippen steht der Cursor (am Ende) wieder im Bild");
    }

    #[test]
    fn find_by_test_id_follows_scroll_offset() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(500.0, 400.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let choice = Signal::new(usize::MAX);
        let mut view = move |_cx: &mut Cx| {
            col().full().child(crate::element::scroll().w(420.0).h(200.0).test_id("list").child(
                col().w_full().children((0..40).map(|i| {
                    button_outline(&format!("Zeile {i}"))
                        .h(40.0)
                        .test_id(format!("row-{i}"))
                        .on_click(move |_| choice.set(i))
                })),
            ))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.find_by_test_id("row-10").is_none(), "Zeile 10 liegt außerhalb des sichtbaren Bereichs");
        let list = ui.find_by_test_id("list").unwrap();
        ui.pointer_move(list.center());
        for _ in 0..10 {
            ui.scroll(Point::new(0.0, -40.0), true, ScrollPhase::Moved);
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        for _ in 0..90 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let r = ui.find_by_test_id("row-10").expect("Zeile 10 nach dem Scrollen sichtbar");
        assert!(
            r.y >= list.y - 0.5 && r.bottom() <= list.bottom() + 0.5,
            "Rechteck muss im Scrollbereich liegen: {r:?} / {list:?}"
        );
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        assert_eq!(choice.get(), 10, "click-id-Position muss genau Zeile 10 treffen");
    }

    /// `scroll_x()`: waagerechte Geste scrollt die Leiste, eine senkrechte geht an die Seite
    /// außen; ohne Scroller außen scrollt auch das Mausrad die Leiste.
    #[test]
    fn scroll_x_waagerecht_und_verschachtelt() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(500.0, 400.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = move |_cx: &mut Cx| {
            let strip = || {
                crate::element::scroll_x()
                    .w(300.0)
                    .gap(10.0)
                    .test_id("strip")
                    .children((0..10).map(|i| div().size(100.0, 60.0).test_id(format!("card-{i}"))))
            };
            col().full().child(
                crate::element::scroll()
                    .h(300.0)
                    .w_full()
                    .test_id("page")
                    .child(strip())
                    .children((0..10).map(|i| div().h(80.0).w_full().test_id(format!("block-{i}")))),
            )
        };
        let mut frames = |ui: &mut Ui, n: usize| {
            for _ in 0..n {
                ui.frame(&mut view, &mut scene, &mut atlas);
            }
        };
        frames(&mut ui, 1);
        let strip = ui.find_by_test_id("strip").unwrap();
        assert_eq!((strip.w, strip.h), (300.0, 60.0), "Höhe vom Inhalt, Breite vom Bereich");
        assert!(ui.find_by_test_id("card-4").is_none(), "Karte 4 liegt rechts außerhalb");
        let card0 = ui.find_by_test_id("card-0").unwrap();
        let block2 = ui.find_by_test_id("block-2").unwrap();

        // waagerechte Trackpad-Geste über der Leiste
        ui.pointer_move(strip.center());
        for _ in 0..5 {
            ui.scroll(Point::new(-40.0, -3.0), true, ScrollPhase::Moved);
            frames(&mut ui, 1);
        }
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        frames(&mut ui, 60);
        let c3 = ui.find_by_test_id("card-3").expect("Karte 3 nach 200 pt sichtbar");
        assert!((c3.x - (card0.x + 130.0)).abs() < 1.0, "Leiste ist 200 pt waagerecht gescrollt: {c3:?}");
        assert_eq!(ui.find_by_test_id("strip").unwrap().y, strip.y, "Seite steht still");

        // senkrechte Geste über der Leiste: die Seite scrollt
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        for _ in 0..3 {
            ui.scroll(Point::new(0.0, -30.0), true, ScrollPhase::Moved);
            frames(&mut ui, 1);
        }
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        frames(&mut ui, 60);
        let b2 = ui.find_by_test_id("block-2").unwrap();
        assert!((b2.y - (block2.y - 90.0)).abs() < 1.0, "Seite ist 90 pt nach oben gewandert: {b2:?}");
    }

    /// `run_pending` (die Shell vor dem Schlafen) misst Fälligkeit an derselben Uhr wie `frame` –
    /// in Tests also an der virtuellen.
    #[test]
    fn run_pending_follows_the_virtual_clock() {
        velt_core::clock::freeze();
        let fired = Signal::new(false);
        let mut ui = Ui::new(TextSystem::new_fast());
        set_timeout(Duration::from_secs(10), move || fired.set(true));
        ui.run_pending();
        assert!(!fired.get(), "virtuell noch nicht fällig");
        velt_core::clock::advance(Duration::from_secs(10));
        ui.run_pending();
        assert!(fired.get(), "virtuell fällig, ohne Frame");
        velt_core::clock::unfreeze();
    }

    #[test]
    fn precise_scroll_ends_after_the_cursor_leaves() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = |_: &mut Cx| {
            col().child(crate::element::scroll().size(200.0, 100.0).test_id("liste").child(div().h(300.0)))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_move(ui.find_by_test_id("liste").unwrap().center());
        ui.scroll(Point::new(0.0, 50.0), true, ScrollPhase::Moved);
        let id = ui.scroll_latch.expect("Geste gehört der Liste").id;
        assert!(ui.store.scroll(id).offset < 0.0);
        ui.pointer_leave();
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        assert!(ui.scroll_latch.is_none());
        assert!(!ui.store.scroll(id).gesture);

        velt_core::clock::advance(Duration::from_secs(1));
        for _ in 0..60 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let scroll = ui.store.scroll(id);
        assert_eq!(scroll.offset, 0.0);
        assert_eq!(scroll.bar.target(), 0.0);
        velt_core::clock::unfreeze();
    }

    /// Links in `markdown()`: Hand-Cursor, alle Wörter eines Links hovern zusammen, Klick gibt
    /// das Ziel an den Link-Handler (nackte URL ohne Satzzeichen), Ziehen öffnet nichts.
    #[test]
    fn markdown_links_hover_together_and_open_on_click() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(600.0, 300.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let opened = Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let seen = opened.clone();
        crate::link::set_link_handler(move |u| {
            seen.borrow_mut().push(u.to_string());
            true
        });
        let mut view = |_: &mut Cx| {
            col().w(560.0).child(crate::widgets::markdown(
                "Siehe [die ganze Doku](https://velt.dev/doku) oder https://velt.dev/x. Und `code`.",
            ))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let links: Vec<(u64, Rect)> = ui.regions.iter().filter_map(|r| r.hover_group.map(|g| (g, r.rect))).collect();
        assert_eq!(links.len(), 4, "drei Wörter + eine nackte URL: {links:?}");
        let (doc, first) = links[0];
        assert!(links[..3].iter().all(|(g, _)| *g == doc), "ein Link, eine Hover-Gruppe");
        assert_ne!(links[3].0, doc);

        // Hover über dem ersten Wort: Hand, die ganze Gruppe gilt als gehovert.
        ui.pointer_move(first.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(ui.cursor, Cursor::Pointer);
        assert!(ui.hovered.contains(&doc));
        let third = ui.regions.iter().find(|r| r.hover_group == Some(doc) && r.rect.x > first.x + 40.0).unwrap();
        assert!(!ui.hovered.contains(&third.id), "das dritte Wort selbst liegt nicht unter dem Zeiger");

        // Klick öffnet, Ziehen nicht.
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        assert_eq!(*opened.borrow(), ["https://velt.dev/doku"]);
        ui.pointer_down(MouseButton::Left);
        ui.pointer_move(first.center() + Point::new(6.0, 0.0));
        assert!(first.contains(first.center() + Point::new(6.0, 0.0)));
        ui.pointer_up(MouseButton::Left);
        assert_eq!(opened.borrow().len(), 1, "gezogen: nicht geöffnet");

        ui.pointer_move(links[3].1.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        assert_eq!(opened.borrow().last().map(String::as_str), Some("https://velt.dev/x"));
        crate::link::clear_link_handler();
    }

    /// `stick_to_end`: beginnt am Ende, wandert mit wachsendem Inhalt im selben Layout mit;
    /// ein Stück zurückgescrollt bleibt die Stelle stehen, ganz unten hängt sie wieder fest.
    #[test]
    fn stick_to_end_follows_new_content_until_you_scroll_up() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let frame = Duration::from_micros(8333);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(frame.as_secs_f32());
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let h = crate::scroll_handle::ScrollHandle::new();
        let rows = Signal::new(3usize);
        let mut view = move |_: &mut Cx| {
            col().child(
                crate::element::scroll()
                    .size(200.0, 100.0)
                    .stick_to_end()
                    .scroll_handle(h)
                    .test_id("chat")
                    .children((0..rows.get()).map(|_| div().h(50.0))),
            )
        };
        let mut tick = |ui: &mut Ui| {
            velt_core::clock::advance(frame);
            ui.frame(&mut view, &mut scene, &mut atlas);
        };
        tick(&mut ui);
        assert_eq!(h.offset(), 50.0, "beginnt am Ende");
        rows.set(5);
        tick(&mut ui);
        assert_eq!(h.offset(), 150.0, "wandert im selben Frame mit");
        assert!(h.stuck_to_end());
        // Mausrad ein Stück hoch: losgelöst, sofort (auch ohne neues Layout).
        ui.pointer_move(ui.find_by_test_id("chat").unwrap().center());
        ui.scroll(Point::new(0.0, 20.0), false, ScrollPhase::None);
        assert!(!h.stuck_to_end());
        for _ in 0..60 {
            tick(&mut ui);
        }
        assert_eq!(h.offset(), 130.0, "Stand live, ohne Layout");
        rows.set(8);
        tick(&mut ui);
        assert_eq!(h.offset(), 130.0, "bleibt, wo du liest");
        // Wieder ganz nach unten: hängt fest.
        ui.scroll(Point::new(0.0, -500.0), false, ScrollPhase::None);
        for _ in 0..60 {
            tick(&mut ui);
        }
        assert_eq!(h.offset(), 300.0);
        rows.set(9);
        tick(&mut ui);
        assert_eq!(h.offset(), 350.0);
    }

    /// Ein Layout mitten im Zurückfedern über das Ende (etwa weil ein Agent schreibt) schneidet es
    /// nicht ab: der Abstand zum Ende bleibt, die Feder läuft weiter.
    #[test]
    fn layout_does_not_cut_a_running_bounce() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let frame = Duration::from_micros(8333);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(frame.as_secs_f32());
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let tall = Signal::new(300.0f32);
        let mut view = move |_: &mut Cx| {
            col().child(crate::element::scroll().size(200.0, 100.0).test_id("liste").child(div().h(tall.get())))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_move(ui.find_by_test_id("liste").unwrap().center());
        let mut tick = |ui: &mut Ui| {
            velt_core::clock::advance(frame);
            ui.frame(&mut view, &mut scene, &mut atlas);
        };
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        for _ in 0..12 {
            ui.scroll(Point::new(0.0, -30.0), true, ScrollPhase::Moved);
            tick(&mut ui);
        }
        let id = ui.scroll_latch.expect("Geste gehört der Liste").id;
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        tick(&mut ui);
        let over = ui.store.scroll(id).offset - 200.0;
        assert!(over > 5.0, "federt noch: {over}");
        // Neues Layout, Inhalt schrumpft um 20 pt: gleicher Abstand zum neuen Ende, weiter federnd.
        tall.set(280.0);
        tick(&mut ui);
        let s = ui.store.scroll(id);
        let now = s.offset - s.max;
        assert!(now > 0.5 && now < over, "nicht abgeschnitten, federt weiter: {over} → {now}");
        for _ in 0..60 {
            tick(&mut ui);
        }
        let s = ui.store.scroll(id);
        assert_eq!(s.offset, s.max);
    }

    /// Echte macOS-Folge über winit: Geste über das Ende, `Ended`, sofort danach der Schwung als
    /// zweite `Started` … `Moved` … `Ended`-Folge. Der Schwung hält das Überdehnen nicht fest: es
    /// federt ab dem Loslassen gleichmäßig zurück und ist nach spätestens 350 ms an der Grenze.
    #[test]
    fn momentum_after_lift_does_not_hold_the_overscroll() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let frame = Duration::from_micros(8333);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(frame.as_secs_f32());
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = |_: &mut Cx| {
            col().child(crate::element::scroll().size(200.0, 100.0).test_id("liste").child(div().h(300.0)))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_move(ui.find_by_test_id("liste").unwrap().center());
        let mut tick = |ui: &mut Ui| {
            velt_core::clock::advance(frame);
            ui.frame(&mut view, &mut scene, &mut atlas);
        };
        // Finger: bis ans Ende und darüber hinaus.
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        for _ in 0..12 {
            ui.scroll(Point::new(0.0, -30.0), true, ScrollPhase::Moved);
            tick(&mut ui);
        }
        let id = ui.scroll_latch.expect("Geste gehört der Liste").id;
        let max = ui.store.scroll(id).max;
        assert!(ui.store.scroll(id).offset > max + 10.0, "überdehnt");
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        // Schwung (winit: Started, Moved …, Ended), ~0,7 s.
        let mut prev = ui.store.scroll(id).offset;
        let mut back = None;
        let mut d = -40.0_f32;
        for i in 0..90 {
            let phase = if i == 0 { ScrollPhase::Started } else { ScrollPhase::Moved };
            ui.scroll(Point::new(0.0, d), true, phase);
            d *= 0.95;
            tick(&mut ui);
            let s = ui.store.scroll(id);
            assert!(!s.gesture, "Schwung ist keine Fingergeste");
            assert!(s.offset <= prev + 1e-6, "keine Haltephase: {prev} → {}", s.offset);
            prev = s.offset;
            if back.is_none() && s.offset - max < 0.5 {
                back = Some(i + 1);
            }
        }
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        let back = back.expect("zurück an der Grenze");
        assert!(back <= 42, "zurückgefedert nach {back} Frames");
        assert_eq!(ui.store.scroll(id).offset, max);

        // Neue Berührung später: wieder eine Fingergeste mit Gummiband.
        velt_core::clock::advance(Duration::from_millis(300));
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        ui.scroll(Point::new(0.0, -30.0), true, ScrollPhase::Moved);
        let s = ui.store.scroll(id);
        assert!(s.gesture && s.offset > max, "Finger überdehnen wieder");
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        velt_core::clock::unfreeze();
    }

    /// Finger aufs Trackpad (`Started` ohne Bewegung) hält den Bereich unter dem Zeiger fest; auch
    /// dieses Festhalten endet bei ihm, wenn der Zeiger inzwischen weg ist. Das erste Delta wählt
    /// den Bereich nach seiner Achse und gibt einen anderen wieder frei.
    #[test]
    fn precise_scroll_without_motion_is_latched_too() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = |_: &mut Cx| {
            col().size(300.0, 200.0).child(
                crate::element::scroll().size(300.0, 200.0).test_id("seite").child(
                    col()
                        .child(
                            crate::element::scroll_x()
                                .size(300.0, 60.0)
                                .test_id("leiste")
                                .child(div().size(900.0, 60.0)),
                        )
                        .child(div().h(600.0)),
                ),
            )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_move(ui.find_by_test_id("leiste").unwrap().center());

        // Festhalten, Zeiger weg, Ende: der festgehaltene Bereich ist wieder frei.
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        let strip = ui.scroll_latch.expect("Geste hält die Leiste").id;
        assert!(ui.store.scroll(strip).gesture);
        ui.pointer_leave();
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        assert!(ui.scroll_latch.is_none());
        assert!(!ui.store.scroll(strip).gesture, "Leiste hängt in der Geste");

        // Festhalten über der Leiste, dann senkrecht: die Seite übernimmt, die Leiste ist frei.
        ui.pointer_move(ui.find_by_test_id("leiste").unwrap().center());
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        ui.scroll(Point::new(0.0, -30.0), true, ScrollPhase::Moved);
        let page = ui.scroll_latch.expect("Geste gehört der Seite").id;
        assert_ne!(page, strip);
        assert!(!ui.store.scroll(strip).gesture, "Leiste hängt in der Geste");
        assert!(ui.store.scroll(page).gesture);

        // Fenster verliert den Fokus: die Geste endet.
        ui.end_scroll_gesture();
        assert!(ui.scroll_latch.is_none());
        assert!(!ui.store.scroll(page).gesture);
    }

    /// Scrollleiste für die Tests: Bereich 200 × 100 pt mit 1000 pt Inhalt und einem klickbaren
    /// Streifen unter der Leiste. Daumen: 32 pt lang, 64 pt Weg, oben bei y = 2.
    fn scrollbar_ui(clicks: Signal<u32>) -> (Ui, impl FnMut(&mut Cx) -> Element) {
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(400.0, 300.0), 1.0);
        let view = move |_: &mut Cx| {
            col().child(scroll().size(200.0, 100.0).test_id("liste").child(
                div().h(1000.0).w_full().child(div().h(100.0).w_full().on_click(move |_| clicks.update(|c| *c += 1))),
            ))
        };
        (ui, view)
    }

    fn scroll_id(ui: &Ui) -> u64 {
        ui.regions.iter().find(|r| r.scroll).expect("Scrollbereich").id
    }

    /// Daumen ziehen scrollt proportional, über das Ende hinaus bis ans Ende; der Klick darunter
    /// kommt nicht an, der Zeiger ist ein Pfeil.
    #[test]
    fn scrollleiste_daumen_ziehen() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let clicks = Signal::new(0u32);
        let (mut ui, mut view) = scrollbar_ui(clicks);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        ui.frame(&mut view, &mut scene, &mut atlas);
        let id = scroll_id(&ui);
        ui.pointer_move(Point::new(195.0, 20.0));
        assert_eq!(ui.bar_hover, Some(id), "Zeiger steht auf der Leiste");
        assert_eq!(ui.cursor(), Cursor::Default);
        for _ in 0..30 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!(ui.store.scroll(id).wide.value() > 0.9, "Leiste wird beim Überfahren breit");
        ui.pointer_down(MouseButton::Left);
        assert!(ui.scroll_drag.is_some(), "Daumen gegriffen (Griff 18 pt unter seinem Anfang)");
        ui.pointer_move(Point::new(195.0, 52.0));
        assert!((ui.store.scroll(id).offset - 450.0).abs() < 0.5, "halber Weg = halber Inhalt");
        ui.pointer_move(Point::new(260.0, 400.0));
        assert_eq!(ui.store.scroll(id).offset, 900.0, "weiter als das Ende: am Ende");
        ui.pointer_up(MouseButton::Left);
        assert!(ui.scroll_drag.is_none() && !ui.store.scroll(id).bar_drag);
        for _ in 0..30 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert_eq!(ui.store.scroll(id).offset, 900.0, "bleibt stehen, federt nicht zurück");
        assert_eq!(clicks.get(), 0, "der Streifen unter der Leiste bekam keinen Klick");
        velt_core::clock::unfreeze();
    }

    /// Klick in die Leiste neben den Daumen blättert eine Seite (90 % des Bereichs) in diese Richtung.
    #[test]
    fn scrollleiste_klick_blaettert() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let clicks = Signal::new(0u32);
        let (mut ui, mut view) = scrollbar_ui(clicks);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        ui.frame(&mut view, &mut scene, &mut atlas);
        let id = scroll_id(&ui);
        ui.pointer_move(Point::new(195.0, 80.0));
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        for _ in 0..90 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!((ui.store.scroll(id).offset - 90.0).abs() < 0.5, "eine Seite weiter: {}", ui.store.scroll(id).offset);
        // Daumen liegt jetzt bei y ≈ 8.4: darüber geklickt geht es zurück.
        ui.pointer_move(Point::new(195.0, 4.0));
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        for _ in 0..90 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert_eq!(ui.store.scroll(id).offset, 0.0);
        assert_eq!(clicks.get(), 0);
        // Mitten im Inhalt klickt es wie immer.
        ui.pointer_move(Point::new(100.0, 50.0));
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        assert_eq!(clicks.get(), 1);
        velt_core::clock::unfreeze();
    }

    /// Windows/Linux: Zeiger über dem Bereich zeigt die Leiste kurz; macOS erst beim Scrollen.
    #[test]
    fn scrollleiste_zeigt_sich_beim_ueberfahren_unter_windows() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        for (scheme, visible) in [(KeyScheme::Mac, false), (KeyScheme::Pc, true)] {
            KeyScheme::set_for_thread(Some(scheme));
            let (mut ui, mut view) = scrollbar_ui(Signal::new(0));
            let mut scene = Scene::new();
            let mut atlas = GlyphAtlas::new();
            ui.frame(&mut view, &mut scene, &mut atlas);
            let id = scroll_id(&ui);
            ui.pointer_move(Point::new(100.0, 50.0));
            for _ in 0..30 {
                ui.frame(&mut view, &mut scene, &mut atlas);
            }
            assert_eq!(ui.store.scroll(id).bar.target() > 0.5, visible, "{scheme:?}");
            if visible {
                velt_core::clock::advance(Duration::from_secs(2));
                for _ in 0..30 {
                    ui.frame(&mut view, &mut scene, &mut atlas);
                }
                assert_eq!(ui.store.scroll(id).bar.target(), 0.0, "verschwindet wieder");
            }
        }
        KeyScheme::set_for_thread(None);
        velt_core::clock::unfreeze();
    }

    #[test]
    fn scroll_x_mausrad_ohne_scroller_aussen() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(500.0, 200.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = move |_cx: &mut Cx| {
            col().full().child(
                crate::element::scroll_x()
                    .w(300.0)
                    .test_id("strip")
                    .children((0..10).map(|i| div().size(100.0, 60.0).test_id(format!("card-{i}")))),
            )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let strip = ui.find_by_test_id("strip").unwrap();
        ui.pointer_move(strip.center());
        ui.scroll(Point::new(0.0, -120.0), false, ScrollPhase::None);
        for _ in 0..60 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let c2 = ui.find_by_test_id("card-2").unwrap();
        assert!((c2.x - (strip.x + 80.0)).abs() < 1.0, "Mausrad scrollt 120 pt nach rechts: {c2:?}");
    }

    #[test]
    fn textarea_submit_on_enter_sends_and_shift_enter_breaks() {
        use crate::widgets::textarea;
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(600.0, 400.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let draft = Signal::new(String::new());
        let sent = Signal::new(Vec::<String>::new());
        let mut view = move |_cx: &mut Cx| {
            col().full().p(20.0).child(
                textarea(draft, "Nachricht")
                    .submit_on_enter()
                    .test_id("chat")
                    .on_submit(move |v| sent.update(|s| s.push(v.to_string()))),
            )
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let r = ui.find_by_test_id("chat").unwrap();
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        typ(&mut ui, "Zeile 1");
        key(&mut ui, Key::Enter, true);
        typ(&mut ui, "Zeile 2");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(draft.get(), "Zeile 1\nZeile 2", "⇧Enter bricht um");
        assert!(sent.get().is_empty(), "⇧Enter sendet nicht ab");
        key(&mut ui, Key::Enter, false);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(sent.get(), vec!["Zeile 1\nZeile 2".to_string()], "Enter sendet den ganzen Text ab");
        assert_eq!(draft.get(), "Zeile 1\nZeile 2", "Enter fügt keinen Umbruch ein");
    }

    #[test]
    fn textarea_multiline_editing_undo_redo_and_ime() {
        use crate::widgets::textarea;
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 30.0);
        ui.set_viewport(Size::new(600.0, 500.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let note = Signal::new(String::new());
        let single = Signal::new(String::new());
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .p(20.0)
                .gap(10.0)
                .child(textarea(note, "Notiz").test_id("note"))
                .child(input(single, "Einzeilig").test_id("single"))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let h0 = ui.find_by_test_id("note").unwrap().h;
        let r = ui.find_by_test_id("note").unwrap();
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        typ(&mut ui, "Hallo");
        key(&mut ui, Key::Enter, false);
        typ(&mut ui, "Welt");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(note.get(), "Hallo\nWelt", "Enter fügt im Textarea einen Umbruch ein");
        // Hoch: in die erste Zeile, gleiche Spalte → Tippen landet dort.
        key(&mut ui, Key::Up, false);
        typ(&mut ui, "!");
        ui.frame(&mut view, &mut scene, &mut atlas);
        let v = note.get();
        let (l1, l2) = v.split_once('\n').unwrap();
        assert!(l1.contains('!') && l1.starts_with("Hall") && l2 == "Welt", "Hoch landet in Zeile 1: {v:?}");
        // Viele Zeilen → Feld wächst.
        key(&mut ui, Key::End, false);
        for _ in 0..6 {
            key(&mut ui, Key::Enter, false);
            typ(&mut ui, "x");
        }
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!(ui.find_by_test_id("note").unwrap().h > h0 + 40.0, "Textarea wächst mit dem Inhalt");
        // Rückgängig/Wiederholen (⌘Z / ⇧⌘Z bzw. Strg).
        let cmd = |ui: &mut Ui, c: &str, shift: bool| {
            let mods = if cfg!(target_os = "macos") {
                Modifiers { cmd: true, shift, ..Default::default() }
            } else {
                Modifiers { ctrl: true, shift, ..Default::default() }
            };
            ui.key(KeyEvent { key: Key::Char(c.into()), text: Some(c.into()), modifiers: mods, repeat: false });
        };
        let full = note.get();
        cmd(&mut ui, "z", false);
        assert_ne!(note.get(), full);
        cmd(&mut ui, "z", true);
        assert_eq!(note.get(), full, "Wiederholen stellt den Stand her");
        for _ in 0..40 {
            cmd(&mut ui, "z", false);
        }
        assert_eq!(note.get(), "", "alles rückgängig");
        // Einzeilig: Enter sendet, fügt nichts ein; IME-Vorschau + Bestätigung.
        ui.frame(&mut view, &mut scene, &mut atlas);
        let r = ui.find_by_test_id("single").unwrap();
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        key(&mut ui, Key::Enter, false);
        ui.ime_preedit("にほ");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(single.get(), "", "Vorschau ist noch kein Text");
        assert!(ui.ime_cursor_area().is_some());
        ui.ime_commit("日本");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(single.get(), "日本");
    }

    #[test]
    fn panicking_handlers_and_views_do_not_kill_the_app() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 30.0);
        ui.set_viewport(Size::new(600.0, 400.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let boom_view = Signal::new(false);
        let n = Signal::new(0i32);
        let mut view = move |_cx: &mut Cx| {
            if boom_view.get() {
                panic!("View kaputt");
            }
            col()
                .full()
                .child(button_primary("Kaputt").test_id("boom").on_click(|_| panic!("Klick kaputt")))
                .child(button_primary("Heil").test_id("ok").on_click(n.inc()))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let click = |ui: &mut Ui, id: &str| {
            let r = ui.find_by_test_id(id).unwrap();
            ui.pointer_move(r.center());
            ui.pointer_down(MouseButton::Left);
            ui.pointer_up(MouseButton::Left);
        };
        click(&mut ui, "boom");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ERRORS.with(|e| e.borrow().iter().any(|(m, _)| m.contains("Klick kaputt"))));
        // App lebt: anderer Button funktioniert weiter.
        click(&mut ui, "ok");
        assert_eq!(n.get(), 1);
        // Panische View: letzter guter Baum bleibt stehen.
        boom_view.set(true);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(ui.find_by_test_id("ok").is_some(), "alter Baum bleibt bedienbar");
        assert!(ERRORS.with(|e| e.borrow().iter().any(|(m, _)| m.contains("View kaputt"))));
        ERRORS.with(|e| e.borrow_mut().clear());
    }

    #[test]
    fn modal_without_focusable_content_does_not_request_frames_forever() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use crate::viewport_portal;
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(420.0, 320.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view =
            |_cx: &mut Cx| col().full().child(viewport_portal(col().p(16.0).modal(true).child(text("Lädt …"))));
        for _ in 0..6 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        assert!(!ui.needs_frame(), "Modal ohne fokussierbare Inhalte darf nicht dauerhaft Frames anfordern");
    }

    #[test]
    fn a11y_tree_names_roles_states_and_respects_modal() {
        use crate::a11y::{A11yAction, Role};
        use crate::widgets::{checkbox, icon_button_vec, title};
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        crate::i18n::set_locale("de");
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(900.0, 700.0), 2.0);
        ui.set_a11y_active(true);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let count = Signal::new(0i32);
        let agree = Signal::new(true);
        let open = Signal::new(false);
        let pw = Signal::new(String::from("geheim"));
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .child(title("Zähler"))
                .child(text(count))
                .child(button_primary("+1").on_click(count.inc()))
                .child(icon_button_vec(crate::icons::Icon::X).aria_label("Leeren").on_click(count.set_to(0)))
                .child(checkbox(agree, "AGB akzeptiert"))
                .child(input(pw, "Passwort").secure())
                .child(
                    Dialog::new(open)
                        .title("Einstellungen")
                        .child(col().child(text("Inhalt")))
                        .footer(row().child(button_primary("OK"))),
                )
        };
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let tree = ui.a11y_tree("Hallo");
        assert!(tree.find(Role::Heading, "Zähler").is_some(), "{tree:#?}");
        let plus = tree.find(Role::Button, "+1").expect("Button +1 mit Namen aus dem Text");
        assert!(plus.clickable && plus.bounds.w > 0.0);
        assert!(tree.find(Role::Button, "Leeren").is_some(), "Icon-Button bekommt aria_label");
        let cb = tree.find(Role::CheckBox, "AGB akzeptiert").expect("Checkbox");
        assert_eq!(cb.checked, Some(true));
        let pw_node = tree.nodes.iter().find(|n| n.role == Role::PasswordInput).expect("Passwortfeld");
        assert!(!pw_node.value.as_deref().unwrap_or("").contains("geheim"), "Passwort nie im Klartext");
        // VoiceOver „Drücken“ löst den Klick aus.
        let plus_id = plus.id;
        assert!(ui.a11y_action(plus_id, A11yAction::Click));
        assert_eq!(count.get(), 1);
        // Offener Dialog: nur der Dialog ist sichtbar (aria-modal).
        open.set(true);
        for _ in 0..4 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let tree = ui.a11y_tree("Hallo");
        let dlg = tree.nodes.iter().find(|n| n.role == Role::Dialog).expect("Dialog-Knoten");
        assert_eq!(dlg.label, "Einstellungen");
        assert!(tree.find(Role::Button, "+1").is_none(), "Inhalt hinter dem Modal ist ausgeblendet");
        assert!(tree.find(Role::Button, "OK").is_some());
        assert!(tree.find(Role::Button, "Schließen").is_some());
        // Jeder Knoten ist erreichbar und hat eine eindeutige ID.
        let mut ids: Vec<u64> = tree.nodes.iter().map(|n| n.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), tree.nodes.len());
    }

    #[test]
    fn memo_skips_500_cards_on_search_typing_and_keeps_inner_state() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 120.0);
        ui.set_viewport(Size::new(1200.0, 900.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();

        let search = Signal::new(String::new());
        let reload_cards = Signal::new(0u32);
        let memo_builds = Rc::new(Cell::new(0u32));
        let inner_counter: Rc<Cell<Option<Signal<i32>>>> = Rc::new(Cell::new(None));

        let builds_ref = memo_builds.clone();
        let inner_ref = inner_counter.clone();
        let mut view = move |_cx: &mut Cx| {
            let b = builds_ref.clone();
            let ir = inner_ref.clone();
            col().full().gap(12.0).child(row().child(text(format!("Suche: {}", search.get())))).child(memo(
                "cards-500",
                move || {
                    b.set(b.get() + 1);
                    let _ver = reload_cards.get();
                    let local_cnt = use_state(|| 42i32);
                    ir.set(Some(local_cnt));
                    grid(3).w_full().gap(8.0).children((0..500).map(|i| {
                        col()
                            .p(8.0)
                            .gap(4.0)
                            .child(text(format!("Karte #{i}")))
                            .child(progress(((i % 90) + 10) as f32 / 100.0))
                    }))
                },
            ))
        };

        // Frame 1: baut die 500 Karten genau 1x
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(memo_builds.get(), 1);
        let init_build_us = ui.stats().build_us;
        let init_layout_us = ui.stats().layout_us;
        let inner_sig = inner_counter.get().expect("inner use_state existiert");
        assert_eq!(inner_sig.get(), 42);

        // 8 Tastendrücke ins Suchfeld → 500-Karten-Grid darf NICHT neu bauen!
        let mut sum_build_us = 0u64;
        let mut sum_layout_us = 0u64;
        for ch in "benchmark".chars().take(8) {
            search.update(|s| s.push(ch));
            ui.frame(&mut view, &mut scene, &mut atlas);
            sum_build_us += ui.stats().build_us as u64;
            sum_layout_us += ui.stats().layout_us as u64;
        }
        assert_eq!(memo_builds.get(), 1, "500-Karten-Memo darf beim Tippen im Suchfeld kein einziges Mal neu bauen");
        assert_eq!(inner_sig.get(), 42, "innerer use_state-Slot darf nicht durch GC verloren gehen");
        eprintln!(
            "Memo 500 Karten: Erstbuild {} µs / Layout {} µs → Suchfeld-Tastendruck Ø {} µs Build / {} µs Layout",
            init_build_us,
            init_layout_us,
            sum_build_us / 8,
            sum_layout_us / 8
        );

        // Ändert sich ein Signal INNERHALB des memo, baut es sofort genau 1x neu!
        reload_cards.update(|v| *v += 1);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(memo_builds.get(), 2);
    }

    /// Lange Zeilen- und Spaltenlisten zeichnen nur die Kinder im Sichtbereich (Binärsuche statt
    /// jedes Kind einzeln zu verwerfen) – das Bild muss genau dasselbe bleiben.
    #[test]
    fn culling_long_lists_paints_the_same_scene() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // Mac-Verhalten festhalten: unter Windows/Linux blendet die Scrollleiste ein, sobald der
        // Zeiger über dem Bereich steht – nach der Wanduhr, also je Frame anders.
        let _keys = KeySchemeGuard::set(KeyScheme::Mac);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 120.0);
        ui.set_viewport(Size::new(700.0, 500.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let mut view = |_: &mut Cx| {
            let t = theme::theme();
            let (card, muted, dot) = (t.card, t.muted, t.primary);
            let rows = (0..200).map(move |i| {
                row()
                    .h(28.0)
                    .gap(4.0)
                    .items_center()
                    .bg(if i % 2 == 0 { card } else { muted })
                    .hover(|v| v.offset(0.0, -2.0).scale(1.02))
                    .child(text(format!("Zeile {i}")).w(80.0))
                    .child(
                        row().gap(2.0).children((0..120).map(move |k| div().size(6.0, 6.0 + (k % 3) as f32).bg(dot))),
                    )
            });
            col().full().p(8.0).child(scroll().w_full().h(400.0).child(col().w_full().children(rows)))
        };
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        // Mitten in die Liste – Versatz direkt gesetzt, ohne Eingabe: keine Scrollleiste, die nach der
        // Wanduhr ausblendet. Der Zeiger steht über einer Zeile (Hover hebt sie an).
        let scroller = ui.root.as_ref().expect("Baum").children[0].id;
        ui.store.scroll(scroller).offset = 2500.0;
        ui.pointer_move(Point::new(150.0, 200.0));
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let list = &ui.root.as_ref().expect("Baum").children[0].children[0];
        assert_eq!(list.sorted & 0x03, crate::layout::SORTED_Y, "200 Zeilen untereinander: geordnet");
        assert_eq!(list.children[0].children[1].sorted & 0x03, crate::layout::SORTED_X, "120 Kästchen nebeneinander");
        ui.frame(&mut view, &mut scene, &mut atlas);
        let culled = format!("{:?}", scene.instances);

        fn unsorted(el: &mut Element) {
            el.sorted = 0;
            el.children.iter_mut().for_each(unsorted);
        }
        unsorted(ui.root.as_mut().expect("Baum"));
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(!ui.stats().rebuilt && ui.stats().layout_us == 0, "Vergleichsframe darf nicht neu layouten");
        assert_eq!(culled, format!("{:?}", scene.instances), "Culling zeichnet anders als ohne");
    }

    /// Eingefügte, herausgefilterte und umgeordnete Kinder – mit und ohne Schlüssel, in einer
    /// gescrollten Liste: nach der Layout-Übernahme exakt dasselbe Bild wie ein frisches `Ui` mit
    /// derselben Scroll-Position. Fokus und Eingabe bleiben beim Umordnen mit Schlüssel an ihrem
    /// Feld, die Scroll-Position bleibt stehen.
    #[test]
    fn moved_children_paint_like_a_fresh_ui_and_keep_focus_and_scroll() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _keys = KeySchemeGuard::set(KeyScheme::Mac);
        let order = Signal::new((0..40usize).collect::<Vec<_>>());
        let keyed = Signal::new(true);
        let note = Signal::new(String::new());
        let mut view = move |_: &mut Cx| {
            let keyed = keyed.get();
            let rows = order.get().into_iter().map(move |i| {
                let r = row()
                    .gap(6.0)
                    .items_center()
                    .child(text(format!("Zeile {i}")).grow(1.0))
                    .child(text("Fließtext, der in der schmalen Spalte umbricht.").w(120.0))
                    .child(text(format!("{} €", i * 3)).text_right().w(60.0));
                let r = if i == 2 { r.child(input(note, "Notiz").w(80.0).test_id("note")) } else { r };
                if keyed { r.key(i) } else { r }
            });
            col()
                .full()
                .p(12.0)
                .gap(8.0)
                .child(text("Kopf"))
                .child(scroll().w_full().h(300.0).child(col().w_full().gap(2.0).children(rows)))
        };
        let mut atlas = GlyphAtlas::new();
        fn fresh_ui() -> Ui {
            let mut ui = Ui::new(TextSystem::new_fast());
            ui.fixed_dt = Some(1.0 / 120.0);
            ui.set_viewport(Size::new(460.0, 400.0), 2.0);
            ui
        }
        // Scroll-Position direkt gesetzt (ohne Eingabe: keine Scrollleiste nach der Wanduhr).
        fn shot(ui: &mut Ui, atlas: &mut GlyphAtlas, view: &mut dyn FnMut(&mut Cx) -> Element) -> String {
            let mut scene = Scene::new();
            ui.frame(view, &mut scene, atlas);
            let scroller = ui.root.as_ref().expect("Baum").children[1].id;
            ui.store.scroll(scroller).offset = 120.0;
            for _ in 0..3 {
                ui.frame(view, &mut scene, atlas);
            }
            format!("{:?}", scene.instances)
        }
        let all: Vec<usize> = (0..40).collect();
        let orders: Vec<Vec<usize>> = vec![
            all.iter().copied().filter(|i| i % 3 != 0).collect(),
            all.clone(),
            all.iter().rev().copied().collect(),
            [vec![100, 101], all.clone()].concat(),
            [all.clone(), vec![102]].concat(),
            all[5..].to_vec(),
            (0..40)
                .map(|i| {
                    if i == 3 {
                        30
                    } else if i == 30 {
                        3
                    } else {
                        i
                    }
                })
                .collect(),
            all.clone(),
        ];
        for k in [true, false] {
            keyed.set(k);
            order.set(all.clone());
            let mut reused = fresh_ui();
            shot(&mut reused, &mut atlas, &mut view);
            for o in &orders {
                order.set(o.clone());
                let after_rebuild = shot(&mut reused, &mut atlas, &mut view);
                let fresh = shot(&mut fresh_ui(), &mut atlas, &mut view);
                assert_eq!(after_rebuild, fresh, "Übernahme zeichnet anders (Schlüssel: {k}, Reihenfolge {o:?})");
            }
        }

        // Fokus und Scroll-Position beim Umordnen mit Schlüssel. Das Feld (Zeile 2) bleibt dabei
        // sichtbar – nur gezeichnete Felder nehmen Eingaben an.
        keyed.set(true);
        order.set(all.clone());
        let mut ui = fresh_ui();
        let mut scene = Scene::new();
        ui.frame(&mut view, &mut scene, &mut atlas);
        let scroller = ui.root.as_ref().expect("Baum").children[1].id;
        ui.store.scroll(scroller).offset = 30.0;
        focus("note");
        ui.frame(&mut view, &mut scene, &mut atlas);
        typ(&mut ui, "ab");
        let focused = ui.focused;
        assert!(focused.is_some(), "Feld hat den Fokus");
        let moves: Vec<Vec<usize>> = vec![
            orders[0].clone(),
            all.clone(),
            [vec![100, 101], all.clone()].concat(),
            [all.clone(), vec![102]].concat(),
            orders[6].clone(),
            (0..6).rev().chain(6..40).collect(),
            all.clone(),
        ];
        for (n, o) in moves.iter().enumerate() {
            order.set(o.clone());
            for _ in 0..2 {
                ui.frame(&mut view, &mut scene, &mut atlas);
            }
            assert_eq!(ui.focused, focused, "Fokus nach Umordnen {n} verloren");
            typ(&mut ui, &n.to_string());
            assert_eq!(ui.store.scroll(scroller).offset, 30.0, "Scroll-Position nach Umordnen {n}");
        }
        assert_eq!(note.get(), "ab0123456", "Eingabe landet nach jedem Umordnen im selben Feld");
    }

    /// Ein Rebuild übernimmt Messungen unveränderter Teilbäume. Das Bild muss trotzdem exakt dem eines
    /// frisch aufgebauten Ui gleichen – auch wenn darüber etwas umbricht, dazukommt und alles verschiebt.
    #[test]
    fn layout_reuse_paints_like_a_fresh_ui() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (long, hint) = (Signal::new(false), Signal::new(false));
        let mut view = move |_: &mut Cx| {
            let dot = theme::theme().primary;
            let title =
                if long.get() { "Ein deutlich längerer Titel, der in der Zeile umbrechen muss" } else { "Titel" };
            col()
                .full()
                .p(12.0)
                .gap(8.0)
                .child(row().gap(8.0).child(text(title).grow(1.0)).child(text("rechts").text_center().w(90.0)))
                .children(hint.get().then(|| text("Neu eingeblendeter Hinweis").semibold()))
                .child(scroll().w_full().h(260.0).child(col().w_full().gap(2.0).children((0..60).map(|i| {
                    row().gap(6.0).child(text(format!("Zeile {i}")).w(70.0)).child(
                        text("Fließtext, der in der schmalen Spalte umbricht und mehrere Zeilen belegt.").grow(1.0),
                    )
                }))))
                .child(row().gap(4.0).children((0..40).map(move |_| div().size(8.0, 8.0).bg(dot))))
                .child(text("Fußzeile mit etwas Text, die sich mit allem darüber nach unten verschiebt."))
        };
        // Gemeinsamer Atlas: gleiche Glyphen landen an derselben Stelle, die Szenen sind vergleichbar.
        let mut atlas = GlyphAtlas::new();
        fn shot(ui: &mut Ui, atlas: &mut GlyphAtlas, view: &mut dyn FnMut(&mut Cx) -> Element) -> String {
            let mut scene = Scene::new();
            for _ in 0..3 {
                ui.frame(view, &mut scene, atlas);
            }
            format!("{:?}", scene.instances)
        }
        fn fresh_ui() -> Ui {
            let mut ui = Ui::new(TextSystem::new_fast());
            ui.set_viewport(Size::new(420.0, 600.0), 2.0);
            ui
        }
        let mut reused = fresh_ui();
        shot(&mut reused, &mut atlas, &mut view);
        // Titel bricht um: alles darunter rutscht nach unten, die Liste wird übernommen.
        // Dann ein eingeschobener Hinweis (Kinder verschieben sich), dann alles zurück.
        for (l, h) in [(true, false), (true, true), (false, false)] {
            long.set(l);
            hint.set(h);
            let after_rebuild = shot(&mut reused, &mut atlas, &mut view);
            let fresh = shot(&mut fresh_ui(), &mut atlas, &mut view);
            assert_eq!(after_rebuild, fresh, "Rebuild mit Übernahme zeichnet anders (Titel lang: {l}, Hinweis: {h})");
        }
    }

    #[test]
    fn own_key_handler_of_a_field_runs_before_editing() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _keys = KeySchemeGuard::set(KeyScheme::Mac);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(500.0, 300.0), 2.0);
        let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
        let query = Signal::new(String::new());
        let note = Signal::new(String::new());
        let picked = Signal::new(0i32);
        let app_keys = Signal::new(0i32);
        let mut view = move |_cx: &mut Cx| {
            col()
                .full()
                .on_key(move |k| {
                    let nav = k.key == Key::Up && k.modifiers.alt && k.modifiers.cmd;
                    if nav {
                        app_keys.update(|n| *n += 1);
                    }
                    nav
                })
                .child(
                    crate::element::raw_input(query, "Suche".into())
                        .on_key(move |k| match k.key {
                            Key::Down => {
                                picked.update(|n| *n += 1);
                                true
                            }
                            _ => false,
                        })
                        .w(200.0)
                        .h(30.0)
                        .test_id("q"),
                )
                .child(crate::widgets::textarea(note, "Notiz").test_id("note"))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let r = ui.find_by_test_id("q").unwrap();
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        typ(&mut ui, "abc");
        assert_eq!(query.get(), "abc");
        // ↓ gehört dem eigenen Handler (Liste), nicht dem Feld (Cursor ans Ende).
        let id = ui.focused.unwrap();
        ui.store.input(id).cursor = 1;
        ui.store.input(id).anchor = 1;
        assert!(press(&mut ui, Key::Down, Modifiers::default()));
        assert_eq!(picked.get(), 1, "eigener Handler zuerst");
        assert_eq!(ui.store.input(id).cursor, 1, "das Feld hat ↓ nicht mehr bekommen");
        // Was der eigene Handler nicht nimmt, bearbeitet das Feld wie immer – und nur einmal.
        assert!(press(&mut ui, Key::Up, Modifiers::default()));
        assert_eq!(ui.store.input(id).cursor, 0);
        typ(&mut ui, "x");
        assert_eq!(query.get(), "xabc");
        assert_eq!(picked.get(), 1);
        // ⌥⌘↑ im mehrzeiligen Feld ist keine Textbewegung: die App bekommt sie.
        ui.frame(&mut view, &mut scene, &mut atlas);
        let r = ui.find_by_test_id("note").unwrap();
        ui.pointer_move(r.center());
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        typ(&mut ui, "eins");
        assert!(press(&mut ui, Key::Up, Modifiers { alt: true, cmd: true, ..Default::default() }));
        assert_eq!(app_keys.get(), 1);
        assert_eq!(note.get(), "eins");
    }

    #[test]
    fn find_counts_marks_and_reveals_matches_in_a_scroll() {
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.set_viewport(Size::new(400.0, 300.0), 2.0);
        let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
        let find = crate::find::FindHandle::new();
        let list = crate::scroll_handle::ScrollHandle::new();
        let mut view = move |_cx: &mut Cx| {
            scroll().full().scroll_handle(list).find(find).child(col().w_full().gap(10.0).children((0..60).map(|i| {
                // Jede zehnte Zeile trägt das Wort; Zeile 42 steckt in einem Memo.
                let line = if i % 10 == 2 { format!("Zeile {i}: Schatten") } else { format!("Zeile {i}") };
                if i == 42 {
                    memo(i, move || text(line.clone()).h(20.0).test_id("z42"))
                } else {
                    text(line).h(20.0).test_id(format!("z{i}"))
                }
            })))
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(find.count(), 0);
        find.set_query("SCHATTEN");
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(find.count(), 6, "Zeilen 2, 12, 22, 32, 42 (Memo), 52");
        assert_eq!(find.current(), Some(0), "erster Treffer ab der sichtbaren Stelle");
        assert_eq!(list.offset(), 0.0, "schon sichtbar: kein Sprung");
        // Weiter bis Zeile 42 (vierter Sprung): liegt tief unten, die Fläche scrollt hin.
        for _ in 0..4 {
            find.next();
        }
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(find.current(), Some(4));
        let y42 = 42.0 * 30.0;
        assert!(list.offset() > y42 - 300.0 && list.offset() < y42, "Treffer im Bild (offset {})", list.offset());
        // Zurück über den Anfang: der letzte.
        for _ in 0..5 {
            find.prev();
        }
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(find.current(), Some(5));
        // Aus: keine Treffer mehr.
        find.clear();
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!((find.count(), find.current()), (0, None));
        // Zu einem Element springen: Zeile 30 an den oberen Rand, 8 pt darunter.
        list.scroll_to_id("z30", 8.0);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!((list.offset() - (30.0 * 30.0 - 8.0)).abs() < 0.5, "offset {}", list.offset());
        // Unbekannte Id: bleibt stehen.
        list.scroll_to_id("gibt-es-nicht", 0.0);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!((list.offset() - (30.0 * 30.0 - 8.0)).abs() < 0.5);
    }

    /// Eigene Editoren und Terminals: Ein Klick fokussiert ein Element mit `on_raw_key`; Tab,
    /// Enter und IME-Text kommen dann zuerst bei ihm an. `on_focus` meldet Kommen und Gehen (vor
    /// dem Neuaufbau), `on_wheel` bekommt das Mausrad statt des Scrollbereichs drumherum.
    #[test]
    fn rohe_tasten_fokus_und_mausrad_fuer_eigene_editoren() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(300.0, 300.0), 1.0);
        let keys = Signal::new(Vec::<String>::new());
        let focus_log = Signal::new(Vec::<bool>::new());
        let wheel = Signal::new(0.0_f32);
        let name = Signal::new(String::new());
        let mut view = move |_cx: &mut Cx| {
            let editor = div()
                .size(200.0, 100.0)
                .on_raw_key(move |k| {
                    let label = format!("{:?}:{}", k.key, k.text.clone().unwrap_or_default());
                    keys.update(|v| v.push(label));
                    !k.modifiers.cmd
                })
                .on_focus(move |on| focus_log.update(|v| v.push(on)))
                .on_wheel(move |e| wheel.update(|w| *w += e.delta.y));
            col()
                .full()
                .child(scroll().h(150.0).child(col().child(editor).child(div().h(400.0).w(10.0).test_id("filler"))))
                .child(crate::element::raw_input(name, String::new()).w(200.0).h(30.0))
        };
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        ui.frame(&mut view, &mut scene, &mut atlas);
        click_at(&mut ui, &mut view, Point::new(50.0, 50.0));
        assert!(ui.has_focus(), "Klick fokussiert den Editor (IME an)");
        assert_eq!(focus_log.get(), vec![true]);

        key(&mut ui, Key::Tab, false);
        key(&mut ui, Key::Enter, false);
        key(&mut ui, Key::Char("a".into()), false);
        ui.ime_commit("é");
        assert_eq!(keys.get(), vec!["Tab:", "Enter:", "Char(\"a\"):a", "Other:é"]);
        // Nicht verbraucht (⌘): geht seinen gewohnten Weg.
        let handled = press(&mut ui, Key::Char("x".into()), Modifiers { cmd: true, ..Default::default() });
        assert!(!handled);

        // Mausrad über dem Editor: an ihn, der Scrollbereich bleibt stehen.
        ui.pointer_move(Point::new(50.0, 50.0));
        ui.scroll(Point::new(0.0, -48.0), false, ScrollPhase::None);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(wheel.get(), -48.0);
        assert_eq!(ui.find_by_test_id("filler").map(|r| r.y), Some(100.0), "Bereich bleibt stehen");
        // Neben dem Editor scrollt der Bereich wie immer.
        ui.pointer_move(Point::new(150.0, 120.0));
        ui.scroll(Point::new(0.0, -48.0), false, ScrollPhase::None);
        for _ in 0..20 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let filler = ui.find_by_test_id("filler").expect("Füllfläche");
        assert!(filler.y < 100.0 - 20.0, "Bereich scrollt neben dem Editor: {filler:?}");
        assert_eq!(wheel.get(), -48.0);

        // Klick ins Textfeld: Fokus geht, `on_focus(false)` kommt im nächsten Frame.
        click_at(&mut ui, &mut view, Point::new(100.0, 165.0));
        assert_eq!(focus_log.get(), vec![true, false]);
        typ(&mut ui, "hi");
        assert_eq!(name.get(), "hi");
        assert_eq!(keys.get().len(), 5, "Tasten fürs Textfeld gehen nicht an den Editor");
    }

    /// Mausrad über einer festen Fläche (Seitenleiste, Titelleiste, ohne Scrollbereich): scrollt
    /// die größte sichtbare senkrechte Scroll-Fläche der Seite – wie im Browser. Ein Modal oder
    /// eine undurchlässige Fläche fängt das Rad ab.
    #[test]
    fn wheel_over_fixed_chrome_scrolls_the_page() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let frame = Duration::from_micros(8333);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(frame.as_secs_f32());
        ui.set_viewport(Size::new(500.0, 400.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let blocked = Signal::new(false);
        let h = ScrollHandle::new();
        let mut view = move |_: &mut Cx| {
            col()
                .full()
                .child(
                    row().full().child(col().w(140.0).h_full().test_id("sidebar")).child(
                        col().grow(1.0).h_full().min_w(0.0).child(
                            scroll()
                                .grow(1.0)
                                .w_full()
                                .scroll_handle(h)
                                .test_id("page")
                                .child(col().w_full().child(div().h(200.0)).child(div().h(900.0))),
                        ),
                    ),
                )
                .child_if(blocked.get(), || div().absolute().left(0.0).top(0.0).size(500.0, 400.0).opaque())
        };
        let mut tick = |ui: &mut Ui| {
            velt_core::clock::advance(frame);
            ui.frame(&mut view, &mut scene, &mut atlas);
        };
        tick(&mut ui);
        // Mausrad über der festen Seitenleiste: die Seite scrollt.
        ui.pointer_move(Point::new(60.0, 200.0));
        ui.scroll(Point::new(0.0, -120.0), false, ScrollPhase::None);
        for _ in 0..40 {
            tick(&mut ui);
        }
        let moved = h.offset();
        assert!(moved > 50.0, "Seite scrollt über der Seitenleiste: {moved}");
        // Trackpad-Geste am festen Rand (kein Scrollbereich): scrollt ebenfalls.
        ui.pointer_move(Point::new(250.0, 5.0));
        ui.scroll(Point::ZERO, true, ScrollPhase::Started);
        for _ in 0..4 {
            ui.scroll(Point::new(0.0, -24.0), true, ScrollPhase::Moved);
            tick(&mut ui);
        }
        ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
        for _ in 0..40 {
            tick(&mut ui);
        }
        let after = h.offset();
        assert!(after > moved + 50.0, "Geste über festem Rand scrollt die Seite: {moved} → {after}");
        // Undurchlässige Fläche (Modal) unter dem Zeiger: nichts dahinter scrollt.
        blocked.set(true);
        tick(&mut ui);
        let held = h.offset();
        ui.pointer_move(Point::new(250.0, 200.0));
        ui.scroll(Point::new(0.0, -160.0), false, ScrollPhase::None);
        for _ in 0..40 {
            tick(&mut ui);
        }
        assert_eq!(h.offset(), held, "hinter dem Modal bleibt die Seite stehen");
        velt_core::clock::unfreeze();
    }

    /// Ein bedingtes Geschwisterkind (`child_if` / `child_opt`) darf die Pfad-IDs und damit den
    /// Scrollstand der übrigen Seite nicht verschieben (z. B. beim Ein-/Ausblenden der Seitenleiste).
    #[test]
    fn toggling_a_conditional_child_keeps_the_scroll_state_of_siblings() {
        let _guard = HOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        velt_core::clock::freeze();
        let frame = Duration::from_micros(8333);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(frame.as_secs_f32());
        ui.set_viewport(Size::new(500.0, 400.0), 1.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let sidebar = Signal::new(true);
        let h = ScrollHandle::new();
        let mut view = move |_: &mut Cx| {
            row().full().child_if(sidebar.get(), || col().w(140.0).h_full().child(text("Menü"))).child(
                col().grow(1.0).h_full().min_w(0.0).child(
                    scroll()
                        .grow(1.0)
                        .w_full()
                        .scroll_handle(h)
                        .test_id("page")
                        .child(col().w_full().child(div().h(300.0).test_id("top")).child(div().h(900.0))),
                ),
            )
        };
        let mut tick = |ui: &mut Ui| {
            velt_core::clock::advance(frame);
            ui.frame(&mut view, &mut scene, &mut atlas);
        };
        tick(&mut ui);
        let rect = ui.find_by_test_id("page").unwrap();
        ui.pointer_move(rect.center());
        ui.scroll(Point::new(0.0, -140.0), false, ScrollPhase::None);
        for _ in 0..40 {
            tick(&mut ui);
        }
        let scrolled = h.offset();
        assert!(scrolled > 50.0, "Seite ist gescrollt: {scrolled}");
        let top = ui.find_by_test_id("top").unwrap().y;
        // Seitenleiste aus- und wieder einblenden: der Stand bleibt.
        sidebar.set(false);
        for _ in 0..5 {
            tick(&mut ui);
        }
        assert_eq!(h.offset(), scrolled, "Scrollstand bleibt beim Ausblenden");
        assert_eq!(ui.find_by_test_id("top").unwrap().y, top);
        sidebar.set(true);
        for _ in 0..5 {
            tick(&mut ui);
        }
        assert_eq!(h.offset(), scrolled, "Scrollstand bleibt beim Einblenden");
        assert_eq!(ui.find_by_test_id("top").unwrap().y, top);
        velt_core::clock::unfreeze();
    }
}
