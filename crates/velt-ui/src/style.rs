//! Stil-Typen: Layout (eigenes Flex-/Grid-Modell) und Visual (alles, was animierbar ist).

use velt_core::{Color, Corners, Edges, Point};
use velt_text::{FontFamily, TextAlign, TextStyle};

/// Größenangabe einer Achse.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Length {
    /// Inhalt bestimmt die Größe.
    #[default]
    Auto,
    /// Feste Größe in pt.
    Px(f32),
    /// Voller verfügbarer Platz.
    Fill,
    /// Anteil (0..1) des Elterninhalts.
    Percent(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Direction {
    #[default]
    Column,
    Row,
    /// Kinder liegen übereinander (Z-Stack).
    Stack,
    /// Raster mit festen, gleich breiten Spalten (`grid-cols-N`).
    Grid,
}

/// Ausrichtung quer zur Hauptachse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Align {
    /// Spalte → Stretch, Zeile → Center, Stack → Stretch.
    #[default]
    Auto,
    Start,
    Center,
    End,
    Stretch,
}

impl Align {
    pub(crate) fn resolve(self, dir: Direction) -> Align {
        match (self, dir) {
            (Align::Auto, Direction::Row) => Align::Center,
            (Align::Auto, _) => Align::Stretch,
            (a, _) => a,
        }
    }
}

/// Verteilung entlang der Hauptachse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Absolute Positionierung relativ zum Eltern-Rechteck.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Inset {
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
}

/// Seiten-Bitmaske (Rahmen, Auto-Margins).
pub mod sides {
    pub const TOP: u8 = 1;
    pub const RIGHT: u8 = 2;
    pub const BOTTOM: u8 = 4;
    pub const LEFT: u8 = 8;
    pub const ALL: u8 = 15;
}

/// Layout-Stil eines Elements. Das Häufige liegt direkt darin; Mindest-/Höchstmaße, Außenabstand,
/// absolute Lage, Seitenverhältnis und Raster in [`LayoutRare`] hinter einer Box (Builder-Ketten
/// verschieben das Element bei jedem Aufruf) – gelesen über [`LayoutStyle::rare`].
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutStyle {
    pub direction: Direction,
    pub width: Length,
    pub height: Length,
    pub padding: Edges,
    pub gap: f32,
    pub grow: f32,
    pub align: Align,
    pub justify: Justify,
    pub align_self: Align,
    /// `display: none` – Element wird weder gelayoutet noch gezeichnet.
    pub hidden: bool,
    /// Zeilen umbrechen (`flex-wrap`).
    pub wrap: bool,
    pub(crate) rare: Option<Box<LayoutRare>>,
}

/// Selten gesetzter Teil von [`LayoutStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutRare {
    pub min_w: f32,
    pub max_w: f32,
    pub min_h: f32,
    pub max_h: f32,
    /// Außenabstand (CSS-Margin).
    pub margin: Edges,
    /// Seiten mit `auto`-Margin (`ml-auto` schiebt nach rechts, `mx-auto` zentriert).
    pub margin_auto: u8,
    /// Abstand zwischen umbrochenen Zeilen / Grid-Zeilen (Standard: `gap`).
    pub row_gap: Option<f32>,
    pub absolute: Option<Inset>,
    /// Breite / Höhe (z. B. 1.0 = quadratisch, 16/9 = Video).
    pub aspect: Option<f32>,
    /// Spaltenzahl bei `Direction::Grid`.
    pub grid_cols: u16,
    /// Spaltenbreite eines Kindes im Grid (`col-span-N`).
    pub col_span: u16,
    /// Nur dieser Anteil (0…1) der natürlichen Höhe zählt im Layout; der Inhalt behält seine volle
    /// Höhe (oben ausgerichtet) – Grundlage von `widgets::collapse`.
    pub(crate) reveal: Option<f32>,
}

impl LayoutRare {
    pub const DEFAULT: LayoutRare = LayoutRare {
        min_w: 0.0,
        max_w: f32::INFINITY,
        min_h: 0.0,
        max_h: f32::INFINITY,
        margin: Edges::ZERO,
        margin_auto: 0,
        row_gap: None,
        absolute: None,
        aspect: None,
        grid_cols: 0,
        col_span: 1,
        reveal: None,
    };
}

impl LayoutStyle {
    /// Selten Gesetztes – ohne eigene Box die Standardwerte.
    #[inline]
    pub fn rare(&self) -> &LayoutRare {
        self.rare.as_deref().unwrap_or(&LayoutRare::DEFAULT)
    }

    /// Selten Gesetztes zum Ändern – legt die Box beim ersten Zugriff an.
    #[inline]
    pub fn rare_mut(&mut self) -> &mut LayoutRare {
        self.rare.get_or_insert_with(|| Box::new(LayoutRare::DEFAULT))
    }
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            direction: Direction::Column,
            width: Length::Auto,
            height: Length::Auto,
            padding: Edges::ZERO,
            gap: 0.0,
            grow: 0.0,
            align: Align::Auto,
            justify: Justify::Start,
            align_self: Align::Auto,
            hidden: false,
            wrap: false,
            rare: None,
        }
    }
}

/// Schatten (CSS-Semantik: `blur` ≈ 2σ).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub color: Color,
    pub offset: Point,
    pub blur: f32,
    pub spread: f32,
}

impl Shadow {
    /// Kein Schatten (wird beim Zeichnen übersprungen).
    pub const NONE: Shadow = Shadow { color: Color::TRANSPARENT, offset: Point::ZERO, blur: 0.0, spread: 0.0 };

    pub const fn new(color: Color, x: f32, y: f32, blur: f32, spread: f32) -> Self {
        Self { color, offset: Point::new(x, y), blur, spread }
    }
}

/// Hintergrund: Volltonfarbe oder linearer OKLab-Verlauf (Winkel wie CSS: 90° = nach rechts).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Background {
    Solid(Color),
    Linear { angle: f32, from: Color, to: Color },
}

impl From<Color> for Background {
    fn from(c: Color) -> Self {
        Background::Solid(c)
    }
}

/// Milchglas (Backdrop-Blur).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glass {
    pub tint: Color,
    pub saturation: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Cursor {
    #[default]
    Default,
    Pointer,
    Text,
    Grab,
    Grabbing,
    ResizeHorizontal,
    ResizeVertical,
    Move,
    NotAllowed,
}

/// Rahmenbreite für eine echte 1-Pixel-Haarlinie (unabhängig vom Retina-Faktor).
pub const HAIRLINE: f32 = -1.0;

/// Alles Sichtbare eines Elements. Hover-/Press-Varianten sind Funktionen `Visual → Visual`,
/// und mit `.transition()` werden alle Änderungen per Feder animiert.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visual {
    pub bg: Option<Background>,
    pub border_width: f32,
    pub border_color: Color,
    /// Welche Seiten den Rahmen bekommen (`sides::ALL` = alle).
    pub border_sides: u8,
    pub radius: Corners,
    /// 0 = Kreisbogen-Ecken, 1 = Squircle (Apple „continuous corners“).
    pub smoothing: f32,
    pub shadows: [Option<Shadow>; 2],
    /// Ring außen um das Element (Fokus-Ring, `ring-2`).
    pub ring_width: f32,
    pub ring_color: Color,
    pub opacity: f32,
    pub scale: f32,
    pub offset: Point,
    /// Drehung in Grad im Uhrzeigersinn (nur Icons, siehe `Element::rotate`).
    pub rotate: f32,
    pub text_color: Option<Color>,
    pub glass: Option<Glass>,
}

impl Default for Visual {
    fn default() -> Self {
        Self {
            bg: None,
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
            border_sides: sides::ALL,
            radius: Corners::ZERO,
            smoothing: 0.0,
            shadows: [None, None],
            ring_width: 0.0,
            ring_color: Color::TRANSPARENT,
            opacity: 1.0,
            scale: 1.0,
            offset: Point::ZERO,
            rotate: 0.0,
            text_color: None,
            glass: None,
        }
    }
}

impl Visual {
    pub fn bg(mut self, b: impl Into<Background>) -> Self {
        self.bg = Some(b.into());
        self
    }
    pub fn border_color(mut self, c: Color) -> Self {
        self.border_color = c;
        self
    }
    pub fn opacity(mut self, o: f32) -> Self {
        self.opacity = o;
        self
    }
    pub fn scale(mut self, s: f32) -> Self {
        self.scale = s;
        self
    }
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = Point::new(x, y);
        self
    }
    /// Drehung in Grad (nur Icons), z. B. im Hover: `.hover(|v| v.rotate(90.0))`.
    pub fn rotate(mut self, deg: f32) -> Self {
        self.rotate = deg;
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.text_color = Some(c);
        self
    }
    pub fn shadow(mut self, s: Shadow) -> Self {
        self.shadows = [Some(s), None];
        self
    }
    pub fn shadows(mut self, a: Shadow, b: Shadow) -> Self {
        self.shadows = [Some(a), Some(b)];
        self
    }
    pub fn ring(mut self, width: f32, color: Color) -> Self {
        self.ring_width = width;
        self.ring_color = color;
        self
    }
}

/// Der häufig gesetzte Teil von [`Visual`], direkt im Element: Fläche (Vollton), Rahmen, Ecken,
/// Deckkraft, Textfarbe. Verlauf, Schatten, Ring, Glas, Skalierung und Versatz liegen in
/// `element::Rare` hinter einer Box – Builder-Ketten verschieben das Element bei jedem Aufruf,
/// jedes Byte hier kostet beim Bauen großer Bäume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VisualCore {
    /// Volltonfläche; ein Verlauf steht in `Rare::gradient` (dann ist das hier `None`).
    pub bg: Option<Color>,
    pub border_width: f32,
    pub border_color: Color,
    pub border_sides: u8,
    pub radius: Corners,
    pub smoothing: f32,
    pub opacity: f32,
    pub text_color: Option<Color>,
}

impl VisualCore {
    pub const DEFAULT: VisualCore = VisualCore {
        bg: None,
        border_width: 0.0,
        border_color: Color::TRANSPARENT,
        border_sides: sides::ALL,
        radius: Corners::ZERO,
        smoothing: 0.0,
        opacity: 1.0,
        text_color: None,
    };
}

/// Text-Eigenschaften, die an Kinder **vererbt** werden (wie CSS): `text_sm()` an einer
/// Karte gilt für alle Texte darin, solange sie nichts Eigenes setzen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextProps {
    pub size: Option<f32>,
    pub weight: Option<u16>,
    pub family: Option<FontFamily>,
    /// Zeilenhöhe als Vielfaches der Schriftgröße.
    pub line_height: Option<f32>,
    /// Zeilenhöhe in pt (hat Vorrang vor `line_height`).
    pub line_height_px: Option<f32>,
    pub tracking: Option<f32>,
    pub italic: Option<bool>,
    pub tabular: Option<bool>,
    pub align: Option<TextAlign>,
    pub wrap: Option<bool>,
    pub truncate: Option<bool>,
    pub transform: Option<TextTransform>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextTransform {
    None,
    Upper,
    Lower,
    Capitalize,
}

impl TextProps {
    /// `child` überschreibt `self`.
    pub fn merge(&self, c: &TextProps) -> TextProps {
        TextProps {
            size: c.size.or(self.size),
            weight: c.weight.or(self.weight),
            family: c.family.or(self.family),
            line_height: if c.line_height_px.is_some() { None } else { c.line_height.or(self.line_height) },
            line_height_px: if c.line_height.is_some() { None } else { c.line_height_px.or(self.line_height_px) },
            tracking: c.tracking.or(self.tracking),
            italic: c.italic.or(self.italic),
            tabular: c.tabular.or(self.tabular),
            align: c.align.or(self.align),
            wrap: c.wrap.or(self.wrap),
            truncate: c.truncate.or(self.truncate),
            transform: c.transform.or(self.transform),
        }
    }

    pub fn is_empty(&self) -> bool {
        // Nur Diskriminanten prüfen, nicht `PartialEq` auf `Option<f32>`: das wäre für den
        // heißesten Pfad (`resolve_text` je Element) um ein Vielfaches teurer (NaN-Vergleiche).
        self.size.is_none()
            && self.weight.is_none()
            && self.family.is_none()
            && self.line_height.is_none()
            && self.line_height_px.is_none()
            && self.tracking.is_none()
            && self.italic.is_none()
            && self.tabular.is_none()
            && self.align.is_none()
            && self.wrap.is_none()
            && self.truncate.is_none()
            && self.transform.is_none()
    }

    /// Fertiger Stil (fehlende Werte = Standard: 14 pt, normal, Systemschrift).
    pub fn to_style(&self) -> TextStyle {
        let d = TextStyle::default();
        let size = self.size.unwrap_or(d.size);
        let line_height = match (self.line_height_px, self.line_height) {
            (Some(px), _) if size > 0.0 => px / size,
            (_, Some(m)) => m,
            _ => d.line_height,
        };
        TextStyle {
            size,
            weight: self.weight.unwrap_or(d.weight),
            family: self.family.unwrap_or(d.family),
            line_height,
            tabular: self.tabular.unwrap_or(d.tabular),
            italic: self.italic.unwrap_or(d.italic),
            tracking: self.tracking.unwrap_or(d.tracking),
            align: self.align.unwrap_or(d.align),
        }
    }
}

/// Zeitbasierte Effekte, die ohne Rebuild laufen – und nur, solange das Element sichtbar ist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    /// Deckkraft pulsiert (Skeletons, `animate-pulse`).
    Pulse,
    /// Dreht sich (Lade-Symbole, `animate-spin`) – nur für Icons/Canvas.
    Spin,
    /// Glanzband läuft über den Text (`.shimmer()`), siehe [`Shimmer`].
    Shimmer(Shimmer),
}

/// Glanzband über Text, wie T3 Codes `live-tool-shine`: Ein Band von `band` pt Breite läuft in
/// `period` Sekunden von links nach rechts über das Element, in `steps` Sprüngen (spart Bilder:
/// 30 Schritte je 2,2 s ≈ 14 Bilder/s statt jedes Bildschirmbild). Jede Glyphe bekommt ihre
/// Farbe aus ihrer x-Position: Grundfarbe = Textfarbe des Elements, zur Bandmitte hin `peak`
/// (Profil 0/12/55/100/55/12/0 % bei 0/15/35/50/65/85/100 % der Bandbreite).
///
/// An einem Container gilt das Band für allen Text darin (Verb + Ziel einer Zeile, `markdown`),
/// gemessen über die Breite des Containers. Bei `reduce_motion` bleibt die Grundfarbe stehen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shimmer {
    /// Sekunden je Durchlauf.
    pub period: f32,
    /// Breite des Bandes (pt).
    pub band: f32,
    /// Sprünge je Durchlauf (gerastert wie CSS `steps(30)`).
    pub steps: u32,
    /// Farbe in der Bandmitte. `None`: `theme().foreground` – oder, wenn der Text schon diese Farbe
    /// hat, die Grundfarbe halb zum Hintergrund hin (das Band dunkelt dann ab statt aufzuhellen).
    pub peak: Option<Color>,
}

impl Shimmer {
    /// T3-Werte: 72 pt, 2,2 s, 30 Schritte, Spitze aus dem Theme.
    pub const DEFAULT: Shimmer = Shimmer { period: 2.2, band: 72.0, steps: 30, peak: None };

    /// Gleiches Band mit eigener Spitzenfarbe.
    pub const fn peak(self, c: Color) -> Shimmer {
        Shimmer { peak: Some(c), ..self }
    }

    /// Anteil der Spitzenfarbe (0…1) im Abstand `d` (pt) von der Bandmitte.
    pub fn profile(&self, d: f32) -> f32 {
        // Stützstellen ab der Mitte (Anteil der Bandbreite): 0 → 100 %, 0,15 → 55 %, 0,35 → 12 %, 0,5 → 0.
        const PTS: [(f32, f32); 4] = [(0.0, 1.0), (0.15, 0.55), (0.35, 0.12), (0.5, 0.0)];
        let u = d.abs() / self.band.max(1.0);
        for w in PTS.windows(2) {
            let ((u0, a), (u1, b)) = (w[0], w[1]);
            if u <= u1 {
                return a + (b - a) * ((u - u0) / (u1 - u0));
            }
        }
        0.0
    }

    /// Dauer eines Schritts (s).
    pub fn step_secs(&self) -> f32 {
        self.period.max(0.05) / self.steps.max(1) as f32
    }

    /// Bandmitte (pt ab dem linken Rand) zur Zeit `time` über `width` pt: läuft von `-band/2`
    /// bis `width + band/2`, gerastert auf `steps`.
    pub fn center(&self, time: f32, width: f32) -> f32 {
        let n = self.steps.max(1) as f32;
        let phase = (time / self.period.max(0.05)).rem_euclid(1.0);
        let t = (phase * n).floor() / n;
        -self.band * 0.5 + t * (width + self.band)
    }
}

impl Default for Shimmer {
    fn default() -> Self {
        Shimmer::DEFAULT
    }
}
