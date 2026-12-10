//! Glyphen-Atlas: CPU-seitige Verwaltung (Shelf-Packing) + ausstehende Uploads.
//! Die GPU-Texturen gehören dem Renderer; der Atlas sammelt nur, was hochmuss.

use std::sync::atomic::{AtomicU64, Ordering};
use velt_core::FxHashMap;

pub const MASK_ATLAS_SIZE: u32 = 2048;
/// 2048² RGBA (16 MB): Platz für Emoji, Bilder, farbige SVGs und Verläufe in Vektorpfaden.
pub const COLOR_ATLAS_SIZE: u32 = 2048;
const PAD: u32 = 1;

/// Fertig gerasterte Glyphe.
pub struct GlyphBitmap {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    /// true = RGBA (Emoji), false = 8-Bit-Maske.
    pub color: bool,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
pub struct AtlasEntry {
    /// Normierte UV (x, y, w, h).
    pub uv: [f32; 4],
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub color: bool,
}

pub(crate) struct Upload {
    pub color: bool,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

struct Row {
    y: u32,
    h: u32,
    x: u32,
}

struct Shelves {
    size: u32,
    rows: Vec<Row>,
    next_y: u32,
}

impl Shelves {
    fn new(size: u32) -> Self {
        Self { size, rows: Vec::new(), next_y: 0 }
    }

    fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        if w > self.size || h > self.size {
            return None;
        }
        let mut best: Option<usize> = None;
        for (i, row) in self.rows.iter().enumerate() {
            let fits = row.h >= h && row.x + w <= self.size && row.h <= h + h / 2 + 4;
            if fits && best.is_none_or(|b| self.rows[b].h > row.h) {
                best = Some(i);
            }
        }
        if let Some(i) = best {
            let row = &mut self.rows[i];
            let pos = (row.x, row.y);
            row.x += w;
            return Some(pos);
        }
        let rh = (h + 3) & !3;
        if self.next_y + rh > self.size {
            return None;
        }
        let y = self.next_y;
        self.next_y += rh;
        self.rows.push(Row { y, h: rh, x: w });
        Some((0, y))
    }

    fn used_fraction(&self) -> f32 {
        self.next_y as f32 / self.size as f32
    }
}

pub struct GlyphAtlas {
    map: FxHashMap<u64, Option<AtlasEntry>>,
    mask: Shelves,
    color: Shelves,
    pub(crate) uploads: Vec<Upload>,
    overflow: bool,
    /// Stand der Einträge, siehe [`GlyphAtlas::generation`].
    generation: u64,
}

/// Quelle für [`GlyphAtlas::generation`]: eindeutig über alle Atlanten des Prozesses, nie 0.
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);

fn next_generation() -> u64 {
    NEXT_GENERATION.fetch_add(1, Ordering::Relaxed)
}

impl Default for GlyphAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl GlyphAtlas {
    pub fn new() -> Self {
        Self {
            map: FxHashMap::with_capacity_and_hasher(1024, Default::default()),
            mask: Shelves::new(MASK_ATLAS_SIZE),
            color: Shelves::new(COLOR_ATLAS_SIZE),
            uploads: Vec::new(),
            overflow: false,
            generation: next_generation(),
        }
    }

    /// Stand der Einträge: bleibt gleich, solange jeder Schlüssel dasselbe Ergebnis liefert, und
    /// ändert sich beim Leeren und wenn ein Eintrag keinen Platz mehr fand. Über alle Atlanten
    /// eindeutig und nie 0 – wer Einträge zwischenspeichert (die Glyphen eines Text-Layouts), prüft
    /// damit, ob sie noch gelten.
    #[inline]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Liefert die Glyphe aus dem Cache oder rastert sie genau einmal.
    pub fn get_or_insert(&mut self, key: u64, rasterize: impl FnOnce() -> Option<GlyphBitmap>) -> Option<AtlasEntry> {
        if let Some(e) = self.map.get(&key) {
            return *e;
        }
        let entry = match rasterize() {
            None => None,
            Some(b) if b.width == 0 || b.height == 0 => None,
            Some(b) => {
                let (shelves, size) =
                    if b.color { (&mut self.color, COLOR_ATLAS_SIZE) } else { (&mut self.mask, MASK_ATLAS_SIZE) };
                match shelves.alloc(b.width + PAD * 2, b.height + PAD * 2) {
                    None => {
                        // Kein Platz: dieses `None` gilt nur bis zum Leeren – wer es zwischenspeichert,
                        // muss es dann neu anfragen.
                        self.overflow = true;
                        self.generation = next_generation();
                        return None;
                    }
                    Some((x, y)) => {
                        let (x, y) = (x + PAD, y + PAD);
                        let s = size as f32;
                        let entry = AtlasEntry {
                            uv: [x as f32 / s, y as f32 / s, b.width as f32 / s, b.height as f32 / s],
                            left: b.left,
                            top: b.top,
                            width: b.width,
                            height: b.height,
                            color: b.color,
                        };
                        self.uploads.push(Upload { color: b.color, x, y, w: b.width, h: b.height, data: b.data });
                        Some(entry)
                    }
                }
            }
        };
        self.map.insert(key, entry);
        entry
    }

    /// Überschreibt die Pixel eines vorhandenen Eintrags gleicher Größe an Ort und Stelle
    /// (z. B. nächster GIF-Frame). `false`, wenn der Schlüssel fehlt oder `data` nicht passt.
    pub fn update(&mut self, key: u64, data: Vec<u8>) -> bool {
        let Some(Some(e)) = self.map.get(&key).copied() else { return false };
        let (bpp, size) = if e.color { (4, COLOR_ATLAS_SIZE) } else { (1, MASK_ATLAS_SIZE) };
        if data.len() != (e.width * e.height) as usize * bpp {
            return false;
        }
        let (x, y) = ((e.uv[0] * size as f32).round() as u32, (e.uv[1] * size as f32).round() as u32);
        self.uploads.push(Upload { color: e.color, x, y, w: e.width, h: e.height, data });
        true
    }

    /// War der Atlas in diesem Frame voll? Dann leeren und neu zeichnen.
    pub fn take_overflow(&mut self) -> bool {
        std::mem::replace(&mut self.overflow, false)
    }

    pub fn clear(&mut self) {
        self.generation = next_generation();
        self.map.clear();
        self.mask = Shelves::new(MASK_ATLAS_SIZE);
        self.color = Shelves::new(COLOR_ATLAS_SIZE);
        self.uploads.clear();
    }

    pub fn glyph_count(&self) -> usize {
        self.map.len()
    }

    /// Belegung (0..1) der Masken- und Farbseite.
    pub fn usage(&self) -> (f32, f32) {
        (self.mask.used_fraction(), self.color.used_fraction())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bitmap(w: u32, h: u32) -> Option<GlyphBitmap> {
        Some(GlyphBitmap { left: 0, top: 0, width: w, height: h, color: false, data: vec![255; (w * h) as usize] })
    }

    /// Die Generation sagt Zwischenspeichern (Glyphen-Cache der Text-Layouts), ob ihre Einträge noch
    /// gelten: gleich beim Nachschlagen, Einfügen und Überschreiben, neu beim Leeren und bei Platzmangel.
    #[test]
    fn generation_changes_exactly_when_entries_become_invalid() {
        let mut atlas = GlyphAtlas::new();
        let other = GlyphAtlas::new();
        let g0 = atlas.generation();
        assert_ne!(g0, 0);
        assert_ne!(g0, other.generation(), "zwei Atlanten teilen nie eine Generation");

        let a = atlas.get_or_insert(1, || bitmap(10, 12)).expect("Platz");
        assert_eq!(atlas.get_or_insert(1, || unreachable!()).map(|e| e.uv), Some(a.uv));
        assert!(atlas.get_or_insert(2, || None).is_none());
        assert!(atlas.update(1, vec![0; 120]));
        assert_eq!(atlas.generation(), g0, "Einfügen und Überschreiben lassen alte Einträge gültig");

        atlas.clear();
        let g1 = atlas.generation();
        assert!(g1 != g0 && g1 != other.generation(), "Leeren macht alle Einträge ungültig");

        // Platzmangel: das `None` gilt nur bis zum Leeren.
        let mut key = 10;
        while atlas.get_or_insert(key, || bitmap(MASK_ATLAS_SIZE - 2, 600)).is_some() {
            key += 1;
        }
        assert!(atlas.take_overflow());
        assert_ne!(atlas.generation(), g1, "volle Seite: neue Generation");
    }
}
