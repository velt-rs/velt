//! Bild-Dekoder ohne UI-Zustand (laufen im Hintergrund-Thread): Format am Dateikopf erkennen,
//! Abmessungen aus dem Kopf lesen, PNG/JPEG/GIF/WebP zu RGBA8 dekodieren, verkleinern,
//! Mip-Stufen bauen. Alles rein Rust; GIF/WebP hinter den Features `gif`/`webp`.

/// Größte Kantenlänge eines dekodierten Bildes in Pixeln: die Farb-Atlas-Seite ohne den
/// Rand, den ein Eintrag wirklich braucht ([`ATLAS_EDGE`]: 1 px Bild-Rand + 1 px Regal-Rand je Seite).
/// Zusätzlich begrenzt [`fit_edge`] die Fläche auf das Atlas-Budget eines Frames – was nie
/// gezeichnet werden könnte, wird nicht im Speicher gehalten.
pub const MAX_IMAGE_PX: u32 = velt_render::COLOR_ATLAS_SIZE - ATLAS_EDGE;

/// Pixel, die ein Bild je Kante über seine Größe hinaus im Atlas belegt (Rand des Bildes + Regal).
pub(crate) const ATLAS_EDGE: u32 = 4;

/// Belegte Atlas-Pixel eines `w × h`-Bildes: Breite + Ränder, Höhe auf die Regalzeile (4 px) gerundet.
pub(crate) fn atlas_footprint(w: u32, h: u32) -> u64 {
    (w + ATLAS_EDGE) as u64 * ((h + ATLAS_EDGE + 3) & !3) as u64
}

/// Größe nach [`downscale`] mit Obergrenze `max` (dieselbe Rundung).
pub(crate) fn scaled_dims(w: u32, h: u32, max: u32) -> (u32, u32) {
    if w <= max && h <= max {
        return (w, h);
    }
    let k = (w.max(h) as f32 / max as f32).max(1.0);
    (((w as f32 / k).round() as u32).clamp(1, max), ((h as f32 / k).round() as u32).clamp(1, max))
}

/// Größte Kante, auf die ein `w × h`-Bild verkleinert wird: höchstens [`MAX_IMAGE_PX`] **und**
/// so, dass es allein im Atlas-Budget eines Frames liegt (sonst fiele `paint_image` ohnehin auf
/// die nächste Mip-Stufe und die Stufe 0 wäre nur Speicher). 1600×1200 bleibt unverändert.
pub(crate) fn fit_edge(w: u32, h: u32) -> u32 {
    let budget = (crate::image::ATLAS_BUDGET * (velt_render::COLOR_ATLAS_SIZE as f32).powi(2)) as u64;
    let fits = |m: u32| {
        let (a, b) = scaled_dims(w, h, m);
        atlas_footprint(a, b) <= budget
    };
    let mut m = w.max(h).clamp(1, MAX_IMAGE_PX);
    if fits(m) {
        return m;
    }
    // Schätzung über die Fläche, danach auf die Rundungsgrenze genau absteigen.
    let est = (m as f64
        * (budget as f64 / atlas_footprint(scaled_dims(w, h, m).0, scaled_dims(w, h, m).1) as f64).sqrt())
        as u32;
    m = est.clamp(1, m);
    while m > 1 && !fits(m) {
        m -= 1;
    }
    m
}

/// Größte Kante, in der SVGs als Bytes gerastert werden (`decode_svg`; vektorscharf: `svg_bytes`).
#[cfg(feature = "svg")]
const MAX_SVG_RASTER_PX: u32 = 1000;

/// Obergrenze für alle Frames einer Animation zusammen (danach wird sie gekürzt).
#[cfg(any(feature = "gif", feature = "webp"))]
const MAX_ANIMATION_BYTES: usize = 192 << 20;

/// Kleinste Kante einer Mip-Stufe – darunter lohnt sich keine weitere Stufe.
const MIN_MIP_PX: u32 = 32;

/// Obergrenze für dekodierte Pixel eines Bildes (36 Mio. ≈ 144 MB RGBA). Schützt vor
/// OOM/Abort durch winzige, aber riesig deklarierte Dateien (GIF/WebP/JPEG/PNG).
pub(crate) const MAX_DECODE_PIXELS: u64 = 36_000_000;

/// Obergrenze für kodierte Eingabebytes (Datei, Download, eingebettete Daten).
pub(crate) const MAX_ENCODED_BYTES: u64 = 512 << 20;

/// Prüft Abmessungen gegen das Pixelbudget und liefert die RGBA-Bytezahl.
pub(crate) fn checked_rgba_len(w: u32, h: u32, what: &str) -> Result<usize, String> {
    if w == 0 || h == 0 {
        return Err(format!("{what}: empty dimensions"));
    }
    let pixels = w as u64 * h as u64;
    if pixels > MAX_DECODE_PIXELS {
        return Err(format!("{what}: {w}×{h} is too large (limit {MAX_DECODE_PIXELS} pixels)"));
    }
    usize::try_from(pixels * 4).map_err(|_| format!("{what}: too large"))
}

/// Liest höchstens [`MAX_ENCODED_BYTES`] aus einer Datei – nie die ganze Datei ungeprüft.
pub(crate) fn read_limited(path: &std::path::Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let len = f.metadata().map_err(|e| format!("{}: {e}", path.display()))?.len();
    if len > MAX_ENCODED_BYTES {
        return Err(format!("{}: file too large ({len} bytes, limit {MAX_ENCODED_BYTES})", path.display()));
    }
    let mut buf = Vec::with_capacity(len.min(1 << 20) as usize);
    f.take(MAX_ENCODED_BYTES + 1).read_to_end(&mut buf).map_err(|e| format!("{}: {e}", path.display()))?;
    if buf.len() as u64 > MAX_ENCODED_BYTES {
        return Err(format!("{}: file too large (limit {MAX_ENCODED_BYTES} bytes)", path.display()));
    }
    Ok(buf)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    Png,
    Jpeg,
    Gif,
    Webp,
    Svg,
    Unknown,
}

/// Format am Dateikopf erkennen (nicht an der Endung).
pub(crate) fn sniff(b: &[u8]) -> Format {
    if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        Format::Png
    } else if b.starts_with(&[0xFF, 0xD8]) {
        Format::Jpeg
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        Format::Gif
    } else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Format::Webp
    } else if looks_like_svg(b) {
        Format::Svg
    } else {
        Format::Unknown
    }
}

/// `<svg` oder `<?xml` am Anfang (nach BOM, Leerraum und Kommentaren).
fn looks_like_svg(b: &[u8]) -> bool {
    let head = &b[..b.len().min(1024)];
    let head = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
    let text = String::from_utf8_lossy(head);
    let t = text.trim_start();
    t.starts_with("<svg") || t.starts_with("<?xml") || (t.starts_with("<!--") && t.contains("<svg"))
}

// ------------------------------------------------------------------ Abmessungen

/// Abmessungen (nach EXIF-Drehung) aus dem Dateikopf, ohne zu dekodieren.
pub(crate) fn probe_size(b: &[u8]) -> Option<(u32, u32)> {
    let (w, h) = match sniff(b) {
        Format::Png => (b.len() >= 24 && &b[12..16] == b"IHDR").then(|| (be32(&b[16..]), be32(&b[20..])))?,
        Format::Gif => (b.len() >= 10).then(|| (le16(&b[6..]) as u32, le16(&b[8..]) as u32))?,
        Format::Webp => probe_webp(b)?,
        Format::Jpeg => {
            let (w, h, o) = probe_jpeg(b)?;
            if o >= 5 { (h, w) } else { (w, h) }
        }
        Format::Svg | Format::Unknown => return None,
    };
    (w > 0 && h > 0).then_some((w, h))
}

fn be16(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}
fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}
fn le16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn le24(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], 0])
}

fn probe_webp(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 30 {
        return None;
    }
    match &b[12..16] {
        // Verlustbehaftet: Startcode 9d 01 2a, dann 14-Bit-Breite/-Höhe.
        b"VP8 " => (b[23..26] == [0x9d, 0x01, 0x2a])
            .then(|| ((le16(&b[26..]) & 0x3fff) as u32, (le16(&b[28..]) & 0x3fff) as u32)),
        // Verlustfrei: Signatur 0x2f, dann je 14 Bit (Breite-1, Höhe-1).
        b"VP8L" => (b[20] == 0x2f).then(|| {
            let v = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
            ((v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1)
        }),
        // Erweitert (Alpha, Animation): Leinwand je 24 Bit (minus 1).
        b"VP8X" => Some((le24(&b[24..]) + 1, le24(&b[27..]) + 1)),
        _ => None,
    }
}

/// JPEG-Segmente bis zum Frame-Kopf durchlaufen: (Breite, Höhe, EXIF-Ausrichtung 1…8).
fn probe_jpeg(b: &[u8]) -> Option<(u32, u32, u8)> {
    let mut i = 2;
    let mut orientation = 1;
    while i + 4 <= b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let m = b[i + 1];
        if m == 0xFF {
            i += 1; // Füllbyte
            continue;
        }
        if (0xD0..=0xD9).contains(&m) || m == 0x01 {
            i += 2; // Marker ohne Länge
            continue;
        }
        let len = be16(&b[i + 2..]) as usize;
        if len < 2 {
            return None;
        }
        let seg = &b[(i + 4).min(b.len())..(i + 2 + len).min(b.len())];
        match m {
            0xE1 if seg.starts_with(b"Exif\0\0") => orientation = exif_orientation(&seg[6..]).unwrap_or(1),
            0xC0..=0xCF if !matches!(m, 0xC4 | 0xC8 | 0xCC) => {
                if seg.len() < 5 {
                    return None;
                }
                return Some((be16(&seg[3..]) as u32, be16(&seg[1..]) as u32, orientation));
            }
            _ => {}
        }
        i += 2 + len;
    }
    None
}

/// Orientation-Tag (0x0112) aus IFD0 eines TIFF-/EXIF-Blocks.
fn exif_orientation(t: &[u8]) -> Option<u8> {
    let le = match t.get(..4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let u16_at = |o: usize| t.get(o..o + 2).map(|s| if le { le16(s) } else { be16(s) });
    let u32_at =
        |o: usize| t.get(o..o + 4).map(|s| if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { be32(s) });
    let ifd = u32_at(4)? as usize;
    let n = u16_at(ifd)? as usize;
    (0..n.min(64)).find_map(|k| {
        let e = ifd + 2 + k * 12;
        (u16_at(e)? == 0x0112).then(|| u16_at(e + 8)).flatten().map(|v| v as u8).filter(|v| (1..=8).contains(v))
    })
}

// ------------------------------------------------------------------ Dekodieren

/// Alle Frames eines Bildes (Standbild = ein Frame), RGBA8 ohne Vormultiplikation.
pub(crate) struct Frames {
    pub width: u32,
    pub height: u32,
    /// Pixel + Anzeigedauer in ms.
    pub frames: Vec<(Vec<u8>, u32)>,
    /// Wiederholungen einer Animation (`None` = endlos).
    pub loops: Option<u32>,
    /// Pixel je pt (2 = in doppelter natürlicher Größe gerastert, z. B. SVG über eine URL).
    pub density: f32,
}

impl std::fmt::Debug for Frames {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Frames({}×{}, {} Frame(s))", self.width, self.height, self.frames.len())
    }
}

impl Frames {
    fn still(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Frames { width, height, frames: vec![(rgba, 0)], loops: None, density: 1.0 }
    }
}

/// PNG, JPEG, GIF oder WebP (am Dateikopf erkannt) dekodieren und auf [`MAX_IMAGE_PX`] verkleinern.
pub(crate) fn decode(bytes: &[u8]) -> Result<Frames, String> {
    if bytes.len() as u64 > MAX_ENCODED_BYTES {
        return Err(format!("image too large ({} bytes, limit {MAX_ENCODED_BYTES})", bytes.len()));
    }
    let mut f = match sniff(bytes) {
        Format::Png => decode_png(bytes)?,
        Format::Jpeg => decode_jpeg(bytes)?,
        Format::Gif => decode_gif(bytes)?,
        Format::Webp => decode_webp(bytes)?,
        Format::Svg => decode_svg(bytes)?,
        Format::Unknown => return Err("unknown image format (supported: PNG, JPEG, GIF, WebP)".into()),
    };
    let max = fit_edge(f.width, f.height);
    if f.width > max || f.height > max {
        let (w, h) = (f.width, f.height);
        for (px, _) in &mut f.frames {
            let (nw, nh, out) = downscale(w, h, std::mem::take(px), max);
            *px = out;
            (f.width, f.height) = (nw, nh);
        }
    }
    cap_animation(&mut f);
    Ok(f)
}

/// Animationen nach dem Verkleinern kürzen: alle Frames samt Mip-Ketten (≈ 4/3) bleiben unter
/// [`MAX_ANIMATION_BYTES`] (mindestens zwei Frames).
fn cap_animation(f: &mut Frames) {
    #[cfg(any(feature = "gif", feature = "webp"))]
    if f.frames.len() > 2 {
        let per = (f.width as usize * f.height as usize * 4) * 4 / 3;
        let keep = (MAX_ANIMATION_BYTES / per.max(1)).max(2);
        f.frames.truncate(keep);
    }
    #[cfg(not(any(feature = "gif", feature = "webp")))]
    let _ = f;
}

/// SVG, das als Bytes über `image_loader`/`image_url` kommt: einmal in doppelter natürlicher
/// Größe gerastert (scharf bis 2×). Vektorscharf in jeder Größe: `svg_bytes(…)`.
#[cfg(feature = "svg")]
fn decode_svg(bytes: &[u8]) -> Result<Frames, String> {
    use resvg::{tiny_skia, usvg};
    let mut opts = usvg::Options::default();
    // Keine Dateipfade aus SVGs öffnen (sonst liest `<image href="/…">` beliebige lokale Dateien).
    opts.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let tree = usvg::Tree::from_data(bytes, &opts).map_err(|e| format!("SVG: {e}"))?;
    let size = tree.size();
    let k = (MAX_SVG_RASTER_PX as f32 / size.width().max(size.height())).min(2.0);
    let (w, h) = (((size.width() * k).round() as u32).max(1), ((size.height() * k).round() as u32).max(1));
    let mut pm = tiny_skia::Pixmap::new(w, h).ok_or("SVG: empty area")?;
    let ts = tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(&tree, ts, &mut pm.as_mut());
    let mut f = Frames::still(w, h, pm.take_demultiplied());
    f.density = k.max(1.0);
    Ok(f)
}

/// SVG so gerastert, dass es genau in `edge × edge` Pixel passt (längere Kante = `edge`) –
/// vektorscharf für kleine Symbole (Tray), statt ein großes Raster zu verkleinern.
#[cfg(feature = "svg")]
pub(crate) fn rasterize_svg(bytes: &[u8], edge: u32) -> Result<(u32, u32, Vec<u8>), String> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default()).map_err(|e| format!("SVG: {e}"))?;
    let size = tree.size();
    let k = edge.max(1) as f32 / size.width().max(size.height());
    let (w, h) = (((size.width() * k).round() as u32).max(1), ((size.height() * k).round() as u32).max(1));
    let mut pm = tiny_skia::Pixmap::new(w, h).ok_or("SVG: empty area")?;
    let ts = tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(&tree, ts, &mut pm.as_mut());
    Ok((w, h, pm.take_demultiplied()))
}

#[cfg(not(feature = "svg"))]
pub(crate) fn rasterize_svg(_: &[u8], _: u32) -> Result<(u32, u32, Vec<u8>), String> {
    Err("SVG support is disabled (feature `svg`)".into())
}

#[cfg(not(feature = "svg"))]
fn decode_svg(_: &[u8]) -> Result<Frames, String> {
    Err("SVG support is disabled (feature `svg`)".into())
}

fn decode_png(bytes: &[u8]) -> Result<Frames, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("PNG: {e}"))?;
    let (pw, ph) = (reader.info().width, reader.info().height);
    checked_rgba_len(pw, ph, "PNG")?;
    let buf_len = reader.output_buffer_size().ok_or("PNG: too large")?;
    if buf_len as u64 > MAX_DECODE_PIXELS * 4 {
        return Err(format!("PNG: buffer too large ({buf_len} bytes)"));
    }
    let mut buf = vec![0; buf_len];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("PNG: {e}"))?;
    let (w, h) = (info.width, info.height);
    let px = checked_rgba_len(w, h, "PNG")? / 4;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..px * 4].to_vec(),
        png::ColorType::Rgb => buf[..px * 3].as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            buf[..px * 2].as_chunks::<2>().0.iter().flat_map(|c| [c[0], c[0], c[0], c[1]]).collect()
        }
        png::ColorType::Grayscale => buf[..px].iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("PNG: palette not expanded".into()),
    };
    Ok(Frames::still(w, h, rgba))
}

#[cfg(feature = "jpeg")]
fn decode_jpeg(bytes: &[u8]) -> Result<Frames, String> {
    use zune_jpeg::JpegDecoder;
    use zune_jpeg::zune_core::bytestream::ZCursor;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    // Nicht strikt: echte Kamera-/Web-JPEGs enthalten oft Füllbytes zwischen den Segmenten.
    let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA).set_strict_mode(false);
    let mut dec = JpegDecoder::new_with_options(ZCursor::new(bytes), opts);
    dec.decode_headers().map_err(|e| format!("JPEG: {e:?}"))?;
    let (w, h) = dec.dimensions().ok_or("JPEG: no dimensions")?;
    let (wu, hu) = (u32::try_from(w).map_err(|_| "JPEG: too large")?, u32::try_from(h).map_err(|_| "JPEG: too large")?);
    checked_rgba_len(wu, hu, "JPEG")?;
    let px = dec.decode().map_err(|e| format!("JPEG: {e:?}"))?;
    let (w, h) = (wu, hu);
    // Handyfotos liegen oft gedreht in der Datei – die EXIF-Ausrichtung sagt, wie herum.
    let o = probe_jpeg(bytes).map_or(1, |(_, _, o)| o);
    let (w, h, px) = orient(w, h, px, o);
    Ok(Frames::still(w, h, px))
}

#[cfg(not(feature = "jpeg"))]
fn decode_jpeg(_: &[u8]) -> Result<Frames, String> {
    Err("JPEG support is disabled (feature `jpeg`)".into())
}

/// Wendet die EXIF-Ausrichtung 1…8 an (Spiegeln/Drehen), sodass das Bild aufrecht steht.
#[cfg_attr(not(feature = "jpeg"), allow(dead_code))]
pub(crate) fn orient(w: u32, h: u32, px: Vec<u8>, o: u8) -> (u32, u32, Vec<u8>) {
    let Some(len) = (w as u64).checked_mul(h as u64).and_then(|n| n.checked_mul(4)) else { return (w, h, px) };
    if !(2..=8).contains(&o) || px.len() < len as usize {
        return (w, h, px);
    }
    let (nw, nh) = if o >= 5 { (h, w) } else { (w, h) };
    let Some(out_len) = (nw as u64).checked_mul(nh as u64).and_then(|n| n.checked_mul(4)) else {
        return (w, h, px);
    };
    let Ok(out_len) = usize::try_from(out_len) else { return (w, h, px) };
    let mut out = vec![0u8; out_len];
    for y in 0..nh {
        for x in 0..nw {
            let (sx, sy) = match o {
                2 => (w - 1 - x, y),
                3 => (w - 1 - x, h - 1 - y),
                4 => (x, h - 1 - y),
                5 => (y, x),
                6 => (y, h - 1 - x),
                7 => (w - 1 - y, h - 1 - x),
                _ => (w - 1 - y, x), // 8
            };
            let s = ((sy * w + sx) * 4) as usize;
            let d = ((y * nw + x) * 4) as usize;
            out[d..d + 4].copy_from_slice(&px[s..s + 4]);
        }
    }
    (nw, nh, out)
}

/// Anzeigedauer wie in Browsern: 0–10 ms gelten als 100 ms (sonst rasen alte GIFs).
#[cfg(any(feature = "gif", feature = "webp"))]
fn frame_delay(ms: u32) -> u32 {
    if ms <= 10 { 100 } else { ms }
}

#[cfg(feature = "gif")]
fn decode_gif(bytes: &[u8]) -> Result<Frames, String> {
    let mut opts = gif::DecodeOptions::new();
    opts.set_color_output(gif::ColorOutput::RGBA);
    let mut dec = opts.read_info(std::io::Cursor::new(bytes)).map_err(|e| format!("GIF: {e}"))?;
    let (w, h) = (dec.width() as u32, dec.height() as u32);
    let canvas_len = checked_rgba_len(w, h, "GIF")?;
    let loops = match dec.repeat() {
        gif::Repeat::Infinite => None,
        gif::Repeat::Finite(n) => Some(n as u32 + 1),
    };
    // Frames sind Teilflächen mit Entsorgungs-Regel – hier zu vollen Bildern zusammengesetzt.
    let mut canvas = vec![0u8; canvas_len];
    let mut frames: Vec<(Vec<u8>, u32)> = Vec::new();
    let mut total = 0usize;
    loop {
        let frame = match dec.read_next_frame() {
            Ok(Some(f)) => f,
            Ok(None) => break,
            // Abgeschnittene Datei: was bis hierher kam, zeigen.
            Err(_) if !frames.is_empty() => break,
            Err(e) => return Err(format!("GIF: {e}")),
        };
        let previous = (frame.dispose == gif::DisposalMethod::Previous).then(|| canvas.clone());
        let (fx, fy, fw, fh) = (frame.left as u32, frame.top as u32, frame.width as u32, frame.height as u32);
        for row in 0..fh {
            let y = fy + row;
            if y >= h {
                break;
            }
            for col in 0..fw {
                let x = fx + col;
                if x >= w {
                    break;
                }
                let s = ((row * fw + col) * 4) as usize;
                let Some(src) = frame.buffer.get(s..s + 4) else { continue };
                if src[3] == 0 {
                    continue; // transparent: darunterliegendes bleibt sichtbar
                }
                let d = ((y * w + x) * 4) as usize;
                canvas[d..d + 4].copy_from_slice(src);
            }
        }
        frames.push((canvas.clone(), frame_delay(frame.delay as u32 * 10)));
        total += canvas.len();
        if total >= MAX_ANIMATION_BYTES {
            break;
        }
        match frame.dispose {
            gif::DisposalMethod::Background => {
                for y in fy..(fy + fh).min(h) {
                    let a = ((y * w + fx) * 4) as usize;
                    let b = ((y * w + (fx + fw).min(w)) * 4) as usize;
                    canvas[a..b].fill(0);
                }
            }
            gif::DisposalMethod::Previous => {
                if let Some(p) = previous {
                    canvas = p;
                }
            }
            _ => {}
        }
    }
    if frames.is_empty() {
        return Err("GIF: no frames".into());
    }
    if frames.len() == 1 {
        frames[0].1 = 0;
    }
    Ok(Frames { width: w, height: h, frames, loops, density: 1.0 })
}

#[cfg(not(feature = "gif"))]
fn decode_gif(_: &[u8]) -> Result<Frames, String> {
    Err("GIF support is disabled (feature `gif`)".into())
}

#[cfg(feature = "webp")]
fn decode_webp(bytes: &[u8]) -> Result<Frames, String> {
    use image_webp::{LoopCount, WebPDecoder};
    let mut dec = WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| format!("WebP: {e}"))?;
    let (w, h) = dec.dimensions();
    let rgba_len = checked_rgba_len(w, h, "WebP")?;
    let alpha = dec.has_alpha();
    let size = dec.output_buffer_size().ok_or("WebP: too large")?;
    if size > rgba_len {
        return Err(format!("WebP: buffer too large ({size} bytes)"));
    }
    let to_rgba = |buf: &[u8]| -> Vec<u8> {
        if alpha { buf.to_vec() } else { buf.as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect() }
    };
    if !dec.is_animated() {
        let mut buf = vec![0; size];
        dec.read_image(&mut buf).map_err(|e| format!("WebP: {e}"))?;
        return Ok(Frames::still(w, h, to_rgba(&buf)));
    }
    let loops = match dec.loop_count() {
        LoopCount::Forever => None,
        LoopCount::Times(n) => Some(n.get() as u32),
    };
    let mut frames = Vec::new();
    let mut total = 0usize;
    let mut buf = vec![0; size];
    for _ in 0..dec.num_frames() {
        match dec.read_frame(&mut buf) {
            Ok(ms) => frames.push((to_rgba(&buf), frame_delay(ms))),
            Err(_) if !frames.is_empty() => break,
            Err(e) => return Err(format!("WebP: {e}")),
        }
        total = total.saturating_add(rgba_len);
        if total >= MAX_ANIMATION_BYTES {
            break;
        }
    }
    if frames.is_empty() {
        return Err("WebP: no frames".into());
    }
    Ok(Frames { width: w, height: h, frames, loops, density: 1.0 })
}

#[cfg(not(feature = "webp"))]
fn decode_webp(_: &[u8]) -> Result<Frames, String> {
    Err("WebP support is disabled (feature `webp`)".into())
}

// ------------------------------------------------------------------ Pixel-Helfer

/// Flächenmittelnde Verkleinerung (alpha-gewichtet: keine dunklen Säume an transparenten Kanten).
pub(crate) fn downscale(w: u32, h: u32, rgba: Vec<u8>, max: u32) -> (u32, u32, Vec<u8>) {
    downscale_with(w, h, rgba, max, rgba_opaque)
}

/// Alle Pixel deckend? Dann entfällt das Alpha-Gewichten (gleiches Ergebnis, weniger Rechnen).
fn rgba_opaque(px: &[u8]) -> bool {
    px.as_chunks::<4>().0.iter().all(|p| p[3] == 255)
}

pub(crate) fn downscale_with(
    w: u32,
    h: u32,
    rgba: Vec<u8>,
    max: u32,
    opaque: impl FnOnce(&[u8]) -> bool,
) -> (u32, u32, Vec<u8>) {
    if w <= max && h <= max {
        return (w, h, rgba);
    }
    let k = (w.max(h) as f32 / max as f32).max(1.0);
    let (nw, nh) = scaled_dims(w, h, max);
    let opaque = opaque(&rgba);
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        let y0 = (y as f32 * k) as u32;
        let y1 = (((y + 1) as f32 * k) as u32).min(h).max(y0 + 1);
        for x in 0..nw {
            let x0 = (x as f32 * k) as u32;
            let x1 = (((x + 1) as f32 * k) as u32).min(w).max(x0 + 1);
            let n = ((y1 - y0) * (x1 - x0)) as u64;
            let o = ((y * nw + x) * 4) as usize;
            if opaque {
                // Alpha überall 255: Summe der Farben ohne Gewichten; die Rundung ist dieselbe wie unten
                // (Gewicht a = 255·n), also bitgleich.
                let mut acc = [0u64; 3];
                for sy in y0..y1 {
                    let row = ((sy * w) * 4) as usize;
                    for sx in x0..x1 {
                        let i = row + (sx * 4) as usize;
                        acc[0] += rgba[i] as u64;
                        acc[1] += rgba[i + 1] as u64;
                        acc[2] += rgba[i + 2] as u64;
                    }
                }
                let a = 255 * n;
                for c in 0..3 {
                    out[o + c] = ((acc[c] * 255 + a / 2) / a) as u8;
                }
                out[o + 3] = 255;
                continue;
            }
            let mut acc = [0u64; 4];
            for sy in y0..y1 {
                let row = ((sy * w) * 4) as usize;
                for sx in x0..x1 {
                    let i = row + (sx * 4) as usize;
                    let a = rgba[i + 3] as u64;
                    acc[0] += rgba[i] as u64 * a;
                    acc[1] += rgba[i + 1] as u64 * a;
                    acc[2] += rgba[i + 2] as u64 * a;
                    acc[3] += a;
                }
            }
            if let Some(a) = std::num::NonZeroU64::new(acc[3]) {
                for c in 0..3 {
                    out[o + c] = ((acc[c] + a.get() / 2) / a) as u8;
                }
            }
            out[o + 3] = ((acc[3] + n / 2) / n.max(1)) as u8;
        }
    }
    (nw, nh, out)
}

/// Halbe Größe (2×2-Box, alpha-gewichtet) – die nächste Mip-Stufe.
#[cfg(test)]
pub(crate) fn half(w: u32, h: u32, px: &[u8]) -> (u32, u32, Vec<u8>) {
    half_with(w, h, px, rgba_opaque(px))
}

/// Wie [`half`]; `opaque` = alle Alpha-Werte 255 (Ergebnis bitgleich, ohne Alpha-Gewichten).
pub(crate) fn half_with(w: u32, h: u32, px: &[u8], opaque: bool) -> (u32, u32, Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            let o = ((y * nw + x) * 4) as usize;
            if opaque {
                let mut acc = [0u32; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                    let i = ((sy * w + sx) * 4) as usize;
                    acc[0] += px[i] as u32;
                    acc[1] += px[i + 1] as u32;
                    acc[2] += px[i + 2] as u32;
                }
                for c in 0..3 {
                    out[o + c] = ((acc[c] * 255 + 510) / 1020) as u8;
                }
                out[o + 3] = 255;
                continue;
            }
            let mut acc = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                let i = ((sy * w + sx) * 4) as usize;
                let a = px[i + 3] as u32;
                acc[0] += px[i] as u32 * a;
                acc[1] += px[i + 1] as u32 * a;
                acc[2] += px[i + 2] as u32 * a;
                acc[3] += a;
            }
            if let Some(a) = std::num::NonZeroU32::new(acc[3]) {
                for c in 0..3 {
                    out[o + c] = ((acc[c] + a.get() / 2) / a) as u8;
                }
            }
            out[o + 3] = ((acc[3] + 2) / 4) as u8;
        }
    }
    (nw, nh, out)
}

/// Mip-Kette ab Stufe 0 (jede halb so groß), bis die kürzere Kante unter [`MIN_MIP_PX`] fiele.
pub(crate) fn mip_chain(w: u32, h: u32, px: Vec<u8>) -> Vec<(u32, u32, Vec<u8>)> {
    let opaque = rgba_opaque(&px); // deckende Stufe → alle halben Stufen sind deckend
    let mut levels = vec![(w, h, px)];
    loop {
        let (lw, lh, lp) = levels.last().expect("at least level 0");
        if lw.min(lh) / 2 < MIN_MIP_PX {
            break;
        }
        let next = half_with(*lw, *lh, lp, opaque);
        levels.push(next);
    }
    levels
}

/// Farbe voll transparenter Pixel aus deckenden Nachbarn übernehmen („Alpha bleeding“):
/// Der Atlas wird bilinear gefiltert – ohne das entstünden dunkle Säume an Kanten.
pub(crate) fn bleed(w: u32, h: u32, px: &mut [u8]) {
    if px.len() < (w * h * 4) as usize || !px.as_chunks::<4>().0.iter().any(|p| p[3] == 0) {
        return;
    }
    let src = px.to_vec();
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if src[i + 3] != 0 {
                continue;
            }
            let mut acc = [0u32; 3];
            let mut n = 0;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let j = ((ny as u32 * w + nx as u32) * 4) as usize;
                    if src[j + 3] != 0 {
                        acc[0] += src[j] as u32;
                        acc[1] += src[j + 1] as u32;
                        acc[2] += src[j + 2] as u32;
                        n += 1;
                    }
                }
            }
            if let Some(n) = std::num::NonZeroU32::new(n) {
                for c in 0..3 {
                    px[i + c] = (acc[c] / n) as u8;
                }
            }
        }
    }
}

/// Ein Pixel Rand ringsum, Randpixel wiederholt (`bpp` Bytes je Pixel): Bilineares Filtern
/// greift am Rand eines Atlas-Eintrags so nie in den Nachbarn – wie `ClampToEdge`.
pub(crate) fn pad_edges(w: u32, h: u32, px: &[u8], bpp: usize) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let pw = w + 2;
    let mut out = vec![0u8; pw * (h + 2) * bpp];
    if w == 0 || h == 0 || px.len() < w * h * bpp {
        return out;
    }
    for y in 0..h + 2 {
        let sy = y.saturating_sub(1).min(h - 1);
        let row = &px[sy * w * bpp..][..w * bpp];
        let o = y * pw * bpp;
        out[o + bpp..o + bpp + row.len()].copy_from_slice(row);
        out[o..o + bpp].copy_from_slice(&row[..bpp]);
        out[o + (pw - 1) * bpp..o + pw * bpp].copy_from_slice(&row[row.len() - bpp..]);
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn png_bytes(w: u32, h: u32) -> Vec<u8> {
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
    fn sniffs_formats_by_magic_bytes() {
        assert_eq!(sniff(&png_bytes(2, 2)), Format::Png);
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Format::Jpeg);
        assert_eq!(sniff(b"GIF89a\x01\x00\x01\x00"), Format::Gif);
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Format::Webp);
        assert_eq!(sniff(b"\xEF\xBB\xBF  <svg xmlns='x'/>"), Format::Svg);
        assert_eq!(sniff(b"<?xml version='1.0'?><svg/>"), Format::Svg);
        assert_eq!(sniff(b"<!-- logo --><svg/>"), Format::Svg);
        assert_eq!(sniff(b"hello"), Format::Unknown);
        assert_eq!(sniff(b""), Format::Unknown);
    }

    #[test]
    fn probes_sizes_without_decoding() {
        assert_eq!(probe_size(&png_bytes(37, 11)), Some((37, 11)));
        assert_eq!(probe_size(b"GIF89a\x20\x01\x10\x00rest"), Some((288, 16)));
        // VP8L: 14 Bit Breite-1 = 99, 14 Bit Höhe-1 = 49.
        let v: u32 = 99 | (49 << 14);
        let mut webp = b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2f".to_vec();
        webp.extend_from_slice(&v.to_le_bytes());
        webp.resize(32, 0);
        assert_eq!(probe_size(&webp), Some((100, 50)));
        let mut vp8x = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x10\0\0\0".to_vec();
        vp8x.extend_from_slice(&[0x1f, 0x03, 0x00, 0xc7, 0x00, 0x00]); // 800 × 200
        vp8x.resize(32, 0);
        assert_eq!(probe_size(&vp8x), Some((800, 200)));
        assert_eq!(probe_size(b"GIF89a"), None);
        assert_eq!(probe_size(b"nonsense"), None);
    }

    /// Minimales JPEG-Gerüst: SOI, optional EXIF mit Ausrichtung, SOF0 mit Abmessungen.
    fn jpeg_header(w: u16, h: u16, orientation: Option<u16>) -> Vec<u8> {
        let mut b = vec![0xFF, 0xD8];
        if let Some(o) = orientation {
            let mut tiff = b"MM\0*\0\0\0\x08".to_vec();
            tiff.extend_from_slice(&1u16.to_be_bytes());
            tiff.extend_from_slice(&0x0112u16.to_be_bytes());
            tiff.extend_from_slice(&3u16.to_be_bytes());
            tiff.extend_from_slice(&1u32.to_be_bytes());
            tiff.extend_from_slice(&o.to_be_bytes());
            tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
            let mut seg = b"Exif\0\0".to_vec();
            seg.extend_from_slice(&tiff);
            b.extend_from_slice(&[0xFF, 0xE1]);
            b.extend_from_slice(&((seg.len() + 2) as u16).to_be_bytes());
            b.extend_from_slice(&seg);
        }
        b.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        b.extend_from_slice(&h.to_be_bytes());
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
        b
    }

    #[test]
    fn probes_jpeg_size_and_exif_rotation() {
        assert_eq!(probe_size(&jpeg_header(640, 480, None)), Some((640, 480)));
        assert_eq!(probe_size(&jpeg_header(640, 480, Some(1))), Some((640, 480)));
        // 6 = 90° im Uhrzeigersinn: Hochformat-Foto, quer gespeichert.
        assert_eq!(probe_size(&jpeg_header(640, 480, Some(6))), Some((480, 640)));
        assert_eq!(probe_jpeg(&jpeg_header(640, 480, Some(8))).map(|p| p.2), Some(8));
    }

    #[test]
    fn orientation_rotates_and_mirrors() {
        // 2×1: rot, grün.
        let px = vec![255, 0, 0, 255, 0, 255, 0, 255];
        let (w, h, o) = orient(2, 1, px.clone(), 6);
        assert_eq!((w, h), (1, 2));
        assert_eq!(&o[..4], &[255, 0, 0, 255], "90° rechts: links wird oben");
        let (_, _, o) = orient(2, 1, px.clone(), 8);
        assert_eq!(&o[..4], &[0, 255, 0, 255], "90° links: rechts wird oben");
        let (_, _, o) = orient(2, 1, px.clone(), 2);
        assert_eq!(&o[..4], &[0, 255, 0, 255], "gespiegelt");
        assert_eq!(orient(2, 1, px.clone(), 1).2, px);
    }

    #[test]
    fn decodes_png_and_downscales_large_images() {
        let small = decode(&png_bytes(8, 4)).unwrap();
        assert_eq!((small.width, small.height, small.frames.len()), (8, 4, 1));
        assert_eq!(&small.frames[0].0[..4], &[0, 40, 200, 255]);
        let big = decode(&png_bytes(4200, 2100)).unwrap();
        assert_eq!(big.frames[0].0.len(), (big.width * big.height * 4) as usize);
        assert!(big.width <= MAX_IMAGE_PX && atlas_footprint(big.width, big.height) <= ATLAS_PIXELS);
        assert!((big.width as f32 / big.height as f32 - 2.0).abs() < 0.01, "Seitenverhältnis bleibt");
        // Bis zur Grenze bleibt ein Bild unverändert (Retina: 1600 px für 800 pt).
        let fits = decode(&png_bytes(1600, 1200)).unwrap();
        assert_eq!((fits.width, fits.height), (1600, 1200));
    }

    /// Hälfte der Farb-Atlas-Seite in Pixeln: das Budget eines Frames.
    const ATLAS_PIXELS: u64 = (velt_render::COLOR_ATLAS_SIZE as u64).pow(2) / 2;

    #[test]
    fn fit_edge_respects_edge_and_atlas_budget_and_keeps_aspect() {
        assert_eq!(MAX_IMAGE_PX + ATLAS_EDGE, velt_render::COLOR_ATLAS_SIZE);
        // Kleine und gängige Bilder bleiben unberührt (4:3 bis 1600×1200, 16:9 bis 1920×1080).
        for (w, h) in [(8, 4), (1000, 1000), (1600, 1200), (1920, 1080), (1200, 1600), (1440, 1440)] {
            assert_eq!(scaled_dims(w, h, fit_edge(w, h)), (w, h), "{w}×{h}");
        }
        for (w, h) in [(4032, 3024), (3024, 4032), (6000, 400), (400, 6000), (4000, 4000), (2046, 1535), (9000, 9000)] {
            let m = fit_edge(w, h);
            let (a, b) = scaled_dims(w, h, m);
            assert!(a <= MAX_IMAGE_PX && b <= MAX_IMAGE_PX, "{w}×{h} → {a}×{b}");
            assert!(atlas_footprint(a, b) <= ATLAS_PIXELS, "{w}×{h} → {a}×{b} passt nicht ins Budget");
            // Genau an der Grenze: eine Kante mehr passte nicht (kein Speicher unter Wert).
            if m < MAX_IMAGE_PX.min(w.max(h)) {
                let (c, d) = scaled_dims(w, h, m + 1);
                assert!(atlas_footprint(c, d) > ATLAS_PIXELS, "{w}×{h}: {m} ist nicht die größte Kante");
            }
        }
        // Breit: die Kante begrenzt (2044), nicht die Fläche.
        assert_eq!(scaled_dims(6000, 400, fit_edge(6000, 400)), (2044, 136));
        // 4:3-Foto: Stufe 0 deutlich über 1600×1200, aber im Budget.
        let (a, b) = scaled_dims(4032, 3024, fit_edge(4032, 3024));
        assert!(a >= 1600 && b >= 1200 && a < 1800, "{a}×{b}");
    }

    #[test]
    fn largest_image_with_mips_stays_bounded() {
        let (a, b) = scaled_dims(4032, 3024, fit_edge(4032, 3024));
        let levels = mip_chain(a, b, vec![0; (a * b * 4) as usize]);
        let bytes: usize = levels.iter().map(|(_, _, p)| p.len()).sum();
        assert!(bytes < 12 << 20, "{bytes}");
    }

    #[test]
    fn opaque_fast_paths_are_bit_identical() {
        // Pseudozufällig, deckend: schnelle und allgemeine Rechnung müssen dasselbe liefern.
        let (w, h) = (301u32, 197u32);
        let mut px = vec![0u8; (w * h * 4) as usize];
        let mut st = 12345u32;
        for p in px.as_chunks_mut::<4>().0 {
            for c in &mut p[..3] {
                st = st.wrapping_mul(1664525).wrapping_add(1013904223);
                *c = (st >> 24) as u8;
            }
            p[3] = 255;
        }
        for max in [150, 100, 77, 7] {
            assert_eq!(
                downscale_with(w, h, px.clone(), max, |_| true),
                downscale_with(w, h, px.clone(), max, |_| false)
            );
        }
        for (lw, lh) in [(w, h), (w - 1, h), (3, 5), (1, 1)] {
            let p = &px[..(lw * lh * 4) as usize];
            assert_eq!(half_with(lw, lh, p, true), half_with(lw, lh, p, false), "{lw}×{lh}");
        }
        // Mit einem halbtransparenten Pixel ist der schnelle Pfad aus.
        px[3] = 200;
        assert!(!rgba_opaque(&px));
    }

    #[test]
    fn retina_display_picks_full_resolution_level() {
        use crate::image_cache::Decoded;
        let f = decode(&png_bytes(4200, 2100)).unwrap();
        let w = f.width as f32;
        let d = Decoded::new(f);
        // Fast volle Breite bei Faktor 2: Stufe 0, nicht die halbe.
        assert_eq!(d.level_for(w * 0.99, w * 0.495), 0);
        // Faktor 1 (800 px): die kleinere Stufe genügt und spart Atlas.
        assert_eq!(d.level_for(800.0, 400.0), 1);
    }

    #[test]
    fn rejects_oversized_declared_dimensions_without_panicking() {
        assert!(checked_rgba_len(0, 10, "test").is_err());
        assert!(checked_rgba_len(10, 0, "test").is_err());
        assert!(checked_rgba_len(65535, 65535, "test").is_err());
        assert!(checked_rgba_len(u32::MAX, u32::MAX, "test").is_err());
        assert!(checked_rgba_len(4000, 3000, "test").is_ok());
        // Winzige GIF-Datei mit riesiger deklarierter Leinwand.
        let gif = b"GIF89a\xff\xff\xff\xff\x00\x00\x00;";
        assert!(decode(gif).is_err());
        // Winzige WebP-Datei (VP8X) mit riesiger Leinwand.
        let mut webp = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x10\0\0\0".to_vec();
        webp.extend_from_slice(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
        webp.resize(32, 0);
        assert!(decode(&webp).is_err());
        // JPEG-Kopf mit 16384×16384 (über dem Pixelbudget).
        #[cfg(feature = "jpeg")]
        assert!(decode(&jpeg_header(16384, 16384, None)).is_err());
        // Zu große Datei wird abgelehnt, bevor dekodiert wird.
        assert!(decode(&vec![0u8; (MAX_ENCODED_BYTES as usize) + 1]).is_err());
    }

    #[test]
    fn svg_external_image_href_is_ignored() {
        #[cfg(feature = "svg")]
        {
            // Ohne abgeschalteten Datei-Resolver würde `/dev/zero` den Dekoder blockieren/OOMen.
            let svg = b"<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'>\
                        <image href='/dev/zero' width='10' height='10'/>\
                        <rect width='10' height='10' fill='#00ff00'/></svg>";
            let f = decode(svg).unwrap();
            assert_eq!((f.width, f.height), (20, 20));
            assert!(f.frames[0].0.len() >= 20 * 20 * 4);
        }
    }

    #[test]
    fn reports_decoding_errors() {
        assert!(decode(b"").is_err());
        assert!(decode(b"definitely not an image").unwrap_err().contains("unknown image format"));
        let png = png_bytes(16, 16);
        assert!(decode(&png[..png.len() / 2]).unwrap_err().starts_with("PNG"));
        let svg =
            b"<svg xmlns='http://www.w3.org/2000/svg' width='30' height='20'><rect width='30' height='20'/></svg>";
        #[cfg(not(feature = "svg"))]
        assert!(decode(svg).unwrap_err().contains("svg"));
        #[cfg(feature = "svg")]
        {
            // Über eine Ladefunktion: doppelt so fein gerastert, natürliche Größe bleibt 30×20 pt.
            let f = decode(svg).unwrap();
            assert_eq!((f.width, f.height, f.density), (60, 40, 2.0));
            assert_eq!(&f.frames[0].0[..4], &[0, 0, 0, 255]);
            assert!(decode(b"<svg><rect").unwrap_err().starts_with("SVG"));
        }
    }

    #[cfg(feature = "jpeg")]
    #[test]
    fn decodes_jpeg() {
        const JPG: &[u8] = include_bytes!("testdata/tiny.jpg");
        let img = decode(JPG).unwrap();
        assert_eq!((img.width, img.height), (16, 8));
        assert_eq!(img.frames[0].0.len(), 16 * 8 * 4);
        assert_eq!(img.frames[0].0[3], 255);
        assert_eq!(probe_size(JPG), Some((16, 8)));
        // Farbverlauf, alle Zeilen gleich. Referenz: macOS ImageIO (libjpeg-Verhalten) – jedes
        // Pixel höchstens 2 daneben, auch die vorletzte Spalte (zune-jpeg 0.4 lag dort um 11 daneben).
        const REF: [[u8; 3]; 16] = [
            [6, 57, 198],
            [17, 60, 201],
            [33, 60, 201],
            [48, 59, 201],
            [65, 61, 200],
            [81, 60, 201],
            [95, 61, 199],
            [113, 60, 200],
            [128, 59, 201],
            [145, 58, 201],
            [161, 60, 202],
            [177, 60, 201],
            [192, 59, 200],
            [208, 60, 200],
            [225, 61, 200],
            [235, 63, 203],
        ];
        for (i, px) in img.frames[0].0.as_chunks::<4>().0.iter().enumerate() {
            let want = REF[i % 16];
            for c in 0..3 {
                assert!(px[c].abs_diff(want[c]) <= 2, "Pixel {i}, Kanal {c}: {} statt {}", px[c], want[c]);
            }
        }
    }

    #[cfg(feature = "gif")]
    pub(crate) fn gif_bytes(frames: &[[u8; 3]], delay_cs: u16, repeat: gif::Repeat) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let palette: Vec<u8> = frames.iter().flatten().copied().collect();
            let mut enc = gif::Encoder::new(&mut out, 4, 2, &palette).unwrap();
            enc.set_repeat(repeat).unwrap();
            for (i, _) in frames.iter().enumerate() {
                let mut f = gif::Frame { width: 4, height: 2, delay: delay_cs, ..Default::default() };
                f.buffer = std::borrow::Cow::Owned(vec![i as u8; 8]);
                enc.write_frame(&f).unwrap();
            }
        }
        out
    }

    #[cfg(feature = "gif")]
    #[test]
    fn decodes_animated_gif_with_timing() {
        let bytes = gif_bytes(&[[255, 0, 0], [0, 255, 0], [0, 0, 255]], 5, gif::Repeat::Finite(1));
        assert_eq!(probe_size(&bytes), Some((4, 2)));
        let f = decode(&bytes).unwrap();
        assert_eq!((f.width, f.height, f.frames.len()), (4, 2, 3));
        assert_eq!(&f.frames[1].0[..4], &[0, 255, 0, 255]);
        assert_eq!(f.frames[0].1, 50, "5 cs = 50 ms");
        assert_eq!(f.loops, Some(2), "Finite(1) = einmal wiederholen = zwei Durchläufe");
        let fast = decode(&gif_bytes(&[[1, 2, 3], [4, 5, 6]], 0, gif::Repeat::Infinite)).unwrap();
        assert_eq!(fast.frames[0].1, 100, "0 cs wird wie im Browser zu 100 ms");
        assert_eq!(fast.loops, None);
    }

    #[cfg(feature = "webp")]
    #[test]
    fn decodes_lossless_webp() {
        let mut out = Vec::new();
        let px: Vec<u8> = (0..6 * 3).flat_map(|i| [i as u8 * 10, 100, 50, 255]).collect();
        image_webp::WebPEncoder::new(&mut out).encode(&px, 6, 3, image_webp::ColorType::Rgba8).unwrap();
        assert_eq!(sniff(&out), Format::Webp);
        assert_eq!(probe_size(&out), Some((6, 3)));
        let f = decode(&out).unwrap();
        assert_eq!((f.width, f.height, f.frames.len()), (6, 3, 1));
        assert_eq!(&f.frames[0].0[4..8], &[10, 100, 50, 255]);
        assert!(decode(&out[..out.len() - 8]).is_err());
    }

    #[test]
    fn mips_halve_until_small_and_keep_color_at_transparent_edges() {
        let levels = mip_chain(256, 128, vec![200; 256 * 128 * 4]);
        let sizes: Vec<_> = levels.iter().map(|(w, h, _)| (*w, *h)).collect();
        assert_eq!(sizes, vec![(256, 128), (128, 64), (64, 32)]);
        // Rot deckend neben transparentem Schwarz: halbe Größe bleibt rot, nur Alpha sinkt.
        let px = [255, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 255, 0, 0, 0, 0];
        let (_, _, h) = half(2, 2, &px);
        assert_eq!(h, vec![255, 0, 0, 128]);
    }

    #[test]
    fn bleed_fills_transparent_neighbours() {
        let mut px = vec![10, 20, 30, 255, 0, 0, 0, 0];
        bleed(2, 1, &mut px);
        assert_eq!(px, vec![10, 20, 30, 255, 10, 20, 30, 0]);
    }

    #[test]
    fn padding_repeats_the_edge_pixels() {
        // 2×1-Maske [1, 2] → 4×3 mit wiederholtem Rand.
        assert_eq!(pad_edges(2, 1, &[1, 2], 1), vec![1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2]);
        let rgba = pad_edges(1, 1, &[9, 8, 7, 6], 4);
        assert_eq!(rgba.len(), 3 * 3 * 4);
        assert!(rgba.as_chunks::<4>().0.iter().all(|p| *p == [9, 8, 7, 6]));
        assert_eq!(pad_edges(2, 2, &[0; 3], 1), vec![0; 16], "zu wenig Daten: leer statt Panik");
    }
}

/// Messung der Bild-Pipeline (Verkleinern, Mips, Ausbluten) – reproduzierbar, nicht Teil des
/// normalen Testlaufs:
/// `cargo test --release -p velt-ui image_pipeline_bench -- --ignored --nocapture`
/// (`VELT_BENCH_RUNS=n`, Vorgabe 9). Nutzt ein synthetisches 4032×3024-Bild mit feiner Textur.
#[cfg(test)]
mod bench {
    use super::*;
    use std::time::Instant;

    fn synthetic(w: u32, h: u32) -> Vec<u8> {
        let mut px = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let n = (x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663)) >> 7 & 0x3f;
                let stripes = if (x / 3 + y / 5) % 2 == 0 { 70 } else { 0 };
                let o = ((y * w + x) * 4) as usize;
                px[o] = ((x * 255 / w) as u8).saturating_add(stripes as u8 / 2);
                px[o + 1] = ((y * 255 / h) as u8).wrapping_add(n as u8);
                px[o + 2] = (stripes + n) as u8;
                px[o + 3] = 255;
            }
        }
        px
    }

    fn median(v: &mut [f64]) -> f64 {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[v.len() / 2]
    }

    /// Bilinear auf `tw × th` (wie die Grafikkarte sie beim Zeichnen anwendet).
    fn bilinear(w: u32, h: u32, px: &[u8], tw: u32, th: u32) -> Vec<u8> {
        let mut out = vec![0u8; (tw * th * 4) as usize];
        for y in 0..th {
            let fy = ((y as f32 + 0.5) * h as f32 / th as f32 - 0.5).clamp(0.0, (h - 1) as f32);
            let (y0, ty) = (fy as u32, fy.fract());
            let y1 = (y0 + 1).min(h - 1);
            for x in 0..tw {
                let fx = ((x as f32 + 0.5) * w as f32 / tw as f32 - 0.5).clamp(0.0, (w - 1) as f32);
                let (x0, tx) = (fx as u32, fx.fract());
                let x1 = (x0 + 1).min(w - 1);
                for c in 0..3 {
                    let g = |xx: u32, yy: u32| px[((yy * w + xx) * 4) as usize + c] as f32;
                    let top = g(x0, y0) * (1.0 - tx) + g(x1, y0) * tx;
                    let bot = g(x0, y1) * (1.0 - tx) + g(x1, y1) * tx;
                    out[((y * tw + x) * 4) as usize + c] = (top * (1.0 - ty) + bot * ty + 0.5) as u8;
                }
            }
        }
        out
    }

    fn psnr(a: &[u8], b: &[u8]) -> f64 {
        let mut se = 0f64;
        let mut n = 0f64;
        for (p, q) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
            for c in 0..3 {
                let d = p[c] as f64 - q[c] as f64;
                se += d * d;
                n += 1.0;
            }
        }
        10.0 * (255.0f64 * 255.0 / (se / n).max(1e-9)).log10()
    }

    #[test]
    #[ignore = "Messung, kein Test"]
    fn image_pipeline_bench() {
        let runs: usize = std::env::var("VELT_BENCH_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(9);
        let (w, h) = (4032u32, 3024u32);
        let src = synthetic(w, h);
        let fit = fit_edge(w, h);
        println!("quelle {w}×{h}, {runs} Läufe je Wert (Median), Obergrenzen 1000, {MAX_IMAGE_PX} und fit_edge {fit}");
        for cap in [1000u32, MAX_IMAGE_PX, fit] {
            let (mut t_down, mut t_mips, mut t_bleed) = (vec![], vec![], vec![]);
            let mut bytes = 0usize;
            let mut dims = (0, 0);
            for _ in 0..runs {
                let t = Instant::now();
                let (nw, nh, px) = downscale(w, h, src.clone(), cap);
                t_down.push(t.elapsed().as_secs_f64() * 1e3);
                dims = (nw, nh);
                let t = Instant::now();
                let mut levels = mip_chain(nw, nh, px);
                t_mips.push(t.elapsed().as_secs_f64() * 1e3);
                let t = Instant::now();
                bytes = 0;
                for (lw, lh, p) in &mut levels {
                    bleed(*lw, *lh, p);
                    bytes += p.len();
                }
                t_bleed.push(t.elapsed().as_secs_f64() * 1e3);
            }
            let (d, m, b) = (median(&mut t_down), median(&mut t_mips), median(&mut t_bleed));
            println!(
                "cap {cap:>4}: {}×{}  downscale {d:7.1} ms  mips {m:6.1} ms  bleed {b:5.1} ms  gesamt {:7.1} ms  Cache {:5.1} MiB",
                dims.0,
                dims.1,
                d + m + b,
                bytes as f64 / 1048576.0
            );
        }
        // Schärfe: Anzeige 1600×1200 px (800×600 pt bei Faktor 2) gegen die Referenz aus der Quelle.
        let (tw, th) = (1600u32, 1200u32);
        let (_, _, reference) = downscale(w, h, src.clone(), tw);
        for cap in [1000u32, MAX_IMAGE_PX, fit] {
            let (nw, nh, px) = downscale(w, h, src.clone(), cap);
            let shown = bilinear(nw, nh, &px, tw, th);
            println!("Schärfe bei {tw}×{th}: cap {cap:>4} → PSNR {:.2} dB gegen die Quelle", psnr(&reference, &shown));
        }
    }
}
