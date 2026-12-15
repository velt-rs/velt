//! Bild-Element: PNG, JPEG, GIF und WebP (auch animiert), SVG und rohe RGBA-Pixel über den Atlas.
//!
//! ```ignore
//! image_bytes(include_bytes!("logo.png")).size(64.0, 64.0)     // eingebettet
//! image_file("~/Bilder/foto.jpg").w(320.0).fit(ImageFit::Cover) // Höhe folgt dem Seitenverhältnis
//! image_file("lade.gif").playing(false)                         // Animation anhalten
//! ```
//! Dekodiert wird erst, wenn das Bild sichtbar wird, und zwar im Hintergrund (Platzhalter,
//! dann Einblenden); der Cache hat ein Speicherbudget ([`set_image_cache_budget`]). Auf die
//! Grafikkarte kommt die Mip-Stufe, die zur Anzeigegröße passt – kleine Vorschaubilder belegen
//! wenig Atlas und flimmern nicht.

use std::cell::{Cell, RefCell};
use std::hash::Hash;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};
use velt_core::{Color, Corners, FxHashMap, Rect, Size, Transform, hash_of};
use velt_render::{AtlasEntry, COLOR_ATLAS_SIZE, Clip, Fill, GlyphAtlas, GlyphBitmap, MASK_ATLAS_SIZE};

pub use crate::decode::MAX_IMAGE_PX;
use crate::decode::{self, Format};
use crate::element::{Element, Kind};
use crate::image_cache::{Decoded, Input, State};
pub use crate::image_cache::{image_cache_usage, set_image_cache_budget};
use crate::paint::PaintCx;

/// Wie ein Bild seine Fläche füllt (wie CSS `object-fit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ImageFit {
    /// Füllt die Fläche, Überstand wird abgeschnitten (Vorgabe).
    #[default]
    Cover,
    /// Passt ganz hinein, Rest bleibt frei.
    Contain,
    /// Auf die Fläche gestreckt (Seitenverhältnis wird ignoriert).
    Fill,
}

/// Bild-Element (intern; gebaut über `image_*`/`svg*`).
#[derive(Clone)]
pub struct ImageSpec {
    pub(crate) src: Src,
    /// Natürliche Größe in pt (0 = noch unbekannt).
    pub(crate) natural: (f32, f32),
    pub(crate) fit: ImageFit,
    pub(crate) tint: Option<Color>,
    pub(crate) playing: bool,
    pub(crate) frame: Option<u32>,
}

#[derive(Clone)]
pub(crate) enum Src {
    /// Rasterbild aus dem Cache (`input: None` = rohe Pixel, liegen in `ready`).
    Raster { key: u64, input: Option<Input>, ready: Option<Arc<Decoded>>, relayout: bool },
    #[cfg(feature = "svg")]
    Svg(std::rc::Rc<crate::svg::SvgDoc>),
    /// Nicht darstellbar (Fehler steht im Fehlerhinweis): ruhiger Platzhalter.
    Broken,
}

/// Dekodiertes Standbild (erster Frame), RGBA8 nicht vormultipliziert.
#[derive(Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<[u8]>,
}

/// PNG, JPEG, GIF oder WebP (am Dateikopf erkannt) zu RGBA8 dekodieren – erster Frame,
/// verkleinert auf höchstens [`MAX_IMAGE_PX`]. Passt direkt zu [`image_rgba`].
pub fn decode_image(bytes: &[u8]) -> Result<DecodedImage, String> {
    let mut f = decode::decode(bytes)?;
    let (px, _) = f.frames.swap_remove(0);
    Ok(DecodedImage { width: f.width, height: f.height, rgba: px.into() })
}

/// Ist das ein SVG (am Inhalt erkannt)? Dann rastert [`decode_image_fit`] es vektorscharf.
pub fn is_svg(bytes: &[u8]) -> bool {
    decode::sniff(bytes) == Format::Svg
}

/// Wie [`decode_image`], aber ein SVG wird gleich so gerastert, dass seine längere Kante genau
/// `edge` Pixel hat (scharf in jeder Größe, z. B. für Tray-Symbole je DPI). Rasterbilder kommen
/// in ihrer eigenen Größe zurück. Ohne Feature `svg` ist ein SVG ein Fehler.
pub fn decode_image_fit(bytes: &[u8], edge: u32) -> Result<DecodedImage, String> {
    if is_svg(bytes) {
        let (width, height, px) = decode::rasterize_svg(bytes, edge)?;
        return Ok(DecodedImage { width, height, rgba: px.into() });
    }
    decode_image(bytes)
}

const TAG_FILE: u64 = 0x494d_4646;
const TAG_BYTES: u64 = 0x494d_4221;
const TAG_DATA: u64 = 0x494d_4444;
const TAG_RGBA: u64 = 0x494d_5247;
const TAG_LOADER: u64 = 0x494d_4c44;
const TAG_FRAMES: u64 = 0x494d_4652;
const TAG_ATLAS: u64 = 0x494d_4700;
const TAG_ANIM: u64 = 0x494d_414e;

/// Einblenden eines im Hintergrund fertig gewordenen Bildes.
const FADE: Duration = Duration::from_millis(200);

/// Format und Abmessungen aus dem Dateikopf (je Schlüssel einmal gelesen).
#[derive(Clone, Copy)]
struct Meta {
    format: Format,
    size: Option<(u32, u32)>,
}

/// Allokation → (schwacher Verweis, Inhalts-Hash).
type ContentKeys = FxHashMap<usize, (Weak<[u8]>, u64)>;

thread_local! {
    static META: RefCell<FxHashMap<u64, Meta>> = RefCell::new(FxHashMap::default());
    /// Inhalts-Hash je lebendiger Allokation (`image_rgba`/`image_data` ohne erneutes Hashen).
    static CONTENT: RefCell<ContentKeys> = RefCell::new(FxHashMap::default());
    /// Abspielzustand animierter Bilder je Element.
    static PLAYBACK: RefCell<FxHashMap<u64, Playback>> = RefCell::new(FxHashMap::default());
    /// Welcher Frame gerade im Atlas-Platz einer Animation liegt.
    static ANIM_SLOTS: RefCell<FxHashMap<u64, (usize, Instant)>> = RefCell::new(FxHashMap::default());
    /// Atlas-Belegung durch Bilder, SVGs und Vektorpfade im laufenden Frame: [Maske, Farbe].
    static FRAME_USE: Cell<(Option<Instant>, [f32; 2])> = const { Cell::new((None, [0.0; 2])) };
    /// Schon gemeldete Fehler (Hash der Meldung).
    static REPORTED: RefCell<FxHashMap<u64, ()>> = RefCell::new(FxHashMap::default());
}

/// Fehler einmal melden – nicht bei jedem Rebuild oder Frame erneut an Hinweis und Fehler-Hook.
pub(crate) fn report_once(msg: &str) {
    let fresh = REPORTED.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() >= 256 {
            r.clear();
        }
        r.insert(hash_of(&msg), ()).is_none()
    });
    if fresh {
        crate::ui::report_error(msg);
    }
}

/// Höchstens dieser Anteil einer Atlas-Seite geht je Frame an Bilder, SVGs und Vektorpfade; der
/// Rest bleibt für Text und Emoji. Was darüber hinausginge, wird kleiner gerastert – etwas
/// unschärfer, aber ohne Atlas-Überlauf (der hieße: jeden Frame alles neu rastern).
pub(crate) const ATLAS_BUDGET: f32 = 0.5;

/// Bucht `w × h` Atlas-Pixel im Budget dieses Frames (`now` = Frame-Zeitpunkt). `false`: passt
/// nicht mehr – der Aufrufer nimmt eine kleinere Stufe.
pub(crate) fn reserve_atlas(now: Instant, w: u32, h: u32, color: bool) -> bool {
    budget(now, w, h, color, |fits| fits)
}

/// Passt `w × h` noch ins Budget dieses Frames? Bucht nichts.
#[cfg(feature = "vector")]
pub(crate) fn atlas_fits(now: Instant, w: u32, h: u32, color: bool) -> bool {
    budget(now, w, h, color, |_| false)
}

/// Bucht `w × h` in jedem Fall (liegt schon im Atlas und wird gezeichnet).
#[cfg(feature = "vector")]
pub(crate) fn book_atlas(now: Instant, w: u32, h: u32, color: bool) {
    budget(now, w, h, color, |_| true);
}

fn budget(now: Instant, w: u32, h: u32, color: bool, book: impl FnOnce(bool) -> bool) -> bool {
    let side = if color { COLOR_ATLAS_SIZE } else { MASK_ATLAS_SIZE } as f32;
    // Wirklicher Platz: Bild-Rand + Regal-Rand, Zeilenhöhe auf 4 gerundet (siehe `atlas_footprint`).
    let need = decode::atlas_footprint(w, h) as f32 / (side * side);
    FRAME_USE.with(|c| {
        let (at, mut used) = c.get();
        if at != Some(now) {
            used = [0.0; 2];
        }
        let i = usize::from(color);
        let fits = used[i] + need <= ATLAS_BUDGET;
        if book(fits) {
            used[i] += need;
        }
        c.set((Some(now), used));
        fits
    })
}

fn meta(key: u64, probe: impl FnOnce() -> Meta) -> Meta {
    if let Some(m) = META.with(|m| m.borrow().get(&key).copied()) {
        return m;
    }
    let m = probe();
    META.with(|c| {
        let mut c = c.borrow_mut();
        // Ständig neue Inhalte (`image_data` je Kamerabild …) dürfen die Tabelle nicht wachsen lassen.
        if c.len() >= 4096 {
            c.clear();
        }
        c.insert(key, m);
    });
    m
}

fn meta_of(bytes: &[u8]) -> Meta {
    Meta { format: decode::sniff(bytes), size: decode::probe_size(bytes) }
}

/// Inhalts-Hash, gemerkt je Allokation – dieselben Pixel werden pro Rebuild nicht neu gehasht.
fn content_key(tag: u64, data: &Arc<[u8]>) -> u64 {
    let ptr = Arc::as_ptr(data) as *const u8 as usize;
    let hit = CONTENT
        .with(|c| c.borrow().get(&ptr).and_then(|(w, h)| w.upgrade().filter(|a| Arc::ptr_eq(a, data)).map(|_| *h)));
    if let Some(h) = hit {
        return h;
    }
    let h = hash_of(&(tag, &data[..]));
    CONTENT.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 512 {
            c.retain(|_, (w, _)| w.strong_count() > 0);
        }
        c.insert(ptr, (Arc::downgrade(data), h));
    });
    h
}

fn element(src: Src, natural: (f32, f32)) -> Element {
    let mut e = Element::new(Kind::Image(Box::new(ImageSpec {
        src,
        natural,
        fit: ImageFit::Cover,
        tint: None,
        playing: true,
        frame: None,
    })));
    // Nur eine Kante vorgegeben (`.w(320)`)? Die andere folgt dem Seitenverhältnis.
    if natural.0 > 0.0 && natural.1 > 0.0 {
        e.layout.rare_mut().aspect = Some(natural.0 / natural.1);
    }
    e
}

/// Rasterbild aus `input`; schon dekodiert → sofort, sonst beim ersten Zeichnen.
fn raster(key: u64, input: Input, size: Option<(u32, u32)>) -> Element {
    let ready = crate::image_cache::ready(key);
    let natural = match (&ready, size) {
        (Some(d), _) => (d.width as f32 / d.density, d.height as f32 / d.density),
        (None, Some((w, h))) => fit_max(w, h),
        (None, None) => (0.0, 0.0),
    };
    let relayout = natural.0 <= 0.0;
    element(Src::Raster { key, input: Some(input), ready, relayout }, natural)
}

/// Natürliche Größe nach dem Verkleinern (wie `decode` sie liefert: Kante und Atlas-Budget).
fn fit_max(w: u32, h: u32) -> (f32, f32) {
    let (w, h) = decode::scaled_dims(w, h, decode::fit_edge(w, h));
    (w as f32, h as f32)
}

fn broken(msg: &str) -> Element {
    report_once(&format!("Image: {msg}"));
    element(Src::Broken, (0.0, 0.0))
}

/// Eingebettetes Bild, z. B. `image_bytes(include_bytes!("logo.png"))`: PNG, JPEG, GIF, WebP
/// oder SVG (mit Feature `svg`).
pub fn image_bytes(bytes: &'static [u8]) -> Element {
    let key = hash_of(&(TAG_BYTES, bytes.as_ptr() as usize, bytes.len()));
    let m = meta(key, || meta_of(bytes));
    if m.format == Format::Svg {
        return svg_or_broken(key, bytes);
    }
    raster(key, Input::Static(bytes), m.size)
}

/// Bild aus Bytes im Speicher (Download, Datenbank …): PNG, JPEG, GIF, WebP oder SVG.
/// Gleicher Inhalt = gleiches Bild; ein `Arc<[u8]>` wird nicht bei jedem Rebuild neu gehasht.
pub fn image_data(bytes: impl Into<Arc<[u8]>>) -> Element {
    let data: Arc<[u8]> = bytes.into();
    let key = content_key(TAG_DATA, &data);
    let m = meta(key, || meta_of(&data));
    if m.format == Format::Svg {
        return svg_or_broken(key, &data);
    }
    raster(key, Input::Shared(data), m.size)
}

/// Bild von der Platte (`~` wird aufgelöst): PNG, JPEG, GIF, WebP oder SVG. Neu geladen,
/// wenn sich die Datei ändert.
pub fn image_file(path: impl AsRef<Path>) -> Element {
    let p = expand_home(path.as_ref());
    let stamp = std::fs::metadata(&p).ok().map(|m| (m.len(), m.modified().ok()));
    let key = hash_of(&(TAG_FILE, p.to_string_lossy().as_ref(), format!("{stamp:?}")));
    let m = meta(key, || read_head(&p).map(|b| meta_of(&b)).unwrap_or(Meta { format: Format::Unknown, size: None }));
    if m.format == Format::Svg {
        return match decode::read_limited(&p) {
            Ok(b) => svg_or_broken(key, &b),
            Err(e) => broken(&e),
        };
    }
    raster(key, Input::File(p), m.size)
}

/// Dateikopf lesen (64 KB; reicht für PNG/GIF/WebP und fast alle JPEGs, sonst 512 KB).
fn read_head(p: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut f = std::fs::File::open(p).ok()?;
    let mut buf = Vec::with_capacity(64 << 10);
    f.by_ref().take(64 << 10).read_to_end(&mut buf).ok()?;
    if decode::sniff(&buf) == Format::Jpeg && decode::probe_size(&buf).is_none() && buf.len() == 64 << 10 {
        f.take(448 << 10).read_to_end(&mut buf).ok()?;
    }
    Some(buf)
}

/// Bild aus RGBA8-Pixeln (Breite × Höhe × 4 Bytes, nicht vormultipliziert). Der Inhalt ist
/// der Schlüssel – neue Pixel zeigen sich von selbst. Größer als [`MAX_IMAGE_PX`] wird verkleinert.
pub fn image_rgba(width: u32, height: u32, rgba: impl Into<Arc<[u8]>>) -> Element {
    let px: Arc<[u8]> = rgba.into();
    let need = match (width as u64).checked_mul(height as u64).and_then(|n| n.checked_mul(4)) {
        Some(n) if n <= usize::MAX as u64 => n as usize,
        _ => return broken(&format!("image_rgba: {width}×{height} is too large")),
    };
    if width == 0 || height == 0 || width as u64 * height as u64 > decode::MAX_DECODE_PIXELS {
        return broken(&format!(
            "image_rgba: {width}×{height} exceeds the limit of {} pixels",
            decode::MAX_DECODE_PIXELS
        ));
    }
    if px.len() < need {
        return broken(&format!("image_rgba: {width}×{height} needs {need} bytes, got {}", px.len()));
    }
    let key = hash_of(&(TAG_RGBA, content_key(TAG_RGBA, &px), width, height));
    let img = crate::image_cache::ready(key).unwrap_or_else(|| {
        let (w, h, rgba) = decode::downscale(width, height, px[..need].to_vec(), decode::fit_edge(width, height));
        let d = Arc::new(Decoded::new(decode::Frames {
            width: w,
            height: h,
            frames: vec![(rgba, 0)],
            loops: None,
            density: 1.0,
        }));
        crate::image_cache::insert(key, d.clone());
        d
    });
    let natural = (img.width as f32, img.height as f32);
    element(Src::Raster { key, input: None, ready: Some(img), relayout: false }, natural)
}

/// Bild, dessen Bytes `load` im Hintergrund holt (HTTP, Archiv, Datenbank …) – erst wenn es
/// sichtbar wird, genau einmal je `key`. Grundlage für `cloud::image_url`.
pub fn image_loader(key: impl Hash, load: impl Fn() -> Result<Vec<u8>, String> + Send + Sync + 'static) -> Element {
    let key = hash_of(&(TAG_LOADER, hash_of(&key)));
    raster(key, Input::Fetch(Arc::new(load)), None)
}

/// Animation aus selbst gerechneten Einzelbildern (RGBA8, nicht vormultipliziert, je `width ×
/// height × 4` Bytes) – z. B. ein prozeduraler Effekt, der wie ein Shader Pixel für Pixel entsteht.
/// `make` läuft im Hintergrund, erst wenn das Bild sichtbar wird, genau einmal je `key`; das
/// Ergebnis liegt im Bild-Cache. Jedes Bild steht `frame_ms` Millisekunden, die Folge läuft endlos
/// und lässt sich mit [`Element::playing`] anhalten (bleibt dann auf dem aktuellen Bild).
/// `density` = Pixel je pt (2.0 = für Retina gerechnet; die natürliche Größe ist dann halb so groß).
///
/// ```ignore
/// image_frames(("welle", 64), 64, 64, 2.0, 40, || (0..30).map(|i| welle(i)).collect())
///     .size(32.0, 32.0)
///     .playing(hover.get())
/// ```
pub fn image_frames(
    key: impl Hash,
    width: u32,
    height: u32,
    density: f32,
    frame_ms: u32,
    make: impl Fn() -> Vec<Vec<u8>> + Send + Sync + 'static,
) -> Element {
    let key = hash_of(&(TAG_FRAMES, hash_of(&key), width, height, density.to_bits(), frame_ms));
    let need = width as usize * height as usize * 4;
    let input = Input::Frames(Arc::new(move || {
        let frames = make();
        if width == 0 || height == 0 || frames.is_empty() {
            return Err(format!("image_frames: empty ({width}×{height}, {} frames)", frames.len()));
        }
        if let Some(bad) = frames.iter().position(|f| f.len() < need) {
            return Err(format!("image_frames: frame {bad} has too few bytes (needs {need})"));
        }
        let ms = frame_ms.max(1);
        Ok(decode::Frames {
            width,
            height,
            frames: frames.into_iter().map(|f| (f, ms)).collect(),
            loops: None,
            density: density.max(0.1),
        })
    }));
    let natural = (width as f32 / density.max(0.1), height as f32 / density.max(0.1));
    let ready = crate::image_cache::ready(key);
    element(Src::Raster { key, input: Some(input), ready, relayout: false }, natural)
}

#[cfg(feature = "svg")]
fn svg_or_broken(key: u64, bytes: &[u8]) -> Element {
    match crate::svg::doc(key, || bytes.into()) {
        Ok(doc) => crate::svg::element_for(doc),
        Err(e) => broken(&format!("SVG: {e}")),
    }
}

#[cfg(not(feature = "svg"))]
fn svg_or_broken(_: u64, _: &[u8]) -> Element {
    broken("SVG support is disabled (feature `svg`)")
}

#[cfg(feature = "svg")]
pub(crate) fn svg_element(src: Src, natural: (f32, f32)) -> Element {
    element(src, natural)
}

fn expand_home(p: &Path) -> PathBuf {
    match (p.strip_prefix("~"), velt_core::paths::home_dir()) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => p.to_path_buf(),
    }
}

impl Element {
    /// Wie ein Bild/SVG seine Fläche füllt (Vorgabe [`ImageFit::Cover`]).
    pub fn fit(mut self, fit: ImageFit) -> Self {
        if let Kind::Image(s) = &mut self.kind {
            s.fit = fit;
        }
        self
    }

    /// Bild/SVG einfarbig in `color` zeichnen (Silhouette aus dem Alphakanal) – z. B. für
    /// einfarbige Logos und Symbole, die dem Theme folgen sollen.
    pub fn tint(mut self, color: Color) -> Self {
        if let Kind::Image(s) = &mut self.kind {
            s.tint = Some(color);
        }
        self
    }

    /// Animation (GIF, WebP) abspielen (Vorgabe) oder anhalten – bleibt auf dem aktuellen Frame.
    pub fn playing(mut self, on: bool) -> Self {
        if let Kind::Image(s) = &mut self.kind {
            s.playing = on;
        }
        self
    }

    /// Fest einen Frame einer Animation zeigen (0 = erster; zählt modulo Frame-Anzahl).
    pub fn image_frame(mut self, n: u32) -> Self {
        if let Kind::Image(s) = &mut self.kind {
            s.frame = Some(n);
        }
        self
    }
}

pub(crate) fn intrinsic_size(spec: &ImageSpec, avail: Size) -> Size {
    let (w, h) = spec.natural;
    if avail.w.is_finite() && w > 0.0 && h > 0.0 && w > avail.w {
        Size::new(avail.w, avail.w * (h / w))
    } else {
        Size::new(w, h)
    }
}

/// Zielrechteck eines `iw × ih`-Bildes in `dst` (zentriert).
pub(crate) fn fit_rect(dst: Rect, iw: f32, ih: f32, fit: ImageFit) -> Rect {
    if iw <= 0.0 || ih <= 0.0 || dst.w <= 0.0 || dst.h <= 0.0 || fit == ImageFit::Fill {
        return dst;
    }
    let scale = match fit {
        ImageFit::Cover => (dst.w / iw).max(dst.h / ih),
        ImageFit::Contain => (dst.w / iw).min(dst.h / ih),
        ImageFit::Fill => 1.0,
    };
    let (w, h) = (iw * scale, ih * scale);
    Rect::new(dst.x + (dst.w - w) * 0.5, dst.y + (dst.h - h) * 0.5, w, h)
}

/// Auf ganze Pixel legen, solange nicht skaliert animiert wird (gestochen scharf bei 1:1).
pub(crate) fn snap(r: Rect, animating_scale: bool) -> Rect {
    if animating_scale {
        return r;
    }
    let (x, y) = (r.x.round(), r.y.round());
    Rect::new(x, y, (r.x + r.w).round() - x, (r.y + r.h).round() - y)
}

// ------------------------------------------------------------------ Zeichnen

/// Alles Nötige zum Zeichnen eines Bild-Elements.
pub(crate) struct ImagePaint<'a> {
    pub id: u64,
    pub spec: &'a ImageSpec,
    pub xf: &'a Transform,
    /// Inhaltsfläche im Layout (pt, ohne Transform).
    pub inner: Rect,
    /// Elementfläche (physische Pixel) – für Platzhalter und Beschnitt.
    pub pr: Rect,
    pub radii: Corners,
    pub smoothing: f32,
    pub clip: Clip,
    pub opacity: f32,
    /// Für `currentColor` in SVGs.
    #[cfg_attr(not(feature = "svg"), allow(dead_code))]
    pub text_color: Color,
}

pub(crate) fn paint_image(cx: &mut PaintCx, p: ImagePaint) {
    let s = cx.scale;
    let img_clip = Clip { rect: p.pr.intersect(&p.clip.rect), radius: p.radii.max() };
    let boxr = p.xf.apply_rect(&p.inner).scale(s);
    let scaling = (p.xf.scale - 1.0).abs() > 1e-4;
    match &p.spec.src {
        Src::Raster { key, input, ready, relayout } => {
            let (img, fade) = match ready {
                Some(img) => (img.clone(), 1.0),
                None => {
                    let Some(input) = input else { return };
                    match crate::image_cache::request(*key, input, *relayout, cx.now) {
                        State::Ready { img, ready_at } => {
                            let t = ready_at.map_or(1.0, |r| {
                                cx.now.saturating_duration_since(r).as_secs_f32() / FADE.as_secs_f32()
                            });
                            (img, t.min(1.0))
                        }
                        State::Pending => {
                            placeholder(cx, &p, 1.0, true);
                            return;
                        }
                        State::Failed(_) => {
                            placeholder(cx, &p, 1.0, false);
                            return;
                        }
                    }
                }
            };
            let dst = snap(fit_rect(boxr, img.width as f32, img.height as f32, p.spec.fit), scaling);
            let fi = frame_index(cx, p.id, p.spec, &img);
            let mask = p.spec.tint.is_some();
            // Passende Mip-Stufe – oder eine kleinere, wenn der Frame sein Atlas-Budget schon aufgebraucht hat.
            let levels = &img.frames[0].levels;
            let mut li = img.level_for(dst.w, dst.h);
            while li + 1 < levels.len() && !reserve_atlas(cx.now, levels[li].w, levels[li].h, !mask) {
                li += 1;
            }
            let entry = if img.animated() {
                anim_entry(cx.atlas, hash_of(&(TAG_ANIM, *key, li, p.id, mask)), &img, fi, li, mask, cx.now)
            } else {
                let level = &img.frames[0].levels[li];
                cx.atlas.get_or_insert(hash_of(&(TAG_ATLAS, *key, li, mask)), || Some(bitmap(level, mask)))
            };
            let a = ease_out(fade);
            if a < 1.0 {
                placeholder(cx, &p, 1.0 - a, false);
                cx.animating = true;
            }
            if let Some(e) = entry {
                let color = p.spec.tint.unwrap_or(Color::WHITE).fade(p.opacity * a);
                cx.scene.glyph(dst, inner_uv(&e), color, !mask, img_clip);
            }
        }
        #[cfg(feature = "svg")]
        Src::Svg(doc) => {
            let layout_px = Rect::new(boxr.x, boxr.y, p.inner.w * s, p.inner.h * s);
            crate::svg::paint_doc(cx, doc, p.spec, boxr, layout_px, scaling, img_clip, p.opacity, p.text_color);
        }
        Src::Broken => placeholder(cx, &p, 1.0, false),
    }
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Ruhige Fläche in `muted` – beim Laden sanft pulsierend.
fn placeholder(cx: &mut PaintCx, p: &ImagePaint, alpha: f32, pulse: bool) {
    let mut a = alpha * p.opacity;
    if pulse {
        a *= 0.55 + 0.45 * (cx.time * 3.2).sin().abs();
        cx.animating = true;
    }
    if a <= 0.002 || p.pr.is_empty() {
        return;
    }
    let c = cx.theme.muted.fade(a);
    cx.scene.quad(p.pr, p.radii, p.smoothing, Fill::Solid(c), 0.0, Color::TRANSPARENT, p.clip);
}

/// Pixel einer Mip-Stufe für den Atlas: mit Rand ([`padded`]), als Maske nur Alpha.
fn pixels(level: &crate::image_cache::Level, mask: bool) -> Vec<u8> {
    if mask {
        let a: Vec<u8> = level.px.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
        decode::pad_edges(level.w, level.h, &a, 1)
    } else {
        decode::pad_edges(level.w, level.h, &level.px, 4)
    }
}

fn bitmap(level: &crate::image_cache::Level, mask: bool) -> GlyphBitmap {
    GlyphBitmap { left: 0, top: 0, width: level.w + 2, height: level.h + 2, color: !mask, data: pixels(level, mask) }
}

/// Atlas-Bitmap mit einem Pixel wiederholtem Rand – gezeichnet wird mit [`inner_uv`].
#[cfg(feature = "svg")]
pub(crate) fn padded(w: u32, h: u32, data: &[u8], color: bool) -> GlyphBitmap {
    let data = decode::pad_edges(w, h, data, if color { 4 } else { 1 });
    GlyphBitmap { left: 0, top: 0, width: w + 2, height: h + 2, color, data }
}

/// UV des Inhalts eines gepolsterten Atlas-Eintrags (ohne den wiederholten Rand).
pub(crate) fn inner_uv(e: &AtlasEntry) -> [f32; 4] {
    let (fx, fy) = (e.uv[2] / e.width.max(1) as f32, e.uv[3] / e.height.max(1) as f32);
    [e.uv[0] + fx, e.uv[1] + fy, e.uv[2] - 2.0 * fx, e.uv[3] - 2.0 * fy]
}

/// Abspielzustand je Element: Start und – angehalten – erreichte Zeit.
struct Playback {
    start: Instant,
    paused_at: Option<Duration>,
    seen: Instant,
}

/// Aktueller Frame; weckt die UI genau zum nächsten Wechsel (kein Dauer-Rendern, unsichtbar = nichts).
fn frame_index(cx: &mut PaintCx, id: u64, spec: &ImageSpec, img: &Decoded) -> usize {
    if !img.animated() {
        return 0;
    }
    if let Some(n) = spec.frame {
        return n as usize % img.frames.len();
    }
    let now = cx.now;
    let playing = spec.playing && !crate::ui::window_metrics().reduce_motion;
    let (fi, next) = PLAYBACK.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 256 {
            m.retain(|_, p| now.saturating_duration_since(p.seen) < Duration::from_secs(30));
        }
        let pb = m.entry(id).or_insert(Playback { start: now, paused_at: None, seen: now });
        pb.seen = now;
        let elapsed = match (playing, pb.paused_at) {
            (true, Some(at)) => {
                pb.start = now - at;
                pb.paused_at = None;
                at
            }
            (true, None) => now.saturating_duration_since(pb.start),
            (false, Some(at)) => at,
            (false, None) => {
                let at = now.saturating_duration_since(pb.start);
                pb.paused_at = Some(at);
                at
            }
        };
        let (fi, next) = img.frame_at(elapsed.as_millis() as u64);
        (fi, if playing { next } else { None })
    });
    if let Some(ms) = next {
        let t = now + Duration::from_millis(ms.max(1));
        cx.wakeup = Some(cx.wakeup.map_or(t, |w| w.min(t)));
    }
    fi
}

/// Ein Atlas-Platz je animiertem Element: neuer Frame = Pixel an Ort und Stelle ersetzen.
fn anim_entry(
    atlas: &mut GlyphAtlas,
    slot: u64,
    img: &Decoded,
    fi: usize,
    li: usize,
    mask: bool,
    now: Instant,
) -> Option<AtlasEntry> {
    let level = &img.frames[fi].levels[li];
    let shown = ANIM_SLOTS.with(|s| s.borrow().get(&slot).map(|(f, _)| *f));
    if shown != Some(fi) {
        // Fehlt der Platz (neu oder Atlas geleert), legt `get_or_insert` ihn mit diesem Frame an.
        let _ = atlas.update(slot, pixels(level, mask));
    }
    ANIM_SLOTS.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() > 256 {
            s.retain(|_, (_, seen)| now.saturating_duration_since(*seen) < Duration::from_secs(30));
        }
        s.insert(slot, (fi, now));
    });
    atlas.get_or_insert(slot, || Some(bitmap(level, mask)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::tests::png_bytes;

    #[test]
    fn fit_math_covers_contains_and_fills() {
        let dst = Rect::new(10.0, 20.0, 200.0, 100.0);
        // 100×100-Bild: Cover füllt die Breite (200×200, oben/unten abgeschnitten).
        assert_eq!(fit_rect(dst, 100.0, 100.0, ImageFit::Cover), Rect::new(10.0, -30.0, 200.0, 200.0));
        // Contain passt die Höhe ein (100×100, mittig).
        assert_eq!(fit_rect(dst, 100.0, 100.0, ImageFit::Contain), Rect::new(60.0, 20.0, 100.0, 100.0));
        assert_eq!(fit_rect(dst, 100.0, 100.0, ImageFit::Fill), dst);
        assert_eq!(fit_rect(dst, 0.0, 100.0, ImageFit::Cover), dst, "unbekannte Größe: ganze Fläche");
        assert_eq!(snap(Rect::new(10.4, 20.6, 99.5, 50.2), false), Rect::new(10.0, 21.0, 100.0, 50.0));
        assert_eq!(snap(Rect::new(10.4, 20.6, 99.5, 50.2), true), Rect::new(10.4, 20.6, 99.5, 50.2));
    }

    #[test]
    fn natural_size_and_aspect_come_from_the_header() {
        let png: &'static [u8] = Box::leak(png_bytes(300, 150).into_boxed_slice());
        let e = image_bytes(png);
        let Kind::Image(spec) = &e.kind else { panic!() };
        assert_eq!(spec.natural, (300.0, 150.0));
        assert_eq!(e.layout.rare().aspect, Some(2.0), "`.w(x)` allein → Höhe folgt");
        assert_eq!(intrinsic_size(spec, Size::new(120.0, f32::INFINITY)), Size::new(120.0, 60.0));
        assert_eq!(intrinsic_size(spec, Size::new(f32::INFINITY, f32::INFINITY)), Size::new(300.0, 150.0));
        let big: &'static [u8] = Box::leak(png_bytes(3000, 1000).into_boxed_slice());
        let Kind::Image(spec) = &image_bytes(big).kind else { panic!() };
        assert_eq!(spec.natural, (2044.0, 681.0), "wie nach dem Verkleinern auf MAX_IMAGE_PX");
    }

    #[test]
    fn rgba_content_is_the_key() {
        let a: Arc<[u8]> = vec![255u8; 2 * 2 * 4].into();
        let b: Arc<[u8]> = vec![255u8; 2 * 2 * 4].into();
        let c: Arc<[u8]> = vec![0u8; 2 * 2 * 4].into();
        let key = |e: &Element| match &e.kind {
            Kind::Image(spec) => match spec.src {
                Src::Raster { key, .. } => key,
                _ => panic!(),
            },
            _ => panic!(),
        };
        let ka = key(&image_rgba(2, 2, a.clone()));
        assert_eq!(ka, key(&image_rgba(2, 2, a)), "gleiche Allokation");
        assert_eq!(ka, key(&image_rgba(2, 2, b)), "gleicher Inhalt, andere Allokation");
        assert_ne!(ka, key(&image_rgba(2, 2, c)), "anderer Inhalt");
        assert_ne!(ka, key(&image_rgba(1, 4, vec![255u8; 16])), "andere Form");
        let short = image_rgba(4, 4, vec![0u8; 3]);
        assert!(matches!(&short.kind, Kind::Image(s) if matches!(s.src, Src::Broken)));
    }

    #[cfg(feature = "svg")]
    #[test]
    fn decode_image_fit_rasterizes_svg_at_the_exact_edge() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="12"><rect width="24" height="12" fill="red"/></svg>"#;
        assert!(is_svg(svg));
        let d = decode_image_fit(svg, 20).unwrap();
        assert_eq!((d.width, d.height), (20, 10));
        assert_eq!(&d.rgba[..4], &[255, 0, 0, 255]);
    }

    #[test]
    fn decode_image_matches_image_rgba() {
        let d = decode_image(&png_bytes(5, 3)).unwrap();
        assert_eq!((d.width, d.height, d.rgba.len()), (5, 3, 60));
        let Kind::Image(spec) = &image_rgba(d.width, d.height, d.rgba).kind else { panic!() };
        assert_eq!(spec.natural, (5.0, 3.0));
        assert!(decode_image(b"GIF89a").is_err());
    }

    #[test]
    fn builders_set_fit_tint_and_playback() {
        let png: &'static [u8] = Box::leak(png_bytes(4, 4).into_boxed_slice());
        let e = image_bytes(png).fit(ImageFit::Contain).tint(Color::BLACK).playing(false).image_frame(3);
        let Kind::Image(s) = &e.kind else { panic!() };
        assert_eq!((s.fit, s.tint, s.playing, s.frame), (ImageFit::Contain, Some(Color::BLACK), false, Some(3)));
        // Auf anderen Elementen wirkungslos.
        let _ = crate::element::col().fit(ImageFit::Fill).tint(Color::WHITE);
    }

    #[test]
    fn broken_images_report_once() {
        let n = std::rc::Rc::new(Cell::new(0));
        let seen = n.clone();
        crate::ui::set_error_hook(move |_| seen.set(seen.get() + 1));
        for _ in 0..3 {
            let e = image_rgba(4, 4, vec![0u8; 3]); // jeder Rebuild baut das Element neu
            assert!(matches!(&e.kind, Kind::Image(s) if matches!(s.src, Src::Broken)));
        }
        assert_eq!(n.get(), 1, "derselbe Fehler nur einmal an den Hook");
        let _ = image_rgba(5, 5, vec![0u8; 3]);
        assert_eq!(n.get(), 2, "ein anderer Fehler wird gemeldet");
    }

    #[test]
    fn atlas_budget_is_per_frame_and_per_side() {
        let (t0, t1) = (Instant::now(), Instant::now() + Duration::from_millis(16));
        // Ein Viertel der Farbseite (samt Rändern) passt zweimal, ein drittes Mal nicht mehr
        // (Budget: die Hälfte).
        let q = COLOR_ATLAS_SIZE / 2 - decode::ATLAS_EDGE;
        assert!(reserve_atlas(t0, q, q, true));
        assert!(reserve_atlas(t0, q, q, true));
        assert!(!reserve_atlas(t0, q, q, true), "Budget des Frames erschöpft");
        assert!(reserve_atlas(t0, 16, 16, false), "die Maskenseite zählt getrennt");
        assert!(reserve_atlas(t1, q, q, true), "neuer Frame, neues Budget");
    }

    #[cfg(feature = "gif")]
    #[test]
    fn animations_only_wake_while_visible_and_playing() {
        use crate::element::{col, div, scroll};
        use crate::ui::{Cx, Ui};
        use velt_render::Scene;

        let gif = crate::decode::tests::gif_bytes(&[[255, 0, 0], [0, 255, 0]], 10, gif::Repeat::Infinite);
        let gif: &'static [u8] = Box::leak(gif.into_boxed_slice());
        // Nächstes Wecken (relativ zu jetzt) nach zwei Frames.
        let wake = |playing: bool, hidden: bool| {
            let mut ui = Ui::new(velt_text::TextSystem::new_fast());
            ui.fixed_dt = Some(1.0 / 60.0);
            ui.set_viewport(Size::new(400.0, 300.0), 2.0);
            let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
            let mut view = move |_: &mut Cx| {
                let img = image_bytes(gif).size(40.0, 20.0).playing(playing);
                if hidden {
                    // Weit unterhalb des sichtbaren Scrollbereichs.
                    col().full().child(scroll().w(200.0).h(100.0).child(col().child(div().h(500.0)).child(img)))
                } else {
                    col().full().child(img)
                }
            };
            ui.frame(&mut view, &mut scene, &mut atlas);
            ui.frame(&mut view, &mut scene, &mut atlas);
            let now = Instant::now();
            ui.next_wakeup().map(|t| t.saturating_duration_since(now))
        };
        let next = wake(true, false).expect("spielt: weckt zum nächsten Frame");
        assert!(next <= Duration::from_millis(100), "Frame dauert 100 ms: {next:?}");
        assert_eq!(wake(false, false), None, "angehalten: kein Wecken");
        assert_eq!(wake(true, true), None, "unsichtbar: kein Wecken");
    }
}
