//! Eingabe-Typen (plattformneutral – die Shell übersetzt winit hierher).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use unicode_segmentation::GraphemeCursor;
use velt_core::{Color, Point, Rect, Signal};
use velt_text::TextLayout;

use crate::element::Handlers;
use crate::style::Cursor;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// ⌘ auf macOS, Windows-Taste sonst.
    pub cmd: bool,
}

impl Modifiers {
    /// Plattform-Kurzbefehl-Taste: ⌘ auf macOS, Strg unter Windows/Linux – dort aber nicht
    /// zusammen mit Alt, denn Strg+Alt ist unter Windows AltGr (`@`, `€`, `ł` …).
    pub fn primary(&self) -> bool {
        match KeyScheme::current() {
            KeyScheme::Mac => self.cmd,
            KeyScheme::Pc => self.ctrl && !self.alt,
        }
    }

    /// Taste für Wortsprünge und wortweises Löschen: ⌥ auf macOS, Strg unter Windows/Linux.
    pub fn word(&self) -> bool {
        match KeyScheme::current() {
            KeyScheme::Mac => self.alt,
            KeyScheme::Pc => self.ctrl && !self.alt,
        }
    }

    /// Tippt ein Tastendruck mit diesen Modifiern Text? Nicht mit ⌘/Strg (Kurzbefehl) oder dem
    /// macOS-Ctrl; wohl aber mit Shift, ⌥ (macOS) und AltGr (Windows meldet es als Strg+Alt).
    pub fn types_text(&self) -> bool {
        match KeyScheme::current() {
            KeyScheme::Mac => !self.cmd && !self.ctrl,
            KeyScheme::Pc => !self.cmd && (!self.ctrl || self.alt),
        }
    }
}

/// Tastatur-Konventionen: macOS oder Windows/Linux. Bestimmt, welche Taste Kurzbefehle,
/// Wortsprünge und Zeilensprünge auslöst (siehe [`Modifiers::primary`], [`Modifiers::word`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyScheme {
    /// ⌘ für Kurzbefehle und Zeilenanfang/-ende (⌘←/⌘→), ⌥ für Wörter, ⌃⌘F Vollbild.
    Mac,
    /// Strg für Kurzbefehle und Wörter (Strg+←/→, Strg+Rück), Pos1/Ende für Zeilen,
    /// Strg+Pos1/Ende für den ganzen Text, F11 Vollbild, Alt+←/→ bleibt der App (Zurück/Vor).
    Pc,
}

thread_local! {
    static KEY_SCHEME: Cell<Option<KeyScheme>> = const { Cell::new(None) };
}

impl KeyScheme {
    /// Konventionen dieses Systems – oder die mit [`KeyScheme::set_for_thread`] gesetzten.
    pub fn current() -> Self {
        KEY_SCHEME.with(Cell::get).unwrap_or(if cfg!(target_os = "macos") { Self::Mac } else { Self::Pc })
    }

    /// Konventionen für den aktuellen Thread festlegen (`None` = die des Systems). Für Tests,
    /// die das Verhalten unter macOS und Windows/Linux auf einer Maschine prüfen.
    pub fn set_for_thread(scheme: Option<Self>) {
        KEY_SCHEME.with(|s| s.set(scheme));
    }

    /// Kurzbefehl mit der Plattform-Taste in der Schreibweise des Systems:
    /// `shortcut_label(true, "I")` → `⇧⌘I` bzw. `Ctrl+Shift+I`.
    pub fn shortcut_label(self, shift: bool, key: &str) -> String {
        match (self, shift) {
            (Self::Mac, false) => format!("⌘{key}"),
            (Self::Mac, true) => format!("⇧⌘{key}"),
            (Self::Pc, false) => format!("Ctrl+{key}"),
            (Self::Pc, true) => format!("Ctrl+Shift+{key}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollPhase {
    Started,
    Moved,
    Ended,
    /// Schwung nach dem Loslassen (Trackpad): Deltas, die das System nachliefert, wenn die Finger
    /// schon weg sind. Überdehnt nicht, sondern prallt an der Grenze ab. macOS meldet ihn (über
    /// winit) als neue `Started` … `Ended`-Folge direkt nach dem `Ended` der Geste – `Ui::scroll`
    /// erkennt das selbst; wer den Schwung kennt, darf ihn auch direkt so melden.
    Momentum,
    /// Mausrad ohne Gestenphase.
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Char(String),
    Enter,
    Escape,
    Backspace,
    Delete,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Space,
    F(u8),
    Other,
}

#[derive(Clone, Debug)]
pub struct KeyEvent {
    pub key: Key,
    /// Erzeugter Text (bereits mit Shift/Option/Dead-Keys verarbeitet).
    pub text: Option<String>,
    pub modifiers: Modifiers,
    pub repeat: bool,
}

impl KeyEvent {
    /// `true`, wenn z. B. `is_char("k")` für ⌘K.
    pub fn is_char(&self, c: &str) -> bool {
        matches!(&self.key, Key::Char(k) if k.eq_ignore_ascii_case(c))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    Start,
    Move,
    End,
}

/// Kontext für Klick-/Drag-Handler.
#[derive(Clone, Copy, Debug)]
pub struct EventCx {
    /// Position im Fenster (pt).
    pub pos: Point,
    /// Position relativ zum Element.
    pub local: Point,
    /// Element-Rechteck auf dem Bildschirm (pt).
    pub rect: Rect,
    /// Bewegung seit dem letzten Drag-Event.
    pub delta: Point,
    /// Bewegung seit Drag-Start.
    pub total: Point,
    pub phase: DragPhase,
    pub modifiers: Modifiers,
    pub click_count: u32,
}

/// Wünsche an das Fenster (von der Shell ausgeführt).
#[derive(Clone, Debug, PartialEq)]
pub enum WindowAction {
    Drag,
    ToggleMaximize,
    ToggleFullscreen,
    Minimize,
    Close,
}

/// Auf welcher Seite die nativen Fenster-Buttons (Schließen/Minimieren/Zoom) liegen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ControlsSide {
    /// macOS (Rot/Gelb/Grün links oben).
    #[default]
    Left,
    /// Windows / Linux (rechts oben).
    Right,
    /// Vollbild oder keine Fenster-Buttons im Inhaltsbereich.
    None,
}

/// Echtzeit-Geometrie & Status des nativen OS-Fensters (SafeArea, Traffic-Lights,
/// Eckenradius, Vollbild, Fokus, System-Theme).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowMetrics {
    /// Sichere Ränder in pt (oben: Titelleiste/Ampeln bzw. Notch; unten/seitlich: OS-Insets).
    pub safe_area: velt_core::Edges,
    /// Exakte Position & Größe der Fenster-Buttons (macOS: Rot/Gelb/Grün) in pt
    /// relativ zur oberen linken Fensterecke. Im Vollbild `Rect::ZERO`.
    pub window_controls: Rect,
    /// Seite der Fenster-Buttons.
    pub controls_side: ControlsSide,
    /// Eckenradius des nativen Fensters in pt (0 im Vollbild; z. B. ~10 pt macOS 15, ~20 pt macOS 26+).
    pub corner_radius: f32,
    /// Empfohlene Titelleisten-Höhe in pt, in der die Ampeln vertikal zentriert sitzen.
    pub titlebar_height: f32,
    pub fullscreen: bool,
    /// Fenster ist maximiert (Windows/Linux) bzw. gezoomt (macOS, grüne Ampel mit ⌥) – z. B. für
    /// das Symbol „Wiederherstellen“ einer eigenen Titelleiste. Im Vollbild `false`.
    pub maximized: bool,
    pub focused: bool,
    pub system_dark: bool,
    /// Bildschirm-Bildwiederholrate in Hz (z. B. 60 Hz oder 120 Hz ProMotion).
    pub refresh_rate_hz: u32,
    /// System-Akzentfarbe des Mac (`NSColor.controlAccentColor`).
    pub system_accent: Color,
    /// Betriebssystem-Einstellung „Bewegung reduzieren“.
    pub reduce_motion: bool,
}

impl Default for WindowMetrics {
    fn default() -> Self {
        Self {
            safe_area: velt_core::Edges::ZERO,
            window_controls: Rect::ZERO,
            controls_side: ControlsSide::None,
            corner_radius: 0.0,
            titlebar_height: 0.0,
            fullscreen: false,
            maximized: false,
            focused: true,
            system_dark: true,
            refresh_rate_hz: 60,
            system_accent: Color::oklch(0.62, 0.20, 255.0),
            reduce_motion: false,
        }
    }
}

impl WindowMetrics {
    /// Apple-HIG konzentrischer Innenradius: passt sich dem echten Fenster-Eckenradius an.
    pub fn concentric_radius(&self, inset: f32) -> f32 {
        if self.corner_radius > 0.5 { (self.corner_radius - inset).max(6.0) } else { 8.0 }
    }

    /// Platz links oben (pt), damit Inhalt nie mit macOS-Ampeln kollidiert.
    pub fn controls_clearance_left(&self) -> f32 {
        if self.controls_side == ControlsSide::Left && self.window_controls.w > 0.5 {
            self.window_controls.right() + 14.0
        } else {
            0.0
        }
    }

    /// Platz rechts oben (pt) für Windows/Linux-Window-Controls.
    pub fn controls_clearance_right(&self) -> f32 {
        if self.controls_side == ControlsSide::Right && self.window_controls.w > 0.5 {
            self.window_controls.w + 14.0
        } else {
            0.0
        }
    }

    /// Standardwerte des laufenden Systems (Headless/Preview ohne echtes Fenster): macOS mit
    /// transparenter Titelleiste und Ampeln links, Windows/Linux mit nativer Titelleiste über dem
    /// Inhalt – dort ist nichts zu reservieren.
    pub fn platform_default(dark: bool) -> Self {
        if cfg!(target_os = "macos") {
            Self::macos_default(dark)
        } else {
            Self { system_dark: dark, ..Self::default() }
        }
    }

    /// Sinnvolle macOS-Standardwerte (für Headless/Preview ohne echtes NSWindow).
    pub fn macos_default(dark: bool) -> Self {
        let controls = Rect::new(14.0, 14.0, 54.0, 14.0);
        let tb = controls.y * 2.0 + controls.h;
        Self {
            safe_area: velt_core::Edges::new(tb, 0.0, 0.0, 0.0),
            window_controls: controls,
            controls_side: ControlsSide::Left,
            corner_radius: 16.0,
            titlebar_height: tb,
            fullscreen: false,
            maximized: false,
            focused: true,
            system_dark: dark,
            refresh_rate_hz: 120,
            system_accent: Color::oklch(0.62, 0.20, 255.0),
            reduce_motion: false,
        }
    }
}

#[derive(Clone)]
pub(crate) struct InputInfo {
    pub value: Signal<String>,
    pub layout: Arc<TextLayout>,
    pub text_origin_x: f32,
    /// Oberkante des Textes (mehrzeilig, Fensterkoordinaten).
    pub text_origin_y: f32,
    pub multiline: bool,
    /// Enter sendet ab, ⇧Enter bricht um (`Element::submit_on_enter`).
    pub submit_on_enter: bool,
    pub empty: bool,
    pub on_submit: Option<crate::element::SubmitFn>,
    pub on_change: Option<crate::element::SubmitFn>,
    pub on_blur: Option<crate::element::SubmitFn>,
    /// ↑/↓/Bild↑/Bild↓ an die Tasten-Handler weiterreichen (einzeilig).
    pub pass_arrows: bool,
    /// Vor dem Einfügen (`Element::on_paste`); `true` = übernommen.
    pub on_paste: Option<crate::element::PasteFn>,
    /// Passwortfeld: Layout zeigt Maskenzeichen, Cursor-Indizes zeigen in den Klartext.
    pub secure: bool,
    /// Gezeichnete Markierungen (Index in `marks`, Fläche in Fensterkoordinaten) – für Klicks.
    pub marks: Vec<(usize, Rect)>,
    pub on_mark_click: Option<crate::element::MarkFn>,
}

/// Maskenzeichen für `.secure()`-Felder.
pub(crate) const MASK: char = '•';

/// Byte-Index im Klartext → Byte-Index in der Maske („••••“).
pub(crate) fn value_to_mask(v: &str, i: usize) -> usize {
    let i = i.min(v.len());
    let i = (0..=i).rev().find(|&j| v.is_char_boundary(j)).unwrap_or(0);
    v[..i].chars().count() * MASK.len_utf8()
}

/// Byte-Index in der Maske → Byte-Index im Klartext (immer auf einer Zeichengrenze).
pub(crate) fn mask_to_value(v: &str, i: usize) -> usize {
    let n = i / MASK.len_utf8();
    v.char_indices().nth(n).map(|(j, _)| j).unwrap_or(v.len())
}

/// Auch nach externen Änderungen und bei Treffern mitten in einer Ligatur nur
/// vollständige Grapheme auswählen. Der Cursor bekommt den ganzen Text als Chunk.
pub(crate) fn grapheme_floor(s: &str, at: usize) -> usize {
    let mut i = at.min(s.len());
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    if i == 0 || i == s.len() || GraphemeCursor::new(i, s.len(), true).is_boundary(s, 0).unwrap() {
        i
    } else {
        prev_grapheme(s, i)
    }
}

pub(crate) fn prev_grapheme(s: &str, at: usize) -> usize {
    GraphemeCursor::new(at, s.len(), true).prev_boundary(s, 0).unwrap().unwrap_or(0)
}

pub(crate) fn next_grapheme(s: &str, at: usize) -> usize {
    GraphemeCursor::new(at, s.len(), true).next_boundary(s, 0).unwrap().unwrap_or(s.len())
}

impl InputInfo {
    /// Cursor-Index (im Klartext) für eine Bildschirm-Position.
    pub fn hit(&self, p: velt_core::Point) -> usize {
        if self.empty {
            return 0;
        }
        let i = if self.multiline {
            self.layout.hit_point(p.x - self.text_origin_x, p.y - self.text_origin_y)
        } else {
            self.layout.hit_index(p.x - self.text_origin_x)
        };
        self.value.with(|v| grapheme_floor(v, if self.secure { mask_to_value(v, i) } else { i }))
    }
}

/// Interaktive Fläche, beim Zeichnen aufgezeichnet (inkl. Transform/Scroll/Clip).
#[derive(Clone)]
pub(crate) struct HitRegion {
    pub id: u64,
    pub rect: Rect,
    pub clip: Rect,
    pub parent: Option<usize>,
    pub handlers: Handlers,
    pub cursor: Option<Cursor>,
    pub scroll: bool,
    /// Scrollt waagerecht (`scroll_x()`).
    pub scroll_x: bool,
    pub scroll_virtual: bool,
    pub drag_window: bool,
    pub opaque: bool,
    pub focusable: bool,
    pub tooltip: Option<Rc<str>>,
    pub input: Option<InputInfo>,
    /// Key-Context (`.key_context(..)`), gilt für dieses Element und seine Kinder.
    pub key_context: Option<Rc<str>>,
    /// Offenes Eingabe-Protokoll (`.on_input(..)`), fokussiertes Custom-Widget.
    pub custom_input: Option<crate::input_protocol::InputHandlerRef>,
    /// `.hover_group(..)`: Schlüssel, der beim Hovern mit in die Liste der gehoverten IDs kommt.
    pub hover_group: Option<u64>,
}

impl HitRegion {
    pub fn clickable(&self) -> bool {
        self.handlers.click.is_some()
            || self.handlers.press.is_some()
            || self.handlers.drag.is_some()
            || self.handlers.actions.is_some()
            || self.input.is_some()
            || self.custom_input.is_some()
            || self.drag_window
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_macos_metrics_reserve_room_for_window_controls() {
        let mac = WindowMetrics::macos_default(true);
        assert!(mac.controls_clearance_left() > 60.0 && mac.titlebar_height > 0.0 && mac.safe_area.top > 0.0);
        let native = WindowMetrics::default();
        let reserved = native.controls_clearance_left() + native.controls_clearance_right() + native.titlebar_height;
        assert_eq!(reserved + native.safe_area.top, 0.0, "Windows/Linux: nichts für Fenster-Buttons reservieren");
        let here = WindowMetrics::platform_default(false);
        assert!(!here.system_dark);
        if cfg!(target_os = "macos") {
            assert_eq!(here, WindowMetrics::macos_default(false));
        } else {
            // Native Titelleiste über dem Inhalt: keine Ampeln, kein Titelleisten-Abstand.
            assert_eq!(here.controls_side, ControlsSide::None);
            assert_eq!(here.controls_clearance_left() + here.controls_clearance_right(), 0.0);
            assert_eq!((here.titlebar_height, here.safe_area.top), (0.0, 0.0));
        }
    }
}
