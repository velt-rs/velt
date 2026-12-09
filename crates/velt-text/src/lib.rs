//! # velt-text
//!
//! Text-Engine von Velt: Shaping (Ligaturen, Kerning, Emoji, Fallback-Ketten, Bidi)
//! über cosmic-text, plus ein Layout-Cache, damit Text pro Frame praktisch gratis ist.
//! Glyphen werden einmal gerastert und landen im GPU-Atlas des Renderers.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

use cosmic_text::{
    Align, Attrs, Buffer, CacheKey, Family, FeatureTag, FontFeatures, FontSystem, LayoutGlyph, Metrics, Shaping, Style,
    SwashCache, SwashContent, Weight, Wrap, fontdb,
};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Instant;
use velt_core::hash::FxHasher;
use velt_core::{FxHashMap, Size};

pub use cosmic_text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum FontFamily {
    /// Systemschrift (macOS: SF Pro).
    #[default]
    Sans,
    /// Abgerundete Systemschrift (macOS: SF Pro Rounded).
    Rounded,
    /// Serifen (macOS: New York).
    Serif,
    /// Monospace (macOS: SF Mono).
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
    names: [String; 4],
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

fn family_for_file(db: &fontdb::Database, file: &str) -> Option<String> {
    db.faces()
        .find(|f| match &f.source {
            fontdb::Source::File(p) | fontdb::Source::SharedFile(p, _) => {
                p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(file))
            }
            _ => false,
        })
        .and_then(|f| f.families.first().map(|(n, _)| n.clone()))
}

fn first_family(db: &fontdb::Database, files: &[&str], names: &[&str], generic: fontdb::Family) -> String {
    for f in files {
        if let Some(n) = family_for_file(db, f) {
            return n;
        }
    }
    for n in names {
        if db.faces().any(|f| f.families.iter().any(|(fam, _)| fam == n)) {
            return n.to_string();
        }
    }
    // Sonst die generische Familie der Datenbank, falls vorhanden (eigene Schriften, z. B. in Tests).
    let g = db.family_name(&generic);
    if db.faces().any(|f| f.families.iter().any(|(fam, _)| fam == g)) {
        return g.to_string();
    }
    match generic {
        fontdb::Family::Serif => "serif",
        fontdb::Family::Monospace => "monospace",
        _ => "sans-serif",
    }
    .to_string()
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
        Self::from_font_system(FontSystem::new(), t)
    }

    /// Schnellstart: nur die Kernschriften (System, Rounded, Serif, Mono, Emoji, Symbole).
    /// Den vollen Fallback lädt man mit [`TextSystem::load_system_db`] im Hintergrund nach.
    pub fn new_fast() -> Self {
        let t = Instant::now();
        let core: &[&str] = &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/SFNSRounded.ttf",
            "/System/Library/Fonts/NewYork.ttf",
            "/System/Library/Fonts/SFNSMono.ttf",
            "/System/Library/Fonts/Apple Color Emoji.ttc",
            "/System/Library/Fonts/Apple Symbols.ttf",
        ];
        if !core.iter().all(|p| std::path::Path::new(p).exists()) {
            return Self::new();
        }
        let mut db = fontdb::Database::new();
        for p in core {
            let _ = db.load_font_file(p);
        }
        let fonts = FontSystem::new_with_locale_and_db(system_locale(), db);
        Self::from_font_system(fonts, t)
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
        Self::from_font_system(FontSystem::new_with_locale_and_db(locale.to_string(), db), t)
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
        self.cache.clear();
        self.full = true;
        added
    }

    /// Ist die vollständige Fallback-Datenbank geladen?
    pub fn has_full_fonts(&self) -> bool {
        self.full
    }

    fn from_font_system(fonts: FontSystem, t: Instant) -> Self {
        let db = fonts.db();
        let full = db.len() > 32;
        let names = [
            first_family(
                db,
                &["SFNS.ttf"],
                &["Segoe UI", "Inter", "Noto Sans", "DejaVu Sans"],
                fontdb::Family::SansSerif,
            ),
            first_family(db, &["SFNSRounded.ttf"], &["Segoe UI", "Nunito", "Noto Sans"], fontdb::Family::SansSerif),
            first_family(db, &["NewYork.ttf"], &["Georgia", "Noto Serif", "DejaVu Serif"], fontdb::Family::Serif),
            first_family(
                db,
                &["SFNSMono.ttf"],
                &["Menlo", "Cascadia Mono", "Consolas", "DejaVu Sans Mono"],
                fontdb::Family::Monospace,
            ),
        ];
        Self {
            fonts,
            swash: SwashCache::new(),
            cache: FxHashMap::default(),
            frame: 0,
            trim_at: CACHE_TRIM_MIN,
            names,
            stats: TextStats::default(),
            load_ms: t.elapsed().as_secs_f32() * 1000.0,
            full,
        }
    }

    pub fn family_name(&self, f: FontFamily) -> &str {
        &self.names[f as usize]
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
        let mut buffer = Buffer::new_empty(Metrics::new(style.size, line_h));
        buffer.set_size(max_width, None);
        buffer.set_wrap(if max_width.is_some() { Wrap::WordOrGlyph } else { Wrap::None });
        let mut attrs =
            Attrs::new().family(Family::Name(&self.names[style.family as usize])).weight(Weight(style.weight));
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
        buffer.set_text(text, &attrs, Shaping::Advanced, align);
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

    #[test]
    fn layout_is_cached_and_measures() {
        let fast = TextSystem::new_fast();
        eprintln!("Schnellstart: {} Schriften in {:.1} ms", fast.font_count(), fast.load_ms);
        let mut ts = TextSystem::new();
        eprintln!(
            "Schriften: {} in {:.0} ms | Sans={} Rounded={} Serif={} Mono={}",
            ts.font_count(),
            ts.load_ms,
            ts.names[0],
            ts.names[1],
            ts.names[2],
            ts.names[3]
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
}
