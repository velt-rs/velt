//! Glyphen-Atlas: CPU-seitige Verwaltung (Shelf-Packing) + ausstehende Uploads.
//! Die GPU-Texturen gehören dem Renderer; der Atlas sammelt nur, was hochmuss.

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
        }
    }

    /// Liefert die Glyphe aus dem Cache oder rastert sie genau einmal.
    ///
    /// Läuft für jede gezeichnete Glyphe in jedem Frame: der Treffer im Cache wird immer an der
    /// Aufrufstelle eingesetzt, das seltene Einfügen liegt daneben. Ohne die Aufteilung hing es an
    /// der Laune des Inliners (Codegen-Einheiten), ob der ganze Weg eingesetzt wurde – ein
    /// Unterschied von bis zu 10 % der Instruktionen eines Paint-Frames.
    #[inline]
    pub fn get_or_insert(&mut self, key: u64, rasterize: impl FnOnce() -> Option<GlyphBitmap>) -> Option<AtlasEntry> {
        if let Some(e) = self.map.get(&key) {
            return *e;
        }
        self.insert(key, rasterize())
    }

    /// Neue Glyphe in den Atlas legen (oder `None` merken, wenn sie leer ist).
    #[inline(never)]
    fn insert(&mut self, key: u64, bitmap: Option<GlyphBitmap>) -> Option<AtlasEntry> {
        let entry = match bitmap {
            None => None,
            Some(b) if b.width == 0 || b.height == 0 => None,
            Some(b) => {
                let (shelves, size) =
                    if b.color { (&mut self.color, COLOR_ATLAS_SIZE) } else { (&mut self.mask, MASK_ATLAS_SIZE) };
                match shelves.alloc(b.width + PAD * 2, b.height + PAD * 2) {
                    None => {
                        self.overflow = true;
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
