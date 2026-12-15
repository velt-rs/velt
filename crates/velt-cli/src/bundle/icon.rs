//! App-Icons für `velt bundle`: laden (PNG, ICO, ICNS), auf jede Größe skalieren und als `.ico`
//! (Windows), Iconset für `iconutil` (macOS) oder hicolor-PNGs (Linux) ausgeben.
//!
//! Ohne `--icon` sucht [`find_project_icon`] im Projekt (`assets/`, `brand/` …); gibt es dort
//! keins, nimmt `velt bundle` das eingebaute Velt-Icon ([`builtin`]).

use std::path::{Path, PathBuf};

/// RGBA-Bild (8 Bit je Kanal, Alpha nicht vormultipliziert).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// Ein geladenes App-Icon.
#[derive(Clone, Debug)]
pub struct AppIcon {
    /// Größtes verfügbares Bild – Quelle für alle Größen.
    pub image: Image,
    /// Originale `.icns`-Datei (macOS übernimmt sie unverändert).
    pub icns: Option<Vec<u8>>,
    /// Woher das Icon kommt (für Meldungen).
    pub origin: String,
}

/// Wo `velt bundle` ohne `--icon` im Projekt (und in der Workspace-Wurzel) nachsieht – PNG zuerst,
/// weil sich daraus jede Größe sauber rechnen lässt.
pub const PROJECT_ICONS: &[&str] = &[
    "assets/icon.png",
    "assets/app-icon.png",
    "icon.png",
    "brand/app-icon-1024.png",
    "brand/app-icon.png",
    "assets/icon.icns",
    "brand/app-icon.icns",
    "brand/AppIcon.icns",
    "assets/icon.ico",
    "brand/app-icon.ico",
];

/// Erstes vorhandenes Projekt-Icon aus [`PROJECT_ICONS`] in den Ordnern `dirs` (in dieser Reihenfolge).
pub fn find_project_icon(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().flat_map(|d| PROJECT_ICONS.iter().map(move |rel| d.join(rel))).find(|p| p.is_file())
}

/// Icon-Datei laden: `.png`, `.ico` (größter Eintrag, PNG oder 32-Bit-BMP) oder `.icns`
/// (größter PNG-Eintrag). Erkannt wird am Inhalt, nicht an der Endung.
pub fn load(path: &Path) -> Result<AppIcon, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Icon {} lesen: {e}", path.display()))?;
    let origin = path.display().to_string();
    let fail = |e: String| format!("Icon {}: {e}", path.display());
    let (image, icns) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        (decode_png(&bytes).map_err(fail)?, None)
    } else if bytes.starts_with(&[0, 0, 1, 0]) {
        (decode_ico(&bytes).map_err(fail)?, None)
    } else if bytes.starts_with(b"icns") {
        (decode_icns(&bytes).map_err(fail)?, Some(bytes))
    } else {
        return Err(format!("Icon {}: weder PNG noch ICO noch ICNS", path.display()));
    };
    if image.w < 256 || image.h < 256 {
        eprintln!(
            "  Hinweis: Icon {} ist nur {}×{} px – für scharfe Icons mindestens 512×512 (besser 1024×1024)",
            path.display(),
            image.w,
            image.h
        );
    }
    Ok(AppIcon { image, icns, origin })
}

/// Das eingebaute Velt-Standard-Icon (1024 px).
pub fn builtin() -> AppIcon {
    AppIcon { image: draw_builtin(1024), icns: None, origin: "Velt-Standard-Icon".into() }
}

impl Image {
    /// Quadratisch auf `size` × `size` skalieren (Catmull-Rom, vormultipliziertes Alpha).
    /// Nicht quadratische Bilder werden eingepasst und mittig auf Transparenz gesetzt.
    pub fn resized(&self, size: u32) -> Image {
        let scale = size as f32 / self.w.max(self.h) as f32;
        let (w, h) = (((self.w as f32 * scale).round() as u32).max(1), ((self.h as f32 * scale).round() as u32).max(1));
        let fitted = if (w, h) == (self.w, self.h) { self.clone() } else { resample(self, w, h) };
        if (w, h) == (size, size) {
            return fitted;
        }
        let mut out = Image { w: size, h: size, rgba: vec![0; (size * size * 4) as usize] };
        let (ox, oy) = ((size - w) / 2, (size - h) / 2);
        for y in 0..h {
            let src = (y * w * 4) as usize;
            let dst = (((y + oy) * size + ox) * 4) as usize;
            out.rgba[dst..dst + (w * 4) as usize].copy_from_slice(&fitted.rgba[src..src + (w * 4) as usize]);
        }
        out
    }

    pub fn png(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.w, self.h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::High);
            let mut w = enc.write_header().map_err(|e| e.to_string())?;
            w.write_image_data(&self.rgba).map_err(|e| e.to_string())?;
        }
        Ok(out)
    }
}

// ====================================================================== Lesen

fn decode_png(bytes: &[u8]) -> Result<Image, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("PNG: {e}"))?;
    let (pw, ph) = (reader.info().width, reader.info().height);
    if pw == 0 || ph == 0 || pw > 8192 || ph > 8192 || pw as u64 * ph as u64 > 16_000_000 {
        return Err(format!("PNG: ungültige oder zu große Abmessungen ({pw}×{ph})"));
    }
    let buf_len = reader.output_buffer_size().ok_or("PNG: zu groß")?;
    if buf_len as u64 > 64_000_000 {
        return Err("PNG: Puffer zu groß".into());
    }
    let mut buf = vec![0; buf_len];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("PNG: {e}"))?;
    let (w, h) = (info.width, info.height);
    let px = (w * h) as usize;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..px * 4].to_vec(),
        png::ColorType::Rgb => buf[..px * 3].as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            buf[..px * 2].as_chunks::<2>().0.iter().flat_map(|c| [c[0], c[0], c[0], c[1]]).collect()
        }
        png::ColorType::Grayscale => buf[..px].iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("PNG: Palette nicht expandiert".into()),
    };
    Ok(Image { w, h, rgba })
}

/// Breite × Höhe aus dem PNG-Kopf (IHDR), ohne zu dekodieren.
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let be = |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    Some((be(16), be(20)))
}

/// Größter Eintrag einer `.ico`: PNG direkt, BMP nur als 32 Bit mit Alpha.
fn decode_ico(bytes: &[u8]) -> Result<Image, String> {
    let le16 = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let le32 = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let count = le16(4).ok_or("ICO: zu kurz")? as usize;
    let mut best: Option<(u32, &[u8])> = None;
    for i in 0..count {
        let at = 6 + i * 16;
        let size = le32(at + 8).ok_or("ICO: Verzeichnis kaputt")? as usize;
        let off = le32(at + 12).ok_or("ICO: Verzeichnis kaputt")? as usize;
        let data = bytes.get(off..off + size).ok_or("ICO: Eintrag außerhalb der Datei")?;
        let w = match png_size(data) {
            Some((w, _)) => w,
            None => le32(off + 4).unwrap_or(0),
        };
        if best.is_none_or(|(bw, _)| w > bw) {
            best = Some((w, data));
        }
    }
    let (_, data) = best.ok_or("ICO: keine Bilder")?;
    if png_size(data).is_some() { decode_png(data) } else { decode_dib(data) }
}

/// 32-Bit-BMP aus einer `.ico` (BITMAPINFOHEADER, unten beginnend, BGRA).
fn decode_dib(d: &[u8]) -> Result<Image, String> {
    let le32 = |i: usize| d.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let le16 = |i: usize| d.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let header = le32(0).ok_or("BMP zu kurz")? as usize;
    let w = le32(4).ok_or("BMP zu kurz")?;
    let raw_h = le32(8).ok_or("BMP zu kurz")?;
    let h = raw_h / 2; // XOR- und AND-Maske übereinander
    if le16(14) != Some(32) {
        return Err("BMP-Icons nur mit 32 Bit Farbtiefe – bitte ein PNG angeben".into());
    }
    if w == 0 || h == 0 || w > 8192 || h > 8192 || raw_h % 2 != 0 || w as u64 * h as u64 > 16_000_000 {
        return Err(format!("BMP-Icon: ungültige oder zu große Abmessungen ({w}×{raw_h})"));
    }
    let row = w.checked_mul(4).ok_or("BMP: zu groß")? as usize;
    let len = row.checked_mul(h as usize).ok_or("BMP: zu groß")?;
    let end = header.checked_add(len).ok_or("BMP: zu groß")?;
    let px = d.get(header..end).ok_or("BMP-Daten zu kurz")?;
    let mut rgba = vec![0u8; len];
    for y in 0..h as usize {
        let src = &px[(h as usize - 1 - y) * row..][..row];
        for (o, s) in rgba[y * row..][..row].as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
            o.copy_from_slice(&[s[2], s[1], s[0], s[3]]);
        }
    }
    Ok(Image { w, h, rgba })
}

/// Größter PNG-Eintrag einer `.icns` (moderne Dateien speichern ab 32 px als PNG).
fn decode_icns(bytes: &[u8]) -> Result<Image, String> {
    let be32 = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let total = (be32(4).ok_or("ICNS zu kurz")? as usize).min(bytes.len());
    let mut at = 8;
    let mut best: Option<(u32, &[u8])> = None;
    while at + 8 <= total {
        let len = be32(at + 4).ok_or("ICNS kaputt")? as usize;
        if len < 8 || at + len > total {
            break;
        }
        let data = &bytes[at + 8..at + len];
        if let Some((w, _)) = png_size(data)
            && best.is_none_or(|(bw, _)| w > bw)
        {
            best = Some((w, data));
        }
        at += len;
    }
    let (_, data) = best.ok_or("ICNS ohne PNG-Einträge (JPEG 2000 wird nicht unterstützt) – bitte ein PNG angeben")?;
    decode_png(data)
}

// ====================================================================== Skalieren

/// Catmull-Rom (Keys, a = −0.5): scharf und ohne nennenswerte Überschwinger.
fn cubic(x: f32) -> f32 {
    let x = x.abs();
    if x < 1.0 {
        1.5 * x * x * x - 2.5 * x * x + 1.0
    } else if x < 2.0 {
        -0.5 * x * x * x + 2.5 * x * x - 4.0 * x + 2.0
    } else {
        0.0
    }
}

/// Gewichte je Zielpixel einer Achse: (erster Quellindex, Gewichte), normiert auf Summe 1.
fn weights(src: u32, dst: u32) -> Vec<(usize, Vec<f32>)> {
    let scale = dst as f32 / src as f32;
    let stretch = (1.0 / scale).max(1.0); // beim Verkleinern den Filter verbreitern
    let support = 2.0 * stretch;
    (0..dst)
        .map(|i| {
            let center = (i as f32 + 0.5) / scale;
            let lo = ((center - support).floor().max(0.0)) as usize;
            let hi = ((center + support).ceil() as usize).min(src as usize);
            let mut w: Vec<f32> = (lo..hi).map(|j| cubic((j as f32 + 0.5 - center) / stretch)).collect();
            let sum: f32 = w.iter().sum();
            if sum.abs() > f32::EPSILON {
                w.iter_mut().for_each(|v| *v /= sum);
            }
            (lo, w)
        })
        .collect()
}

fn resample(img: &Image, w: u32, h: u32) -> Image {
    // Vormultipliziert in f32, sonst färben transparente Pixel die Kanten ein.
    let src: Vec<f32> = img
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32]
        })
        .collect();
    let (sw, sh) = (img.w as usize, img.h as usize);
    // Waagerecht: sw×sh → w×sh
    let wx = weights(img.w, w);
    let mut tmp = vec![0f32; w as usize * sh * 4];
    for y in 0..sh {
        for (x, (lo, ws)) in wx.iter().enumerate() {
            let mut acc = [0f32; 4];
            for (k, wt) in ws.iter().enumerate() {
                let s = (y * sw + lo + k) * 4;
                for c in 0..4 {
                    acc[c] += src[s + c] * wt;
                }
            }
            tmp[(y * w as usize + x) * 4..][..4].copy_from_slice(&acc);
        }
    }
    // Senkrecht: w×sh → w×h
    let wy = weights(img.h, h);
    let mut out = vec![0u8; (w * h * 4) as usize];
    for (y, (lo, ws)) in wy.iter().enumerate() {
        for x in 0..w as usize {
            let mut acc = [0f32; 4];
            for (k, wt) in ws.iter().enumerate() {
                let s = ((lo + k) * w as usize + x) * 4;
                for c in 0..4 {
                    acc[c] += tmp[s + c] * wt;
                }
            }
            let a = acc[3].clamp(0.0, 255.0);
            let px = &mut out[(y * w as usize + x) * 4..][..4];
            if a > 0.0 {
                let un = 255.0 / a;
                for c in 0..3 {
                    px[c] = (acc[c] * un).round().clamp(0.0, 255.0) as u8;
                }
            }
            px[3] = a.round() as u8;
        }
    }
    Image { w, h, rgba: out }
}

// ====================================================================== Schreiben

/// Größen einer Windows-`.ico` (Explorer, Taskleiste, Startmenü, hohe DPI).
pub const ICO_SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];

/// Größen der hicolor-Icons unter Linux (`/usr/share/icons/hicolor/<n>x<n>/apps`).
pub const HICOLOR_SIZES: [u32; 8] = [16, 24, 32, 48, 64, 128, 256, 512];

/// `.ico` mit allen [`ICO_SIZES`]: bis 128 px als 32-Bit-BMP (verstehen alle Windows-Teile),
/// 256 px als PNG (wie Visual Studio und `rc.exe` es machen).
pub fn ico(src: &Image) -> Result<Vec<u8>, String> {
    let images: Vec<(u32, Vec<u8>)> = ICO_SIZES
        .iter()
        .map(|&s| {
            let img = src.resized(s);
            let data = if s >= 256 { img.png()? } else { dib(&img) };
            Ok((s, data))
        })
        .collect::<Result<_, String>>()?;
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (s, data) in &images {
        let dim = if *s >= 256 { 0 } else { *s as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // Ebenen
        out.extend_from_slice(&32u16.to_le_bytes()); // Bit je Pixel
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &images {
        out.extend_from_slice(data);
    }
    Ok(out)
}

/// 32-Bit-BMP für eine `.ico`: BITMAPINFOHEADER (Höhe doppelt), BGRA von unten, AND-Maske.
fn dib(img: &Image) -> Vec<u8> {
    let (w, h) = (img.w, img.h);
    let mask_row = w.div_ceil(32) * 4;
    let mut out = Vec::with_capacity((40 + w * h * 4 + mask_row * h) as usize);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&(h * 2).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(w * h * 4 + mask_row * h).to_le_bytes());
    out.extend_from_slice(&[0; 16]); // Auflösung, Palette
    for y in (0..h).rev() {
        for x in 0..w {
            let p = &img.rgba[((y * w + x) * 4) as usize..][..4];
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    for y in (0..h).rev() {
        let mut row = vec![0u8; mask_row as usize];
        for x in 0..w {
            if img.rgba[((y * w + x) * 4 + 3) as usize] == 0 {
                row[(x / 8) as usize] |= 0x80 >> (x % 8);
            }
        }
        out.extend_from_slice(&row);
    }
    out
}

/// Dateien eines macOS-Iconsets (`iconutil -c icns`): Name und Kantenlänge.
pub const ICONSET: [(&str, u32); 10] = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
];

// ====================================================================== Velt-Standard-Icon

/// Squircle mit Zink-Verlauf und weißem „V“ – das Icon für Apps ohne eigenes.
fn draw_builtin(size: u32) -> Image {
    let mut px = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let half = s * 0.5;
    let margin = s * 0.09;
    let box_half = half - margin;
    let rad = s * 0.22;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5 - half;
            let fy = y as f32 + 0.5 - half;
            // Squircle-SDF (n = 4)
            let qx = fx.abs() - box_half + rad;
            let qy = fy.abs() - box_half + rad;
            let outer = (qx.max(0.0).powi(4) + qy.max(0.0).powi(4)).powf(0.25);
            let d = outer + qx.max(qy).min(0.0) - rad;
            let alpha = (0.5 - d).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            // Dunkle Zink-Fläche (#18181b → #0b0b0d) mit feiner heller Innenkante
            let grad = (y as f32 / s).clamp(0.0, 1.0);
            let (mut r, mut g, mut b) = (24.0 - grad * 13.0, 24.0 - grad * 13.0, 27.0 - grad * 14.0);
            if d > -s * 0.015 {
                r += 32.0;
                g += 32.0;
                b += 36.0;
            }
            // Weißes „V“ in der Mitte
            let (nx, ny) = (fx / s, fy / s);
            if ny > -0.22 && ny < 0.24 && (nx.abs() - (0.22 - ny) * 0.52).abs() < 0.055 {
                (r, g, b) = (250.0, 250.0, 252.0);
            }
            let i = ((y * size + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[r as u8, g as u8, b as u8, (alpha * 255.0) as u8]);
        }
    }
    Image { w: size, h: size, rgba: px }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bmp_icons_with_absurd_dimensions_are_rejected() {
        let mut d = vec![0u8; 40];
        d[0..4].copy_from_slice(&40u32.to_le_bytes());
        d[4..8].copy_from_slice(&0x4000_0000u32.to_le_bytes());
        d[8..12].copy_from_slice(&0xffff_fffdu32.to_le_bytes());
        d[14..16].copy_from_slice(&32u16.to_le_bytes());
        assert!(decode_dib(&d).is_err());
        let mut zero = d.clone();
        zero[4..8].copy_from_slice(&0u32.to_le_bytes());
        zero[8..12].copy_from_slice(&0u32.to_le_bytes());
        assert!(decode_dib(&zero).is_err());
    }

    use super::*;

    fn checker(w: u32, h: u32) -> Image {
        let rgba = (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                if (x / 8 + y / 8) % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 0] }
            })
            .collect();
        Image { w, h, rgba }
    }

    #[test]
    fn resizing_keeps_colors_clean() {
        let img = checker(64, 64);
        let small = img.resized(16);
        assert_eq!((small.w, small.h, small.rgba.len()), (16, 16, 16 * 16 * 4));
        // Transparente blaue Pixel dürfen das Rot nicht einfärben (vormultipliziertes Alpha).
        for p in small.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 0) {
            assert!(p[0] > 200 && p[2] < 40, "Farbsaum: {p:?}");
        }
        // Einfarbig bleibt einfarbig, auch beim Vergrößern.
        let flat = Image { w: 10, h: 10, rgba: [12, 34, 56, 255].repeat(100) };
        assert!(flat.resized(48).rgba.as_chunks::<4>().0.iter().all(|p| *p == [12, 34, 56, 255]));
    }

    #[test]
    fn non_square_is_centered() {
        let wide = Image { w: 40, h: 20, rgba: [9, 9, 9, 255].repeat(800) };
        let sq = wide.resized(32);
        assert_eq!((sq.w, sq.h), (32, 32));
        assert_eq!(sq.rgba[3], 0, "oben links transparent");
        assert_eq!(sq.rgba[((16 * 32 + 16) * 4 + 3) as usize], 255, "Mitte deckend");
    }

    #[test]
    fn png_roundtrip_and_formats() {
        let img = builtin().image.resized(64);
        let png = img.png().unwrap();
        assert_eq!(png_size(&png), Some((64, 64)));
        assert_eq!(decode_png(&png).unwrap(), img);
    }

    #[test]
    fn ico_layout_and_roundtrip() {
        let src = builtin().image;
        let ico = ico(&src).unwrap();
        assert_eq!(&ico[..6], &[0, 0, 1, 0, ICO_SIZES.len() as u8, 0]);
        let le32 = |i: usize| u32::from_le_bytes([ico[i], ico[i + 1], ico[i + 2], ico[i + 3]]);
        for (i, s) in ICO_SIZES.iter().enumerate() {
            let at = 6 + i * 16;
            assert_eq!(ico[at] as u32, if *s >= 256 { 0 } else { *s });
            let (size, off) = (le32(at + 8) as usize, le32(at + 12) as usize);
            let data = &ico[off..off + size];
            if *s >= 256 {
                assert_eq!(png_size(data), Some((256, 256)));
            } else {
                assert_eq!(le32(off + 4), *s);
                assert_eq!(le32(off + 8), *s * 2, "BMP-Höhe = XOR + AND");
                assert_eq!(size as u32, 40 + s * s * 4 + s.div_ceil(32) * 4 * s);
            }
        }
        // Der größte Eintrag kommt beim Lesen zurück.
        let back = decode_ico(&ico).unwrap();
        assert_eq!((back.w, back.h), (256, 256));
        // Kleine BMP-Einträge lesen sich verlustfrei zurück.
        let only16 = {
            let img = src.resized(16);
            let d = dib(&img);
            (decode_dib(&d).unwrap(), img)
        };
        assert_eq!(only16.0, only16.1);
    }

    #[test]
    fn icns_largest_png_wins() {
        let small = builtin().image.resized(32).png().unwrap();
        let big = builtin().image.resized(128).png().unwrap();
        let mut icns = b"icns\0\0\0\0".to_vec();
        for (ty, data) in [(b"ic11", &small), (b"ic07", &big), (b"info", &b"bplist00"[..].to_vec())] {
            icns.extend_from_slice(ty);
            icns.extend_from_slice(&(data.len() as u32 + 8).to_be_bytes());
            icns.extend_from_slice(data);
        }
        let len = icns.len() as u32;
        icns[4..8].copy_from_slice(&len.to_be_bytes());
        let img = decode_icns(&icns).unwrap();
        assert_eq!((img.w, img.h), (128, 128));
        assert!(decode_icns(b"icns\0\0\0\x08").is_err());
    }

    #[test]
    fn project_icon_search_order() {
        let dir = std::env::temp_dir().join(format!("velt-icon-search-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("brand")).unwrap();
        assert_eq!(find_project_icon(std::slice::from_ref(&dir)), None);
        std::fs::write(dir.join("brand/AppIcon.icns"), b"icns").unwrap();
        assert_eq!(find_project_icon(std::slice::from_ref(&dir)), Some(dir.join("brand/AppIcon.icns")));
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        std::fs::write(dir.join("assets/icon.png"), b"png").unwrap();
        assert_eq!(find_project_icon(std::slice::from_ref(&dir)), Some(dir.join("assets/icon.png")), "PNG vor ICNS");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
