//! Bilder für Snapshots: RGBA8 im Speicher, PNG lesen/schreiben (mit Metadaten) und ein
//! wahrnehmungsnaher Vergleich nach dem Vorbild von pixelmatch: Farbabstand im YIQ-Raum statt
//! Byte-Vergleich, Kantenglättung (Anti-Aliasing) wird erkannt und nicht als Fehler gezählt.

use std::io::{BufReader, BufWriter};
use std::path::Path;

/// Ein Bild in RGBA8, Zeile für Zeile von oben links (physische Pixel).
#[derive(Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` Bytes: R, G, B, A.
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Image({}x{})", self.width, self.height)
    }
}

impl Image {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Image {
        assert_eq!(rgba.len(), (width * height * 4) as usize, "RGBA-Puffer passt nicht zur Größe");
        Image { width, height, rgba }
    }

    /// Farbe des Pixels (x, y) als `[r, g, b, a]`.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    /// Als PNG speichern (Ordner werden angelegt).
    pub fn save_png(&self, path: impl AsRef<Path>) -> Result<(), String> {
        write_png(path.as_ref(), self, &[])
    }

    /// PNG laden (jedes Farbformat; wird zu RGBA8).
    pub fn load_png(path: impl AsRef<Path>) -> Result<Image, String> {
        read_png(path.as_ref()).map(|(img, _)| img)
    }
}

/// PNG schreiben, mit Textfeldern (`tEXt`, nur ASCII) – z. B. womit ein Golden gerendert wurde.
pub(crate) fn write_png(path: &Path, img: &Image, text: &[(&str, String)]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{} anlegen: {e}", dir.display()))?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{} schreiben: {e}", path.display()))?;
    let mut enc = png::Encoder::new(BufWriter::new(file), img.width, img.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    // Goldens landen im Git: lieber etwas kleiner als schnell.
    enc.set_compression(png::Compression::High);
    for (k, v) in text {
        let ascii: String = v.chars().map(|c| if c.is_ascii() && !c.is_ascii_control() { c } else { '?' }).collect();
        enc.add_text_chunk((*k).to_string(), ascii).map_err(|e| format!("PNG-Metadaten: {e}"))?;
    }
    let mut w = enc.write_header().map_err(|e| format!("{} schreiben: {e}", path.display()))?;
    w.write_image_data(&img.rgba).map_err(|e| format!("{} schreiben: {e}", path.display()))?;
    w.finish().map_err(|e| format!("{} schreiben: {e}", path.display()))
}

/// PNG lesen → RGBA8 und die `tEXt`-Felder.
pub(crate) fn read_png(path: &Path) -> Result<(Image, Vec<(String, String)>), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{} lesen: {e}", path.display()))?;
    let mut dec = png::Decoder::new(BufReader::new(file));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("{}: kein gültiges PNG ({e})", path.display()))?;
    let size = reader.output_buffer_size().ok_or_else(|| format!("{}: Bild zu groß", path.display()))?;
    let mut buf = vec![0u8; size];
    let out = reader.next_frame(&mut buf).map_err(|e| format!("{}: PNG-Daten defekt ({e})", path.display()))?;
    buf.truncate(out.buffer_size());
    let (w, h) = (out.width, out.height);
    let n = (w * h) as usize;
    let rgba = match out.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            buf.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], p[1]]).collect()
        }
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err(format!("{}: Palettenbild nicht unterstützt", path.display())),
    };
    if rgba.len() != n * 4 {
        return Err(format!("{}: unerwartete Pixelzahl", path.display()));
    }
    let text = reader.info().uncompressed_latin1_text.iter().map(|t| (t.keyword.clone(), t.text.clone())).collect();
    Ok((Image { width: w, height: h, rgba }, text))
}

// ====================================================================== Vergleich

/// Ergebnis von [`compare`].
pub(crate) struct Diff {
    /// Pixel, die über der Schwelle abweichen (ohne Kantenglättung).
    pub different: usize,
    /// Abweichende Pixel, die als Kantenglättung erkannt und ignoriert wurden.
    pub antialiased: usize,
    /// Größte Abweichung 0…1 (0 = gleich, 1 = Schwarz gegen Weiß).
    pub max_delta: f32,
    /// Diff-Bild: Original blass grau, rot = abweichend, gelb = Kantenglättung.
    pub image: Image,
}

/// Größter möglicher YIQ-Abstand (Schwarz gegen Weiß).
const MAX_YIQ_DELTA: f32 = 35215.0;

fn rgb2y(r: f32, g: f32, b: f32) -> f32 {
    r * 0.298_895_3 + g * 0.586_622_5 + b * 0.114_482_23
}

fn rgb2i(r: f32, g: f32, b: f32) -> f32 {
    r * 0.595_978 - g * 0.274_176_1 - b * 0.321_801_9
}

fn rgb2q(r: f32, g: f32, b: f32) -> f32 {
    r * 0.211_470_17 - g * 0.522_617_1 + b * 0.311_146_94
}

/// Halbtransparent über Weiß mischen (wie pixelmatch).
fn blend(c: f32, a: f32) -> f32 {
    255.0 + (c - 255.0) * a
}

fn rgb_at(px: &[u8], i: usize) -> (f32, f32, f32) {
    let (r, g, b, a) = (px[i] as f32, px[i + 1] as f32, px[i + 2] as f32, px[i + 3]);
    if a < 255 {
        let a = a as f32 / 255.0;
        (blend(r, a), blend(g, a), blend(b, a))
    } else {
        (r, g, b)
    }
}

/// Wahrnehmungsnaher Farbabstand (YIQ, Kotsakis & Kokkinos 2010) – negativ, wenn `b` heller ist.
/// `y_only`: nur die Helligkeit (für die Kantenglättungs-Erkennung).
fn color_delta(a: &[u8], b: &[u8], i: usize, j: usize, y_only: bool) -> f32 {
    if a[i..i + 4] == b[j..j + 4] {
        return 0.0;
    }
    let (r1, g1, b1) = rgb_at(a, i);
    let (r2, g2, b2) = rgb_at(b, j);
    let (y1, y2) = (rgb2y(r1, g1, b1), rgb2y(r2, g2, b2));
    let y = y1 - y2;
    if y_only {
        return y;
    }
    let iq = rgb2i(r1, g1, b1) - rgb2i(r2, g2, b2);
    let q = rgb2q(r1, g1, b1) - rgb2q(r2, g2, b2);
    let delta = 0.5053 * y * y + 0.299 * iq * iq + 0.1957 * q * q;
    if y1 > y2 { -delta } else { delta }
}

/// Liegt (x, y) auf einer geglätteten Kante? Dann hat der Pixel höchstens zwei gleiche Nachbarn,
/// einen helleren und einen dunkleren, und einer davon liegt in einer gleichfarbigen Fläche – in
/// beiden Bildern (pixelmatch: Vysniauskas 2009).
fn antialiased(img: &[u8], x1: u32, y1: u32, w: u32, h: u32, other: &[u8]) -> bool {
    let (x0, y0) = (x1.saturating_sub(1), y1.saturating_sub(1));
    let (x2, y2) = ((x1 + 1).min(w - 1), (y1 + 1).min(h - 1));
    let pos = ((y1 * w + x1) * 4) as usize;
    let mut zeroes = u32::from(x1 == x0 || x1 == x2 || y1 == y0 || y1 == y2);
    let (mut min, mut max) = (0.0f32, 0.0f32);
    let (mut min_at, mut max_at) = ((0, 0), (0, 0));
    for x in x0..=x2 {
        for y in y0..=y2 {
            if x == x1 && y == y1 {
                continue;
            }
            let delta = color_delta(img, img, pos, ((y * w + x) * 4) as usize, true);
            if delta == 0.0 {
                zeroes += 1;
                if zeroes > 2 {
                    return false;
                }
            } else if delta < min {
                min = delta;
                min_at = (x, y);
            } else if delta > max {
                max = delta;
                max_at = (x, y);
            }
        }
    }
    if min == 0.0 || max == 0.0 {
        return false;
    }
    (many_siblings(img, min_at.0, min_at.1, w, h) && many_siblings(other, min_at.0, min_at.1, w, h))
        || (many_siblings(img, max_at.0, max_at.1, w, h) && many_siblings(other, max_at.0, max_at.1, w, h))
}

/// Hat der Pixel mehr als zwei exakt gleiche Nachbarn?
fn many_siblings(img: &[u8], x1: u32, y1: u32, w: u32, h: u32) -> bool {
    let (x0, y0) = (x1.saturating_sub(1), y1.saturating_sub(1));
    let (x2, y2) = ((x1 + 1).min(w - 1), (y1 + 1).min(h - 1));
    let pos = ((y1 * w + x1) * 4) as usize;
    let mut zeroes = u32::from(x1 == x0 || x1 == x2 || y1 == y0 || y1 == y2);
    for x in x0..=x2 {
        for y in y0..=y2 {
            if x == x1 && y == y1 {
                continue;
            }
            let p = ((y * w + x) * 4) as usize;
            if img[pos..pos + 4] == img[p..p + 4] {
                zeroes += 1;
            }
            if zeroes > 2 {
                return true;
            }
        }
    }
    false
}

/// Vergleicht zwei gleich große Bilder. `threshold` 0…1: ab welchem Farbabstand ein Pixel als
/// anders zählt (pixelmatch-Vorgabe 0.1; 0 = jede Abweichung).
pub(crate) fn compare(a: &Image, b: &Image, threshold: f32) -> Diff {
    assert!(a.width == b.width && a.height == b.height, "Bilder unterschiedlich groß");
    let (w, h) = (a.width, a.height);
    let max_delta_allowed = MAX_YIQ_DELTA * threshold * threshold;
    let mut out = vec![0u8; a.rgba.len()];
    let (mut different, mut antialiased_px) = (0usize, 0usize);
    let mut max_delta = 0.0f32;
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let delta = color_delta(&a.rgba, &b.rgba, i, i, false);
            max_delta = max_delta.max(delta.abs());
            if delta.abs() > max_delta_allowed {
                if antialiased(&a.rgba, x, y, w, h, &b.rgba) || antialiased(&b.rgba, x, y, w, h, &a.rgba) {
                    antialiased_px += 1;
                    out[i..i + 4].copy_from_slice(&[255, 200, 0, 255]);
                } else {
                    different += 1;
                    out[i..i + 4].copy_from_slice(&[230, 20, 40, 255]);
                }
            } else {
                // Original blass in Grau, damit man sieht, wo die Abweichungen liegen.
                let (r, g, bl) = rgb_at(&a.rgba, i);
                let v = blend(rgb2y(r, g, bl), 0.1).clamp(0.0, 255.0) as u8;
                out[i..i + 4].copy_from_slice(&[v, v, v, 255]);
            }
        }
    }
    Diff {
        different,
        antialiased: antialiased_px,
        max_delta: (max_delta / MAX_YIQ_DELTA).sqrt(),
        image: Image { width: w, height: h, rgba: out },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, c: [u8; 4]) -> Image {
        Image::new(w, h, c.iter().copied().cycle().take((w * h * 4) as usize).collect())
    }

    fn set(img: &mut Image, x: u32, y: u32, c: [u8; 4]) {
        let i = ((y * img.width + x) * 4) as usize;
        img.rgba[i..i + 4].copy_from_slice(&c);
    }

    #[test]
    fn identical_images_have_no_difference() {
        let a = solid(8, 8, [20, 30, 40, 255]);
        let d = compare(&a, &a.clone(), 0.1);
        assert_eq!((d.different, d.antialiased), (0, 0));
        assert_eq!(d.max_delta, 0.0);
    }

    #[test]
    fn threshold_ignores_tiny_color_shifts() {
        let a = solid(8, 8, [100, 100, 100, 255]);
        let mut b = a.clone();
        set(&mut b, 3, 3, [102, 101, 100, 255]);
        assert_eq!(compare(&a, &b, 0.1).different, 0, "kaum sichtbar");
        assert_eq!(compare(&a, &b, 0.0).different, 1, "Schwelle 0: jede Abweichung zählt");
        set(&mut b, 4, 4, [250, 20, 20, 255]);
        let d = compare(&a, &b, 0.1);
        assert_eq!(d.different, 1);
        assert!(d.max_delta > 0.3, "{}", d.max_delta);
        assert_eq!(d.image.pixel(4, 4), [230, 20, 40, 255]);
    }

    #[test]
    fn antialiased_edge_pixels_are_not_counted() {
        // Linke Hälfte schwarz, rechte weiß; in Bild b ist ein Pixel an der Kante grau (geglättet).
        let (w, h) = (10u32, 10u32);
        let mut a = solid(w, h, [255, 255, 255, 255]);
        for y in 0..h {
            for x in 0..5 {
                set(&mut a, x, y, [0, 0, 0, 255]);
            }
        }
        let mut b = a.clone();
        set(&mut b, 5, 5, [128, 128, 128, 255]);
        let d = compare(&a, &b, 0.1);
        assert_eq!(d.different, 0, "Kantenpixel zählt nicht");
        assert_eq!(d.antialiased, 1);
        // Mitten in einer Fläche ist dieselbe Abweichung ein echter Unterschied.
        let mut c = a.clone();
        set(&mut c, 8, 5, [128, 128, 128, 255]);
        assert_eq!(compare(&a, &c, 0.1).different, 1);
    }

    #[test]
    fn png_roundtrip_keeps_pixels_and_text() {
        let dir = std::env::temp_dir().join(format!("velt-testing-png-{}", std::process::id()));
        let path = dir.join("a.png");
        let mut img = solid(3, 2, [1, 2, 3, 255]);
        set(&mut img, 2, 1, [200, 100, 50, 128]);
        write_png(&path, &img, &[("velt-renderer", "Test-GPU · metal".into())]).unwrap();
        let (back, text) = read_png(&path).unwrap();
        assert_eq!(back, img);
        assert_eq!(text, vec![("velt-renderer".to_string(), "Test-GPU ? metal".to_string())]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
