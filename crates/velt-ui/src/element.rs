//! Das Element: ein Knoten im deklarativen UI-Baum mit Builder-API.
//!
//! ```ignore
//! row().gap(8.0).p(12.0).bg(t.card).squircle(12.0)
//!     .child(text("Hallo").font_size(16.0).semibold())
//!     .child(button("Los").on_click(move |_| count.update(|n| *n += 1)))
//!
//! // Gleiches Ergebnis mit Tailwind-Klassen (einmal übersetzt, dann gecacht):
//! row().tw("flex items-center gap-2 p-3 bg-card rounded-xl").child(text("Hallo").tw("text-base font-semibold"))
//! ```

use std::cell::RefCell;
use std::hash::Hash;
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use velt_core::{Color, Corners, Edges, Point, Rect, Signal, Size, Spring, hash_of, hot};
use velt_text::{FontFamily, TextAlign, TextLayout, TextSpan, TextStyle};

use crate::input::{EventCx, KeyEvent};
use crate::overlay::PortalSpec;
use crate::paint::CanvasCx;
use crate::style::*;

/// Zähler aller `.exit(..)`-Aufrufe (erkennt, ob ein Baum überhaupt Exit-Animationen braucht).
static EXIT_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) fn exit_call_count() -> u64 {
    EXIT_CALLS.load(Ordering::Relaxed)
}

pub type Refine = Rc<dyn Fn(Visual) -> Visual>;
pub type ClickFn = Rc<dyn Fn(&EventCx)>;
pub type HoverFn = Rc<dyn Fn(bool)>;
pub type KeyFn = Rc<dyn Fn(&KeyEvent) -> bool>;
pub type SubmitFn = Rc<dyn Fn(&str)>;
/// `Element::on_paste`: `true` = Einfügen übernommen, das Feld fügt keinen Text ein.
pub type PasteFn = Rc<dyn Fn() -> bool>;
/// Klick auf eine Markierung im Textfeld (`Element::on_mark_click`): Index in `marks`.
pub type MarkFn = Rc<dyn Fn(usize)>;

/// Ein hervorgehobener Bereich im Text eines Eingabefelds ([`Element::marks`]) – Platzhalter für
/// Anhänge, Erwähnungen: eine getönte Fläche hinter dem Text, auf Wunsch fett und mit Symbol.
///
/// ```ignore
/// // „[bild.png]“ als Chip: Symbol statt „[“, Name fett, „]“ unsichtbar.
/// Mark::new(range, fill).bold().icon(Icon::Image).hide_end()
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// Byte-Bereich im Wert.
    pub range: std::ops::Range<usize>,
    pub fill: Color,
    /// Text des Bereichs halbfett.
    pub bold: bool,
    /// Symbol an Stelle des ersten Zeichens (etwa `[` oder `@`): das Zeichen wird nicht
    /// gezeichnet, an seinem Platz steht das Symbol in Schriftgröße.
    pub icon: Option<crate::icons::Icon>,
    /// Das letzte Zeichen nicht zeichnen (etwa `]`); es behält seinen Platz.
    pub hide_end: bool,
}

impl Mark {
    pub fn new(range: std::ops::Range<usize>, fill: Color) -> Self {
        Mark { range, fill, bold: false, icon: None, hide_end: false }
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn icon(mut self, icon: crate::icons::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn hide_end(mut self) -> Self {
        self.hide_end = true;
        self
    }
}

impl From<(std::ops::Range<usize>, Color)> for Mark {
    fn from((range, fill): (std::ops::Range<usize>, Color)) -> Self {
        Mark::new(range, fill)
    }
}

/// Platz für das Symbol einer [`Mark`] hinter ihrem ersten Zeichen, in em.
pub(crate) const MARK_ICON_EM: f32 = 1.15;
/// Größe des Symbols einer [`Mark`] relativ zur Schrift.
pub(crate) const MARK_ICON_SCALE: f32 = 0.92;

/// Verbindet `.on_change(..)` am fertigen Auswahl-Widget mit den Handlern darin. So bauen
/// `switch`, `select`, `tabs` & Co. ihr `on_change` – und eigene Widgets genauso:
///
/// ```ignore
/// pub fn size_picker(value: Signal<usize>) -> Element {
///     let changed = ChangeSlot::new();
///     let buttons = ["S", "M", "L"].into_iter().enumerate().map(|(i, label)| {
///         let changed = changed.clone();
///         button_outline(label).on_click(move |_| {
///             if value.get() != i {
///                 value.set(i);
///                 changed.emit(label); // nach dem Setzen des Signals
///             }
///         })
///     });
///     row().gap(4.0).children(buttons).change_slot(&changed)
/// }
/// ```
#[derive(Clone, Default)]
pub struct ChangeSlot(Rc<RefCell<Option<SubmitFn>>>);

impl ChangeSlot {
    pub fn new() -> Self {
        Self::default()
    }

    /// Eine Änderung durch den Nutzer an `.on_change(..)` melden, mit dem neuen Wert als Text
    /// (Beschriftung der gewählten Option, `"true"`/`"false"`, die Zahl).
    pub fn emit(&self, value: &str) {
        let f = self.0.borrow().clone();
        if let Some(f) = f {
            f(value);
        }
    }

    fn set(&self, f: SubmitFn) {
        *self.0.borrow_mut() = Some(f);
    }
}
pub type RowFn = Rc<dyn Fn(usize) -> Element>;
pub type PaintFn = Rc<dyn Fn(&mut CanvasCx)>;

pub(crate) type ActionList = Rc<Vec<(Rc<str>, crate::actions::ActionFn)>>;

#[derive(Clone, Default)]
pub struct Handlers {
    pub(crate) click: Option<ClickFn>,
    pub(crate) press: Option<ClickFn>,
    pub(crate) drag: Option<ClickFn>,
    pub(crate) hover: Option<HoverFn>,
    pub(crate) pointer_move: Option<ClickFn>,
    pub(crate) key: Option<KeyFn>,
    pub(crate) adjust: Option<Rc<dyn Fn(i32)>>,
    /// Rechtsklick / Kontextmenü.
    pub(crate) context: Option<ClickFn>,
    /// Benannte Actions für Keymap-Bindungen (`.on_action(..)`).
    pub(crate) actions: Option<ActionList>,
    /// Tasten zuerst, solange das Element fokussiert ist (`on_raw_key`, eigene Editoren/Terminals).
    pub(crate) raw_key: Option<KeyFn>,
    /// Fokus kommt oder geht (`on_focus`).
    pub(crate) focus: Option<HoverFn>,
    /// Mausrad/Trackpad über dem Element (`on_wheel`).
    pub(crate) wheel: Option<ClickFn>,
}

impl Handlers {
    pub(crate) fn any(&self) -> bool {
        self.click.is_some()
            || self.press.is_some()
            || self.drag.is_some()
            || self.hover.is_some()
            || self.pointer_move.is_some()
            || self.key.is_some()
            || self.adjust.is_some()
            || self.context.is_some()
            || self.actions.is_some()
            || self.raw_key.is_some()
            || self.focus.is_some()
            || self.wheel.is_some()
    }
}

#[derive(Default)]
pub(crate) struct ElementExtra {
    pub hover: Option<Refine>,
    pub active: Option<Refine>,
    pub focus: Option<Refine>,
    pub group_hover: Option<Refine>,
    pub disabled_style: Option<Refine>,
    pub handlers: Handlers,
    pub tooltip: Option<Rc<str>>,
    pub test_id: Option<Rc<str>>,
    /// Semantik für Screenreader (`.role()`, `.aria_*()`).
    pub a11y: Option<Box<crate::a11y::A11ySpec>>,
    /// Programmgesteuertes Scrollen (`.scroll_handle(..)` an `scroll()`/`virtual_list`).
    pub scroll_handle: Option<crate::scroll_handle::ScrollHandle>,
    /// Suche im Text (`.find(..)` an `scroll()`).
    pub find: Option<crate::find::FindHandle>,
    /// `.stick_to_end()` an `scroll()`/`virtual_list`: am Ende bleiben, wenn Inhalt dazukommt.
    pub stick_end: bool,
    /// `.autofocus()`: Fokus, sobald das Element erscheint.
    pub autofocus: bool,
    /// Auswahl-Widget: hier landet `.on_change(..)` (siehe [`ChangeSlot`]).
    pub change: Option<ChangeSlot>,
    /// Name für Inspector/Devtools (`.name(..)`) – selten, deshalb in der Box.
    pub name: Option<&'static str>,
    /// Inhaltsgröße von Scroll-/Virtuell-Listen (`.content(..)` im Layout).
    pub content: Size,
    /// Key-Context für Keymap-Bindungen (`.key_context(..)`), vererbt sich an Kinder.
    pub key_context: Option<Rc<str>>,
    /// Offenes Eingabe-Protokoll (`.on_input(..)` / `.input_handler(..)`).
    pub input_handler: Option<crate::input_protocol::InputHandlerRef>,
    /// `.hover_group(..)`: gilt als gehovert, sobald ein Element derselben Gruppe es ist.
    pub hover_group: Option<u64>,
}

/// Selten gesetzte Teile eines Elements: der Rest von [`Visual`] (Verlauf, Schatten, Ring, Glas,
/// Skalierung, Versatz) und die Bewegung (Feder, Layout-Animation, Erscheinen, Effekt). Liegt
/// hinter einer Box, weil Builder-Ketten das Element bei jedem Aufruf verschieben; in der
/// Stressszene braucht sie nur jedes zwanzigste Element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rare {
    /// Verlauf als Fläche (`VisualCore::bg` ist dann `None`).
    pub gradient: Option<Background>,
    pub shadows: [Option<Shadow>; 2],
    pub ring_width: f32,
    pub ring_color: Color,
    pub scale: f32,
    pub offset: Point,
    /// Drehung in Grad (`.rotate(..)`, nur Icons).
    pub rotate: f32,
    pub glass: Option<Glass>,
    pub transition: Option<Spring>,
    pub layout_anim: bool,
    pub enter: Option<Enter>,
    /// Exit-Animation: zu welchen Werten ein verschwindendes Element ausblendet.
    pub exit: Option<Exit>,
    /// Verzögerung des Erscheinens (s, `.enter_delay(..)`).
    pub enter_delay: f32,
    pub effect: Option<Effect>,
}

impl Rare {
    pub const DEFAULT: Rare = Rare {
        gradient: None,
        shadows: [None, None],
        ring_width: 0.0,
        ring_color: Color::TRANSPARENT,
        scale: 1.0,
        offset: Point::ZERO,
        rotate: 0.0,
        glass: None,
        transition: None,
        layout_anim: false,
        enter: None,
        exit: None,
        enter_delay: 0.0,
        effect: None,
    };
}

/// Erscheinungs-Animation: Startwerte, von denen aus das Element einfedert.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enter {
    pub opacity: f32,
    pub scale: f32,
    pub offset: Point,
}

impl Default for Enter {
    fn default() -> Self {
        Self { opacity: 0.0, scale: 0.96, offset: Point::new(0.0, 6.0) }
    }
}

/// Exit-Animation für verschwindende Elemente: Feder und Zielwerte (wohin es ausblendet).
/// Gesetzt mit `.exit(spring)` oder `.exit_to(spring, Enter { .. })`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    pub spring: Spring,
    pub to: Enter,
}

impl Exit {
    pub const FADE: Exit = Exit { spring: Spring::SMOOTH, to: Enter { opacity: 0.0, scale: 1.0, offset: Point::ZERO } };
}

impl Enter {
    /// Nur einblenden.
    pub const FADE: Enter = Enter { opacity: 0.0, scale: 1.0, offset: Point::ZERO };
    /// Einblenden + leicht wachsen (Menüs, Popover).
    pub const POP: Enter = Enter { opacity: 0.0, scale: 0.95, offset: Point::ZERO };
    /// Ruhig aufsteigen: einblenden und 4 pt nach oben (T3 Code `step-in`). Für Inhalt, der
    /// gerade geladen wurde, und für Seiten beim Öffnen – mit [`Spring::REVEAL`].
    pub const RISE: Enter = Enter { opacity: 0.0, scale: 1.0, offset: Point { x: 0.0, y: 4.0 } };
    /// Von unten hereingleiten.
    pub fn slide(dx: f32, dy: f32) -> Enter {
        Enter { opacity: 0.0, scale: 1.0, offset: Point::new(dx, dy) }
    }
}

pub(crate) struct TextSpec {
    pub text: String,
    /// Aufgelöster Stil (eigene + geerbte Text-Eigenschaften).
    pub style: TextStyle,
    pub color: Option<Color>,
    pub wrap: bool,
    pub truncate: bool,
}

pub(crate) struct InputSpec {
    pub value: Signal<String>,
    pub placeholder: String,
    pub style: TextStyle,
    pub on_submit: Option<SubmitFn>,
    pub on_change: Option<SubmitFn>,
    /// Fokus verlassen (`on_blur`), mit dem aktuellen Text.
    pub on_blur: Option<SubmitFn>,
    /// Vor dem Einfügen (⌘V bzw. Strg+V); `true` = übernommen.
    pub on_paste: Option<PasteFn>,
    pub secure: bool,
    /// Mehrzeilig (`textarea`): Enter fügt einen Umbruch ein, Text bricht um.
    pub multiline: bool,
    /// Mindesthöhe in Zeilen (mehrzeilig); darüber wächst das Feld mit dem Text.
    pub rows: u16,
    /// Mehrzeilig wie ein Chat-Eingabefeld: Enter sendet ab, ⇧Enter fügt einen Umbruch ein.
    pub submit_on_enter: bool,
    /// ↑/↓/Bild↑/Bild↓ gehen an die `on_key`-Handler statt an den Cursor (`pass_arrow_keys`).
    pub pass_arrows: bool,
    /// Hervorgehobene Bereiche im Wert (`Element::marks`).
    pub marks: Vec<Mark>,
    pub on_mark_click: Option<MarkFn>,
}

impl InputSpec {
    /// Wie `value` gesetzt wird: fette, ausgeblendete und verbreiterte Teile aus den [`Mark`]s.
    /// Leer bei Passwortfeldern (die Maske zeigt keine Markierungen).
    pub(crate) fn spans(&self, value: &str) -> Vec<TextSpan> {
        if self.secure {
            return Vec::new();
        }
        let mut out = Vec::new();
        for m in &self.marks {
            self.mark_spans(m, value, &mut out);
        }
        out
    }

    /// Die Bereiche einer [`Mark`] (siehe [`spans`](Self::spans)).
    pub(crate) fn mark_spans(&self, m: &Mark, value: &str, out: &mut Vec<TextSpan>) {
        let (a, b) = (m.range.start, m.range.end);
        if a >= b || b > value.len() || !value.is_char_boundary(a) || !value.is_char_boundary(b) {
            return;
        }
        if m.bold {
            let weight = if self.style.weight >= 600 { 700 } else { 600 };
            out.push(TextSpan { range: a..b, weight: Some(weight), ..TextSpan::default() });
        }
        if m.icon.is_some() {
            let first = value[a..b].chars().next().map_or(0, char::len_utf8);
            out.push(TextSpan { range: a..a + first, spacing: MARK_ICON_EM, hidden: true, ..TextSpan::default() });
        }
        if m.hide_end {
            let last = value[a..b].chars().next_back().map_or(0, char::len_utf8);
            out.push(TextSpan { range: b - last..b, hidden: true, ..TextSpan::default() });
        }
    }
}

pub(crate) enum Kind {
    Container,
    Text(TextSpec),
    /// Scrollbereich; `x`: waagerecht statt senkrecht.
    Scroll {
        x: bool,
    },
    VirtualList {
        count: usize,
        row_height: f32,
        /// Zeilen unterschiedlich hoch (`virtual_list_measured`): Höhe wird gemessen,
        /// `row_height` ist die Schätzung für noch nicht gemessene Zeilen.
        measured: bool,
        builder: RowFn,
    },
    /// Boxen: Eingabefelder und Bilder sind selten und größer als Text – so bestimmt `TextSpec`
    /// die Größe von `Kind` (und damit jedes Elements).
    TextInput(Box<InputSpec>),
    Canvas(PaintFn),
    /// Inhalt schwebt über allem (Menü, Popover, Dialog) – Kind 0 ist der Inhalt.
    Portal(Box<PortalSpec>),
    Icon(crate::icons::IconSpec),
    Image(Box<crate::image::ImageSpec>),
    Memo(Rc<RefCell<crate::component::MemoCell>>),
}

pub struct Element {
    pub(crate) kind: Kind,
    pub(crate) layout: LayoutStyle,
    /// Häufige Teile des Aussehens; das vollständige [`Visual`] liefert [`Element::full_visual`].
    pub(crate) visual: VisualCore,
    pub(crate) text_props: TextProps,
    pub(crate) extra: Option<Box<ElementExtra>>,
    /// Selten Gesetztes (Verlauf, Schatten, Ring, Glas, Transform, Federn, Effekt); fehlt die Box,
    /// gelten die Standardwerte – gelesen wird über [`Element::rare`].
    pub(crate) rare: Option<Box<Rare>>,
    pub(crate) cursor: Option<Cursor>,
    pub(crate) clip: bool,
    pub(crate) opaque: bool,
    pub(crate) drag_window: bool,
    pub(crate) group: bool,
    pub(crate) disabled: bool,
    pub(crate) focusable: bool,
    pub(crate) key: Option<u64>,
    pub(crate) children: Vec<Element>,
    // --- Ergebnis von Resolve/Layout ---
    pub(crate) id: u64,
    pub(crate) rect: Rect,
    pub(crate) text_layout: Option<Arc<TextLayout>>,
    /// Messungen des letzten Layouts; als Box, weil Builder-Ketten das Element bei jedem Aufruf
    /// verschieben – entsteht beim ersten Messen und wandert bei `reuse_layout` herüber.
    pub(crate) measure_cache: Option<Box<MeasureCache>>,
    pub(crate) has_portal: bool,
    /// Teilbaum unverändert aus dem letzten Layout übernommen (`layout::reuse_layout`): Rechtecke,
    /// Ids und Text-Layouts stimmen, solange Id und Rechteck gleich bleiben.
    pub(crate) reused: bool,
    /// Elemente im Teilbaum, die das letzte Layout gezählt hat (für die Statistik beim Überspringen).
    pub(crate) subtree: u32,
    /// Kinder liegen geordnet entlang einer Achse (`layout::SORTED_Y`/`SORTED_X`, 0 = nein): Paint
    /// sucht die sichtbaren per Binärsuche, statt jedes einzeln zu verwerfen.
    pub(crate) sorted: u8,
}

/// Kleiner Cache: (verfügbarer Platz → gemessene Größe), 4 Einträge, ringförmig.
#[derive(Clone, Copy, Default)]
pub(crate) struct MeasureCache {
    entries: [(Size, Size); 4],
    len: u8,
    next: u8,
}

impl MeasureCache {
    #[inline]
    pub fn get(&self, avail: Size) -> Option<Size> {
        self.entries[..self.len as usize].iter().find(|(a, _)| *a == avail).map(|(_, r)| *r)
    }
    #[inline]
    pub fn put(&mut self, avail: Size, result: Size) {
        self.entries[self.next as usize] = (avail, result);
        self.next = (self.next + 1) % 4;
        self.len = (self.len + 1).min(4);
    }
    #[inline]
    pub fn clear(&mut self) {
        self.len = 0;
        self.next = 0;
    }
}

impl Element {
    pub(crate) fn new(kind: Kind) -> Self {
        Self {
            kind,
            layout: LayoutStyle::default(),
            visual: VisualCore::DEFAULT,
            text_props: TextProps::default(),
            extra: None,
            rare: None,
            cursor: None,
            clip: false,
            opaque: false,
            drag_window: false,
            group: false,
            disabled: false,
            focusable: false,
            key: None,
            children: Vec::new(),
            id: 0,
            rect: Rect::ZERO,
            text_layout: None,
            measure_cache: None,
            has_portal: false,
            reused: false,
            subtree: 0,
            sorted: 0,
        }
    }

    #[inline]
    pub(crate) fn extra_mut(&mut self) -> &mut ElementExtra {
        self.extra.get_or_insert_with(|| Box::new(ElementExtra::default()))
    }

    /// Selten Gesetztes – ohne eigene Box die Standardwerte.
    #[inline]
    pub(crate) fn rare(&self) -> &Rare {
        self.rare.as_deref().unwrap_or(&Rare::DEFAULT)
    }

    #[inline]
    pub(crate) fn rare_mut(&mut self) -> &mut Rare {
        self.rare.get_or_insert_with(|| Box::new(Rare::DEFAULT))
    }

    /// Das vollständige Aussehen (häufige Teile + `rare`) – so sehen es Varianten (`hover` …),
    /// Federn, Paint und die Devtools.
    pub(crate) fn full_visual(&self) -> Visual {
        let c = &self.visual;
        let r = self.rare();
        Visual {
            bg: match r.gradient {
                Some(g) => Some(g),
                None => c.bg.map(Background::Solid),
            },
            border_width: c.border_width,
            border_color: c.border_color,
            border_sides: c.border_sides,
            radius: c.radius,
            smoothing: c.smoothing,
            shadows: r.shadows,
            ring_width: r.ring_width,
            ring_color: r.ring_color,
            opacity: c.opacity,
            scale: r.scale,
            offset: r.offset,
            rotate: r.rotate,
            text_color: c.text_color,
            glass: r.glass,
        }
    }

    /// Gegenstück zu [`Element::full_visual`]: verteilt ein ganzes `Visual` auf `visual` und
    /// `rare` (die Box entsteht nur, wenn selten Gesetztes vom Standard abweicht).
    pub(crate) fn set_full_visual(&mut self, v: Visual) {
        let (bg, gradient) = match v.bg {
            Some(Background::Solid(c)) => (Some(c), None),
            other => (None, other),
        };
        self.visual = VisualCore {
            bg,
            border_width: v.border_width,
            border_color: v.border_color,
            border_sides: v.border_sides,
            radius: v.radius,
            smoothing: v.smoothing,
            opacity: v.opacity,
            text_color: v.text_color,
        };
        let d = &Rare::DEFAULT;
        let rare_default = gradient.is_none()
            && v.shadows == d.shadows
            && v.ring_width == d.ring_width
            && v.ring_color == d.ring_color
            && v.scale == d.scale
            && v.offset == d.offset
            && v.rotate == d.rotate
            && v.glass.is_none();
        if self.rare.is_some() || !rare_default {
            let r = self.rare_mut();
            r.gradient = gradient;
            r.shadows = v.shadows;
            r.ring_width = v.ring_width;
            r.ring_color = v.ring_color;
            r.scale = v.scale;
            r.offset = v.offset;
            r.rotate = v.rotate;
            r.glass = v.glass;
        }
    }

    pub(crate) fn is_portal(&self) -> bool {
        matches!(self.kind, Kind::Portal(_))
    }

    /// Nimmt nicht am normalen Fluss teil (absolut, Portal, versteckt).
    pub(crate) fn out_of_flow(&self) -> bool {
        self.layout.rare().absolute.is_some() || self.layout.hidden || self.is_portal()
    }
}

// ------------------------------------------------------------------ Konstruktoren

/// Spalte (vertikaler Stack).
pub fn col() -> Element {
    Element::new(Kind::Container)
}

/// Zeile (horizontaler Stack, Kinder vertikal zentriert).
pub fn row() -> Element {
    let mut e = Element::new(Kind::Container);
    e.layout.direction = Direction::Row;
    e
}

/// Z-Stack: Kinder liegen übereinander.
pub fn stack() -> Element {
    let mut e = Element::new(Kind::Container);
    e.layout.direction = Direction::Stack;
    e
}

/// Raster mit `cols` gleich breiten Spalten (wie `grid grid-cols-N`).
pub fn grid(cols: u16) -> Element {
    let mut e = Element::new(Kind::Container);
    e.layout.direction = Direction::Grid;
    e.layout.rare_mut().grid_cols = cols.max(1);
    e
}

/// Leerer Container (Spalte) – Alias für `col()`.
pub fn div() -> Element {
    col()
}

/// Ausgeblendeter Platzhalter für ein bedingtes Kind ([`Element::child_if`], [`Element::child_opt`]):
/// hält den Index für die Pfad-IDs der Geschwister frei, wird aber weder gemessen noch gezeichnet.
fn placeholder() -> Element {
    div().hidden(true)
}

/// Dehnbarer Abstandhalter.
pub fn spacer() -> Element {
    col().grow(1.0)
}

/// Konvertiert Text-Literale, Strings, Referenzen oder direkte `Signal<T>`-Werte in anzuzeigenden Text.
pub trait IntoText {
    fn into_text(self) -> String;
}

impl IntoText for String {
    fn into_text(self) -> String {
        self
    }
}

impl IntoText for &str {
    fn into_text(self) -> String {
        self.to_string()
    }
}

impl IntoText for &String {
    fn into_text(self) -> String {
        self.clone()
    }
}

impl IntoText for std::borrow::Cow<'_, str> {
    fn into_text(self) -> String {
        self.into_owned()
    }
}

impl IntoText for Box<str> {
    fn into_text(self) -> String {
        self.into_string()
    }
}

impl<T: std::fmt::Display + 'static> IntoText for Signal<T> {
    fn into_text(self) -> String {
        self.to_string()
    }
}

/// Text. Farbe und Schrift werden von Eltern geerbt (wie CSS). Akzeptiert Literale, `String` und `Signal<T>`.
#[track_caller]
pub fn text(s: impl IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "text", 0).unwrap_or_else(|| s.into_text());
    Element::new(Kind::Text(TextSpec {
        text: s,
        style: TextStyle::default(),
        color: None,
        wrap: true,
        truncate: false,
    }))
}

enum ChangeTarget<'a> {
    Field(&'a mut InputSpec),
    Slot(&'a ChangeSlot),
}

/// Handler dürfen etwas zurückgeben, der Wert wird verworfen – ein `Result` meldet der
/// Debug-Build aber einmal je Aufrufstelle, damit kein Fehler still verschwindet. Für eigene
/// Builder-Methoden mit `#[track_caller]`, die Handler entgegennehmen.
#[doc(hidden)]
#[track_caller]
pub fn check_handler_return<R>() {
    if cfg!(debug_assertions) && std::any::type_name::<R>().starts_with("core::result::Result<") {
        warn_at(
            Location::caller(),
            "result",
            "handler returns a `Result` that is discarded".to_string(),
            "Handle the error in the handler (`if let Err(e) = … { report_error(e.to_string()) }`) or discard it \
             on purpose with `.ok();`.",
        );
    }
}

/// Debug-Warnung einmal je Aufrufstelle und Art.
#[cold]
fn warn_at(at: &'static Location<'static>, kind: &'static str, msg: String, hint: &str) {
    thread_local! {
        static WARNED: RefCell<Vec<(&'static Location<'static>, &'static str)>> = const { RefCell::new(Vec::new()) };
    }
    if !cfg!(debug_assertions) {
        return;
    }
    let first = WARNED.with(|w| {
        let mut w = w.borrow_mut();
        let first = !w.contains(&(at, kind));
        if first {
            w.push((at, kind));
        }
        first
    });
    if !first {
        return;
    }
    crate::devtools::log::log_with(
        crate::devtools::Level::Warn,
        "element",
        &format!("{msg} ({at})"),
        vec![
            ("hint".to_string(), crate::devtools::Json::from(hint)),
            ("location".to_string(), crate::devtools::Json::from(at.to_string())),
        ],
    );
}

/// `.on_submit(..)` & Co. auf einem Element ohne Textfeld: im Debug-Build einmal je Aufrufstelle
/// warnen, statt still nichts zu tun.
#[cold]
fn warn_no_field(method: &'static str, at: &'static Location<'static>) {
    warn_at(
        at,
        method,
        format!(".{method}(..) has no effect here: the element is not a text field and contains none"),
        if method == "on_change" {
            "Works on text fields, selection widgets (`switch`, `checkbox`, `select`, `tabs`, `segmented`, `slider`, \
             `radio_group`, `toggle_group`, `combobox`) and elements that contain one of them."
        } else {
            "Works on `input`, `text_input`, `textarea`, `raw_input` and on elements that contain one \
             (`search_input`, `form.field` …)."
        },
    );
}

/// Scrollbarer Bereich (senkrecht) mit Trackpad-Momentum & Gummiband. Kinder stehen
/// untereinander wie in `col()`; waagerecht scrollt [`scroll_x`].
pub fn scroll() -> Element {
    let mut e = Element::new(Kind::Scroll { x: false });
    e.clip = true;
    e
}

/// Waagerecht scrollbarer Bereich: Kinder stehen nebeneinander wie in `row()` und dürfen
/// zusammen breiter sein als der Bereich (Karten-Leisten, breite Tabellen). Trackpad und
/// Shift+Mausrad scrollen waagerecht; das bloße Mausrad nur, wenn außen nichts senkrecht scrollt.
pub fn scroll_x() -> Element {
    let mut e = Element::new(Kind::Scroll { x: true });
    e.layout.direction = Direction::Row;
    e.clip = true;
    e
}

/// Virtualisierte Liste: baut nur sichtbare Zeilen – 1.000.000 Einträge kein Problem.
pub fn virtual_list(count: usize, row_height: f32, builder: impl Fn(usize) -> Element + 'static) -> Element {
    let mut e = Element::new(Kind::VirtualList { count, row_height, measured: false, builder: Rc::new(builder) });
    e.clip = true;
    e
}

/// Virtualisierte Liste mit **variablen Zeilenhöhen**: baut nur sichtbare Zeilen, misst jede
/// gebaute Zeile und merkt sich ihre Höhe; noch nicht gemessene bekommen `estimate` als
/// Schätzung. Beim Scrollen bleibt die obere sichtbare Zeile als Anker an ihrer Stelle, wenn
/// sich Höhen darüber ändern (z. B. umbrochener Text).
///
/// Die Zeilen dürfen beliebige Höhen haben (z. B. `col()` mit umbrochenem Text); Breite ist die
/// des Listenbereichs. Für sehr große Listen mit fester Höhe bleibt [`virtual_list`] der
/// schnellere Pfad (O(1) statt O(log n) je Zeile).
pub fn virtual_list_measured(count: usize, estimate: f32, builder: impl Fn(usize) -> Element + 'static) -> Element {
    let mut e = Element::new(Kind::VirtualList {
        count,
        row_height: estimate.max(1.0),
        measured: true,
        builder: Rc::new(builder),
    });
    e.clip = true;
    e
}

/// Eigene Zeichenfläche.
pub fn canvas(paint: impl Fn(&mut CanvasCx) + 'static) -> Element {
    Element::new(Kind::Canvas(Rc::new(paint)))
}

/// Ungestyltes Textfeld (ohne Rahmen, Höhe, Fokusring) – Grundlage für eigene Eingabe-Widgets.
/// Für normale Formulare `input`/`textarea` aus den Widgets nehmen.
pub fn raw_input(value: Signal<String>, placeholder: String) -> Element {
    let mut e = Element::new(Kind::TextInput(Box::new(InputSpec {
        value,
        placeholder,
        style: TextStyle::default(),
        on_submit: None,
        on_change: None,
        on_blur: None,
        on_paste: None,
        secure: false,
        multiline: false,
        rows: 1,
        submit_on_enter: false,
        pass_arrows: false,
        marks: Vec::new(),
        on_mark_click: None,
    })));
    e.cursor = Some(Cursor::Text);
    e.focusable = true;
    e
}

impl From<&str> for Element {
    fn from(s: &str) -> Self {
        text(s)
    }
}

impl From<String> for Element {
    fn from(s: String) -> Self {
        text(s)
    }
}

impl From<&String> for Element {
    fn from(s: &String) -> Self {
        text(s.clone())
    }
}

impl<T: std::fmt::Display + 'static> From<Signal<T>> for Element {
    fn from(s: Signal<T>) -> Self {
        text(s.to_string())
    }
}

// ------------------------------------------------------------------ Builder

impl Element {
    // --- Kinder ---
    pub fn child(mut self, c: impl Into<Element>) -> Self {
        self.children.push(c.into());
        self
    }

    pub fn children<I, E>(mut self, iter: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<Element>,
    {
        self.children.extend(iter.into_iter().map(Into::into));
        self
    }

    /// Kurzer Alias für [`Element::children`].
    pub fn kids<I, E>(self, iter: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<Element>,
    {
        self.children(iter)
    }

    /// Kind nur, wenn `cond` wahr ist. Ein ausgeblendeter Platzhalter hält den Platz in der
    /// Kindliste frei – die Pfad-IDs der Geschwister (und damit Scrollstand, Fokus und Eingaben)
    /// bleiben beim Ein- und Ausblenden unverändert (wie ein `false` in einer React-Kindliste).
    pub fn child_if(self, cond: bool, f: impl FnOnce() -> Element) -> Self {
        if cond { self.child(f()) } else { self.child(placeholder()) }
    }

    /// Optionales Kind; hält wie [`Element::child_if`] den Platz für die Geschwister frei.
    pub fn child_opt(self, c: Option<impl Into<Element>>) -> Self {
        match c {
            Some(c) => self.child(c),
            None => self.child(placeholder()),
        }
    }

    /// Bedingt weiterbauen: `.when(aktiv, |e| e.bg(t.accent))`.
    pub fn when(self, cond: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if cond { f(self) } else { self }
    }

    /// Beliebig weiterbauen (für eigene Helfer-Funktionen).
    pub fn map(self, f: impl FnOnce(Self) -> Self) -> Self {
        f(self)
    }

    /// Stabiler Schlüssel für die Identität des *Elements*: Federn, Erscheinen, Layout-Animation,
    /// Fokus, Textcursor und Scroll-Position folgen ihm beim Umordnen. Hook-Zustand (`use_state`,
    /// `use_memo`, `use_resource`, `memo`) folgt ihm nicht – die Hooks laufen, bevor `.key` gesetzt
    /// wird. Dafür die Zeile in `with_key(id, || …)` bauen; für zustandsbehaftete Listen beides.
    pub fn key(mut self, k: impl Hash) -> Self {
        self.key = Some(hash_of(&k));
        self
    }

    /// Name für Inspector, `--dump-tree` und Design-Lint (z. B. „Button“).
    pub fn name(mut self, n: &'static str) -> Self {
        self.extra_mut().name = Some(n);
        self
    }

    /// Stabile Test-/Agent-ID für Headless-Automation (`--dump-tree`, `click-id`, `assert-id`).
    pub fn test_id(mut self, id: impl Into<String>) -> Self {
        let s: String = id.into();
        self.extra_mut().test_id = Some(Rc::from(s.as_str()));
        self
    }

    // --- Tailwind ---
    /// Tailwind-Klassen (Teilmenge von Tailwind v4 mit shadcn-Tokens), z. B.
    /// `"flex items-center gap-2 rounded-md border bg-card px-3 py-2 text-sm hover:bg-accent"`.
    /// Nimmt jeden String – Literal, `String`, `&str` (`.tw(format!("gap-{n}"))`); übersetzt wird
    /// jeder Klassen-String einmal, danach kommt er aus dem Cache. Unbekannte Klassen meldet der
    /// Debug-Build einmal im Log (`velt tw: …`), mit Aufrufstelle und Vorschlag.
    #[track_caller]
    pub fn tw(self, classes: impl AsRef<str>) -> Self {
        let at = Location::caller();
        match hot::str_at(at, "tw", 0) {
            Some(patched) => crate::tw::apply(self, &patched, at),
            None => crate::tw::apply(self, classes.as_ref(), at),
        }
    }

    /// Früher für zur Laufzeit gebaute Klassen – `tw` nimmt inzwischen jeden String.
    #[deprecated(since = "0.2.0", note = "`.tw(..)` takes any string (also `String` and `&str`)")]
    #[track_caller]
    pub fn tw_dyn(self, classes: &str) -> Self {
        crate::tw::apply(self, classes, Location::caller())
    }

    // --- Richtung ---
    pub fn direction(mut self, d: Direction) -> Self {
        self.layout.direction = d;
        self
    }
    pub fn grid_cols(mut self, n: u16) -> Self {
        self.layout.direction = Direction::Grid;
        self.layout.rare_mut().grid_cols = n.max(1);
        self
    }
    /// Breite im Grid in Spalten.
    pub fn col_span(mut self, n: u16) -> Self {
        self.layout.rare_mut().col_span = n.max(1);
        self
    }
    /// Kinder umbrechen, wenn die Zeile voll ist.
    pub fn wrap(mut self) -> Self {
        self.layout.wrap = true;
        self
    }

    // --- Größe ---
    #[track_caller]
    pub fn w(mut self, v: f32) -> Self {
        self.layout.width = Length::Px(hot::f32_at(Location::caller(), "w", 0, v));
        self
    }
    #[track_caller]
    pub fn h(mut self, v: f32) -> Self {
        self.layout.height = Length::Px(hot::f32_at(Location::caller(), "h", 0, v));
        self
    }
    #[track_caller]
    pub fn size(mut self, w: f32, h: f32) -> Self {
        let loc = Location::caller();
        self.layout.width = Length::Px(hot::f32_at(loc, "size", 0, w));
        self.layout.height = Length::Px(hot::f32_at(loc, "size", 1, h));
        self
    }
    /// Quadratisch (`size-N`).
    #[track_caller]
    pub fn square(mut self, v: f32) -> Self {
        let v = hot::f32_at(Location::caller(), "square", 0, v);
        self.layout.width = Length::Px(v);
        self.layout.height = Length::Px(v);
        self
    }
    pub fn w_full(mut self) -> Self {
        self.layout.width = Length::Fill;
        self
    }
    pub fn h_full(mut self) -> Self {
        self.layout.height = Length::Fill;
        self
    }
    pub fn full(self) -> Self {
        self.w_full().h_full()
    }
    pub fn w_pct(mut self, p: f32) -> Self {
        self.layout.width = Length::Percent(p);
        self
    }
    pub fn h_pct(mut self, p: f32) -> Self {
        self.layout.height = Length::Percent(p);
        self
    }
    pub fn width(mut self, l: Length) -> Self {
        self.layout.width = l;
        self
    }
    pub fn height(mut self, l: Length) -> Self {
        self.layout.height = l;
        self
    }
    #[track_caller]
    pub fn min_w(mut self, v: f32) -> Self {
        self.layout.rare_mut().min_w = hot::f32_at(Location::caller(), "min_w", 0, v);
        self
    }
    #[track_caller]
    pub fn max_w(mut self, v: f32) -> Self {
        self.layout.rare_mut().max_w = hot::f32_at(Location::caller(), "max_w", 0, v);
        self
    }
    #[track_caller]
    pub fn min_h(mut self, v: f32) -> Self {
        self.layout.rare_mut().min_h = hot::f32_at(Location::caller(), "min_h", 0, v);
        self
    }
    #[track_caller]
    pub fn max_h(mut self, v: f32) -> Self {
        self.layout.rare_mut().max_h = hot::f32_at(Location::caller(), "max_h", 0, v);
        self
    }
    /// Seitenverhältnis Breite/Höhe (1.0 = quadratisch).
    pub fn aspect(mut self, ratio: f32) -> Self {
        self.layout.rare_mut().aspect = Some(ratio);
        self
    }
    /// Anteil am freien Platz entlang der Eltern-Hauptachse.
    pub fn grow(mut self, g: f32) -> Self {
        self.layout.grow = g;
        self
    }
    pub fn flex_1(self) -> Self {
        self.grow(1.0)
    }
    /// Element ausblenden (`display: none`).
    pub fn hidden(mut self, hide: bool) -> Self {
        self.layout.hidden = hide;
        self
    }
    /// Nur `fraction` (0…1) der natürlichen Höhe belegen; die Kinder liegen in voller Höhe oben
    /// (mit `.clip()` abgeschnitten). Für [`crate::widgets::collapse`].
    pub(crate) fn reveal(mut self, fraction: f32) -> Self {
        self.layout.rare_mut().reveal = Some(fraction.clamp(0.0, 1.0));
        self
    }

    // --- Innenabstände ---
    #[track_caller]
    pub fn p(mut self, v: f32) -> Self {
        self.layout.padding = Edges::all(hot::f32_at(Location::caller(), "p", 0, v));
        self
    }
    #[track_caller]
    pub fn px(mut self, v: f32) -> Self {
        let v = hot::f32_at(Location::caller(), "px", 0, v);
        self.layout.padding.left = v;
        self.layout.padding.right = v;
        self
    }
    #[track_caller]
    pub fn py(mut self, v: f32) -> Self {
        let v = hot::f32_at(Location::caller(), "py", 0, v);
        self.layout.padding.top = v;
        self.layout.padding.bottom = v;
        self
    }
    #[track_caller]
    pub fn pt(mut self, v: f32) -> Self {
        self.layout.padding.top = hot::f32_at(Location::caller(), "pt", 0, v);
        self
    }
    #[track_caller]
    pub fn pb(mut self, v: f32) -> Self {
        self.layout.padding.bottom = hot::f32_at(Location::caller(), "pb", 0, v);
        self
    }
    #[track_caller]
    pub fn pl(mut self, v: f32) -> Self {
        self.layout.padding.left = hot::f32_at(Location::caller(), "pl", 0, v);
        self
    }
    #[track_caller]
    pub fn pr(mut self, v: f32) -> Self {
        self.layout.padding.right = hot::f32_at(Location::caller(), "pr", 0, v);
        self
    }
    pub fn padding(mut self, e: Edges) -> Self {
        self.layout.padding = e;
        self
    }
    /// Addiert die aktuellen OS-Safe-Area-Ränder (Titelleiste/Ampeln, Notch) zum Innenabstand.
    pub fn safe_area(mut self) -> Self {
        let sa = crate::ui::window_metrics().safe_area;
        self.layout.padding.top += sa.top;
        self.layout.padding.right += sa.right;
        self.layout.padding.bottom += sa.bottom;
        self.layout.padding.left += sa.left;
        self
    }
    /// Addiert nur den oberen Safe-Area-Rand (z. B. für Titelleiste/Notch).
    pub fn safe_area_top(mut self) -> Self {
        self.layout.padding.top += crate::ui::window_metrics().safe_area.top;
        self
    }
    /// Konzentrische Squircle-Ecken passend zum echten Fenster-Eckenradius (`outer - inset`).
    pub fn concentric_corners(self, inset: f32) -> Self {
        let r = crate::ui::window_metrics().concentric_radius(inset);
        self.squircle(r)
    }
    #[track_caller]
    pub fn gap(mut self, v: f32) -> Self {
        self.layout.gap = hot::f32_at(Location::caller(), "gap", 0, v);
        self
    }
    /// Abstand zwischen umbrochenen Zeilen / Grid-Zeilen.
    #[track_caller]
    pub fn row_gap(mut self, v: f32) -> Self {
        self.layout.rare_mut().row_gap = Some(hot::f32_at(Location::caller(), "row_gap", 0, v));
        self
    }

    // --- Außenabstände ---
    #[track_caller]
    pub fn m(mut self, v: f32) -> Self {
        self.layout.rare_mut().margin = Edges::all(hot::f32_at(Location::caller(), "m", 0, v));
        self
    }
    #[track_caller]
    pub fn mx(mut self, v: f32) -> Self {
        let v = hot::f32_at(Location::caller(), "mx", 0, v);
        let m = &mut self.layout.rare_mut().margin;
        m.left = v;
        m.right = v;
        self
    }
    #[track_caller]
    pub fn my(mut self, v: f32) -> Self {
        let v = hot::f32_at(Location::caller(), "my", 0, v);
        let m = &mut self.layout.rare_mut().margin;
        m.top = v;
        m.bottom = v;
        self
    }
    #[track_caller]
    pub fn mt(mut self, v: f32) -> Self {
        self.layout.rare_mut().margin.top = hot::f32_at(Location::caller(), "mt", 0, v);
        self
    }
    #[track_caller]
    pub fn mr(mut self, v: f32) -> Self {
        self.layout.rare_mut().margin.right = hot::f32_at(Location::caller(), "mr", 0, v);
        self
    }
    #[track_caller]
    pub fn mb(mut self, v: f32) -> Self {
        self.layout.rare_mut().margin.bottom = hot::f32_at(Location::caller(), "mb", 0, v);
        self
    }
    #[track_caller]
    pub fn ml(mut self, v: f32) -> Self {
        self.layout.rare_mut().margin.left = hot::f32_at(Location::caller(), "ml", 0, v);
        self
    }
    /// Schiebt das Element ans rechte Ende der Zeile (`ml-auto`).
    pub fn ml_auto(mut self) -> Self {
        self.layout.rare_mut().margin_auto |= sides::LEFT;
        self
    }
    pub fn mr_auto(mut self) -> Self {
        self.layout.rare_mut().margin_auto |= sides::RIGHT;
        self
    }
    pub fn mt_auto(mut self) -> Self {
        self.layout.rare_mut().margin_auto |= sides::TOP;
        self
    }
    pub fn mb_auto(mut self) -> Self {
        self.layout.rare_mut().margin_auto |= sides::BOTTOM;
        self
    }
    /// Horizontal zentrieren (`mx-auto`).
    pub fn mx_auto(mut self) -> Self {
        self.layout.rare_mut().margin_auto |= sides::LEFT | sides::RIGHT;
        self
    }

    // --- Ausrichtung ---
    pub fn align(mut self, a: Align) -> Self {
        self.layout.align = a;
        self
    }
    pub fn items_start(self) -> Self {
        self.align(Align::Start)
    }
    pub fn items_center(self) -> Self {
        self.align(Align::Center)
    }
    pub fn items_end(self) -> Self {
        self.align(Align::End)
    }
    pub fn items_stretch(self) -> Self {
        self.align(Align::Stretch)
    }
    pub fn justify(mut self, j: Justify) -> Self {
        self.layout.justify = j;
        self
    }
    pub fn justify_center(self) -> Self {
        self.justify(Justify::Center)
    }
    pub fn justify_end(self) -> Self {
        self.justify(Justify::End)
    }
    pub fn justify_between(self) -> Self {
        self.justify(Justify::SpaceBetween)
    }
    pub fn justify_around(self) -> Self {
        self.justify(Justify::SpaceAround)
    }
    pub fn justify_evenly(self) -> Self {
        self.justify(Justify::SpaceEvenly)
    }
    /// Kinder in beiden Achsen zentrieren.
    pub fn center(self) -> Self {
        self.items_center().justify_center()
    }
    pub fn self_align(mut self, a: Align) -> Self {
        self.layout.align_self = a;
        self
    }

    // --- Absolute Position ---
    fn inset_mut(&mut self) -> &mut Inset {
        self.layout.rare_mut().absolute.get_or_insert_with(Inset::default)
    }
    pub fn absolute(mut self) -> Self {
        self.inset_mut();
        self
    }
    pub fn top(mut self, v: f32) -> Self {
        self.inset_mut().top = Some(v);
        self
    }
    pub fn right(mut self, v: f32) -> Self {
        self.inset_mut().right = Some(v);
        self
    }
    pub fn bottom(mut self, v: f32) -> Self {
        self.inset_mut().bottom = Some(v);
        self
    }
    pub fn left(mut self, v: f32) -> Self {
        self.inset_mut().left = Some(v);
        self
    }
    /// Füllt das Eltern-Element komplett (absolut).
    pub fn inset(self, v: f32) -> Self {
        self.top(v).right(v).bottom(v).left(v)
    }

    // --- Aussehen ---
    pub fn bg(mut self, b: impl Into<Background>) -> Self {
        match b.into() {
            Background::Solid(c) => {
                self.visual.bg = Some(c);
                if let Some(r) = &mut self.rare {
                    r.gradient = None;
                }
            }
            g => {
                self.visual.bg = None;
                self.rare_mut().gradient = Some(g);
            }
        }
        self
    }
    /// Linearer Verlauf in OKLab (Winkel wie CSS: 90° = nach rechts, 180° = nach unten).
    pub fn gradient(self, angle: f32, from: Color, to: Color) -> Self {
        self.bg(Background::Linear { angle, from, to })
    }
    #[track_caller]
    pub fn radius(mut self, r: f32) -> Self {
        self.visual.radius = Corners::all(hot::f32_at(Location::caller(), "radius", 0, r));
        self
    }
    pub fn radii(mut self, c: Corners) -> Self {
        self.visual.radius = c;
        self
    }
    /// Apple-artige „continuous corners“.
    #[track_caller]
    pub fn squircle(mut self, r: f32) -> Self {
        self.visual.radius = Corners::all(hot::f32_at(Location::caller(), "squircle", 0, r));
        self.visual.smoothing = 1.0;
        self
    }
    /// Komplett runde Enden (Pille/Kreis).
    pub fn rounded_full(mut self) -> Self {
        self.visual.radius = Corners::all(9999.0);
        self.visual.smoothing = 0.0;
        self
    }
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.visual.border_width = width;
        self.visual.border_color = color;
        self.visual.border_sides = sides::ALL;
        self
    }
    /// Rahmen nur an bestimmten Seiten (`sides::BOTTOM | sides::TOP` …).
    pub fn border_sides(mut self, width: f32, color: Color, which: u8) -> Self {
        self.visual.border_width = width;
        self.visual.border_color = color;
        self.visual.border_sides = which;
        self
    }
    pub fn border_b(self, width: f32, color: Color) -> Self {
        self.border_sides(width, color, sides::BOTTOM)
    }
    pub fn border_t(self, width: f32, color: Color) -> Self {
        self.border_sides(width, color, sides::TOP)
    }
    pub fn border_l(self, width: f32, color: Color) -> Self {
        self.border_sides(width, color, sides::LEFT)
    }
    pub fn border_r(self, width: f32, color: Color) -> Self {
        self.border_sides(width, color, sides::RIGHT)
    }
    /// Vorhandenen Rahmen (Breite, Farbe) nur noch an diesen Seiten zeichnen – z. B. für
    /// aneinanderstoßende Buttons einer Gruppe: `.border_only(sides::ALL & !sides::LEFT)`.
    pub fn border_only(mut self, which: u8) -> Self {
        self.visual.border_sides = which;
        self
    }
    /// Echte 1-Pixel-Linie (auch auf Retina).
    pub fn hairline(self, color: Color) -> Self {
        self.border(HAIRLINE, color)
    }
    /// Ring außen um das Element (z. B. Fokus, Auswahl).
    pub fn ring(mut self, width: f32, color: Color) -> Self {
        let r = self.rare_mut();
        r.ring_width = width;
        r.ring_color = color;
        self
    }
    pub fn shadow(mut self, s: Shadow) -> Self {
        self.rare_mut().shadows = [Some(s), None];
        self
    }
    pub fn shadows(mut self, s: [Shadow; 2]) -> Self {
        self.rare_mut().shadows = [Some(s[0]), Some(s[1])];
        self
    }
    #[track_caller]
    pub fn opacity(mut self, o: f32) -> Self {
        self.visual.opacity = hot::f32_at(Location::caller(), "opacity", 0, o);
        self
    }
    pub fn scale(mut self, s: f32) -> Self {
        self.rare_mut().scale = s;
        self
    }
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.rare_mut().offset = Point::new(x, y);
        self
    }
    /// Dreht ein Icon um `deg` Grad im Uhrzeigersinn um seine Mitte – mit `.transition(..)`
    /// federnd, etwa der Aufklapp-Pfeil von 0° auf 90°. Wirkt nur auf `icon(..)` (eingebaute und
    /// SVG-Icons; SVG in 3°-Schritten gerastert und gecacht), nicht auf Container oder Text.
    ///
    /// ```ignore
    /// icon(CARET_RIGHT).icon_size(11.0).rotate(if open { 90.0 } else { 0.0 }).transition(Spring::new(0.24, 1.0))
    /// ```
    pub fn rotate(mut self, deg: f32) -> Self {
        self.rare_mut().rotate = deg;
        self
    }
    /// Textfarbe (Text-Elemente direkt, Container vererben sie).
    pub fn color(mut self, c: Color) -> Self {
        match &mut self.kind {
            Kind::Text(t) => t.color = Some(c),
            _ => self.visual.text_color = Some(c),
        }
        self
    }
    /// Milchglas: geblurter Hintergrund, eingefärbt mit `tint`.
    pub fn glass(mut self, tint: Color) -> Self {
        self.rare_mut().glass = Some(Glass { tint, saturation: 1.5 });
        self
    }
    pub fn clip(mut self) -> Self {
        self.clip = true;
        self
    }
    pub fn visual(mut self, f: impl FnOnce(Visual) -> Visual) -> Self {
        let v = f(self.full_visual());
        self.set_full_visual(v);
        self
    }
    /// Pulsierende Deckkraft (Lade-Platzhalter).
    pub fn pulse(mut self) -> Self {
        self.rare_mut().effect = Some(Effect::Pulse);
        self
    }
    /// Dreht sich (für Icons/Canvas, z. B. Lade-Symbol).
    pub fn spin(mut self) -> Self {
        self.rare_mut().effect = Some(Effect::Spin);
        self
    }
    /// Glanzband läuft über den Text – für „läuft gerade“ (laufendes Werkzeug, „Denkt …“).
    /// Grundfarbe ist die Textfarbe, die Spitze `theme().foreground`; Band 72 pt, 2,2 s je
    /// Durchlauf in 30 Schritten (siehe [`Shimmer`]). An einem Container läuft das Band über allen
    /// Text darin. Zeichnet nur, solange sichtbar, und steht bei `reduce_motion` still.
    ///
    /// ```ignore
    /// row().gap(4.0).shimmer()
    ///     .child(text("Liest").medium())
    ///     .child(text("src/main.rs").mono())
    ///     .color(theme().muted_foreground)
    /// ```
    pub fn shimmer(self) -> Self {
        self.shimmer_with(Shimmer::DEFAULT)
    }
    /// [`Element::shimmer`] mit eigenen Werten:
    /// `.shimmer_with(Shimmer::DEFAULT.peak(theme().primary))`.
    pub fn shimmer_with(mut self, s: Shimmer) -> Self {
        self.rare_mut().effect = Some(Effect::Shimmer(s));
        self
    }

    // --- Zustände & Bewegung ---
    /// Aussehen beim Hovern (mehrfach aufrufbar – Varianten werden kombiniert).
    pub fn hover(mut self, f: impl Fn(Visual) -> Visual + 'static) -> Self {
        let e = self.extra_mut();
        e.hover = Some(compose(e.hover.take(), f));
        self
    }
    /// Aussehen beim Drücken.
    pub fn active(mut self, f: impl Fn(Visual) -> Visual + 'static) -> Self {
        let e = self.extra_mut();
        e.active = Some(compose(e.active.take(), f));
        self
    }
    /// Aussehen mit Tastaturfokus (Textfelder: bei jedem Fokus).
    pub fn focused(mut self, f: impl Fn(Visual) -> Visual + 'static) -> Self {
        let e = self.extra_mut();
        e.focus = Some(compose(e.focus.take(), f));
        self
    }
    /// Markiert eine Gruppe: Kinder mit `.group_hover()` reagieren auf Hover über ihr.
    pub fn group(mut self) -> Self {
        self.group = true;
        self
    }
    /// Hover-Gruppe über Geschwister hinweg: Alle Elemente mit demselben Schlüssel gelten als
    /// gehovert, sobald der Zeiger über einem von ihnen ist – ihr `.hover()` und (mit `.group()`)
    /// das `.group_hover()` ihrer Kinder. Für Dinge, die das Layout zerteilt, z. B. einen Link,
    /// dessen Wörter einzeln umbrechen.
    pub fn hover_group(mut self, key: impl Hash) -> Self {
        // Eigener Namensraum, damit der Schlüssel nie wie die ID eines Elements aussieht.
        self.extra_mut().hover_group = Some(hash_of(&("velt-hover-group", key)));
        self
    }
    /// Aussehen, wenn die nächste `.group()` darüber gehovert wird.
    pub fn group_hover(mut self, f: impl Fn(Visual) -> Visual + 'static) -> Self {
        let e = self.extra_mut();
        e.group_hover = Some(compose(e.group_hover.take(), f));
        self
    }
    /// Deaktiviert: keine Klicks, kein Hover, halbe Deckkraft (oder `disabled_style`).
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
    pub fn disabled_style(mut self, f: impl Fn(Visual) -> Visual + 'static) -> Self {
        let e = self.extra_mut();
        e.disabled_style = Some(compose(e.disabled_style.take(), f));
        self
    }
    /// Per Tab erreichbar; Enter/Leertaste lösen `on_click` aus.
    pub fn focusable(mut self) -> Self {
        self.focusable = true;
        self
    }
    /// Nicht per Tab erreichbar (z. B. Abdunkel-Fläche hinter einem Dialog, die nur per Klick schließt).
    pub fn no_focus(mut self) -> Self {
        self.focusable = false;
        self
    }
    /// Nur für Portale: `true` = modal wie ein Dialog (Tab bleibt im Portal, beim Schließen kehrt
    /// der Fokus zurück, Screenreader sehen nur das Portal). `viewport_portal` ist modal,
    /// `anchored_portal`/`point_portal` nicht – z. B. `viewport_portal(toasts).modal(false)`.
    pub fn modal(mut self, modal: bool) -> Self {
        if let Kind::Portal(spec) = &mut self.kind {
            spec.modal = modal;
        }
        self
    }
    /// Bekommt den Tastaturfokus, sobald es erscheint (Dialog öffnet sich, Seite wechselt) – das
    /// Element selbst oder das erste fokussierbare darin, z. B. das Textfeld in `search_input(..)`.
    /// Danach entscheidet der Nutzer; erst wenn das Element verschwindet und wiederkommt, greift
    /// es erneut. Fokus aus einem Handler heraus: [`focus`](crate::focus).
    pub fn autofocus(mut self) -> Self {
        self.extra_mut().autofocus = true;
        self
    }

    // --- Barrierefreiheit (Screenreader) ---
    fn a11y_mut(&mut self) -> &mut crate::a11y::A11ySpec {
        self.extra_mut().a11y.get_or_insert_with(Default::default)
    }
    /// Semantische Rolle für Screenreader (sonst automatisch erkannt).
    pub fn role(mut self, role: crate::a11y::Role) -> Self {
        self.a11y_mut().role = Some(role);
        self
    }
    /// Vorgelesener Name (z. B. für Icon-Buttons ohne Text).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        let s: String = label.into();
        self.a11y_mut().label = Some(Rc::from(s.as_str()));
        self
    }
    /// Zusätzliche Beschreibung (wird nach dem Namen vorgelesen).
    pub fn aria_description(mut self, d: impl Into<String>) -> Self {
        let s: String = d.into();
        self.a11y_mut().description = Some(Rc::from(s.as_str()));
        self
    }
    /// Angezeigter Wert (z. B. „3 von 10“).
    pub fn aria_value(mut self, v: impl Into<String>) -> Self {
        let s: String = v.into();
        self.a11y_mut().value = Some(Rc::from(s.as_str()));
        self
    }
    /// An/aus-Zustand (Checkbox, Switch, Radio).
    pub fn aria_checked(mut self, on: bool) -> Self {
        self.a11y_mut().checked = Some(on);
        self
    }
    /// Ausgewählt (Tab, Listeneintrag).
    pub fn aria_selected(mut self, on: bool) -> Self {
        self.a11y_mut().selected = Some(on);
        self
    }
    /// Auf-/zugeklappt (Akkordeon, Baumknoten, Menü-Auslöser).
    pub fn aria_expanded(mut self, on: bool) -> Self {
        self.a11y_mut().expanded = Some(on);
        self
    }
    /// Zahlenbereich (Slider, Fortschritt).
    pub fn aria_range(mut self, value: f32, min: f32, max: f32) -> Self {
        self.a11y_mut().range = Some((value, min, max));
        self
    }
    /// Rein dekorativ: für Screenreader unsichtbar.
    pub fn aria_hidden(mut self) -> Self {
        self.a11y_mut().hidden = true;
        self
    }
    /// Griff zum programmgesteuerten Scrollen (wirkt an `scroll()` und `virtual_list(..)`).
    pub fn scroll_handle(mut self, h: crate::scroll_handle::ScrollHandle) -> Self {
        self.extra_mut().scroll_handle = Some(h);
        self
    }
    /// Am Ende bleiben, wenn Inhalt dazukommt – für Chats, Protokolle, Terminals. Die Fläche
    /// beginnt am Ende; scrollt der Mensch auch nur ein Stück zurück, bleibt sie, wo sie ist, bis er
    /// wieder ans Ende scrollt (oder `ScrollHandle::scroll_to_bottom`). Das Mitwandern passiert im
    /// Layout selbst: kein Frame Verzug, und Gummiband, Abprall und Mausrad-Feder laufen weiter.
    pub fn stick_to_end(mut self) -> Self {
        self.extra_mut().stick_end = true;
        self
    }
    /// Suche im Text dieser Scroll-Fläche (wie ⌘F im Browser): Treffer markieren, den aktuellen ins
    /// Bild holen. Begriff, Weiter/Zurück und Zähler über den [`FindHandle`](crate::FindHandle).
    pub fn find(mut self, h: crate::find::FindHandle) -> Self {
        self.extra_mut().find = Some(h);
        self
    }
    /// Tooltip nach kurzem Verweilen mit der Maus.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        let s: String = text.into();
        self.extra_mut().tooltip = Some(Rc::from(s.as_str()));
        self
    }
    /// Alle Änderungen (Farbe, Deckkraft, Skalierung, Versatz) federn weich.
    pub fn transition(mut self, spring: Spring) -> Self {
        self.rare_mut().transition = Some(spring);
        self
    }
    pub fn animate(self) -> Self {
        self.transition(Spring::SNAPPY)
    }
    /// Positions-/Größenänderungen durch Layout federn (FLIP-Animation).
    pub fn animate_layout(mut self, spring: Spring) -> Self {
        let r = self.rare_mut();
        r.layout_anim = true;
        r.transition = Some(spring);
        self
    }
    /// Beim ersten Erscheinen einfedern (aus `Enter`-Werten).
    pub fn enter(mut self, e: Enter) -> Self {
        let r = self.rare_mut();
        r.enter = Some(e);
        if r.transition.is_none() {
            r.transition = Some(Spring::SMOOTH);
        }
        self
    }
    pub fn appear(self) -> Self {
        self.enter(Enter::default())
    }
    /// Beim Verschwinden ausblenden statt einfach zu verschwinden: Das Element bleibt als
    /// „Geist“ liegen und blendet mit `spring` zu den [`Enter`]-Werten aus (Standard: nur
    /// Deckkraft → 0). Funktioniert für entfernte Kinder und für Elemente, die ihre Art wechseln.
    pub fn exit(mut self, spring: Spring) -> Self {
        EXIT_CALLS.fetch_add(1, Ordering::Relaxed);
        self.rare_mut().exit = Some(Exit { spring, to: Enter::FADE });
        self
    }
    /// Wie [`exit`](Self::exit), aber mit eigenen Zielwerten (z. B. schrumpfen und nach oben
    /// gleiten: `Enter { opacity: 0.0, scale: 0.92, offset: Point::new(0.0, -6.0) }`).
    pub fn exit_to(mut self, spring: Spring, to: Enter) -> Self {
        EXIT_CALLS.fetch_add(1, Ordering::Relaxed);
        self.rare_mut().exit = Some(Exit { spring, to });
        self
    }
    /// Erscheinen um `d` verzögern: so lange bleibt das Element in seinen `Enter`-Werten stehen
    /// (unsichtbar bei `opacity: 0`), dann federt es ein – für gestaffelte Listen. Das Layout
    /// steht sofort; nur das Zeichnen wartet. Ohne `.enter(..)` gilt `Enter::FADE`. Wartet ohne
    /// Dauerzeichnen (Weckruf zum Start); bei `reduce_motion` erscheint alles sofort.
    ///
    /// ```ignore
    /// col().children(lines.iter().enumerate().map(|(i, l)| {
    ///     text(l).key(i).enter(Enter::slide(0.0, 2.0)).enter_delay(Duration::from_millis(12 * i.min(24) as u64))
    /// }))
    /// ```
    pub fn enter_delay(mut self, d: std::time::Duration) -> Self {
        let r = self.rare_mut();
        r.enter_delay = d.as_secs_f32();
        if r.enter.is_none() {
            r.enter = Some(Enter::FADE);
        }
        if r.transition.is_none() {
            r.transition = Some(Spring::SMOOTH);
        }
        self
    }
    pub fn cursor(mut self, c: Cursor) -> Self {
        self.cursor = Some(c);
        self
    }
    /// Schluckt Maus-Events (z. B. Modal-Fläche über einem klickbaren Hintergrund).
    pub fn opaque(mut self) -> Self {
        self.opaque = true;
        self
    }
    /// Fenster lässt sich an dieser Fläche ziehen (eigene Titelleiste).
    pub fn drag_window(mut self) -> Self {
        self.drag_window = true;
        self
    }

    // --- Events ---
    // Handler dürfen etwas zurückgeben (`.on_click(|_| toast(..))`); der Wert wird verworfen.

    /// Klick (auch Enter/Leertaste, wenn fokussiert). Macht das Element fokussierbar.
    #[track_caller]
    pub fn on_click<R>(mut self, f: impl Fn(&EventCx) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.click = Some(Rc::new(move |e: &EventCx| {
            f(e);
        }));
        if self.cursor.is_none() {
            self.cursor = Some(Cursor::Pointer);
        }
        self.focusable = true;
        self
    }
    /// Maustaste gedrückt (vor dem Loslassen).
    #[track_caller]
    pub fn on_press<R>(mut self, f: impl Fn(&EventCx) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.press = Some(Rc::new(move |e: &EventCx| {
            f(e);
        }));
        self
    }
    /// Drag mit Phase Start/Move/End, `local` ist relativ zum Element.
    #[track_caller]
    pub fn on_drag<R>(mut self, f: impl Fn(&EventCx) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.drag = Some(Rc::new(move |e: &EventCx| {
            f(e);
        }));
        self
    }
    /// Maus kommt (`true`) oder geht (`false`).
    #[track_caller]
    pub fn on_hover<R>(mut self, f: impl Fn(bool) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.hover = Some(Rc::new(move |h: bool| {
            f(h);
        }));
        self
    }
    /// Mausbewegung innerhalb des Elements (ideal für interaktive Charts & Scrubbing).
    #[track_caller]
    pub fn on_pointer_move<R>(mut self, f: impl Fn(&EventCx) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.pointer_move = Some(Rc::new(move |e: &EventCx| {
            f(e);
        }));
        self
    }
    /// Rechtsklick (Kontextmenü). `pos` im Event ist die Mausposition im Fenster.
    #[track_caller]
    pub fn on_context_menu<R>(mut self, f: impl Fn(&EventCx) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.context = Some(Rc::new(move |e: &EventCx| {
            f(e);
        }));
        self
    }
    /// Schritte eines Reglers per Tastatur oder Screenreader (negativ = verringern).
    pub fn on_adjust(mut self, f: impl Fn(i32) + 'static) -> Self {
        self.extra_mut().handlers.adjust = Some(Rc::new(f));
        self.focusable()
    }

    /// Tastatur-Handler (oberstes Element zuerst). `true` = verbraucht.
    pub fn on_key(mut self, f: impl Fn(&KeyEvent) -> bool + 'static) -> Self {
        self.extra_mut().handlers.key = Some(Rc::new(f));
        self
    }

    /// Key-Context für [`Keymap`](crate::Keymap)-Bindungen: gilt für dieses Element und alle
    /// Kinder, solange ein Element darin den Fokus hat.
    pub fn key_context(mut self, context: impl Into<String>) -> Self {
        let s: String = context.into();
        self.extra_mut().key_context = Some(Rc::from(s.as_str()));
        self
    }

    /// Handler für eine benannte Action (`Keymap::bind("mod-s", "file.save")`). Actions laufen
    /// vom fokussierten Element nach außen zu den Eltern; das erste Element mit passendem
    /// Handler verbraucht sie. Gibt der Handler etwas zurück, wird es verworfen.
    #[track_caller]
    pub fn on_action<R>(
        mut self,
        action: impl Into<String>,
        f: impl Fn(&crate::actions::ActionEvent) -> R + 'static,
    ) -> Self {
        check_handler_return::<R>();
        let action: Rc<str> = Rc::from(action.into().as_str());
        let f: crate::actions::ActionFn = Rc::new(move |e| {
            f(e);
        });
        let ex = self.extra_mut();
        match &mut ex.handlers.actions {
            Some(list) => Rc::make_mut(list).push((action, f)),
            None => ex.handlers.actions = Some(Rc::new(vec![(action, f)])),
        }
        self
    }

    /// Offenes Eingabe-Protokoll: dieses Element wird fokussierbar und bekommt Tastatur und IME
    /// über den geteilten [`InputHandler`](crate::InputHandler). Den Handler in einem Signal/Hook
    /// halten, damit sein Zustand Rebuilds überlebt (`shared_input(..)`).
    pub fn input_handler(mut self, handler: crate::input_protocol::InputHandlerRef) -> Self {
        self.extra_mut().input_handler = Some(handler);
        self.focusable = true;
        if self.cursor.is_none() {
            self.cursor = Some(Cursor::Text);
        }
        self
    }

    /// Wie [`input_handler`](Self::input_handler), packt einen frisch gebauten Handler ein.
    /// Achtung: bei jedem Rebuild neu erzeugt – für bleibenden Zustand den Handler in
    /// `use_state`/`Signal` halten und `input_handler(..)` mit der geteilten Referenz nutzen.
    pub fn on_input(self, handler: impl crate::input_protocol::InputHandler + 'static) -> Self {
        self.input_handler(crate::input_protocol::shared_input(handler))
    }
    /// Rohe Tastatur für eigene Editoren und Terminals: Ist das Element fokussiert (Klick darauf,
    /// Tab oder [`focus`](crate::focus)), bekommt `f` jede Taste vor allem anderen – auch Tab,
    /// Enter, Leertaste und Escape – und Text aus der Eingabemethode (Dead Keys, IME) als
    /// `KeyEvent` mit `Key::Other` und `text`. `true` = verbraucht; sonst geht die Taste ihren
    /// gewohnten Weg (Kurzbefehle der App). Macht das Element fokussierbar.
    pub fn on_raw_key(mut self, f: impl Fn(&KeyEvent) -> bool + 'static) -> Self {
        self.extra_mut().handlers.raw_key = Some(Rc::new(f));
        self.focusable = true;
        self
    }
    /// Tastaturfokus kommt (`true`) oder geht (`false`). Gemeldet zu Beginn des nächsten Frames,
    /// vor dem Neuaufbau – ein Signal, das der Handler setzt, gilt also schon im selben Bild.
    /// Verschwindet das fokussierte Element, kommt sein `false` erst, wenn der Fokus woanders
    /// hingeht (Klick, Tab, nächste Taste).
    #[track_caller]
    pub fn on_focus<R>(mut self, f: impl Fn(bool) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.focus = Some(Rc::new(move |on: bool| {
            f(on);
        }));
        self
    }
    /// Mausrad und Trackpad über dem Element (sonst bekäme es der Scrollbereich darunter). `delta`
    /// wie vom System (pt, positiv = Inhalt nach unten bzw. rechts; eine Mausrad-Raste = 48 pt),
    /// `pos`/`local` = Zeiger. Ein Scrollbereich *im* Element hat Vorrang.
    #[track_caller]
    pub fn on_wheel<R>(mut self, f: impl Fn(&EventCx) -> R + 'static) -> Self {
        check_handler_return::<R>();
        self.extra_mut().handlers.wheel = Some(Rc::new(move |e: &EventCx| {
            f(e);
        }));
        self
    }
    /// Enter im Textfeld (⌘Enter in `textarea`), mit dem aktuellen Text. Auf einem Element, das
    /// ein Textfeld enthält (`search_input`, `form.field` …), geht der Handler an dieses Feld.
    #[track_caller]
    pub fn on_submit<R>(mut self, f: impl Fn(&str) -> R + 'static) -> Self {
        check_handler_return::<R>();
        match self.field_spec() {
            Some(s) => {
                s.on_submit = Some(Rc::new(move |t: &str| {
                    f(t);
                }))
            }
            None => warn_no_field("on_submit", Location::caller()),
        }
        self
    }
    /// Nach jeder Änderung durch den Nutzer, mit dem neuen Wert als Text; das gebundene Signal
    /// ist schon aktualisiert. Textfelder liefern ihren Text, Auswahl-Widgets (`select`, `tabs`,
    /// `segmented`, `radio_group`, `toggle_group`, `combobox`) die Beschriftung der gewählten
    /// Option, `switch`/`checkbox` `"true"`/`"false"`, `slider` die Zahl. Auf einem Element, das
    /// ein solches enthält (`search_input`, `form.field`), geht der Handler an das erste darin.
    #[track_caller]
    pub fn on_change<R>(mut self, f: impl Fn(&str) -> R + 'static) -> Self {
        check_handler_return::<R>();
        let f: SubmitFn = Rc::new(move |t: &str| {
            f(t);
        });
        match self.change_target() {
            Some(ChangeTarget::Field(s)) => s.on_change = Some(f),
            Some(ChangeTarget::Slot(slot)) => slot.set(f),
            None => warn_no_field("on_change", Location::caller()),
        }
        self
    }

    /// Textfeld verliert den Tastaturfokus (Klick daneben, Tab, Fenster-Fokus per `focus(..)`),
    /// mit dem aktuellen Text – der Ort für „beim Verlassen prüfen/übernehmen“. Wie `on_submit`
    /// auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn on_blur<R>(mut self, f: impl Fn(&str) -> R + 'static) -> Self {
        check_handler_return::<R>();
        match self.field_spec() {
            Some(s) => {
                s.on_blur = Some(Rc::new(move |t: &str| {
                    f(t);
                }))
            }
            None => warn_no_field("on_blur", Location::caller()),
        }
        self
    }

    /// Einzeiliges Textfeld: ↑/↓ und Bild↑/Bild↓ bewegen nicht den Cursor, sondern gehen an die
    /// `.on_key(..)`-Handler – für Zahlenfelder (Schritt hoch/runter) und Vorschlagslisten. Wie
    /// `on_submit` auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn pass_arrow_keys(mut self) -> Self {
        match self.field_spec() {
            Some(s) => s.pass_arrows = true,
            None => warn_no_field("pass_arrow_keys", Location::caller()),
        }
        self
    }

    /// ⌘V bzw. Strg+V im Textfeld, bevor Text eingefügt wird – z. B. um kopierte Dateien
    /// ([`clipboard::files`](crate::clipboard::files)) oder ein Bild
    /// ([`clipboard::image`](crate::clipboard::image)) anzuhängen statt ihren Namen einzufügen.
    /// `true` = übernommen, das Feld fügt nichts ein; `false` = wie immer den Text einfügen. Wie
    /// `on_submit` auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn on_paste(mut self, f: impl Fn() -> bool + 'static) -> Self {
        match self.field_spec() {
            Some(s) => s.on_paste = Some(Rc::new(f)),
            None => warn_no_field("on_paste", Location::caller()),
        }
        self
    }

    /// Bereiche im Text eines Eingabefelds hervorheben – Platzhalter für Anhänge, Erwähnungen:
    /// eine getönte, abgerundete Fläche hinter dem Text, auf Wunsch fett und mit Symbol
    /// ([`Mark`]; `(bereich, farbe)` geht auch). Bereiche sind Byte-Bereiche im Wert; was nicht
    /// (mehr) in den Text passt, fällt weg, die App berechnet sie also bei jedem Aufbau aus dem
    /// Text. Wie `on_submit` auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn marks<M: Into<Mark>>(mut self, marks: impl IntoIterator<Item = M>) -> Self {
        let marks = marks.into_iter().map(Into::into).collect();
        match self.field_spec() {
            Some(s) => s.marks = marks,
            None => warn_no_field("marks", Location::caller()),
        }
        self
    }

    /// Klick auf einen Bereich aus [`marks`](Self::marks): `f` bekommt seinen Index (etwa: Vorschau
    /// des Anhangs öffnen). Die Schreibmarke setzt der Klick trotzdem; über den Bereichen zeigt der
    /// Zeiger eine Hand. Wie `on_submit` auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn on_mark_click(mut self, f: impl Fn(usize) + 'static) -> Self {
        match self.field_spec() {
            Some(s) => s.on_mark_click = Some(Rc::new(f)),
            None => warn_no_field("on_mark_click", Location::caller()),
        }
        self
    }

    /// Für eigene Auswahl-Widgets: `.on_change(..)` an diesem Element landet in `slot`, das
    /// Widget meldet Änderungen mit [`ChangeSlot::emit`].
    pub fn change_slot(mut self, slot: &ChangeSlot) -> Self {
        self.extra_mut().change = Some(slot.clone());
        self
    }
    /// Mehrzeiliges Textfeld mit mindestens `rows` Zeilen (wächst mit dem Inhalt). Wie
    /// `on_submit` auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn multiline(mut self, rows: u16) -> Self {
        match self.field_spec() {
            Some(s) => {
                s.multiline = true;
                s.rows = rows.max(1);
            }
            None => warn_no_field("multiline", Location::caller()),
        }
        self
    }
    /// Enter sendet ab (`on_submit`), ⇧Enter fügt einen Umbruch ein – wie in Chat-Eingaben. Nur
    /// für mehrzeilige Felder von Bedeutung (`textarea`, `.multiline(..)`); einzeilige senden mit
    /// Enter ohnehin. Wie `on_submit` auch auf Elementen, die ein Textfeld enthalten.
    #[track_caller]
    pub fn submit_on_enter(mut self) -> Self {
        match self.field_spec() {
            Some(s) => s.submit_on_enter = true,
            None => warn_no_field("submit_on_enter", Location::caller()),
        }
        self
    }
    /// Passwortfeld: Zeichen werden als Punkte gezeigt. Wie `on_submit` auch auf Elementen, die
    /// ein Textfeld enthalten.
    #[track_caller]
    pub fn secure(mut self) -> Self {
        match self.field_spec() {
            Some(s) => s.secure = true,
            None => warn_no_field("secure", Location::caller()),
        }
        self
    }

    /// Das Textfeld für `on_submit`, `on_change`, `on_paste`, `secure` und `multiline`: das Element selbst
    /// oder das erste darin (Wrapper wie `search_input` oder `form.field`).
    fn field_spec(&mut self) -> Option<&mut InputSpec> {
        if let Kind::TextInput(s) = &mut self.kind {
            return Some(s);
        }
        self.children.iter_mut().find_map(Element::field_spec)
    }

    /// Wohin `.on_change(..)` geht: Textfeld oder Auswahl-Widget, das Element selbst oder das
    /// erste darin.
    fn change_target(&mut self) -> Option<ChangeTarget<'_>> {
        if let Kind::TextInput(s) = &mut self.kind {
            return Some(ChangeTarget::Field(s));
        }
        if let Some(slot) = self.extra.as_deref().and_then(|e| e.change.as_ref()) {
            return Some(ChangeTarget::Slot(slot));
        }
        self.children.iter_mut().find_map(Element::change_target)
    }

    // --- Typografie (wird an Kinder vererbt) ---
    fn with_text(mut self, f: impl FnOnce(&mut TextProps)) -> Self {
        f(&mut self.text_props);
        self
    }
    #[track_caller]
    pub fn font_size(self, px: f32) -> Self {
        let px = hot::f32_at(Location::caller(), "font_size", 0, px);
        self.with_text(|s| s.size = Some(px))
    }
    pub fn weight(self, w: u16) -> Self {
        self.with_text(|s| s.weight = Some(w))
    }
    pub fn light(self) -> Self {
        self.weight(300)
    }
    pub fn normal(self) -> Self {
        self.weight(400)
    }
    pub fn medium(self) -> Self {
        self.weight(500)
    }
    pub fn semibold(self) -> Self {
        self.weight(600)
    }
    pub fn bold(self) -> Self {
        self.weight(700)
    }
    pub fn heavy(self) -> Self {
        self.weight(800)
    }
    pub fn family(self, f: FontFamily) -> Self {
        self.with_text(|s| s.family = Some(f))
    }
    pub fn mono(self) -> Self {
        self.family(FontFamily::Mono)
    }
    pub fn rounded(self) -> Self {
        self.family(FontFamily::Rounded)
    }
    pub fn serif(self) -> Self {
        self.family(FontFamily::Serif)
    }
    /// Gleich breite Ziffern (Zähler, Tabellen).
    pub fn tabular(self) -> Self {
        self.with_text(|s| s.tabular = Some(true))
    }
    pub fn italic(self) -> Self {
        self.with_text(|s| s.italic = Some(true))
    }
    /// Zeilenhöhe als Vielfaches der Schriftgröße.
    pub fn line_height(self, m: f32) -> Self {
        self.with_text(|s| {
            s.line_height = Some(m);
            s.line_height_px = None;
        })
    }
    /// Laufweite in em (z. B. -0.02 für große Headlines).
    pub fn tracking(self, em: f32) -> Self {
        self.with_text(|s| s.tracking = Some(em))
    }
    pub fn text_align(self, a: TextAlign) -> Self {
        self.with_text(|s| s.align = Some(a))
    }
    pub fn text_center(self) -> Self {
        self.text_align(TextAlign::Center)
    }
    pub fn text_right(self) -> Self {
        self.text_align(TextAlign::End)
    }
    /// Kein Zeilenumbruch.
    pub fn nowrap(self) -> Self {
        self.with_text(|s| s.wrap = Some(false))
    }
    /// Einzeilig, zu lange Texte enden mit „…“.
    pub fn truncate(self) -> Self {
        self.with_text(|s| {
            s.wrap = Some(false);
            s.truncate = Some(true);
        })
    }
    pub fn uppercase(self) -> Self {
        self.with_text(|s| s.transform = Some(TextTransform::Upper))
    }
    /// Schriftgröße + passende Zeilenhöhe wie Tailwind (`text-xs` … `text-4xl`).
    fn tw_size(self, size: f32, lh: f32) -> Self {
        self.with_text(|s| {
            s.size = Some(size);
            s.line_height_px = Some(lh);
            s.line_height = None;
        })
    }
    pub fn text_xs(self) -> Self {
        self.tw_size(12.0, 16.0)
    }
    pub fn text_sm(self) -> Self {
        self.tw_size(14.0, 20.0)
    }
    pub fn text_base(self) -> Self {
        self.tw_size(16.0, 24.0)
    }
    pub fn text_lg(self) -> Self {
        self.tw_size(18.0, 28.0)
    }
    pub fn text_xl(self) -> Self {
        self.tw_size(20.0, 28.0)
    }
    pub fn text_2xl(self) -> Self {
        self.tw_size(24.0, 32.0)
    }
    pub fn text_3xl(self) -> Self {
        self.tw_size(30.0, 36.0)
    }
    pub fn text_4xl(self) -> Self {
        self.tw_size(36.0, 40.0)
    }
}

/// Zwei Varianten-Funktionen hintereinander schalten.
pub(crate) fn compose(prev: Option<Refine>, f: impl Fn(Visual) -> Visual + 'static) -> Refine {
    match prev {
        Some(p) => Rc::new(move |v| f(p(v))),
        None => Rc::new(f),
    }
}

/// Löst die Text-Eigenschaften *eines* Elements auf (eigene + geerbte), schreibt den
/// endgültigen Stil in Text/TextInput und aktualisiert Memo-Kinder. Liefert die für die Kinder
/// geltenden Eigenschaften. Wird von [`resolve_text`] und der gemeinsamen Auflöse-/Layout-Übernahme
/// (`layout::reuse_layout_resolved`) genutzt.
pub(crate) fn resolve_text_node(el: &mut Element, inherited: &TextProps) -> TextProps {
    let inherited_empty = inherited.is_empty();
    let own_empty = el.text_props.is_empty();
    // Häufigster Fall: nichts zu erben und nichts Eigenes. Dann stehen TextSpec/TextInput
    // schon auf den Standardwerten, und weder Merge noch Schreiben lohnt sich.
    if inherited_empty && own_empty {
        if let Kind::Memo(cell) = &el.kind {
            let mut c = cell.borrow_mut();
            if !c.resolved || !c.last_inherit.is_empty() {
                resolve_text(&mut c.child, inherited);
                c.last_inherit = TextProps::default();
                c.resolved = true;
            }
        }
        return TextProps::default();
    }
    let merged = if own_empty {
        *inherited
    } else if inherited_empty {
        el.text_props
    } else {
        inherited.merge(&el.text_props)
    };
    match &mut el.kind {
        Kind::Text(spec) => {
            spec.style = merged.to_style();
            spec.wrap = merged.wrap.unwrap_or(true);
            spec.truncate = merged.truncate.unwrap_or(false);
            if let Some(t) = merged.transform {
                match t {
                    TextTransform::Upper => spec.text = spec.text.to_uppercase(),
                    TextTransform::Lower => spec.text = spec.text.to_lowercase(),
                    TextTransform::Capitalize => spec.text = capitalize(&spec.text),
                    TextTransform::None => {}
                }
            }
        }
        Kind::TextInput(spec) => spec.style = merged.to_style(),
        _ => {}
    }
    // Text-Eigenschaften des Elements selbst gelten für seine Kinder.
    el.text_props = merged;
    if let Kind::Memo(cell) = &el.kind {
        let mut c = cell.borrow_mut();
        if !c.resolved || c.last_inherit != merged {
            resolve_text(&mut c.child, &merged);
            c.last_inherit = merged;
            c.resolved = true;
        }
    }
    merged
}

/// `resolve_text` für das Element selbst (und den Inhalt eines Memo), ohne seine Kinder – die
/// Layout-Übernahme löst Kind für Kind im selben Durchgang auf. Danach stehen in `text_props` die
/// aufgelösten Eigenschaften, die die Kinder erben.
pub(crate) fn resolve_node(el: &mut Element, inherited: &TextProps) {
    let _ = resolve_text_node(el, inherited);
}

/// Text-Eigenschaften auflösen (nach dem Build, vor dem Layout): jedes Text-Element
/// bekommt seinen endgültigen Stil aus eigenen + geerbten Eigenschaften.
pub(crate) fn resolve_text(el: &mut Element, inherited: &TextProps) {
    let merged = resolve_text_node(el, inherited);
    for c in &mut el.children {
        resolve_text(c, &merged);
    }
}

fn capitalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for ch in s.chars() {
        if start && ch.is_alphabetic() {
            out.extend(ch.to_uppercase());
            start = false;
        } else {
            out.push(ch);
        }
        if ch.is_whitespace() {
            start = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Häufige Builder (Fläche, Rahmen, Ecken, Abstände, Text) legen keine Box an – nur das
    /// Seltene. Sonst kostete die Aufteilung beim Bauen ein malloc je Element.
    #[test]
    fn common_builders_stay_inline() {
        let c = Color::rgba(0.2, 0.4, 0.6, 1.0);
        let e = row().p(8.0).gap(4.0).w(120.0).h_full().grow(1.0).bg(c).hairline(c).squircle(6.0).opacity(0.9);
        let e = e.color(c).text_sm().items_center().justify_between().clip();
        assert!(e.rare.is_none() && e.layout.rare.is_none() && e.extra.is_none());
        let t = text("Hallo").font_size(13.0).semibold().color(c).nowrap();
        assert!(t.rare.is_none() && t.layout.rare.is_none());

        assert!(col().shadow(Shadow::new(c, 0.0, 1.0, 2.0, 0.0)).rare.is_some());
        assert!(col().animate().rare.is_some());
        assert!(col().max_w(200.0).layout.rare.is_some());
        assert!(col().mt(4.0).layout.rare.is_some());
    }

    /// `.visual(..)` sieht das ganze `Visual` und schreibt es verlustfrei zurück – auch Verlauf,
    /// Schatten, Ring, Glas, Skalierung und Versatz in der Box.
    #[test]
    fn full_visual_round_trips() {
        let (a, b) = (Color::rgba(1.0, 0.0, 0.0, 1.0), Color::rgba(0.0, 0.0, 1.0, 0.5));
        let rich = col()
            .gradient(90.0, a, b)
            .border_b(2.0, a)
            .radius(4.0)
            .shadows([Shadow::new(a, 0.0, 1.0, 2.0, 0.0), Shadow::new(b, 0.0, 4.0, 8.0, -1.0)])
            .ring(2.0, b)
            .glass(a)
            .scale(0.98)
            .offset(1.0, 2.0)
            .opacity(0.5)
            .color(b);
        let v = rich.full_visual();
        assert_eq!(v.bg, Some(Background::Linear { angle: 90.0, from: a, to: b }));
        assert_eq!((v.ring_width, v.scale, v.offset), (2.0, 0.98, Point::new(1.0, 2.0)));
        assert_eq!(rich.visual(|v| v).full_visual(), v, "Identität über `.visual(..)`");

        // Vollton ersetzt den Verlauf (und umgekehrt), ohne Reste in der Box.
        let solid = col().gradient(0.0, a, b).bg(b);
        assert_eq!(solid.full_visual().bg, Some(Background::Solid(b)));
        let plain = col().visual(|v| v.bg(a).opacity(0.5));
        assert!(plain.rare.is_none(), "nur Häufiges geändert: keine Box");
        assert_eq!(plain.full_visual(), Visual::default().bg(a).opacity(0.5));
    }
}
