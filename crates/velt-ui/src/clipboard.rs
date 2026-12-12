//! Zwischenablage für macOS, Windows und Linux (Wayland data-control, sonst X11) über `arboard`:
//! Text ([`get`]/[`set`]), im Finder/Explorer kopierte Dateien ([`files`]/[`set_files`]) und mit
//! dem Feature `clipboard-image` Bilder ([`image`]/[`set_image`]).
//!
//! Je Thread gibt es genau ein Handle: angelegt beim ersten Zugriff, danach wiederverwendet –
//! kein Prozess pro Einfügen. Die Zugriffe selbst laufen prozessweit nacheinander: parallel
//! gelesen/geschrieben stürzt `NSPasteboard` ab, und Windows erlaubt die Zwischenablage ohnehin
//! nur einem Thread zugleich. Ohne Bildschirm (Headless, CI, SSH ohne X11/Wayland) oder wenn das
//! System die Zwischenablage verweigert, liefern die Lesefunktionen nichts (`None`, leere Liste)
//! und die Schreibfunktionen tun nichts. Nichts davon löst eine Panik aus; ein Leseversuch wartet
//! höchstens so lange wie `arboard` (X11: 4 s).
//!
//! Linux: Den kopierten Inhalt stellt die App selbst bereit, solange eines ihrer Handles lebt.
//! Am besten vom UI-Thread aus kopieren – endet ein Hintergrund-Thread, verschwindet sein Handle.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Ein Bild aus der Zwischenablage: RGBA8-Pixel Zeile für Zeile, nicht vormultipliziert –
/// passt direkt zu [`image_rgba`](crate::image_rgba).
#[derive(Clone, PartialEq, Eq)]
pub struct ClipImage {
    /// Breite in Pixeln.
    pub w: u32,
    /// Höhe in Pixeln.
    pub h: u32,
    /// `w × h × 4` Bytes.
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for ClipImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ClipImage({}×{}, {} Bytes)", self.w, self.h, self.rgba.len())
    }
}

impl ClipImage {
    /// Passen die Pixel zur Größe (`w × h × 4` Bytes, nicht leer)?
    pub fn is_valid(&self) -> bool {
        self.w > 0
            && self.h > 0
            && (self.w as usize).checked_mul(self.h as usize).and_then(|n| n.checked_mul(4)) == Some(self.rgba.len())
    }

    /// Sind alle Pixel voll deckend (Bildschirmfotos, Fotos)?
    pub fn is_opaque(&self) -> bool {
        self.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255)
    }

    /// Als PNG kodieren, z. B. um ein eingefügtes Bild als Datei abzulegen – ohne Alphakanal,
    /// wenn alle Pixel deckend sind (ein Viertel weniger Daten). `None`, wenn die Pixel nicht zur
    /// Größe passen. Kodiert schnell statt maximal klein; große Bilder lieber im Hintergrund.
    pub fn to_png(&self) -> Option<Vec<u8>> {
        if !self.is_valid() {
            return None;
        }
        let opaque = self.is_opaque();
        let rgb: Vec<u8>;
        let data = if opaque {
            rgb = self.rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
            &rgb[..]
        } else {
            &self.rgba[..]
        };
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, self.w, self.h);
        enc.set_color(if opaque { png::ColorType::Rgb } else { png::ColorType::Rgba });
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(data).ok()?;
        writer.finish().ok()?;
        Some(out)
    }
}

/// Legt Text in die Zwischenablage. Ohne verfügbare Zwischenablage wirkungslos.
pub fn set(s: &str) {
    #[cfg(test)]
    if test_board::set(s) {
        return;
    }
    imp::set(s);
}

/// Text aus der Zwischenablage – `None`, wenn sie leer ist, keinen Text enthält oder nicht
/// verfügbar ist. Kopierte Dateien liefern hier je nach System ihren Namen; die Pfade selbst
/// gibt [`files`].
pub fn get() -> Option<String> {
    #[cfg(test)]
    if let Some(v) = test_board::get() {
        return v;
    }
    imp::get()
}

/// Im Finder/Explorer/Dateimanager kopierte Dateien und Ordner als absolute Pfade – leer, wenn
/// keine darin sind oder die Zwischenablage nicht verfügbar ist.
pub fn files() -> Vec<PathBuf> {
    #[cfg(test)]
    if let Some(v) = test_board::files() {
        return v;
    }
    imp::files()
}

/// Legt Dateien in die Zwischenablage (zum Einfügen im Finder/Explorer). Ohne verfügbare
/// Zwischenablage wirkungslos.
pub fn set_files(paths: &[impl AsRef<Path>]) {
    #[cfg(test)]
    if test_board::set_files(paths.iter().map(|p| p.as_ref().to_path_buf()).collect()) {
        return;
    }
    imp::set_files(paths);
}

/// Bild in der Zwischenablage (Bildschirmfoto, „Bild kopieren“ im Browser) als RGBA8 –
/// `None` ohne Bild, ohne Zwischenablage oder ohne das Feature `clipboard-image`. Dekodiert das
/// ganze Bild: nur aufrufen, wenn es gebraucht wird (z. B. beim Einfügen), nicht je Frame.
pub fn image() -> Option<ClipImage> {
    #[cfg(test)]
    if let Some(v) = test_board::image() {
        return v;
    }
    imp::image()
}

/// Legt ein Bild in die Zwischenablage. Ohne das Feature `clipboard-image`, ohne Zwischenablage
/// oder bei unpassenden Pixeln ([`ClipImage::is_valid`]) wirkungslos.
pub fn set_image(img: &ClipImage) {
    #[cfg(test)]
    if test_board::set_image(img.clone()) {
        return;
    }
    if img.is_valid() {
        imp::set_image(img);
    }
}

/// Gibt es einen Bildschirm-Server, über den die Zwischenablage läuft? macOS und Windows haben
/// immer einen; Linux/BSD nur mit `WAYLAND_DISPLAY` oder `DISPLAY` (sonst gar nicht erst verbinden).
fn display_available(needs_server: bool, env: &dyn Fn(&str) -> Option<OsString>) -> bool {
    !needs_server || ["WAYLAND_DISPLAY", "DISPLAY"].iter().any(|k| env(k).is_some_and(|v| !v.is_empty()))
}

#[cfg(any(windows, all(unix, not(any(target_os = "android", target_os = "ios", target_os = "emscripten")))))]
mod imp {
    use std::cell::RefCell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, PoisonError};

    thread_local! {
        /// `None` = noch nicht geöffnet, `Some(None)` = nicht verfügbar (gemerkt), sonst das Handle.
        static HANDLE: RefCell<Option<Option<arboard::Clipboard>>> = const { RefCell::new(None) };
    }

    /// Ein Zugriff zur Zeit, prozessweit (siehe Modul-Doku).
    static ACCESS: Mutex<()> = Mutex::new(());

    #[cfg(test)]
    thread_local! {
        pub(super) static OPENED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    /// Führt `f` mit dem Handle dieses Threads aus (öffnet es beim ersten Mal).
    fn with<R>(f: impl FnOnce(&mut arboard::Clipboard) -> Option<R>) -> Option<R> {
        HANDLE.with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            let _access = ACCESS.lock().unwrap_or_else(PoisonError::into_inner);
            let handle = slot.get_or_insert_with(|| open(&|k| std::env::var_os(k))).as_mut()?;
            catch_unwind(AssertUnwindSafe(|| f(handle))).ok().flatten()
        })
    }

    pub(super) fn open(env: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Option<arboard::Clipboard> {
        #[cfg(test)]
        OPENED.with(|n| n.set(n.get() + 1));
        let needs_server = cfg!(not(any(windows, target_os = "macos")));
        if !super::display_available(needs_server, env) {
            return None;
        }
        match catch_unwind(arboard::Clipboard::new) {
            Ok(Ok(cb)) => Some(cb),
            Ok(Err(e)) => {
                warn_once(&e.to_string());
                None
            }
            Err(_) => {
                warn_once("panic while opening");
                None
            }
        }
    }

    /// Einmal je Prozess melden – Headless ohne Bildschirm bleibt still (dort ist das normal).
    fn warn_once(why: &str) {
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            eprintln!("velt: clipboard not available ({why}) – copy/paste will have no effect");
        }
    }

    pub fn set(s: &str) {
        with(|cb| cb.set_text(s).ok());
    }

    pub fn get() -> Option<String> {
        with(|cb| cb.get_text().ok())
    }

    pub fn files() -> Vec<PathBuf> {
        with(|cb| cb.get().file_list().ok()).unwrap_or_default()
    }

    pub fn set_files(paths: &[impl AsRef<Path>]) {
        with(|cb| cb.set().file_list(paths).ok());
    }

    #[cfg(feature = "clipboard-image")]
    pub fn image() -> Option<super::ClipImage> {
        with(|cb| {
            let img = cb.get_image().ok()?;
            let (w, h) = (u32::try_from(img.width).ok()?, u32::try_from(img.height).ok()?);
            Some(super::ClipImage { w, h, rgba: img.bytes.into_owned() })
        })
        .filter(super::ClipImage::is_valid)
    }

    #[cfg(not(feature = "clipboard-image"))]
    pub fn image() -> Option<super::ClipImage> {
        None
    }

    #[cfg(feature = "clipboard-image")]
    pub fn set_image(img: &super::ClipImage) {
        let data = arboard::ImageData {
            width: img.w as usize,
            height: img.h as usize,
            bytes: std::borrow::Cow::Borrowed(&img.rgba),
        };
        with(|cb| cb.set_image(data).ok());
    }

    #[cfg(not(feature = "clipboard-image"))]
    pub fn set_image(_img: &super::ClipImage) {}
}

#[cfg(not(any(windows, all(unix, not(any(target_os = "android", target_os = "ios", target_os = "emscripten"))))))]
mod imp {
    use std::path::{Path, PathBuf};

    pub fn set(_s: &str) {}

    pub fn get() -> Option<String> {
        None
    }

    pub fn files() -> Vec<PathBuf> {
        Vec::new()
    }

    pub fn set_files(_paths: &[impl AsRef<Path>]) {}

    pub fn image() -> Option<super::ClipImage> {
        None
    }

    pub fn set_image(_img: &super::ClipImage) {}
}

/// Zwischenablage nur im Speicher dieses Threads – Tests teilen sich sonst die echte des Systems.
/// Wie die echte hält sie genau einen Inhalt: Text, Dateien oder ein Bild.
#[cfg(test)]
pub(crate) mod test_board {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::ClipImage;

    #[derive(Clone, Default)]
    pub(crate) enum Content {
        #[default]
        Empty,
        Text(String),
        Files(Vec<PathBuf>),
        Image(ClipImage),
    }

    thread_local! {
        static BOARD: RefCell<Option<Content>> = const { RefCell::new(None) };
    }

    /// Ab jetzt landen alle Zugriffe dieses Threads im Speicher statt im System.
    pub(crate) fn enable() {
        BOARD.with(|b| *b.borrow_mut() = Some(Content::Empty));
    }

    /// Inhalt ersetzen (`false`: Test-Zwischenablage nicht eingeschaltet).
    fn put(c: Content) -> bool {
        BOARD.with(|b| match &mut *b.borrow_mut() {
            Some(v) => {
                *v = c;
                true
            }
            None => false,
        })
    }

    /// Inhalt lesen (`None`: Test-Zwischenablage nicht eingeschaltet).
    fn read<R>(f: impl FnOnce(&Content) -> R) -> Option<R> {
        BOARD.with(|b| b.borrow().as_ref().map(f))
    }

    pub(super) fn set(s: &str) -> bool {
        put(Content::Text(s.to_string()))
    }

    pub(super) fn set_files(paths: Vec<PathBuf>) -> bool {
        put(Content::Files(paths))
    }

    pub(super) fn set_image(img: ClipImage) -> bool {
        put(Content::Image(img))
    }

    pub(super) fn get() -> Option<Option<String>> {
        read(|c| if let Content::Text(t) = c { Some(t.clone()) } else { None })
    }

    pub(super) fn files() -> Option<Vec<PathBuf>> {
        read(|c| if let Content::Files(f) = c { f.clone() } else { Vec::new() })
    }

    pub(super) fn image() -> Option<Option<ClipImage>> {
        read(|c| if let Content::Image(i) = c { Some(i.clone()) } else { None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_detection_reads_injected_env() {
        let none = |_: &str| None;
        let x11 = |k: &str| (k == "DISPLAY").then(|| OsString::from(":0"));
        let wayland = |k: &str| (k == "WAYLAND_DISPLAY").then(|| OsString::from("wayland-0"));
        let empty = |_: &str| Some(OsString::new());
        assert!(!display_available(true, &none), "SSH/CI ohne X11/Wayland");
        assert!(!display_available(true, &empty), "leere Variable zählt nicht");
        assert!(display_available(true, &x11));
        assert!(display_available(true, &wayland));
        assert!(display_available(false, &none), "macOS/Windows brauchen keinen Server");
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn no_display_means_no_handle_and_no_hang() {
        let t = std::time::Instant::now();
        assert!(imp::open(&|_| None).is_none());
        assert!(t.elapsed() < std::time::Duration::from_millis(500));
    }

    #[cfg(any(windows, all(unix, not(any(target_os = "android", target_os = "ios", target_os = "emscripten")))))]
    #[test]
    fn one_handle_per_thread() {
        std::thread::spawn(|| {
            let _ = get();
            let _ = get();
            assert_eq!(imp::OPENED.with(|n| n.get()), 1, "Handle wird je Thread nur einmal geöffnet");
        })
        .join()
        .unwrap();
    }

    /// Mehrere Threads zugleich (läuft parallel zum Rundlauf-Test): kein Absturz, keine Verklemmung.
    #[test]
    fn parallel_reads_from_many_threads() {
        let threads: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    for _ in 0..10 {
                        let _ = get();
                        let _ = files();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
    }

    #[test]
    fn test_board_is_thread_local() {
        test_board::enable();
        assert_eq!(get(), None);
        set("nur hier");
        assert_eq!(get().as_deref(), Some("nur hier"));
        std::thread::spawn(|| assert!(test_board::get().is_none())).join().unwrap();
    }

    #[test]
    fn test_board_holds_one_kind_at_a_time() {
        test_board::enable();
        set_files(&[PathBuf::from("/tmp/a.txt"), PathBuf::from("/tmp/b")]);
        assert_eq!(files(), vec![PathBuf::from("/tmp/a.txt"), PathBuf::from("/tmp/b")]);
        assert_eq!((get(), image()), (None, None));
        let img = ClipImage { w: 1, h: 1, rgba: vec![1, 2, 3, 255] };
        set_image(&img);
        assert_eq!(image(), Some(img));
        assert!(files().is_empty(), "ein neuer Inhalt ersetzt den alten");
        set("Text");
        assert_eq!((get().as_deref(), image()), (Some("Text"), None));
    }

    #[test]
    fn images_check_their_size() {
        assert!(ClipImage { w: 2, h: 1, rgba: vec![0; 8] }.is_valid());
        assert!(!ClipImage { w: 2, h: 1, rgba: vec![0; 7] }.is_valid(), "zu wenige Bytes");
        assert!(!ClipImage { w: 0, h: 0, rgba: Vec::new() }.is_valid(), "leer");
        assert_eq!(ClipImage { w: 2, h: 2, rgba: vec![0; 3] }.to_png(), None);
        assert_eq!(format!("{:?}", ClipImage { w: 2, h: 1, rgba: vec![0; 8] }), "ClipImage(2×1, 8 Bytes)");
    }

    /// Farbtyp im IHDR-Block eines PNG (2 = RGB, 6 = RGBA).
    fn png_color_type(png: &[u8]) -> u8 {
        assert_eq!(&png[1..4], b"PNG");
        png[25]
    }

    #[test]
    fn png_keeps_pixels_and_drops_alpha_only_when_opaque() {
        // 3×2, deckend: RGB-PNG, Pixel kommen unverändert zurück.
        let rgba: Vec<u8> = (0..6u8).flat_map(|i| [i * 40, 255 - i * 40, i, 255]).collect();
        let opaque = ClipImage { w: 3, h: 2, rgba };
        assert!(opaque.is_opaque());
        let png = opaque.to_png().unwrap();
        assert_eq!(png_color_type(&png), 2);
        let back = crate::decode_image(&png).unwrap();
        assert_eq!((back.width, back.height, &back.rgba[..]), (3, 2, &opaque.rgba[..]));
        // Ein halb durchsichtiges Pixel: RGBA bleibt.
        let mut rgba = opaque.rgba.clone();
        rgba[7] = 128;
        let soft = ClipImage { w: 3, h: 2, rgba };
        assert!(!soft.is_opaque());
        let png = soft.to_png().unwrap();
        assert_eq!(png_color_type(&png), 6);
        assert_eq!(&crate::decode_image(&png).unwrap().rgba[..], &soft.rgba[..]);
    }

    #[test]
    fn clipboard_roundtrip_if_available() {
        let prev = get();
        let probe = "Velt Zwischenablage ✓ 🦀";
        set(probe);
        if let Some(got) = get() {
            assert_eq!(got, probe);
        }
        if let Some(old) = prev {
            set(&old);
        }
    }

    /// Dateien und Bild durch die echte Zwischenablage des Systems – überschreibt sie kurz, darum
    /// nur auf Wunsch: `cargo test -p velt-ui --features clipboard-image -- --ignored clipboard`.
    /// Was vorher darin war (Text, Dateien oder Bild), kommt danach zurück.
    #[test]
    #[ignore = "überschreibt kurz die echte Zwischenablage"]
    fn system_clipboard_files_and_image() {
        let (prev_files, prev_image, prev_text) = (files(), image(), get());
        let dir = std::env::temp_dir().join(format!("velt-clip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("bericht.txt");
        std::fs::write(&file, "x").unwrap();
        let file = std::fs::canonicalize(&file).unwrap();

        set_files(&[file.clone(), dir.clone()]);
        let got: Vec<PathBuf> = files().iter().map(|p| std::fs::canonicalize(p).unwrap()).collect();
        assert_eq!(got, vec![file.clone(), std::fs::canonicalize(&dir).unwrap()]);

        let img = ClipImage { w: 4, h: 3, rgba: (0..12u8).flat_map(|i| [i * 20, 100, 200 - i * 10, 255]).collect() };
        set_image(&img);
        if cfg!(feature = "clipboard-image") {
            assert_eq!(image().as_ref().map(|i| (i.w, i.h)), Some((4, 3)));
            assert_eq!(image().unwrap().rgba[..4], img.rgba[..4], "erstes Pixel");
            assert!(files().is_empty(), "das Bild hat die Dateien ersetzt");
        }
        set("Text statt Bild");
        assert_eq!(get().as_deref(), Some("Text statt Bild"));
        assert_eq!(image(), None, "Text hat das Bild ersetzt");

        // Vorherigen Inhalt zurücklegen.
        if !prev_files.is_empty() {
            set_files(&prev_files);
        } else if let Some(i) = prev_image {
            set_image(&i);
        } else if let Some(t) = prev_text {
            set(&t);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
