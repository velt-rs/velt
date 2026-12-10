//! Pixel des Tray-Symbols: Quellen sammeln (PNG/JPEG, SVG, ICO mit mehreren Größen), je
//! Zielgröße die passende wählen und sauber auf genau die Pixelgröße bringen, die das System will.
//!
//! Windows zeigt Tray-Symbole in `SM_CXSMICON` (16 px bei 100 %, 20 bei 125 %, 24 bei 150 %,
//! 32 bei 200 %) und skaliert alles andere selbst – grob, deshalb unscharf. Hier wird vorher
//! flächengenau verkleinert (jedes Quellpixel zählt mit seinem Anteil, auf vormultipliziertem
//! Alpha), ein SVG direkt in der Zielgröße gerastert. Reines Rust, ohne UI-Zustand.
//!
//! Warum kein Bikubisch/Lanczos beim Verkleinern: bei 4:1 (64 → 16 px) verwischen deren breite
//! Träger feine Linien stärker, und ihre negativen Keulen legen einen dunklen Ring um runde
//! Kanten. Die Flächenmittelung bleibt am schärfsten, ohne zu flimmern.

use std::sync::Arc;

/// RGBA8, nicht vormultipliziert.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Img {
    pub(crate) rgba: Vec<u8>,
    pub(crate) w: u32,
    pub(crate) h: u32,
}

#[derive(Clone, Debug)]
pub(crate) enum Source {
    Pixels(Img),
    /// SVG-Quelltext: wird je Zielgröße neu gerastert.
    Vector(Arc<[u8]>),
}

/// Alle Größen eines Symbols; leer = Vorgabe-Symbol des Systems bzw. von Velt.
#[derive(Clone, Debug, Default)]
pub(crate) struct IconSet {
    pub(crate) sources: Vec<Source>,
}

impl IconSet {
    /// PNG, JPEG (je eine Größe), ICO (alle Größen darin) oder SVG (vektorscharf).
    pub(crate) fn decode<B: AsRef<[u8]>>(inputs: &[B]) -> Result<IconSet, String> {
        let mut sources = Vec::new();
        for bytes in inputs {
            let bytes = bytes.as_ref();
            if velt_ui::is_svg(bytes) {
                // Einmal probehalber rastern: Fehler (kaputt, Feature `svg` fehlt) gleich melden.
                velt_ui::decode_image_fit(bytes, 16).map_err(|e| format!("Tray-Symbol: {e}"))?;
                sources.push(Source::Vector(bytes.into()));
            } else if let Some(images) = parse_ico(bytes) {
                if images.is_empty() {
                    return Err("Tray-Symbol: ICO ohne lesbares Bild (unterstützt: PNG und BMP)".into());
                }
                sources.extend(images.into_iter().map(Source::Pixels));
            } else {
                let img = velt_ui::decode_image(bytes).map_err(|e| format!("Tray-Symbol: {e}"))?;
                sources.push(Source::Pixels(Img { rgba: img.rgba.to_vec(), w: img.width, h: img.height }));
            }
        }
        Ok(IconSet { sources })
    }

    pub(crate) fn is_default(&self) -> bool {
        self.sources.is_empty()
    }

    /// Genau `size × size` Pixel: SVG in dieser Größe gerastert, sonst die kleinste Quelle, die
    /// mindestens so groß ist (gibt es keine, die größte), gefiltert verkleinert und mittig gesetzt.
    /// Leere Menge: ein weicher Punkt.
    pub(crate) fn render(&self, size: u32) -> Img {
        let size = size.max(1);
        let vector = self.sources.iter().find_map(|s| match s {
            Source::Vector(svg) => velt_ui::decode_image_fit(svg, size).ok(),
            Source::Pixels(_) => None,
        });
        if let Some(v) = vector {
            return fit_square(&Img { rgba: v.rgba.to_vec(), w: v.width, h: v.height }, size);
        }
        match pick(self.pixels(), size) {
            Some(img) => fit_square(img, size),
            None => dot(size, [255, 255, 255]),
        }
    }

    /// Die größte Fassung (macOS skaliert selbst auf die Menüleiste); ein SVG in `vector_edge` px.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(crate) fn largest(&self, vector_edge: u32) -> Option<Img> {
        if self.sources.iter().any(|s| matches!(s, Source::Vector(_))) {
            return Some(self.render(vector_edge));
        }
        self.pixels().max_by_key(|i| i.w.max(i.h)).cloned()
    }

    /// Alle Pixelgrößen (Linux: der StatusNotifier-Host wählt selbst); ein SVG in `vector_edges`.
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
    pub(crate) fn all(&self, vector_edges: &[u32]) -> Vec<Img> {
        if self.sources.iter().any(|s| matches!(s, Source::Vector(_))) {
            return vector_edges.iter().map(|&e| self.render(e)).collect();
        }
        self.pixels().cloned().collect()
    }

    fn pixels(&self) -> impl Iterator<Item = &Img> {
        self.sources.iter().filter_map(|s| match s {
            Source::Pixels(i) => Some(i),
            Source::Vector(_) => None,
        })
    }
}

/// Kleinste Fassung mit längerer Kante ≥ `size`; sonst die größte.
fn pick<'a>(images: impl Iterator<Item = &'a Img>, size: u32) -> Option<&'a Img> {
    let images: Vec<&Img> = images.collect();
    let edge = |i: &&&Img| i.w.max(i.h);
    images.iter().filter(|i| edge(i) >= size).min_by_key(edge).or_else(|| images.iter().max_by_key(edge)).copied()
}

/// Auf `size × size` bringen: Seitenverhältnis bleibt, längere Kante = `size`, mittig.
pub(crate) fn fit_square(img: &Img, size: u32) -> Img {
    if img.w == size && img.h == size {
        return img.clone();
    }
    let k = size as f32 / img.w.max(img.h) as f32;
    let nw = ((img.w as f32 * k).round() as u32).clamp(1, size);
    let nh = ((img.h as f32 * k).round() as u32).clamp(1, size);
    let scaled = resample(img, nw, nh);
    if nw == size && nh == size {
        return scaled;
    }
    let mut out = vec![0u8; (size * size * 4) as usize];
    let (ox, oy) = ((size - nw) / 2, (size - nh) / 2);
    for y in 0..nh {
        let src = (y * nw * 4) as usize;
        let dst = (((y + oy) * size + ox) * 4) as usize;
        out[dst..dst + (nw * 4) as usize].copy_from_slice(&scaled.rgba[src..src + (nw * 4) as usize]);
    }
    Img { rgba: out, w: size, h: size }
}

/// Catmull-Rom (bikubisch, a = −0,5) – nur zum Vergrößern zu kleiner Quellen.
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

/// Gewichte je Zielpixel: (erstes Quellpixel, Gewichte). Verkleinern: Flächenanteil jedes
/// Quellpixels am Zielpixel (wie Pillows `BOX`); vergrößern: Catmull-Rom.
fn weights(src: u32, dst: u32) -> Vec<(usize, Vec<f32>)> {
    let scale = src as f32 / dst as f32;
    (0..dst)
        .map(|i| {
            let (first, mut w) = if scale > 1.0 {
                let (lo, hi) = (i as f32 * scale, (i + 1) as f32 * scale);
                let first = lo.floor() as usize;
                let last = (hi.ceil() as usize).min(src as usize);
                let w: Vec<f32> = (first..last).map(|j| (hi.min(j as f32 + 1.0) - lo.max(j as f32)).max(0.0)).collect();
                (first, w)
            } else {
                let center = (i as f32 + 0.5) * scale;
                let first = ((center - 2.0).floor().max(0.0)) as usize;
                let last = ((center + 2.0).ceil() as usize).min(src as usize);
                (first, (first..last).map(|j| cubic(j as f32 + 0.5 - center)).collect())
            };
            let sum: f32 = w.iter().sum();
            if sum.abs() > f32::EPSILON {
                w.iter_mut().for_each(|v| *v /= sum);
            }
            (first, w)
        })
        .collect()
}

/// Zweistufig (erst Zeilen, dann Spalten) auf vormultipliziertem Alpha – keine dunklen Säume an
/// durchsichtigen Kanten.
pub(crate) fn resample(img: &Img, nw: u32, nh: u32) -> Img {
    if img.w == nw && img.h == nh {
        return img.clone();
    }
    let (w, h) = (img.w as usize, img.h as usize);
    let src: Vec<[f32; 4]> = img
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a]
        })
        .collect();
    let wx = weights(img.w, nw);
    let mut tmp = vec![[0f32; 4]; nw as usize * h];
    for y in 0..h {
        for (x, (first, ws)) in wx.iter().enumerate() {
            let mut acc = [0f32; 4];
            for (k, wt) in ws.iter().enumerate() {
                let p = src[y * w + first + k];
                for c in 0..4 {
                    acc[c] += p[c] * wt;
                }
            }
            tmp[y * nw as usize + x] = acc;
        }
    }
    let wy = weights(img.h, nh);
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    for (first, ws) in &wy {
        for x in 0..nw as usize {
            let mut acc = [0f32; 4];
            for (k, wt) in ws.iter().enumerate() {
                let p = tmp[(first + k) * nw as usize + x];
                for c in 0..4 {
                    acc[c] += p[c] * wt;
                }
            }
            let a = acc[3].clamp(0.0, 1.0);
            if a <= 0.5 / 255.0 {
                out.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            for c in acc.iter().take(3) {
                out.push(((c.clamp(0.0, a) / a) * 255.0).round() as u8);
            }
            out.push((a * 255.0).round() as u8);
        }
    }
    Img { rgba: out, w: nw, h: nh }
}

/// Vorlage einfärben: nur der Alphakanal zählt (wie macOS-Template-Bilder).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn tint(img: &mut Img, rgb: [u8; 3]) {
    for p in img.rgba.as_chunks_mut::<4>().0 {
        p[..3].copy_from_slice(&rgb);
    }
}

/// Weicher Punkt in genau `size` px (kantengeglättet in der Zielgröße, nicht verkleinert).
pub(crate) fn dot(size: u32, rgb: [u8; 3]) -> Img {
    let n = size.max(1);
    let c = n as f32 / 2.0;
    let r = n as f32 * 11.0 / 32.0;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let a = ((r - (dx * dx + dy * dy).sqrt() + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
        }
    }
    Img { rgba, w: n, h: n }
}

// ---------------------------------------------------------------------- ICO

fn le16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// `.ico`: alle Bilder (PNG oder BMP mit 1/4/8/24/32 Bit). `None` = keine ICO-Datei.
pub(crate) fn parse_ico(b: &[u8]) -> Option<Vec<Img>> {
    if le16(b, 0)? != 0 || le16(b, 2)? != 1 {
        return None;
    }
    let count = le16(b, 4)? as usize;
    if count == 0 || b.len() < 6 + 16 * count {
        return None;
    }
    let mut out: Vec<Img> = Vec::new();
    for i in 0..count {
        let e = 6 + 16 * i;
        let (len, off) = (le32(b, e + 8)? as usize, le32(b, e + 12)? as usize);
        let Some(data) = b.get(off..off.checked_add(len)?) else { continue };
        let img = if data.starts_with(&[0x89, b'P', b'N', b'G']) {
            velt_ui::decode_image(data).ok().map(|d| Img { rgba: d.rgba.to_vec(), w: d.width, h: d.height })
        } else {
            parse_dib(data)
        };
        // Dieselbe Größe mehrmals (verschiedene Farbtiefen): die erste mit Alpha behalten.
        if let Some(img) = img
            && !out.iter().any(|o| o.w == img.w && o.h == img.h)
        {
            out.push(img);
        }
    }
    Some(out)
}

/// BMP-Bild in einer ICO-Datei: BITMAPINFOHEADER, Farbtabelle, Farbbild (von unten nach oben),
/// danach die 1-Bit-UND-Maske (doppelte Höhe im Kopf).
fn parse_dib(d: &[u8]) -> Option<Img> {
    let header = le32(d, 0)? as usize;
    let w = le32(d, 4)? as i32;
    let h2 = le32(d, 8)? as i32;
    let bpp = le16(d, 14)? as u32;
    let compression = le32(d, 16)?;
    if header < 40 || w <= 0 || h2 == 0 || w > 1024 || compression != 0 {
        return None;
    }
    let (w, h) = (w as u32, (h2.unsigned_abs() / 2).max(1));
    if h > 1024 {
        return None;
    }
    let colors = match bpp {
        1 | 4 | 8 => match le32(d, 32)? {
            0 => 1usize << bpp,
            n => n as usize,
        },
        24 | 32 => 0,
        _ => return None,
    };
    let palette = header;
    let pixels = palette + colors * 4;
    let stride = (w * bpp).div_ceil(32) as usize * 4;
    let mask = pixels + stride * h as usize;
    let mask_stride = w.div_ceil(32) as usize * 4;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut any_alpha = false;
    for y in 0..h as usize {
        let row = pixels + (h as usize - 1 - y) * stride;
        for x in 0..w as usize {
            let (r, g, bl, a) = match bpp {
                32 => {
                    let p = d.get(row + x * 4..row + x * 4 + 4)?;
                    (p[2], p[1], p[0], p[3])
                }
                24 => {
                    let p = d.get(row + x * 3..row + x * 3 + 3)?;
                    (p[2], p[1], p[0], 255)
                }
                _ => {
                    let bit = x * bpp as usize;
                    let byte = *d.get(row + bit / 8)?;
                    let idx = (byte >> (8 - bpp as usize - bit % 8)) & ((1u16 << bpp) - 1) as u8;
                    let p = d.get(palette + idx as usize * 4..palette + idx as usize * 4 + 4)?;
                    (p[2], p[1], p[0], 255)
                }
            };
            any_alpha |= bpp == 32 && a != 0;
            let o = (y * w as usize + x) * 4;
            rgba[o..o + 4].copy_from_slice(&[r, g, bl, a]);
        }
    }
    // Ohne Alphakanal (oder 32 Bit mit leerem Alpha) entscheidet die UND-Maske: 1 = durchsichtig.
    if !any_alpha {
        for y in 0..h as usize {
            let row = mask + (h as usize - 1 - y) * mask_stride;
            for x in 0..w as usize {
                let transparent = d.get(row + x / 8).is_some_and(|b| b & (0x80 >> (x % 8)) != 0);
                rgba[(y * w as usize + x) * 4 + 3] = if transparent { 0 } else { 255 };
            }
        }
    }
    Some(Img { rgba, w, h })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, p: [u8; 4]) -> Img {
        Img { rgba: p.repeat((w * h) as usize), w, h }
    }

    /// ICO mit einem 32-Bit-BMP (`w × w`, eine Farbe) und einem PNG.
    fn ico(bmp_size: u32, png: &[u8]) -> Vec<u8> {
        let mut dib = Vec::new();
        dib.extend_from_slice(&40u32.to_le_bytes());
        dib.extend_from_slice(&(bmp_size as i32).to_le_bytes());
        dib.extend_from_slice(&(2 * bmp_size as i32).to_le_bytes());
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&32u16.to_le_bytes());
        dib.extend_from_slice(&[0u8; 24]);
        for _ in 0..bmp_size * bmp_size {
            dib.extend_from_slice(&[30, 20, 10, 200]); // BGRA
        }
        dib.extend(std::iter::repeat_n(0u8, (bmp_size.div_ceil(32) * 4 * bmp_size) as usize));
        let mut out = Vec::new();
        out.extend_from_slice(&[0, 0, 1, 0, 2, 0]);
        let first = 6 + 32;
        for (size, data_len, off) in [(bmp_size, dib.len(), first), (0, png.len(), first + dib.len())] {
            out.extend_from_slice(&[size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
            out.extend_from_slice(&(data_len as u32).to_le_bytes());
            out.extend_from_slice(&(off as u32).to_le_bytes());
        }
        out.extend_from_slice(&dib);
        out.extend_from_slice(png);
        out
    }

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&[0, 128, 255, 255].repeat((w * h) as usize)).unwrap();
        drop(wr);
        out
    }

    #[test]
    fn downscale_keeps_flat_colors_and_exact_size() {
        let img = solid(64, 64, [200, 100, 50, 255]);
        for size in [16, 20, 24, 32] {
            let out = fit_square(&img, size);
            assert_eq!((out.w, out.h, out.rgba.len()), (size, size, (size * size * 4) as usize));
            assert!(out.rgba.as_chunks::<4>().0.iter().all(|p| *p == [200, 100, 50, 255]), "{size} px");
        }
    }

    #[test]
    fn transparent_edges_get_no_dark_fringe() {
        // Links weiß deckend, rechts durchsichtig schwarz: die Kante darf nicht grau werden.
        let mut img = solid(64, 64, [0, 0, 0, 0]);
        for y in 0..64 {
            for x in 0..32 {
                img.rgba[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        let out = resample(&img, 20, 20);
        for p in out.rgba.as_chunks::<4>().0 {
            if p[3] > 0 {
                assert_eq!(&p[..3], &[255, 255, 255], "Farbe bleibt weiß: {p:?}");
            }
        }
    }

    /// 4:1 auf ganzen Pixeln: genau der Mittelwert jedes 4×4-Blocks (scharf, kein Ring).
    #[test]
    fn integer_downscale_is_the_block_average() {
        let mut img = solid(8, 8, [0, 0, 0, 255]);
        for y in 0..8 {
            for x in 0..4 {
                img.rgba[(y * 8 + x) * 4..(y * 8 + x) * 4 + 3].copy_from_slice(&[255, 255, 255]);
            }
        }
        let out = resample(&img, 2, 2);
        assert_eq!(&out.rgba[..4], &[255, 255, 255, 255], "linker Block weiß");
        assert_eq!(&out.rgba[4..8], &[0, 0, 0, 255], "rechter Block schwarz, kein Übersprechen");
        let w = weights(64, 20);
        assert!(w.iter().all(|(_, ws)| (ws.iter().sum::<f32>() - 1.0).abs() < 1e-5));
        assert!(w.iter().all(|(_, ws)| ws.iter().all(|&v| v >= 0.0)), "keine negativen Keulen");
    }

    #[test]
    fn small_sources_are_scaled_up() {
        let out = fit_square(&solid(8, 8, [1, 2, 3, 255]), 24);
        assert_eq!((out.w, out.h), (24, 24));
        assert!(out.rgba.as_chunks::<4>().0.iter().all(|p| *p == [1, 2, 3, 255]));
    }

    #[test]
    fn non_square_sources_are_centered() {
        let out = fit_square(&solid(64, 32, [10, 20, 30, 255]), 16);
        assert_eq!((out.w, out.h), (16, 16));
        assert_eq!(out.rgba[3], 0, "oben leer");
        assert_eq!(out.rgba[((8 * 16 + 8) * 4 + 3) as usize], 255, "Mitte gefüllt");
    }

    #[test]
    fn picks_smallest_source_that_is_large_enough() {
        let set = IconSet { sources: [16, 32, 64].map(|s| Source::Pixels(solid(s, s, [s as u8, 0, 0, 255]))).into() };
        assert_eq!(set.render(16).rgba[0], 16, "16 genau");
        assert_eq!(set.render(20).rgba[0], 32, "20 aus 32");
        assert_eq!(set.render(24).rgba[0], 32, "24 aus 32");
        assert_eq!(set.render(40).rgba[0], 64, "40 aus 64");
        assert_eq!(set.render(128).rgba[0], 64, "größer als alles: die größte");
        assert_eq!(set.largest(44).map(|i| i.w), Some(64));
        assert_eq!(set.all(&[22]).len(), 3);
    }

    #[test]
    fn ico_with_bmp_and_png_entries() {
        let images = parse_ico(&ico(16, &png(48, 48))).expect("ICO");
        assert_eq!(images.iter().map(|i| (i.w, i.h)).collect::<Vec<_>>(), vec![(16, 16), (48, 48)]);
        assert_eq!(&images[0].rgba[..4], &[10, 20, 30, 200], "BGRA → RGBA, Alpha aus dem Bild");
        assert_eq!(&images[1].rgba[..4], &[0, 128, 255, 255]);
        let set = IconSet::decode(&[ico(16, &png(48, 48))]).unwrap();
        assert_eq!(set.render(16).rgba[..4], [10, 20, 30, 200], "16 px direkt aus dem BMP");
        assert_eq!(set.render(24).rgba[..4], [0, 128, 255, 255], "24 px aus dem 48er-PNG");
    }

    #[test]
    fn not_an_ico() {
        assert!(parse_ico(&png(4, 4)).is_none());
        assert!(parse_ico(&[0, 0, 1, 0]).is_none());
        assert!(IconSet::decode(&[b"kein Bild".to_vec()]).is_err());
    }

    #[test]
    fn dot_is_soft_and_exact() {
        let d = dot(32, [96, 96, 96]);
        assert_eq!((d.w, d.h, d.rgba.len()), (32, 32, 32 * 32 * 4));
        assert_eq!(d.rgba[3], 0, "Ecke durchsichtig");
        assert_eq!(d.rgba[((16 * 32 + 16) * 4 + 3) as usize], 255, "Mitte deckend");
        let mut t = dot(16, [0, 0, 0]);
        tint(&mut t, [255, 255, 255]);
        assert!(t.rgba.as_chunks::<4>().0.iter().all(|p| p[..3] == [255, 255, 255]));
    }
}
