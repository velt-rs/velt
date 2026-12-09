//! Geteilte Ressourcen für alle Tests eines Prozesses: GPU-Device und Schriftdatenbank.
//!
//! - **GPU** erst beim ersten Bild-Snapshot/Screenshot – Baum-, Klick- und Text-Tests laufen ganz
//!   ohne GPU (Layout und Zeichenliste rechnet die CPU). Ein Device für alle Test-Threads; jede
//!   `TestApp` bekommt ihren eigenen Renderer darauf. Rendern + Zurücklesen läuft nacheinander
//!   (eine Sperre), damit parallele Tests sich die GPU – oder unter Linux die CPU-Software-GPU
//!   lavapipe – nicht gegenseitig zerreißen.
//! - **Schriften** einmal laden (≈ 100–300 ms), danach je `TestApp` nur klonen.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use velt_render::{GlyphAtlas, OffscreenGpu, Renderer, Scene};
use velt_text::TextSystem;
use velt_text::cosmic_text::fontdb;

struct SharedGpu {
    gpu: OffscreenGpu,
    /// Adapter + Backend, z. B. `Apple M1 | Metal` oder `llvmpipe (LLVM 20.1.2, 256 bits) | Vulkan`.
    adapter: String,
}

static GPU: OnceLock<Result<SharedGpu, String>> = OnceLock::new();
/// Rendern + Zurücklesen nacheinander (siehe Moduldoku).
static RENDER: Mutex<()> = Mutex::new(());

fn shared() -> Result<&'static SharedGpu, String> {
    GPU.get_or_init(|| {
        let gpu = pollster::block_on(velt_render::offscreen_gpu())?;
        let info = gpu.adapter.get_info();
        let adapter = format!("{} | {:?}", info.name.trim(), info.backend);
        Ok(SharedGpu { gpu, adapter })
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// Gibt es eine GPU für Bild-Snapshots (echte GPU oder Software-Rendering wie lavapipe)?
///
/// Der erste Aufruf öffnet das Device (einmal je Prozess); Tests ohne Bild-Snapshots brauchen das
/// nie. Für Tests, die ohne GPU übersprungen werden sollen:
///
/// ```no_run
/// if !velt_testing::gpu_available() {
///     eprintln!("übersprungen: keine GPU");
///     return;
/// }
/// ```
pub fn gpu_available() -> bool {
    shared().is_ok()
}

/// Womit gerendert wird – Adapter und Backend, z. B. `Apple M1 | Metal`. `Err` mit Erklärung,
/// wenn es keine nutzbare GPU gibt.
pub fn renderer_info() -> Result<String, String> {
    shared().map(|g| g.adapter.clone())
}

/// Renderer einer `TestApp` (auf dem geteilten Device).
pub(crate) struct Gpu {
    renderer: Renderer,
}

impl Gpu {
    /// Renderer anlegen; der bisher CPU-seitig gefüllte Glyphen-Atlas zieht mit um (bei einem
    /// Fehler bleibt er, wo er ist).
    pub fn new(atlas: &mut GlyphAtlas) -> Result<Gpu, String> {
        let g = shared()?;
        let mut renderer = Renderer::new(&g.gpu.device, &g.gpu.queue, g.gpu.format);
        renderer.atlas = std::mem::take(atlas);
        Ok(Gpu { renderer })
    }

    pub fn atlas(&mut self) -> &mut GlyphAtlas {
        &mut self.renderer.atlas
    }

    /// Szene rendern und als RGBA8 zurücklesen.
    pub fn capture(&mut self, scene: &Scene, w: u32, h: u32) -> Vec<u8> {
        let _lock = RENDER.lock().unwrap_or_else(|e| e.into_inner());
        self.renderer.capture(scene, w, h)
    }
}

// ====================================================================== Schriften

static SYSTEM_FONTS: OnceLock<fontdb::Database> = OnceLock::new();

/// Wie `FontSystem::new()` in cosmic-text (und damit wie Velts Headless-Modus): alle
/// Systemschriften plus feste Ersatzfamilien.
fn system_fonts() -> &'static fontdb::Database {
    SYSTEM_FONTS.get_or_init(|| {
        let mut db = TextSystem::load_system_db();
        db.set_monospace_family("Noto Sans Mono");
        db.set_sans_serif_family("Open Sans");
        db.set_serif_family("DejaVu Serif");
        db
    })
}

/// Schriftdatenbank für eine `TestApp`: System (Vorgabe) oder nur die Schriften eines Ordners.
pub(crate) fn font_db(dir: Option<&Path>) -> Result<fontdb::Database, String> {
    let Some(dir) = dir else { return Ok(system_fonts().clone()) };
    static DIRS: Mutex<Vec<(PathBuf, fontdb::Database)>> = Mutex::new(Vec::new());
    let mut cache = DIRS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, db)) = cache.iter().find(|(p, _)| p == dir) {
        return Ok(db.clone());
    }
    let mut db = fontdb::Database::new();
    db.load_fonts_dir(dir);
    let Some(family) = db.faces().find_map(|f| f.families.first().map(|(n, _)| n.clone())) else {
        return Err(format!(
            "keine Schriften in {} (erwartet .ttf/.otf/.ttc – z. B. Inter oder Noto Sans)",
            dir.display()
        ));
    };
    // Alles, was nach einer generischen Familie fragt, landet bei den mitgebrachten Schriften.
    let mono = db
        .faces()
        .filter(|f| f.monospaced)
        .find_map(|f| f.families.first().map(|(n, _)| n.clone()))
        .unwrap_or_else(|| family.clone());
    db.set_sans_serif_family(family.clone());
    db.set_serif_family(family.clone());
    db.set_monospace_family(mono);
    db.set_cursive_family(family.clone());
    db.set_fantasy_family(family);
    cache.push((dir.to_path_buf(), db.clone()));
    Ok(db)
}
