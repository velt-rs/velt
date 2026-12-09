//! Bild-Element: zeigt RGBA-Pixel, PNG- und JPEG-Dateien über den Farb-Atlas an.
//!
//! ```ignore
//! image_bytes(include_bytes!("logo.png")).size(64.0, 64.0)   // eingebettet, einmal dekodiert
//! image_file("~/Bilder/foto.jpg").w(320.0).fit(ImageFit::Cover)
//! ```
//! Dekodierte Bilder werden zwischengespeichert (kein erneutes Dekodieren pro Rebuild) und
//! auf höchstens [`MAX_IMAGE_PX`] Pixel Kantenlänge verkleinert (Farb-Atlas 1024²).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use velt_core::{Color, FxHashMap, Size, hash_of};

use crate::element::{Element, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
    Fill,
}

#[derive(Clone)]
pub struct ImageSpec {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<Vec<u8>>,
    pub fit: ImageFit,
    pub tint: Color,
}

/// Größte Kantenlänge eines dekodierten Bildes in Pixeln (passt in den Farb-Atlas).
pub const MAX_IMAGE_PX: u32 = 1000;

/// Dekodiertes Bild (RGBA8, nicht vormultipliziert).
#[derive(Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<Vec<u8>>,
}

thread_local! {
    static DECODED: RefCell<FxHashMap<u64, Result<DecodedImage, String>>> = RefCell::new(FxHashMap::default());
}

/// PNG oder JPEG (am Dateikopf erkannt) zu RGBA8 dekodieren.
pub fn decode_image(bytes: &[u8]) -> Result<DecodedImage, String> {
    let (w, h, rgba) = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        decode_png(bytes)?
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        decode_jpeg(bytes)?
    } else {
        return Err("unbekanntes Bildformat (unterstützt: PNG, JPEG)".into());
    };
    let (w, h, rgba) = downscale(w, h, rgba, MAX_IMAGE_PX);
    Ok(DecodedImage { width: w, height: h, rgba: Arc::new(rgba) })
}

fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("PNG: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("PNG: zu groß")?];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("PNG: {e}"))?;
    let (w, h) = (info.width, info.height);
    let px = (w * h) as usize;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..px * 4].to_vec(),
        png::ColorType::Rgb => buf[..px * 3].chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            buf[..px * 2].chunks_exact(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect()
        }
        png::ColorType::Grayscale => buf[..px].iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("PNG: Palette nicht expandiert".into()),
    };
    Ok((w, h, rgba))
}

#[cfg(feature = "jpeg")]
fn decode_jpeg(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    use zune_jpeg::JpegDecoder;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    // Nicht strikt: echte Kamera-/Web-JPEGs enthalten oft Füllbytes zwischen den Segmenten.
    let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA).set_strict_mode(false);
    let mut dec = JpegDecoder::new_with_options(bytes, opts);
    let px = dec.decode().map_err(|e| format!("JPEG: {e:?}"))?;
    let (w, h) = dec.dimensions().ok_or("JPEG: keine Abmessungen")?;
    Ok((w as u32, h as u32, px))
}

#[cfg(not(feature = "jpeg"))]
fn decode_jpeg(_: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    Err("JPEG-Unterstützung ist abgeschaltet (Feature `jpeg`)".into())
}

/// Flächenmittelnde Verkleinerung (scharf genug für UI, ohne Aliasing).
fn downscale(w: u32, h: u32, rgba: Vec<u8>, max: u32) -> (u32, u32, Vec<u8>) {
    if w <= max && h <= max {
        return (w, h, rgba);
    }
    let k = (w.max(h) as f32 / max as f32).max(1.0);
    let (nw, nh) = (((w as f32 / k).round() as u32).max(1), ((h as f32 / k).round() as u32).max(1));
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        let (y0, y1) = ((y as f32 * k) as u32, (((y + 1) as f32 * k) as u32).min(h).max((y as f32 * k) as u32 + 1));
        for x in 0..nw {
            let (x0, x1) = ((x as f32 * k) as u32, (((x + 1) as f32 * k) as u32).min(w).max((x as f32 * k) as u32 + 1));
            let mut acc = [0u32; 4];
            let mut n = 0u32;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let i = ((sy * w + sx) * 4) as usize;
                    for c in 0..4 {
                        acc[c] += rgba[i + c] as u32;
                    }
                    n += 1;
                }
            }
            let o = ((y * nw + x) * 4) as usize;
            for c in 0..4 {
                out[o + c] = (acc[c] / n.max(1)) as u8;
            }
        }
    }
    (nw, nh, out)
}

fn cached(key: u64, load: impl FnOnce() -> Result<DecodedImage, String>) -> Result<DecodedImage, String> {
    if let Some(r) = DECODED.with(|c| c.borrow().get(&key).cloned()) {
        return r;
    }
    let r = load();
    if let Err(e) = &r {
        crate::ui::report_error(&format!("Bild: {e}"));
    }
    DECODED.with(|c| c.borrow_mut().insert(key, r.clone()));
    r
}

fn from_decoded(key: u64, r: Result<DecodedImage, String>) -> Element {
    match r {
        Ok(d) => image_rgba(key, d.width, d.height, d.rgba),
        // Fehlendes/defektes Bild: leere Fläche statt Absturz (Fehler steht im Hinweis).
        Err(_) => image_rgba(key, 0, 0, Arc::new(Vec::new())),
    }
}

/// Eingebettetes PNG/JPEG, z. B. `image_bytes(include_bytes!("logo.png"))`.
pub fn image_bytes(bytes: &'static [u8]) -> Element {
    let key = hash_of(&(0x494d_4221u64, bytes.as_ptr() as usize, bytes.len()));
    from_decoded(key, cached(key, || decode_image(bytes)))
}

/// PNG/JPEG von der Platte (`~` wird aufgelöst). Neu geladen, wenn sich die Datei ändert.
pub fn image_file(path: impl AsRef<Path>) -> Element {
    let p = expand_home(path.as_ref());
    let stamp = std::fs::metadata(&p).ok().map(|m| (m.len(), m.modified().ok()));
    let key = hash_of(&(0x494d_4646u64, p.to_string_lossy().as_ref(), format!("{stamp:?}")));
    from_decoded(
        key,
        cached(key, || {
            let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            decode_image(&bytes)
        }),
    )
}

fn expand_home(p: &Path) -> PathBuf {
    match (p.strip_prefix("~"), std::env::var_os("HOME")) {
        (Ok(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => p.to_path_buf(),
    }
}

/// Bild aus RGBA8-Bytes erstellen.
pub fn image_rgba(id: u64, width: u32, height: u32, rgba: Arc<Vec<u8>>) -> Element {
    Element::new(Kind::Image(ImageSpec { id, width, height, rgba, fit: ImageFit::Cover, tint: Color::WHITE }))
}

pub(crate) fn intrinsic_size(spec: &ImageSpec, avail: Size) -> Size {
    let (w, h) = (spec.width as f32, spec.height as f32);
    if avail.w.is_finite() && w > 0.0 && h > 0.0 && w > avail.w {
        Size::new(avail.w, avail.w * (h / w))
    } else {
        Size::new(w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(w: u32, h: u32) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, w, h);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let mut wr = enc.write_header().unwrap();
            let data: Vec<u8> = (0..w * h).flat_map(|i| [(i % 256) as u8, 40, 200]).collect();
            wr.write_image_data(&data).unwrap();
        }
        out
    }

    #[test]
    fn decodes_png_and_downscales_large_images() {
        let small = decode_image(&png_bytes(8, 4)).unwrap();
        assert_eq!((small.width, small.height), (8, 4));
        assert_eq!(&small.rgba[..4], &[0, 40, 200, 255]);
        let big = decode_image(&png_bytes(2400, 1200)).unwrap();
        assert_eq!((big.width, big.height), (1000, 500));
        assert!(decode_image(b"GIF89a").is_err());
    }

    #[cfg(feature = "jpeg")]
    #[test]
    fn decodes_jpeg() {
        const JPG: &[u8] = include_bytes!("testdata/tiny.jpg");
        let img = decode_image(JPG).unwrap();
        assert_eq!((img.width, img.height), (16, 8));
        assert_eq!(img.rgba.len(), 16 * 8 * 4);
        assert_eq!(img.rgba[3], 255);
    }
}
