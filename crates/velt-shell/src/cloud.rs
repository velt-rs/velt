//! Cloud-, HTTP-, Background-Task- & JSON-Preferences-Helfer für Desktop-Apps und AI-Workflows.
//!
//! Alles blockierende (HTTP GET/POST, JSON-Sync) über `spawn_bg` starten – weckt die UI nach
//! Abschluss automatisch per `wake_ui()`.

#[cfg(feature = "cloud")]
use std::cell::Cell;
#[cfg(feature = "cloud")]
use std::fs;
#[cfg(feature = "cloud")]
use std::path::Path;
use std::path::PathBuf;
#[cfg(feature = "cloud")]
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
#[cfg(feature = "cloud")]
use std::time::{Duration, Instant};

#[cfg(feature = "cloud")]
fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::CryptoProvider::install_default(rustls::crypto::ring::default_provider());
        let tls_config = ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::Rustls)
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build();
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .tls_config(tls_config)
            .build()
            .new_agent()
    })
}

/// Hintergrund-Arbeit, die danach die UI weckt – siehe [`crate::spawn_bg`] (dort auch ohne `cloud::`).
pub use crate::spawn_bg;

/// Synchrones HTTP GET (aus `spawn_bg` aufrufen) mit optionalen Headern.
#[cfg(feature = "cloud")]
pub fn http_get(url: &str, headers: &[(&str, &str)]) -> Result<String, String> {
    let mut req = agent().get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.call().map_err(|e| format!("HTTP GET {url}: {e}"))?;
    resp.body_mut().read_to_string().map_err(|e| format!("HTTP Body lesen: {e}"))
}

/// Synchrones HTTP GET für Binärdaten (Bilder, Dateien) – höchstens 64 MB.
#[cfg(feature = "cloud")]
pub fn http_get_bytes(url: &str, headers: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut req = agent().get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.call().map_err(|e| format!("HTTP GET {url}: {e}"))?;
    resp.body_mut().with_config().limit(64 << 20).read_to_vec().map_err(|e| format!("HTTP Body lesen: {e}"))
}

/// Bild aus dem Netz (PNG, JPEG, GIF, WebP, SVG): geladen, sobald es sichtbar wird – im
/// Hintergrund, mit Platzhalter und Einblenden, je URL einmal (Cache mit Speicherbudget).
///
/// ```ignore
/// cloud::image_url("https://example.com/avatar.png").size(40.0, 40.0).rounded_full()
/// ```
#[cfg(feature = "cloud")]
pub fn image_url(url: &str) -> velt_ui::Element {
    let u = url.to_owned();
    velt_ui::image_loader(url, move || http_get_bytes(&u, &[]))
}

/// Synchrones HTTP POST JSON (z. B. für OpenAI/Anthropic/Cloudflare Worker APIs).
#[cfg(feature = "cloud")]
pub fn http_post_json(url: &str, json_body: &str, headers: &[(&str, &str)]) -> Result<String, String> {
    let mut req = agent().post(url).header("Content-Type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.send(json_body).map_err(|e| format!("HTTP POST {url}: {e}"))?;
    resp.body_mut().read_to_string().map_err(|e| format!("HTTP Body lesen: {e}"))
}

/// Pfad zu den JSON-App-Einstellungen `<Konfigurationsordner>/<app_id>/prefs.json`: macOS
/// `~/Library/Application Support`, Windows `%APPDATA%`, Linux `$XDG_CONFIG_HOME` bzw. `~/.config`
/// (siehe [`velt_core::paths`]). Die App-ID wird zum harmlosen Ordnernamen (keine Pfadtrenner).
pub fn prefs_path(app_id: &str) -> PathBuf {
    velt_core::paths::app_config_dir(app_id)
        .unwrap_or_else(|| PathBuf::from(".").join(velt_core::paths::app_folder_name(app_id)))
        .join("prefs.json")
}

/// Frühere Velt-Versionen legten `prefs.json` auf jedem System unter `$HOME/Library/Application
/// Support/<app_id>` ab. Unter Windows/Linux wird diese Datei noch gelesen, bis neu gespeichert wird.
#[cfg(feature = "cloud")]
fn legacy_prefs_path(app_id: &str) -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return None;
    }
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty())?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join(velt_core::paths::app_folder_name(app_id))
            .join("prefs.json"),
    )
}

/// Inhalt von `prefs.json`.
#[cfg(feature = "cloud")]
type Prefs = serde_json::Map<String, serde_json::Value>;

/// Lädt die gespeicherte `prefs.json`-Map (leere Map falls noch nicht vorhanden).
#[cfg(feature = "cloud")]
pub fn prefs_load(app_id: &str) -> serde_json::Map<String, serde_json::Value> {
    load_from(&prefs_path(app_id), legacy_prefs_path(app_id).as_deref())
}

/// Speichert die `prefs.json`-Map atomar: Temp-Datei im selben Ordner, `sync_all`, dann `rename`
/// (ersetzt auch unter Windows) – ein Absturz hinterlässt nie eine halbe Datei. Ersetzt die ganze
/// Datei: einzelne Werte ändern mit [`prefs_update`], sonst gehen gleichzeitige Änderungen verloren.
#[cfg(feature = "cloud")]
pub fn prefs_save(app_id: &str, map: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let path = prefs_path(app_id);
    let _lock = PrefsLock::acquire(&path)?;
    save_to(&path, map)
}

/// Ändert `prefs.json` in einem Zug: laden, `edit` anwenden, atomar speichern – gesperrt gegen
/// gleichzeitige Änderungen aus anderen Threads und anderen Prozessen derselben App (ohne Sperre
/// lesen zwei Schreiber denselben Stand, und der zweite überschreibt die Änderung des ersten).
/// Liefert, was `edit` liefert. In `edit` keine weiteren Einstellungen speichern (das ist ein Fehler).
///
/// ```ignore
/// cloud::prefs_update(APP_ID, |prefs| {
///     prefs.insert("window_width".into(), 1200.into());
/// })?;
/// ```
#[cfg(feature = "cloud")]
pub fn prefs_update<R>(
    app_id: &str,
    edit: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>) -> R,
) -> Result<R, String> {
    update_at(&prefs_path(app_id), legacy_prefs_path(app_id).as_deref(), edit)
}

/// Liest einen String-Wert aus `prefs.json`.
#[cfg(feature = "cloud")]
pub fn pref_get_str(app_id: &str, key: &str) -> Option<String> {
    prefs_load(app_id).get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

/// Setzt einen String-Wert in `prefs.json` und speichert ihn dauerhaft (gesperrt wie
/// [`prefs_update`]).
#[cfg(feature = "cloud")]
pub fn pref_set_str(app_id: &str, key: &str, val: &str) -> Result<(), String> {
    prefs_update(app_id, |map| {
        map.insert(key.to_string(), serde_json::Value::String(val.to_string()));
    })
}

/// Map aus `path`; fehlt die Datei, aus `legacy` (frühere Ablage), sonst leer.
#[cfg(feature = "cloud")]
fn load_from(path: &Path, legacy: Option<&Path>) -> Prefs {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => match legacy.and_then(|p| fs::read_to_string(p).ok()) {
            Some(raw) => raw,
            None => return Prefs::new(),
        },
        Err(_) => return Prefs::new(),
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

#[cfg(feature = "cloud")]
fn save_to(path: &Path, map: &Prefs) -> Result<(), String> {
    let body = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    velt_core::paths::write_atomic(path, body.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

/// Lesen, `edit` anwenden, speichern – alles unter der Sperre.
#[cfg(feature = "cloud")]
fn update_at<R>(path: &Path, legacy: Option<&Path>, edit: impl FnOnce(&mut Prefs) -> R) -> Result<R, String> {
    let _lock = PrefsLock::acquire(path)?;
    let mut map = load_from(path, legacy);
    let out = edit(&mut map);
    save_to(path, &map)?;
    Ok(out)
}

/// So lange wird höchstens auf einen anderen Prozess gewartet; der hält die Sperre nur für Lesen
/// und Schreiben einer kleinen Datei.
#[cfg(feature = "cloud")]
const LOCK_WAIT: Duration = Duration::from_secs(5);

#[cfg(feature = "cloud")]
thread_local! {
    /// Hält dieser Thread die Sperre gerade (in `prefs_update`)? Ein zweites Sperren blockierte
    /// sich selbst.
    static HOLDS_LOCK: Cell<bool> = const { Cell::new(false) };
}

/// Sperre der Einstellungen für Lesen-Ändern-Schreiben, solange sie lebt: im Prozess ein Mutex,
/// zwischen Prozessen eine Sperrdatei neben `prefs.json` (`flock` bzw. `LockFileEx`). `prefs.json`
/// selbst lässt sich nicht sperren – `write_atomic` ersetzt sie bei jedem Speichern durch eine neue.
#[cfg(feature = "cloud")]
struct PrefsLock {
    /// Die Sperre fällt mit dem Schließen. `None`: Dateisystem ohne Sperren – dann schützt nur
    /// der Mutex (vor anderen Threads, nicht vor anderen Prozessen).
    _file: Option<fs::File>,
    _guard: MutexGuard<'static, ()>,
}

#[cfg(feature = "cloud")]
impl PrefsLock {
    fn acquire(path: &Path) -> Result<PrefsLock, String> {
        // Ein Mutex für alle Dateien: Einstellungen werden selten geschrieben.
        static IN_PROCESS: Mutex<()> = Mutex::new(());
        if HOLDS_LOCK.with(Cell::get) {
            return Err(format!("{}: in `prefs_update` keine weiteren Einstellungen speichern", path.display()));
        }
        let guard = IN_PROCESS.lock().unwrap_or_else(PoisonError::into_inner);
        let file = lock_file(path)?;
        HOLDS_LOCK.with(|h| h.set(true));
        Ok(PrefsLock { _file: file, _guard: guard })
    }
}

#[cfg(feature = "cloud")]
impl Drop for PrefsLock {
    fn drop(&mut self) {
        let _ = HOLDS_LOCK.try_with(|h| h.set(false));
    }
}

/// Sperrdatei neben der Einstellungsdatei: `.prefs.json.lock`. Bleibt liegen – wer sie löscht,
/// während ein anderer sie gesperrt hält, ließe zwei Schreiber gleichzeitig zu.
#[cfg(feature = "cloud")]
fn lock_path(path: &Path) -> PathBuf {
    let mut name = std::ffi::OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(".lock");
    path.with_file_name(name)
}

/// Sperrdatei neben `path` exklusiv sperren; auf einen anderen Prozess höchstens [`LOCK_WAIT`]
/// warten. `None`, wenn das Dateisystem nicht sperren kann.
#[cfg(feature = "cloud")]
fn lock_file(path: &Path) -> Result<Option<fs::File>, String> {
    let lock = lock_path(path);
    if let Some(dir) = lock.parent() {
        let _ = fs::create_dir_all(dir);
    }
    // Lässt sich die Sperrdatei nicht anlegen, scheitert gleich auch das Speichern – mit dessen Meldung.
    let Ok(file) = fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&lock) else {
        return Ok(None);
    };
    let deadline = Instant::now() + LOCK_WAIT;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(fs::TryLockError::WouldBlock) => {
                return Err(format!(
                    "{}: seit {} s von einem anderen Prozess gesperrt",
                    path.display(),
                    LOCK_WAIT.as_secs()
                ));
            }
            // Manche Netzlaufwerke können nicht sperren: dann schützt nur der Mutex im Prozess.
            Err(fs::TryLockError::Error(_)) => return Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn prefs_live_in_the_config_folder_of_the_os() {
        let config = velt_core::paths::config_dir().expect("Konfigurationsordner");
        let p = prefs_path("dev.velt.test");
        assert!(p.ends_with("dev.velt.test/prefs.json"), "{p:?}");
        assert_eq!(p.parent().and_then(Path::parent), Some(config.as_path()));
        // Eine App-ID mit Pfadteilen kommt nicht aus dem Ordner heraus.
        let evil = prefs_path("../../etc");
        assert_eq!(evil.parent().and_then(Path::parent), Some(config.as_path()), "{evil:?}");
        if !cfg!(target_os = "macos") {
            assert!(!p.components().any(|c| c.as_os_str() == "Library"), "macOS-Pfad auf {p:?}");
        }
    }
}

#[cfg(all(test, feature = "cloud"))]
mod prefs_tests {
    use super::*;

    /// Eigener leerer Ordner je Test im Temp-Ordner; wird am Ende entfernt.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir = std::env::temp_dir().join(format!("velt-prefs-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("Temp-Ordner");
            TempDir(dir)
        }

        fn prefs(&self) -> PathBuf {
            self.0.join("prefs.json")
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn set_at(path: &Path, key: &str, val: &str) -> Result<(), String> {
        update_at(path, None, |map| {
            map.insert(key.into(), val.into());
        })
    }

    /// Mehrere Threads setzen gleichzeitig verschiedene Schlüssel: keine Änderung geht verloren
    /// (vorher lasen zwei Schreiber denselben Stand, und der zweite überschrieb den ersten).
    #[test]
    fn concurrent_writes_keep_every_key() {
        let dir = TempDir::new("parallel");
        let path = dir.prefs();
        let writers: Vec<_> = (0..8)
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    for i in 0..6 {
                        set_at(&path, &format!("k{t}-{i}"), "x").expect("speichern");
                    }
                })
            })
            .collect();
        for w in writers {
            w.join().expect("Thread");
        }
        let map = load_from(&path, None);
        assert_eq!(map.len(), 48, "verlorene Änderungen – übrig: {:?}", map.keys().collect::<Vec<_>>());
    }

    /// Ein anderer Prozess derselben App hält die Sperre: Schreiben wartet, bis er fertig ist. (Ein
    /// eigener Handle auf die Sperrdatei sperrt wie ein fremder Prozess – `flock`/`LockFileEx`
    /// gelten je geöffneter Datei.)
    #[test]
    fn writer_waits_for_the_lock_of_another_process() {
        let dir = TempDir::new("lock");
        let path = dir.prefs();
        let other = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path(&path))
            .expect("Sperrdatei");
        other.lock().expect("sperren");
        let p = path.clone();
        let writer = std::thread::spawn(move || set_at(&p, "theme", "dark"));
        std::thread::sleep(Duration::from_millis(200));
        assert!(!path.exists(), "schreibt nicht, solange der andere Prozess die Sperre hält");
        other.unlock().expect("entsperren");
        writer.join().expect("Thread").expect("speichern");
        assert_eq!(load_from(&path, None).get("theme").and_then(|v| v.as_str()), Some("dark"));
    }

    /// Wer in `prefs_update` noch einmal speichert, bekommt einen Fehler, statt sich selbst zu
    /// blockieren; die äußere Änderung bleibt gültig.
    #[test]
    fn nested_write_in_an_update_fails_instead_of_blocking() {
        let dir = TempDir::new("nested");
        let path = dir.prefs();
        let inner = update_at(&path, None, |map| {
            map.insert("outer".into(), 1.into());
            set_at(&path, "inner", "x")
        })
        .expect("äußere Änderung");
        assert!(inner.is_err(), "verschachteltes Speichern muss scheitern");
        let map = load_from(&path, None);
        assert_eq!(map.get("outer"), Some(&1.into()));
        assert!(!map.contains_key("inner"));
        // Danach ist die Sperre wieder frei.
        set_at(&path, "later", "y").expect("speichern nach dem Update");
    }
}
