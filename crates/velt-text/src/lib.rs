//! # velt-text
//!
//! Text-Engine von Velt: Shaping (Ligaturen, Kerning, Emoji, Fallback-Ketten, Bidi)
//! über cosmic-text, plus ein Layout-Cache, damit Text pro Frame praktisch gratis ist.
//! Glyphen werden einmal gerastert und landen im GPU-Atlas des Renderers; jedes Layout merkt sich
//! die Atlas-Einträge seiner Glyphen je Subpixel-Lage ([`TextLayout::draw_glyphs`]).
//!
//! Schriften kommen vom System (Wahl je Betriebssystem in `families`); Emoji werden nach Unicode
//! mit der farbigen Emoji-Schrift gesetzt (`emoji`). Feature `fallback-font` (Standard) bringt
//! eine eingebaute Ersatzschrift für Systeme ohne passende Schrift mit.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

mod emoji;
mod families;

use cosmic_text::{
    Align, Attrs, Buffer, CacheKey, Family, FeatureTag, FontFeatures, FontSystem, LayoutGlyph, Metrics, Shaping, Style,
    SwashCache, SwashContent, Weight, Wrap, fontdb,
};
use families::Families;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, TryLockError};
use std::time::Instant;
use velt_core::hash::FxHasher;
use velt_core::{FxHashMap, Size};

pub use cosmic_text;

/// Schriftfamilie. Welche installierte Schrift dahintersteht, hängt vom System ab; fehlt eine,
/// springt `Sans` ein.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum FontFamily {
    /// Systemschrift: macOS SF Pro, Windows Segoe UI, Linux Inter/Noto Sans/DejaVu Sans.
    #[default]
    Sans,
    /// Abgerundet: macOS SF Pro Rounded, sonst Nunito (falls installiert).
    Rounded,
    /// Serifen: macOS New York, Windows Georgia, Linux Noto Serif/DejaVu Serif.
    Serif,
    /// Monospace: macOS SF Mono, Windows Cascadia Mono/Consolas, Linux DejaVu Sans Mono/Noto Sans Mono.
    Mono,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    End,
}

/// Ein anders gesetzter Teil des Textes ([`TextSystem::layout_spans`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextSpan {
    /// Byte-Bereich im Text.
    pub range: std::ops::Range<usize>,
    /// Schriftgewicht (400 normal, 600 halbfett); `None` = wie der übrige Text.
    pub weight: Option<u16>,
    /// Zusätzlicher Vorschub hinter jedem Zeichen des Bereichs, in em – Platz, etwa für ein
    /// Symbol, das die App dort zeichnet.
    pub spacing: f32,
    /// Die Zeichen nehmen ihren Platz ein, werden aber nicht gezeichnet (etwa die Klammern um
    /// einen Platzhalter, den die App als Symbol zeigt).
    pub hidden: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: u16,
    pub family: FontFamily,
    /// Zeilenhöhe als Vielfaches der Schriftgröße.
    pub line_height: f32,
    /// Ziffern gleich breit (Tabellen, Zähler wackeln nicht).
    pub tabular: bool,
    pub italic: bool,
    /// Laufweite in em.
    pub tracking: f32,
    pub align: TextAlign,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            size: 14.0,
            weight: 400,
            family: FontFamily::Sans,
            line_height: 1.4,
            tabular: false,
            italic: false,
            tracking: 0.0,
            align: TextAlign::Start,
        }
    }
}

impl TextStyle {
    fn hash_into<H: Hasher>(&self, h: &mut H) {
        self.size.to_bits().hash(h);
        self.weight.hash(h);
        self.family.hash(h);
        self.line_height.to_bits().hash(h);
        self.tabular.hash(h);
        self.italic.hash(h);
        self.tracking.to_bits().hash(h);
        self.align.hash(h);
    }
}

/// Eine gesetzte Glyphe (logische Koordinaten relativ zum Text-Ursprung).
#[derive(Clone, Debug)]
pub struct ShapedGlyph {
    pub glyph: LayoutGlyph,
    /// Grundlinie der Zeile.
    pub line_y: f32,
}

impl ShapedGlyph {
    /// Cache-Key + ganzzahlige physische Position der Glyphe.
    /// `origin_px` = Text-Ursprung in physischen Pixeln (sollte ganzzahlig sein).
    #[inline]
    pub fn physical(&self, origin_px: (f32, f32), scale: f32) -> (CacheKey, i32, i32) {
        let pg = self.glyph.physical(origin_px, scale);
        let baseline = (self.line_y * scale).round() as i32;
        (pg.cache_key, pg.x, baseline + pg.y)
    }
}

#[derive(Clone, Debug)]
pub struct LineInfo {
    pub top: f32,
    pub height: f32,
    pub baseline: f32,
    pub width: f32,
    pub glyphs: std::ops::Range<usize>,
    /// Absoluter Byte-Bereich dieser sichtbaren Zeile im Gesamttext.
    pub start: usize,
    pub end: usize,
    /// Byte-Offset des Absatzes (Glyphen-Indizes sind relativ dazu).
    pub para_start: usize,
}

/// Fertig gesetzter Text – unveränderlich, geteilt über `Arc`.
#[derive(Debug)]
pub struct TextLayout {
    pub size: Size,
    pub glyphs: Vec<ShapedGlyph>,
    pub lines: Vec<LineInfo>,
    pub text_len: usize,
    /// Je Glyphe: nicht zeichnen ([`TextSpan::hidden`]); leer, wenn alle sichtbar sind.
    hidden: Vec<bool>,
    /// Aufgelöste Atlas-Einträge vom letzten Zeichnen (`draw_glyphs`); ändert den Text nicht.
    glyph_cache: Mutex<GlyphCache>,
}

/// Atlas-Eintrag einer Glyphe, wie ihn der Renderer liefert (velt-text kennt den Atlas nicht).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphSprite {
    /// Normierte UV im Atlas (x, y, w, h).
    pub uv: [f32; 4],
    /// Versatz der Bitmap zum Glyphen-Ursprung (physische Pixel, `top` nach oben).
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    /// RGBA (Emoji) statt 8-Bit-Maske.
    pub color: bool,
}

/// Eine Glyphe im Cache eines Layouts.
#[derive(Clone, Copy, Debug)]
struct PlacedGlyph {
    /// Linke obere Ecke der Bitmap in physischen Pixeln, beim Ursprung des Caches.
    x: i32,
    y: i32,
    /// Subpixel-Lage (`x_bin | y_bin << 2`), für die `sprite` aufgelöst ist; `UNRESOLVED`: noch keine.
    bins: u8,
    sprite: Option<GlyphSprite>,
}

impl PlacedGlyph {
    const UNRESOLVED: PlacedGlyph = PlacedGlyph { x: 0, y: 0, bins: u8::MAX, sprite: None };
}

/// Cache der Atlas-Einträge eines Layouts: je Glyphe Eintrag und Subpixel-Lage, dazu Ursprung,
/// Skalierung und Atlas-Generation, für die sie gelten.
#[derive(Debug, Default)]
struct GlyphCache {
    /// Atlas-Generation der Einträge; 0 = ungültig (Atlas-Generationen sind nie 0).
    generation: u64,
    /// Skalierung als Bits – mit der Schriftgröße Teil des `CacheKey`.
    scale: u32,
    /// Text-Ursprung (physische Pixel), zu dem `x`/`y` der Glyphen gehören.
    origin: (f32, f32),
    /// Keine Glyphe hat einen eigenen y-Versatz: die y-Lage folgt dem Ursprung ganzzahlig.
    y_free: bool,
    glyphs: Vec<PlacedGlyph>,
}

impl GlyphCache {
    /// Verschiebung gegenüber dem gespeicherten Ursprung, wenn sie die Glyphen nachweislich nur
    /// ganzzahlig verschiebt – also dieselben Subpixel-Bins und Atlas-Einträge wie bei cosmic-text.
    ///
    /// x: nur bei bitgleichem Ursprung (`mul_add(scale, ox)` rundet je nach `ox` anders).
    /// y: cosmic-text rechnet `trunc((y - y_offset).mul_add(scale, oy))`; ist `y - y_offset`
    /// für alle Glyphen 0 und `oy` ganzzahlig, ergibt das genau `oy` – Bin `Zero`, Lage `oy as i32`.
    fn shift(&self, origin: (f32, f32), scale: f32) -> Option<i32> {
        if origin.0.to_bits() != self.origin.0.to_bits() {
            return None;
        }
        if origin.1.to_bits() == self.origin.1.to_bits() {
            return Some(0);
        }
        // Ganzzahlig und exakt darstellbar (NaN scheitert am Vergleich).
        let whole = |v: f32| v.trunc() == v && v.abs() < 16_777_216.0;
        (self.y_free && scale.is_finite() && whole(origin.1) && whole(self.origin.1))
            .then(|| origin.1 as i32 - self.origin.1 as i32)
    }
}

impl TextLayout {
    fn new(size: Size, glyphs: Vec<ShapedGlyph>, lines: Vec<LineInfo>, text_len: usize) -> Self {
        Self { size, glyphs, lines, text_len, hidden: Vec::new(), glyph_cache: Mutex::default() }
    }

    /// Glyphe `i` wird nicht gezeichnet ([`TextSpan::hidden`]).
    #[inline]
    pub fn is_hidden(&self, i: usize) -> bool {
        self.hidden.get(i).copied().unwrap_or(false)
    }

    /// Zeichnet die Glyphen: `draw(x, y, eintrag)` mit der linken oberen Ecke der Bitmap in
    /// physischen Pixeln, genau wie [`ShapedGlyph::physical`] und `resolve` sie ergeben.
    ///
    /// `resolve` liefert den Atlas-Eintrag zu einem `CacheKey` (rastert bei Bedarf). Das Layout
    /// merkt sich die Einträge je Glyphe und Subpixel-Lage: Wird es bei gleicher Skalierung und
    /// gleicher `atlas_generation` wieder gezeichnet, fragt es `resolve` nur noch für Glyphen, deren
    /// Subpixel-Bin sich geändert hat – bei rein ganzzahliger Verschiebung (Scrollen, derselbe
    /// Ursprung) rechnet es gar keine `CacheKey` mehr aus. Die Bins kommen immer aus cosmic-text
    /// selbst; das Ergebnis ist Glyphe für Glyphe dasselbe wie ohne Cache.
    ///
    /// `atlas_generation` muss sich ändern, sobald `resolve` für einen Schlüssel etwas anderes liefern
    /// kann (Atlas geleert, Eintrag fand keinen Platz) – siehe `GlyphAtlas::generation` in
    /// velt-render. 0 schaltet den Cache ab.
    pub fn draw_glyphs(
        &self,
        origin_px: (f32, f32),
        scale: f32,
        atlas_generation: u64,
        mut resolve: impl FnMut(CacheKey) -> Option<GlyphSprite>,
        mut draw: impl FnMut(i32, i32, &GlyphSprite),
    ) {
        let mut cache = match self.glyph_cache.try_lock() {
            Ok(cache) => cache,
            Err(TryLockError::Poisoned(p)) => {
                // Ein Abbruch mitten im Füllen: Inhalt verwerfen (er ist ohnehin als ungültig markiert).
                self.glyph_cache.clear_poison();
                let mut cache = p.into_inner();
                *cache = GlyphCache::default();
                cache
            }
            Err(TryLockError::WouldBlock) => {
                // Zeichnet ein anderer Thread gerade dasselbe Layout: ohne Cache.
                for (i, g) in self.glyphs.iter().enumerate() {
                    if self.is_hidden(i) {
                        continue;
                    }
                    let (key, x, y) = g.physical(origin_px, scale);
                    if let Some(s) = resolve(key) {
                        draw(x + s.left, y - s.top, &s);
                    }
                }
                return;
            }
        };
        let valid = atlas_generation != 0
            && cache.generation == atlas_generation
            && cache.scale == scale.to_bits()
            && cache.glyphs.len() == self.glyphs.len();
        if valid {
            if let Some(dy) = cache.shift(origin_px, scale) {
                for (i, p) in cache.glyphs.iter().enumerate() {
                    if let Some(s) = &p.sprite
                        && !self.is_hidden(i)
                    {
                        draw(p.x, p.y + dy, s);
                    }
                }
                return;
            }
        } else {
            cache.glyphs.clear();
            cache.glyphs.resize(self.glyphs.len(), PlacedGlyph::UNRESOLVED);
        }
        // Bis zum Ende des Durchlaufs ungültig: bricht er ab, bleibt kein halber Stand stehen.
        cache.generation = 0;
        let mut y_free = true;
        for (i, (g, p)) in self.glyphs.iter().zip(cache.glyphs.iter_mut()).enumerate() {
            let (key, x, y) = g.physical(origin_px, scale);
            let bins = key.x_bin as u8 | (key.y_bin as u8) << 2;
            if p.bins != bins {
                // Neu oder andere Subpixel-Lage; alles andere am `CacheKey` hängt nur an Glyphe und Skalierung.
                p.sprite = resolve(key);
                p.bins = bins;
            }
            y_free &= g.glyph.y - g.glyph.font_size * g.glyph.y_offset == 0.0;
            if let Some(s) = &p.sprite {
                (p.x, p.y) = (x + s.left, y - s.top);
                if !self.is_hidden(i) {
                    draw(p.x, p.y, s);
                }
            }
        }
        cache.generation = atlas_generation;
        cache.scale = scale.to_bits();
        cache.origin = origin_px;
        cache.y_free = y_free;
    }

    /// x-Position eines Cursors vor Byte-Index `idx` (erste Zeile, LTR).
    pub fn caret_x(&self, idx: usize) -> f32 {
        for g in &self.glyphs {
            if g.glyph.start >= idx {
                return g.glyph.x;
            }
        }
        self.glyphs.last().map(|g| g.glyph.x + g.glyph.w).unwrap_or(0.0)
    }

    /// Byte-Index der Cursorposition, die `x` am nächsten liegt.
    pub fn hit_index(&self, x: f32) -> usize {
        for g in &self.glyphs {
            if x < g.glyph.x + g.glyph.w * 0.5 {
                return g.glyph.start;
            }
        }
        self.text_len
    }

    /// Index der sichtbaren Zeile, in der der Cursor vor Byte-Index `idx` steht.
    pub fn line_of(&self, idx: usize) -> usize {
        let mut best = 0;
        for (i, l) in self.lines.iter().enumerate() {
            if idx >= l.start {
                best = i;
            }
            if idx < l.end {
                break;
            }
        }
        best
    }

    /// Cursor-Position (mehrzeilig): `(x, Zeilen-Oberkante, Zeilenhöhe)`.
    pub fn caret(&self, idx: usize) -> (f32, f32, f32) {
        let Some(line) = self.lines.get(self.line_of(idx)) else {
            return (0.0, 0.0, self.size.h);
        };
        let mut x = None;
        for g in &self.glyphs[line.glyphs.clone()] {
            if line.para_start + g.glyph.start >= idx {
                x = Some(g.glyph.x);
                break;
            }
        }
        let x =
            x.unwrap_or_else(|| self.glyphs[line.glyphs.clone()].last().map(|g| g.glyph.x + g.glyph.w).unwrap_or(0.0));
        (x, line.top, line.height)
    }

    /// x-Position von Byte-Index `idx` innerhalb der sichtbaren Zeile `li` (für Auswahl-Rechtecke).
    pub fn x_in_line(&self, li: usize, idx: usize) -> f32 {
        let Some(line) = self.lines.get(li) else { return 0.0 };
        let gl = &self.glyphs[line.glyphs.clone()];
        for g in gl {
            if line.para_start + g.glyph.start >= idx {
                return g.glyph.x;
            }
        }
        gl.last().map(|g| g.glyph.x + g.glyph.w).unwrap_or(0.0)
    }

    /// Byte-Index für einen Punkt (mehrzeilig, relativ zur Text-Oberkante links).
    pub fn hit_point(&self, x: f32, y: f32) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let li = self.lines.iter().position(|l| y < l.top + l.height).unwrap_or(self.lines.len() - 1);
        self.hit_in_line(li, x)
    }

    /// Byte-Index in Zeile `li`, der `x` am nächsten liegt.
    pub fn hit_in_line(&self, li: usize, x: f32) -> usize {
        let Some(line) = self.lines.get(li) else { return self.text_len };
        for g in &self.glyphs[line.glyphs.clone()] {
            if x < g.glyph.x + g.glyph.w * 0.5 {
                return line.para_start + g.glyph.start;
            }
        }
        line.end
    }
}

/// Gerasterte Glyphe (8-Bit-Maske oder RGBA für Emoji).
pub struct RasterGlyph {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub color: bool,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TextStats {
    pub hits: u32,
    pub misses: u32,
    pub cached: usize,
    pub shape_us: u64,
}

/// Untergrenze für das Sofort-Aufräumen des Layout-Caches (Einträge).
const CACHE_TRIM_MIN: usize = 4096;

pub struct TextSystem {
    fonts: FontSystem,
    swash: SwashCache,
    cache: FxHashMap<u64, (Arc<TextLayout>, u64)>,
    frame: u64,
    /// Ab dieser Größe räumt `end_frame` sofort auf (statt nur alle 240 Frames).
    trim_at: usize,
    families: Families,
    pub stats: TextStats,
    pub load_ms: f32,
    full: bool,
}

fn system_locale() -> String {
    std::env::var("LANG")
        .ok()
        .and_then(|l| l.split('.').next().map(|s| s.replace('_', "-")))
        .filter(|l| !l.is_empty() && l != "C")
        .unwrap_or_else(|| "en-US".to_string())
}

impl Default for TextSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl TextSystem {
    /// Lädt ALLE Systemschriften (langsam, ~200 ms) – für vollständigen Fallback.
    pub fn new() -> Self {
        let t = Instant::now();
        let fonts = FontSystem::new();
        let full = fonts.db().len() > 32;
        Self::from_font_system(fonts, t, full)
    }

    /// Schnellstart: nur die Kernschriften (System, Rounded, Serif, Mono, Emoji, Symbole) –
    /// macOS und Windows; sonst alle Systemschriften wie [`TextSystem::new`].
    /// Den vollen Fallback lädt man mit [`TextSystem::load_system_db`] im Hintergrund nach.
    pub fn new_fast() -> Self {
        let t = Instant::now();
        let Some(core) = families::core_font_files() else { return Self::new() };
        let mut db = fontdb::Database::new();
        for p in &core {
            let _ = db.load_font_file(p);
        }
        let fonts = FontSystem::new_with_locale_and_db(system_locale(), db);
        Self::from_font_system(fonts, t, false)
    }

    /// Lädt die Schriften der häufigsten Stile schon einmal: Dateien lesen und zerlegen,
    /// Schrift-Treffer je Gewicht, Shaping und je Schnitt eine gerasterte Glyphe. Für den
    /// Schrift-Thread beim Start – der erste Frame im UI-Thread findet alles fertig vor.
    /// Layout-Cache und Statistik bleiben unberührt; gesetzt wird damit nichts anders.
    pub fn warm_up(&mut self) {
        let sample = "Velt Aa 0123456789";
        for (family, weight) in
            [(FontFamily::Sans, 400), (FontFamily::Sans, 500), (FontFamily::Sans, 600), (FontFamily::Sans, 700)]
                .into_iter()
                .chain([(FontFamily::Mono, 400)])
        {
            let layout = self.layout(sample, &TextStyle { family, weight, ..Default::default() }, None);
            if let Some(g) = layout.glyphs.first() {
                let (key, _, _) = g.physical((0.0, 0.0), 2.0);
                let _ = self.rasterize(key);
            }
        }
        self.cache.clear();
        self.stats = TextStats::default();
    }

    /// Vollständige System-Schriftdatenbank bauen (in einem Hintergrund-Thread aufrufen).
    pub fn load_system_db() -> fontdb::Database {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        db
    }

    /// Mit fertiger Schriftdatenbank und fester Sprache für den Schrift-Fallback (statt `LANG`) –
    /// reproduzierbar, z. B. für UI-Tests: Datenbank einmal laden, je Test klonen.
    pub fn with_db(db: fontdb::Database, locale: &str) -> Self {
        let t = Instant::now();
        let full = db.len() > 32;
        Self::from_font_system(FontSystem::new_with_locale_and_db(locale.to_string(), db), t, full)
    }

    /// Fallback-Schriften einmischen. Bestehende Font-IDs bleiben gültig → der
    /// Glyphen-Atlas bleibt warm; nur Text-Layouts werden mit vollem Fallback neu gesetzt.
    pub fn merge_fonts(&mut self, extra: fontdb::Database) -> usize {
        let key = |f: &fontdb::FaceInfo| match &f.source {
            fontdb::Source::File(p) | fontdb::Source::SharedFile(p, _) => Some((p.clone(), f.index)),
            _ => None,
        };
        let existing: std::collections::HashSet<_> = self.fonts.db().faces().filter_map(key).collect();
        let db = self.fonts.db_mut();
        let mut added = 0;
        for face in extra.faces() {
            if key(face).is_some_and(|k| !existing.contains(&k)) {
                db.push_face_info(face.clone());
                added += 1;
            }
        }
        if added > 0 {
            self.families = Families::resolve(self.fonts.db());
        }
        self.cache.clear();
        self.full = true;
        added
    }

    /// Ein zweites Textsystem für ein weiteres Fenster: dieselbe Schriftdatenbank (geklont, die
    /// Schriftdaten selbst sind geteilt) und damit dieselben Font-IDs – der Glyphen-Atlas des
    /// gemeinsamen Renderers passt für beide. Layout-Cache und Shaping-Zustand sind eigene.
    ///
    /// Kommen später Fallback-Schriften dazu ([`TextSystem::merge_fonts`]), müssen alle Textsysteme
    /// dieselbe Datenbank in derselben Reihenfolge einmischen, damit die IDs gleich bleiben.
    pub fn fork(&self) -> TextSystem {
        let t = Instant::now();
        let fonts = FontSystem::new_with_locale_and_db(self.fonts.locale().to_string(), self.fonts.db().clone());
        Self::from_parts(fonts, self.families.clone(), self.full, t)
    }

    /// Ist die vollständige Fallback-Datenbank geladen?
    pub fn has_full_fonts(&self) -> bool {
        self.full
    }

    /// `full`: die Datenbank enthält schon alle Systemschriften (kein Nachladen im Hintergrund).
    #[cfg_attr(not(feature = "fallback-font"), allow(unused_mut))]
    fn from_font_system(mut fonts: FontSystem, t: Instant, full: bool) -> Self {
        #[cfg(feature = "fallback-font")]
        families::add_builtin(fonts.db_mut());
        let families = Families::resolve(fonts.db());
        families::warn_once(families.text);
        Self::from_parts(fonts, families, full, t)
    }

    fn from_parts(fonts: FontSystem, families: Families, full: bool, t: Instant) -> Self {
        Self {
            fonts,
            swash: SwashCache::new(),
            cache: FxHashMap::default(),
            frame: 0,
            trim_at: CACHE_TRIM_MIN,
            families,
            stats: TextStats::default(),
            load_ms: t.elapsed().as_secs_f32() * 1000.0,
            full,
        }
    }

    pub fn family_name(&self, f: FontFamily) -> &str {
        &self.families.names[f as usize]
    }

    /// Farbige Emoji-Schrift, mit der Emoji gesetzt werden (`None`: keine installiert).
    pub fn emoji_family(&self) -> Option<&str> {
        self.families.emoji.as_ref().map(|(name, _)| name.as_str())
    }

    pub fn font_count(&self) -> usize {
        self.fonts.db().len()
    }

    /// Setzt Text (gecacht). `max_width` = Umbruchbreite in pt.
    pub fn layout(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> Arc<TextLayout> {
        self.layout_spans(text, style, max_width, &[])
    }

    /// Wie [`layout`](Self::layout), aber Teile des Textes anders gesetzt (`spans`: fetter,
    /// mit Platz dahinter, unsichtbar). Bereiche außerhalb des Textes oder mitten in einem Zeichen zählen nicht.
    pub fn layout_spans(
        &mut self,
        text: &str,
        style: &TextStyle,
        max_width: Option<f32>,
        spans: &[TextSpan],
    ) -> Arc<TextLayout> {
        let spans: Vec<&TextSpan> = spans
            .iter()
            .filter(|s| {
                s.range.start < s.range.end
                    && s.range.end <= text.len()
                    && text.is_char_boundary(s.range.start)
                    && text.is_char_boundary(s.range.end)
            })
            .collect();
        let key = {
            let mut h = FxHasher::default();
            text.hash(&mut h);
            style.hash_into(&mut h);
            max_width.map(f32::to_bits).hash(&mut h);
            for s in &spans {
                (s.range.start, s.range.end, s.weight, s.spacing.to_bits(), s.hidden).hash(&mut h);
            }
            h.finish()
        };
        if let Some(e) = self.cache.get_mut(&key) {
            e.1 = self.frame;
            self.stats.hits += 1;
            return e.0.clone();
        }
        self.stats.misses += 1;
        let t = Instant::now();

        let line_h = (style.size * style.line_height).round().max(1.0);
        if self.fonts.db().is_empty() {
            // Ganz ohne Schrift bricht cosmic-text ab („no default font found“): lieber leerer Text
            // (gemeldet in `families::warn_once`) als ein Absturz.
            let layout = Arc::new(TextLayout::new(Size::new(0.0, line_h), Vec::new(), Vec::new(), text.len()));
            self.cache.insert(key, (layout.clone(), self.frame));
            return layout;
        }
        let mut buffer = Buffer::new_empty(Metrics::new(style.size, line_h));
        buffer.set_size(max_width, None);
        buffer.set_wrap(if max_width.is_some() { Wrap::WordOrGlyph } else { Wrap::None });
        let mut attrs =
            Attrs::new().family(Family::Name(&self.families.names[style.family as usize])).weight(Weight(style.weight));
        if style.italic {
            attrs = attrs.style(Style::Italic);
        }
        if style.tracking != 0.0 {
            attrs = attrs.letter_spacing(style.tracking);
        }
        if style.tabular {
            let mut f = FontFeatures::new();
            f.enable(FeatureTag::new(b"tnum"));
            attrs = attrs.font_features(f);
        }
        let align = match style.align {
            TextAlign::Start => None,
            TextAlign::Center => Some(Align::Center),
            TextAlign::End => Some(Align::End),
        };
        let emoji_runs = if self.families.emoji.is_some() { emoji::emoji_runs(text) } else { Vec::new() };
        // Nur Bereiche, die anders gesetzt werden, teilen den Text (`hidden` ändert nur das Zeichnen).
        let styled: Vec<&TextSpan> = spans.iter().copied().filter(|s| s.weight.is_some() || s.spacing != 0.0).collect();
        if emoji_runs.is_empty() && styled.is_empty() {
            buffer.set_text(text, &attrs, Shaping::Advanced, align);
        } else {
            // Abschnitte zwischen allen Grenzen (Emoji, `spans`), jeder mit seinen Attributen.
            let mut cuts: Vec<usize> = vec![0, text.len()];
            cuts.extend(emoji_runs.iter().flat_map(|r| [r.start, r.end]));
            cuts.extend(styled.iter().flat_map(|s| [s.range.start, s.range.end]));
            cuts.sort_unstable();
            cuts.dedup();
            let mut parts = Vec::with_capacity(cuts.len());
            for w in cuts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let mut at = attrs.clone();
                // Alle Bereiche über dem Abschnitt zählen (fett und mit Platz dahinter geht zusammen).
                let mut spacing = 0.0;
                for s in styled.iter().filter(|s| s.range.start <= a && b <= s.range.end) {
                    if let Some(wt) = s.weight {
                        at = at.weight(Weight(wt));
                    }
                    spacing += s.spacing;
                }
                if spacing != 0.0 {
                    at = at.letter_spacing(style.tracking + spacing);
                }
                if let Some((family, weight)) = &self.families.emoji
                    && emoji_runs.iter().any(|r| r.start <= a && b <= r.end)
                {
                    // Emoji ausdrücklich mit der Farbschrift setzen, im Gewicht der Schrift (sonst
                    // gilt sie bei Fett nicht als Treffer) und aufrecht – sonst gewinnt eine
                    // Textschrift mit einfarbiger Glyphe (Linux: DejaVu Sans für `⚡`).
                    at = at.family(Family::Name(family)).weight(Weight(*weight)).style(Style::Normal);
                }
                parts.push((&text[a..b], at));
            }
            buffer.set_rich_text(parts, &attrs, Shaping::Advanced, align);
        }
        buffer.shape_until_scroll(&mut self.fonts, false);

        // Absatz-Anfänge (cosmic-text zählt Glyphen-Bytes je Absatz ab 0).
        let mut para_starts = vec![0usize];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                para_starts.push(i + 1);
            }
        }
        let para_end = |li: usize| para_starts.get(li + 1).map(|n| n - 1).unwrap_or(text.len());
        let mut glyphs = Vec::new();
        let mut hidden = Vec::new();
        let hide: Vec<&std::ops::Range<usize>> = spans.iter().filter(|s| s.hidden).map(|s| &s.range).collect();
        let mut lines: Vec<LineInfo> = Vec::new();
        let (mut w, mut h) = (0.0f32, 0.0f32);
        for run in buffer.layout_runs() {
            let start = glyphs.len();
            glyphs.extend(run.glyphs.iter().map(|g| ShapedGlyph { glyph: g.clone(), line_y: run.line_y }));
            let ps = para_starts.get(run.line_i).copied().unwrap_or(0);
            if !hide.is_empty() {
                hidden.extend(run.glyphs.iter().map(|g| hide.iter().any(|r| r.contains(&(ps + g.start)))));
            }
            let (ls, le) = if run.glyphs.is_empty() {
                (ps, ps)
            } else {
                let a = run.glyphs.iter().map(|g| g.start).min().unwrap_or(0);
                let b = run.glyphs.iter().map(|g| g.end).max().unwrap_or(0);
                (ps + a, (ps + b).min(para_end(run.line_i)))
            };
            // Folgezeile desselben Absatzes: Ende der vorigen ist ihr Anfang (kein Loch).
            if let Some(prev) = lines.last_mut()
                && prev.para_start == ps
                && !run.glyphs.is_empty()
            {
                prev.end = prev.end.min(ls);
            }
            let le = if run.glyphs.is_empty() { ps } else { le.max(ls) };
            lines.push(LineInfo {
                top: run.line_top,
                height: run.line_height,
                baseline: run.line_y,
                width: run.line_w,
                glyphs: start..glyphs.len(),
                start: ls,
                end: if para_end(run.line_i) == le || run.glyphs.is_empty() {
                    para_end(run.line_i).max(ls)
                } else {
                    le
                },
                para_start: ps,
            });
            w = w.max(run.line_w);
            h = h.max(run.line_top + run.line_height);
        }
        if lines.is_empty() {
            h = line_h;
        }
        let mut layout = TextLayout::new(Size::new(w.ceil(), h.ceil()), glyphs, lines, text.len());
        layout.hidden = hidden;
        let layout = Arc::new(layout);
        self.stats.shape_us += t.elapsed().as_micros() as u64;
        self.cache.insert(key, (layout.clone(), self.frame));
        layout
    }

    /// Rastert eine Glyphe (einmalig – danach liegt sie im Atlas).
    pub fn rasterize(&mut self, key: CacheKey) -> Option<RasterGlyph> {
        let img = self.swash.get_image_uncached(&mut self.fonts, key)?;
        let (color, data) = match img.content {
            SwashContent::Mask => (false, img.data),
            SwashContent::Color => (true, img.data),
            SwashContent::SubpixelMask => {
                (false, img.data.as_chunks::<4>().0.iter().map(|p| p[0].max(p[1]).max(p[2])).collect())
            }
        };
        Some(RasterGlyph {
            left: img.placement.left,
            top: img.placement.top,
            width: img.placement.width,
            height: img.placement.height,
            color,
            data,
        })
    }

    /// Frame-Ende: Statistik + alte Einträge verwerfen.
    ///
    /// Verworfen wird nur, was 600 Frames lang nicht abgefragt wurde *und* von niemandem mehr
    /// gehalten wird. Layouts des aktuellen Baums bleiben – auch wenn lange nur gezeichnet
    /// (gescrollt, gehovert) wurde: sonst müsste der nächste Rebuild alles neu setzen. Großer
    /// Cache: aufgeräumt wird erst, wenn er sich seit dem letzten Mal verdoppelt hat, nicht jeden Frame.
    pub fn end_frame(&mut self) {
        self.frame += 1;
        if self.cache.len() > self.trim_at || self.frame.is_multiple_of(240) {
            let f = self.frame;
            self.cache.retain(|_, (layout, last)| f - *last < 600 || Arc::strong_count(layout) > 1);
            self.trim_at = (self.cache.len() * 2).max(CACHE_TRIM_MIN);
        }
        self.stats.cached = self.cache.len();
    }

    pub fn reset_stats(&mut self) {
        self.stats.hits = 0;
        self.stats.misses = 0;
        self.stats.shape_us = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Das Aufwärmen im Schrift-Thread darf nichts anders setzen oder rastern – und keinen
    /// Eintrag im Layout-Cache oder in der Statistik hinterlassen.
    #[test]
    fn warm_up_changes_nothing_visible() {
        let mut cold = TextSystem::new_fast();
        let mut warm = TextSystem::new_fast();
        warm.warm_up();
        assert_eq!((warm.cache.len(), warm.stats.misses, warm.stats.hits), (0, 0, 0));
        assert_eq!(warm.has_full_fonts(), cold.has_full_fonts());
        for (text, style) in [
            ("Velt Aa 0123456789", TextStyle::default()),
            ("Fett und größer", TextStyle { weight: 700, size: 22.0, ..Default::default() }),
            ("let x = 42;", TextStyle { family: FontFamily::Mono, ..Default::default() }),
        ] {
            let (a, b) = (cold.layout(text, &style, None), warm.layout(text, &style, None));
            assert_eq!(a.size, b.size, "{text}");
            assert_eq!(a.glyphs.len(), b.glyphs.len(), "{text}");
            for (ga, gb) in a.glyphs.iter().zip(&b.glyphs) {
                let ((ka, xa, ya), (kb, xb, yb)) = (ga.physical((0.0, 0.0), 2.0), gb.physical((0.0, 0.0), 2.0));
                assert_eq!((ka, xa, ya), (kb, xb, yb), "{text}");
                let (ra, rb) = (cold.rasterize(ka), warm.rasterize(kb));
                assert_eq!(
                    ra.map(|r| (r.left, r.top, r.width, r.height, r.data)),
                    rb.map(|r| (r.left, r.top, r.width, r.height, r.data))
                );
            }
        }
    }

    #[test]
    fn layout_is_cached_and_measures() {
        let fast = TextSystem::new_fast();
        eprintln!("Schnellstart: {} Schriften in {:.1} ms", fast.font_count(), fast.load_ms);
        let mut ts = TextSystem::new();
        let [sans, rounded, serif, mono] = &ts.families.names;
        eprintln!(
            "Schriften: {} in {:.0} ms | Sans={sans} Rounded={rounded} Serif={serif} Mono={mono} Emoji={:?}",
            ts.font_count(),
            ts.load_ms,
            ts.emoji_family(),
        );
        let style = TextStyle { size: 16.0, ..Default::default() };
        let a = ts.layout("Velt – 120 FPS 🚀", &style, None);
        assert!(a.size.w > 50.0 && a.size.h >= 16.0);
        let b = ts.layout("Velt – 120 FPS 🚀", &style, None);
        assert!(Arc::ptr_eq(&a, &b));
        let wrapped = ts.layout("Ein längerer Absatz, der umbrechen muss, weil er nicht passt.", &style, Some(120.0));
        assert!(wrapped.lines.len() > 1);
        // Mehrzeilig: Absätze + Umbruch → Cursor-Positionen und Treffer stimmen absolut.
        let src = "Erste Zeile\nzweite\n\nvierte Zeile ist etwas länger und bricht um";
        let ml = ts.layout(src, &TextStyle::default(), Some(120.0));
        assert!(ml.lines.len() >= 5, "{:?}", ml.lines.iter().map(|l| (l.start, l.end)).collect::<Vec<_>>());
        let zweite = src.find("zweite").unwrap();
        let (_, top2, _) = ml.caret(zweite);
        assert!(top2 > 0.0);
        assert_eq!(ml.line_of(zweite), 1);
        let leer = src.find("\n\n").unwrap() + 1;
        assert_eq!(ml.line_of(leer), 2, "leere Zeile hat eigene Position");
        let (x2, y2, h2) = ml.caret(zweite + 3);
        assert_eq!(ml.hit_point(x2 + 0.1, y2 + h2 * 0.5), zweite + 3);
        assert_eq!(ml.hit_point(999.0, 999.0), src.len());
        let t = Instant::now();
        for i in 0..200 {
            ts.layout(&format!("Zeile {i}"), &style, None);
        }
        eprintln!("200 neue Strings gesetzt in {:?}", t.elapsed());
        let t = Instant::now();
        for i in 0..200 {
            ts.layout(&format!("Zeile {i}"), &style, None);
        }
        eprintln!("200 gecachte Strings in {:?}", t.elapsed());
        let (key, _, _) = a.glyphs[0].physical((0.0, 0.0), 2.0);
        assert!(ts.rasterize(key).is_some());
    }

    #[test]
    fn held_layouts_survive_long_paint_only_phases() {
        let mut ts = TextSystem::new_fast();
        let style = TextStyle::default();
        let held = ts.layout("bleibt im Baum", &style, None);
        drop(ts.layout("nur kurz gebraucht", &style, None));
        // Lange nur gezeichnet (Scrollen, Hover): kein Layout fragt den Cache ab.
        for _ in 0..1000 {
            ts.end_frame();
        }
        let misses = ts.stats.misses;
        assert!(Arc::ptr_eq(&held, &ts.layout("bleibt im Baum", &style, None)), "gehaltenes Layout verworfen");
        assert_eq!(ts.stats.misses, misses);
        ts.layout("nur kurz gebraucht", &style, None);
        assert_eq!(ts.stats.misses, misses + 1, "ungenutztes Layout bleibt ewig im Cache");
    }

    #[test]
    fn text_system_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<TextSystem>();
    }

    /// Atlas-Ersatz: jeder `CacheKey` bekommt einen eigenen festen Eintrag (Versatz, Größe und UV aus
    /// seinem Hash) – ein falscher Subpixel-Bin fiele sofort auf. Manche Schlüssel haben keine Bitmap.
    /// `salt` steht für den Atlas-Inhalt: nach dem Leeren liegen dieselben Glyphen woanders.
    fn fake_sprite(key: CacheKey, salt: u64) -> Option<GlyphSprite> {
        let h = velt_core::combine(velt_core::hash_of(&key), salt);
        (!h.is_multiple_of(13)).then(|| GlyphSprite {
            uv: [(h % 997) as f32 / 997.0, ((h >> 10) % 991) as f32 / 991.0, 0.01, 0.02],
            left: ((h >> 20) % 5) as i32 - 2,
            top: ((h >> 24) % 20) as i32,
            width: 1 + ((h >> 30) % 30) as u32,
            height: 1 + ((h >> 36) % 30) as u32,
            color: (h >> 42).is_multiple_of(2),
        })
    }

    /// `layout_spans`: fett verbreitert, `spacing` schafft Platz hinter dem Zeichen, `hidden`
    /// behält den Platz, zeichnet aber nicht – auch nicht aus dem Cache.
    #[test]
    fn spans_set_bold_spacing_and_hidden() {
        let mut ts = TextSystem::new_fast();
        let style = TextStyle { size: 14.0, ..Default::default() };
        let text = "an [bild.png] weiter";
        let (a, b) = (text.find('[').unwrap(), text.find(']').unwrap() + 1);
        let plain = ts.layout(text, &style, None);
        let spans = [
            TextSpan { range: a..b, weight: Some(600), ..TextSpan::default() },
            TextSpan { range: a..a + 1, spacing: 1.0, hidden: true, ..TextSpan::default() },
            TextSpan { range: b - 1..b, hidden: true, ..TextSpan::default() },
        ];
        let chip = ts.layout_spans(text, &style, None, &spans);
        let slot = |l: &TextLayout| l.caret_x(a + 1) - l.caret_x(a);
        assert!(slot(&chip) >= slot(&plain) + 13.0, "1 em Platz hinter „[“");
        // Halbfett gesetzt (wie breit das wird, hängt an der Schrift).
        let weight =
            |l: &TextLayout, i: usize| l.glyphs.iter().find(|g| g.glyph.start == i).map(|g| g.glyph.font_weight.0);
        assert_eq!(
            (weight(&chip, a + 1), weight(&chip, b + 1), weight(&plain, a + 1)),
            (Some(600), Some(400), Some(400))
        );
        let hidden: Vec<usize> = (0..chip.glyphs.len()).filter(|&i| chip.is_hidden(i)).collect();
        assert_eq!(hidden.iter().map(|&i| chip.glyphs[i].glyph.start).collect::<Vec<_>>(), vec![a, b - 1]);
        assert!((0..plain.glyphs.len()).all(|i| !plain.is_hidden(i)));
        // Gezeichnet wird alles außer den beiden – beim ersten Mal und aus dem Cache.
        for _ in 0..2 {
            let (drawn, _) = cached(&chip, (0.0, 0.0), 2.0, 7, 1);
            let visible = (0..chip.glyphs.len()).filter(|&i| {
                !chip.is_hidden(i) && fake_sprite(chip.glyphs[i].physical((0.0, 0.0), 2.0).0, 1).is_some()
            });
            assert_eq!(drawn.len(), visible.count());
        }
        // Ohne Bereiche dasselbe Layout wie `layout` (gleicher Cache-Eintrag).
        assert!(Arc::ptr_eq(&ts.layout_spans(text, &style, None, &[]), &plain));
    }

    type Drawn = Vec<(i32, i32, GlyphSprite)>;

    /// Ohne Cache: je Glyphe `CacheKey` und Lage von cosmic-text, Eintrag aus dem Atlas.
    fn uncached(layout: &TextLayout, origin: (f32, f32), scale: f32, salt: u64) -> Drawn {
        let place = |g: &ShapedGlyph| {
            let (key, x, y) = g.physical(origin, scale);
            fake_sprite(key, salt).map(|s| (x + s.left, y - s.top, s))
        };
        layout.glyphs.iter().filter_map(place).collect()
    }

    /// Über den Cache des Layouts; zählt die Atlas-Anfragen.
    fn cached(layout: &TextLayout, origin: (f32, f32), scale: f32, generation: u64, salt: u64) -> (Drawn, usize) {
        let (mut out, mut asked) = (Vec::new(), 0);
        let resolve = |key| {
            asked += 1;
            fake_sprite(key, salt)
        };
        layout.draw_glyphs(origin, scale, generation, resolve, |x, y, s| out.push((x, y, *s)));
        (out, asked)
    }

    /// Kopie eines Layouts, deren Glyphen zusätzlich senkrecht versetzt sind (wie Diakritika über
    /// GPOS): dann hängt die y-Lage nicht mehr ganzzahlig am Ursprung.
    fn with_y_offsets(l: &TextLayout) -> TextLayout {
        let mut glyphs = l.glyphs.clone();
        for (i, g) in glyphs.iter_mut().enumerate() {
            g.glyph.y_offset = [0.0, 0.0371, -0.113, 0.25][i % 4];
        }
        TextLayout::new(l.size, glyphs, l.lines.clone(), l.text_len)
    }

    /// Der Cache muss genau dieselben Subpixel-Bins treffen wie cosmic-text – sonst ändern sich
    /// Pixel. Geprüft gegen den Weg ohne Cache, Glyphe für Glyphe, bei krummen Skalierungen und
    /// Ursprüngen: gebrochen, negativ (Text oberhalb des Fensters), um null herum und so groß, dass
    /// `mul_add` je nach Ursprung anders rundet (ab 2²² nur noch halbe Pixel).
    #[test]
    fn cached_glyph_placement_matches_cosmic_text_at_fractional_offsets() {
        let mut ts = TextSystem::new_fast();
        let style = TextStyle { size: 13.0, ..Default::default() };
        let mut layouts = vec![
            ts.layout("Velt – 120 FPS, schnell & genau: Wolf 0123456789", &style, None),
            ts.layout(
                "Ein längerer Absatz mit Umbruch, damit mehrere Zeilen entstehen.\nZweiter Absatz.",
                &TextStyle { size: 15.5, line_height: 1.37, ..Default::default() },
                Some(173.3),
            ),
            ts.layout("Start 🚀 und Strom ⚡ – Tiếng Việt, ﬁ ﬂ", &style, None),
            ts.layout(
                "kursiv und gesperrt",
                &TextStyle { italic: true, tracking: 0.037, weight: 600, family: FontFamily::Mono, ..style },
                None,
            ),
        ];
        let offset = Arc::new(with_y_offsets(&layouts[0]));
        layouts.push(offset);
        let origins: &[(f32, f32)] = &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 17.0),
            (0.0, -3.0),
            (0.0, -41.0),
            (0.0, 1_234_567.0),
            (3.0, 1_234_567.0),
            (3.0, 1_234_568.0),
            (0.3, 5.0),
            (0.3, 5.7),
            (0.125, -0.125),
            (-0.375, 0.875),
            (-0.625, -2.5),
            (101.0, 9.0),
            (101.0, -9.0),
            (4_194_304.0, 12.0),
            (4_194_305.0, 12.0),
            (8_388_609.0, 13.0),
            (16_777_215.0, 2.0),
            (-1000.625, -1000.375),
            (-7.0, 33.0),
            (-7.0, 34.0),
        ];
        for (li, layout) in layouts.iter().enumerate() {
            assert!(!layout.glyphs.is_empty());
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
                for &origin in origins {
                    let (got, _) = cached(layout, origin, scale, 7, 1);
                    assert_eq!(
                        got,
                        uncached(layout, origin, scale, 1),
                        "Layout {li}, Skalierung {scale}, Ursprung {origin:?}"
                    );
                }
            }
        }
        // Gleicher Ursprung und ganzzahliges Scrollen: kein einziger `CacheKey` mehr.
        let plain = &layouts[0];
        cached(plain, (12.0, 30.0), 2.0, 7, 1);
        for oy in [30.0, 31.0, -200.0, 4000.0] {
            let (got, asked) = cached(plain, (12.0, oy), 2.0, 7, 1);
            assert_eq!(asked, 0, "Scrollen auf {oy} fragt den Atlas");
            assert_eq!(got, uncached(plain, (12.0, oy), 2.0, 1));
        }
        assert!(plain.glyph_cache.lock().unwrap().y_free);
        // Mit eigenem y-Versatz je Glyphe rechnet der Cache die Lage neu (Atlas nur bei neuem Bin).
        let shifted = &layouts[4];
        cached(shifted, (12.0, 30.0), 2.0, 7, 1);
        assert!(!shifted.glyph_cache.lock().unwrap().y_free);
        let (got, asked) = cached(shifted, (12.0, 31.0), 2.0, 7, 1);
        assert_eq!(got, uncached(shifted, (12.0, 31.0), 2.0, 1));
        assert_eq!(asked, 0, "gleiches x: dieselben Bins, nur die Lage wird neu gerechnet");
    }

    /// Wird der Atlas geleert (oder findet ein Eintrag keinen Platz), ändert sich seine Generation –
    /// dann darf kein alter Eintrag mehr gezeichnet werden.
    #[test]
    fn glyph_cache_invalidates_with_the_atlas_generation() {
        let mut ts = TextSystem::new_fast();
        let layout = ts.layout("Atlas geleert – alles neu", &TextStyle::default(), None);
        let n = layout.glyphs.len();
        let at = (40.0, 18.0);
        let (first, asked) = cached(&layout, at, 2.0, 5, 1);
        assert_eq!((first.clone(), asked), (uncached(&layout, at, 2.0, 1), n));
        // Gleiche Generation: der Cache gilt, der (inzwischen andere) Atlas wird nicht gefragt.
        assert_eq!(cached(&layout, at, 2.0, 5, 2), (first, 0));
        // Neue Generation: alles neu auflösen, neue Einträge zeichnen.
        let (after, asked) = cached(&layout, at, 2.0, 6, 2);
        assert_eq!((after, asked), (uncached(&layout, at, 2.0, 2), n));
        // Andere Skalierung (Fenster auf anderen Bildschirm): ebenfalls neu.
        assert_eq!(cached(&layout, at, 1.0, 6, 2).1, n);
        // Generation 0: kein Cache.
        for _ in 0..2 {
            assert_eq!(cached(&layout, at, 2.0, 0, 2), (uncached(&layout, at, 2.0, 2), n));
        }

        // Bricht ein Zeichnen mitten im Füllen ab (Panik), gilt der halbe Stand nicht.
        cached(&layout, at, 2.0, 9, 3);
        let mut drawn = 0;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let draw = |_: i32, _: i32, _: &GlyphSprite| {
                drawn += 1;
                assert!(drawn < 3, "Abbruch beim Zeichnen");
            };
            layout.draw_glyphs(at, 2.0, 10, |k| fake_sprite(k, 4), draw);
        }));
        assert!(r.is_err());
        assert_eq!(cached(&layout, at, 2.0, 10, 4), (uncached(&layout, at, 2.0, 4), n));
        // Zeichnet ein anderer Thread dasselbe Layout gerade: ohne Cache, gleiches Ergebnis.
        let busy = layout.glyph_cache.lock().unwrap();
        assert_eq!(cached(&layout, (3.0, 4.0), 2.0, 10, 4), (uncached(&layout, (3.0, 4.0), 2.0, 4), n));
        drop(busy);
    }

    /// Familie der Schrift, mit der die Glyphe ab Byte `at` gesetzt wurde.
    fn font_at(ts: &TextSystem, layout: &TextLayout, at: usize) -> String {
        let g = layout.glyphs.iter().find(|g| g.glyph.start == at).expect("Glyphe an dieser Stelle");
        let face = ts.fonts.db().face(g.glyph.font_id).expect("Schrift");
        face.families[0].0.clone()
    }

    fn system_with(db: fontdb::Database, families: Families) -> TextSystem {
        let fonts = FontSystem::new_with_locale_and_db("en-US".into(), db);
        TextSystem::from_parts(fonts, families, true, Instant::now())
    }

    #[test]
    fn emoji_presentation_uses_the_colour_font() {
        let mut ts = TextSystem::new();
        let Some(emoji) = ts.emoji_family().map(str::to_string) else {
            eprintln!("übersprungen: keine farbige Emoji-Schrift installiert");
            return;
        };
        let src = "Strom ⚡ an, Start 🚀, © bleibt Text";
        let (bolt, rocket, copy) = (src.find('⚡').unwrap(), src.find('🚀').unwrap(), src.find('©').unwrap());
        for style in [
            TextStyle::default(),
            TextStyle { weight: 700, ..Default::default() },
            TextStyle { weight: 600, italic: true, family: FontFamily::Mono, ..Default::default() },
        ] {
            let l = ts.layout(src, &style, None);
            assert_eq!(font_at(&ts, &l, bolt), emoji, "⚡ in {style:?}");
            assert_eq!(font_at(&ts, &l, rocket), emoji, "🚀 in {style:?}");
            assert_ne!(font_at(&ts, &l, copy), emoji, "© ist Text-Standard");
            let g = l.glyphs.iter().find(|g| g.glyph.start == bolt).unwrap();
            let (key, _, _) = g.physical((0.0, 0.0), 2.0);
            assert!(ts.rasterize(key).is_some_and(|r| r.color), "⚡ farbig gerastert");
        }
    }

    /// Der Linux-Fehler nachgestellt: Die Textschrift hat selbst ein einfarbiges `⚡` (DejaVu Sans).
    /// Früher gewann sie; jetzt geht das Emoji an die Farbschrift.
    #[test]
    fn monochrome_symbols_in_the_text_font_do_not_steal_emoji() {
        let all = TextSystem::load_system_db();
        let Some((emoji, _)) = Families::resolve(&all).emoji else {
            eprintln!("übersprungen: keine farbige Emoji-Schrift installiert");
            return;
        };
        let path = |f: &fontdb::FaceInfo| match &f.source {
            fontdb::Source::File(p) | fontdb::Source::SharedFile(p, _) => Some(p.clone()),
            fontdb::Source::Binary(_) => None,
        };
        let Some((text_font, text_path)) = all
            .faces()
            .filter(|f| f.weight.0 == 400 && f.style == fontdb::Style::Normal && !families::is_emoji_face(f))
            .filter(|f| families::face_maps(&all, f.id, '⚡') && families::face_maps(&all, f.id, 'a'))
            .find_map(|f| Some((f.families.first()?.0.clone(), path(f)?)))
        else {
            eprintln!("übersprungen: keine Textschrift mit eigenem ⚡ installiert");
            return;
        };
        eprintln!("Textschrift mit eigenem ⚡: {text_font} ({})", text_path.display());
        let emoji_path = all.faces().find(|f| f.families.iter().any(|(n, _)| *n == emoji)).and_then(path).unwrap();
        let mut db = fontdb::Database::new();
        db.load_font_file(&text_path).unwrap();
        db.load_font_file(&emoji_path).unwrap();
        let known = families::Known { sans: &[text_font.as_str()], ..families::KNOWN };
        let fam = Families::resolve_with(&db, &known);
        assert_eq!(fam.names[0], text_font);
        let mut ts = system_with(db, fam);
        let l = ts.layout("Strom ⚡ an", &TextStyle::default(), None);
        assert_eq!(font_at(&ts, &l, 0), text_font);
        assert_eq!(font_at(&ts, &l, "Strom ".len()), emoji, "⚡ aus {text_font} statt aus {emoji}");
    }

    #[test]
    fn without_any_font_text_is_empty_instead_of_a_crash() {
        let mut ts = system_with(fontdb::Database::new(), Families::resolve(&fontdb::Database::new()));
        let l = ts.layout("Hallo ⚡", &TextStyle::default(), Some(100.0));
        assert!(l.glyphs.is_empty() && l.size.h > 0.0);
        assert_eq!(l.hit_point(5.0, 5.0), 0);
    }

    #[cfg(feature = "fallback-font")]
    #[test]
    fn builtin_font_keeps_text_visible_without_system_fonts() {
        let mut db = fontdb::Database::new();
        families::add_builtin(&mut db);
        let fam = Families::resolve(&db);
        assert_eq!(fam.text, families::TextFont::Builtin);
        let mut ts = system_with(db, fam);
        assert_eq!(ts.family_name(FontFamily::Mono), "Inter");
        let l = ts.layout("Grüße, Привет, Γειά", &TextStyle { weight: 700, ..Default::default() }, None);
        assert!(l.size.w > 100.0);
        let (key, _, _) = l.glyphs[0].physical((0.0, 0.0), 2.0);
        assert!(ts.rasterize(key).is_some_and(|r| r.width > 0 && !r.color));
    }
}
