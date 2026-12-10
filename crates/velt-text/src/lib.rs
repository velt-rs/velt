//! # velt-text
//!
//! Text-Engine von Velt: Shaping (Ligaturen, Kerning, Emoji, Fallback-Ketten, Bidi)
//! über cosmic-text, plus ein Layout-Cache, damit Text pro Frame praktisch gratis ist.
//! Glyphen werden einmal gerastert und landen im GPU-Atlas des Renderers.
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
use std::sync::Arc;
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
}

impl TextLayout {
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
        let key = {
            let mut h = FxHasher::default();
            text.hash(&mut h);
            style.hash_into(&mut h);
            max_width.map(f32::to_bits).hash(&mut h);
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
            let layout = Arc::new(TextLayout {
                size: Size::new(0.0, line_h),
                glyphs: Vec::new(),
                lines: Vec::new(),
                text_len: text.len(),
            });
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
        let emoji_runs = emoji::emoji_runs(text);
        match &self.families.emoji {
            Some((family, weight)) if !emoji_runs.is_empty() => {
                // Emoji ausdrücklich mit der Farbschrift setzen, im Gewicht der Schrift (sonst gilt
                // sie bei Fett nicht als Treffer) und aufrecht – sonst gewinnt eine Textschrift mit
                // einfarbiger Glyphe (Linux: DejaVu Sans für `⚡`).
                let emoji_attrs =
                    attrs.clone().family(Family::Name(family)).weight(Weight(*weight)).style(Style::Normal);
                let mut spans = Vec::with_capacity(emoji_runs.len() * 2 + 1);
                let mut at = 0;
                for run in emoji_runs {
                    if run.start > at {
                        spans.push((&text[at..run.start], attrs.clone()));
                    }
                    at = run.end;
                    spans.push((&text[run], emoji_attrs.clone()));
                }
                if at < text.len() {
                    spans.push((&text[at..], attrs.clone()));
                }
                buffer.set_rich_text(spans, &attrs, Shaping::Advanced, align);
            }
            _ => buffer.set_text(text, &attrs, Shaping::Advanced, align),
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
        let mut lines: Vec<LineInfo> = Vec::new();
        let (mut w, mut h) = (0.0f32, 0.0f32);
        for run in buffer.layout_runs() {
            let start = glyphs.len();
            glyphs.extend(run.glyphs.iter().map(|g| ShapedGlyph { glyph: g.clone(), line_y: run.line_y }));
            let ps = para_starts.get(run.line_i).copied().unwrap_or(0);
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
        let layout = Arc::new(TextLayout { size: Size::new(w.ceil(), h.ceil()), glyphs, lines, text_len: text.len() });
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
            SwashContent::SubpixelMask => (false, img.data.chunks_exact(4).map(|p| p[0].max(p[1]).max(p[2])).collect()),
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
