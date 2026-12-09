//! # velt-update
//!
//! Signierte **Delta-Updates** mit **automatischem Rollback** für macOS-App-Bundles.
//!
//! - **Signiert:** `manifest.json` wird mit Ed25519 signiert (`manifest.json.sig`). Der
//!   öffentliche Schlüssel (32 Byte) steckt in der App; unsignierte oder manipulierte
//!   Manifeste werden abgelehnt, *bevor* sie geparst werden.
//! - **Delta:** Nur geänderte Dateien werden geladen – als bsdiff-Patch gegen die
//!   installierte Version, wenn der deutlich kleiner ist, sonst ganz. Unveränderte Dateien
//!   werden lokal geklont (APFS: Copy-on-Write, kostet nichts).
//! - **Geprüft:** Jede rekonstruierte Datei wird per SHA-256 gegen das Manifest geprüft,
//!   bevor das neue Bundle bereitsteht. Optional zusätzlich `codesign --verify`.
//! - **Atomar:** Das neue Bundle entsteht neben dem alten (`Demo.app.velt-new`) und wird per
//!   `renamex_np(…, RENAME_SWAP)` in einem Schritt getauscht. Die alte Version bleibt als
//!   Backup (`Demo.app.velt-old`).
//! - **Rollback:** Die neue Version ist auf Probe, bis [`mark_healthy`] sie bestätigt.
//!   Startet sie zweimal, ohne gesund zu werden, tauscht [`startup_guard`] das Backup zurück.
//!
//! ## In der App
//!
//! ```ignore
//! use velt::prelude::*;
//!
//! fn main() {
//!     // URL, Schlüssel, Bundle-ID und Version stehen in der Info.plist (von `velt bundle`).
//!     let update = velt_update::Config::from_bundle();
//!     if let Some(cfg) = &update {
//!         velt_update::startup_guard(cfg); // ganz am Anfang: ggf. Rollback + Neustart
//!     }
//!
//!     let healthy = update.clone();
//!     App::new(|_cx| text("Hallo"))
//!         .on_healthy(move || {
//!             if let Some(cfg) = &healthy {
//!                 let _ = velt_update::mark_healthy(cfg); // Probezeit bestanden
//!             }
//!         })
//!         .run();
//! }
//!
//! // Irgendwo im Hintergrund-Thread:
//! fn update_im_hintergrund(cfg: velt_update::Config) -> velt_update::Result<()> {
//!     let updater = velt_update::Updater::new(cfg);
//!     if let Some(info) = updater.check()? {
//!         let staged = updater.download(&info, |p| eprintln!("{:.0} %", p.fraction() * 100.0))?;
//!         staged.install()?; // ab dem nächsten Start läuft die neue Version
//!     }
//!     Ok(())
//! }
//! ```
//!
//! Veröffentlicht wird über das Manifest- & Patch-Format in [`manifest`].

mod bundle;
mod error;
mod health;
mod keys;
mod manifest;
mod patch;
mod transport;
mod util;

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub use bundle::{bundle_of_exe, copy_tree, scan_bundle};
pub use error::{Error, Result};
pub use health::{Crash, Pending, Rollback, Startup, State, install_crash_hook, load_state, mark_healthy, startup_guard};
pub use keys::{PublicKey, SigningKey};
pub use manifest::{EntryKind, FORMAT, FileEntry, Manifest, PatchEntry};
pub use patch::{apply as apply_patch_bytes, diff as diff_patch_bytes};
pub use util::{compare_versions, format_bytes, is_newer, plist_string, rfc3339, sha256_hex};

use bundle::{clone_file, join, remove_tree, set_mode, sibling, swap};
use error::IoContext;
use health::save_state;
use transport::{Transport, resolve, sig_url};

/// Ein Patch wird nur genommen, wenn er höchstens 75 % der ganzen Datei groß ist.
const PATCH_WORTH_NUM: u64 = 3;
const PATCH_WORTH_DEN: u64 = 4;

/// Höchstgröße von `manifest.json` (Schutz vor Speicher-Erschöpfung).
const MANIFEST_LIMIT: u64 = 32 << 20;

/// Konfiguration des Updaters. Mit [`Config::new`] anlegen und Felder bei Bedarf
/// überschreiben: `Config { state_dir: Some(dir), ..Config::new(…) }`.
#[derive(Clone, Debug)]
pub struct Config {
    /// Bundle-ID, z. B. `com.example.demo` – muss im Manifest stehen.
    pub app_id: String,
    /// Version der *laufenden* App (`CFBundleShortVersionString`).
    pub current_version: String,
    /// `https://…/manifest.json` (oder `file://…` für Tests/lokale Spiegel).
    pub manifest_url: String,
    /// Öffentlicher Ed25519-Schlüssel; nur damit signierte Manifeste werden akzeptiert.
    pub public_key: PublicKey,
    /// Installiertes Bundle. `None` = aus dem laufenden Programm ableiten.
    pub bundle_path: Option<PathBuf>,
    /// Ordner für `velt-update.json`. `None` = `~/Library/Application Support/<app_id>`
    /// (oder `$VELT_UPDATE_STATE_DIR/<app_id>`, praktisch für Tests).
    pub state_dir: Option<PathBuf>,
    /// Starts ohne [`mark_healthy`], nach denen zurückgerollt wird (Vorgabe 2).
    pub max_unhealthy_boots: u32,
    /// Nach einem Rollback die alte Version sofort per `exec` starten (Vorgabe `true`).
    pub relaunch: bool,
    /// Vor dem Tausch `codesign --verify --deep --strict` auf das neue Bundle (Vorgabe `true`).
    pub verify_codesign: bool,
}

impl Config {
    pub fn new(
        app_id: impl Into<String>,
        current_version: impl Into<String>,
        manifest_url: impl Into<String>,
        public_key: PublicKey,
    ) -> Config {
        Config {
            app_id: app_id.into(),
            current_version: current_version.into(),
            manifest_url: manifest_url.into(),
            public_key,
            bundle_path: None,
            state_dir: None,
            max_unhealthy_boots: 2,
            relaunch: true,
            verify_codesign: true,
        }
    }

    /// Liest alles aus der Info.plist des laufenden Bundles (`CFBundleIdentifier`,
    /// `CFBundleShortVersionString`, `VeltUpdateURL`, `VeltUpdatePublicKey` – schreibt
    /// `velt bundle` aus `Velt.toml`). `None`, wenn die App nicht als Bundle läuft
    /// (z. B. `cargo run`) oder keine Updates konfiguriert sind.
    pub fn from_bundle() -> Option<Config> {
        let exe = std::env::current_exe().ok()?;
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        let bundle = bundle_of_exe(&exe)?;
        Config::from_bundle_path(&bundle).ok()
    }

    /// Wie [`Config::from_bundle`], aber für ein beliebiges Bundle (Werkzeuge, Tests).
    pub fn from_bundle_path(bundle: &Path) -> Result<Config> {
        let plist = bundle.join("Contents/Info.plist");
        let xml = fs::read_to_string(&plist).ctx("Info.plist lesen", &plist)?;
        let get = |k: &str| {
            plist_string(&xml, k)
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| Error::Config(format!("{k} fehlt in {}", plist.display())))
        };
        let key = PublicKey::from_base64(&get("VeltUpdatePublicKey")?)?;
        let mut cfg = Config::new(get("CFBundleIdentifier")?, get("CFBundleShortVersionString")?, get("VeltUpdateURL")?, key);
        cfg.bundle_path = Some(bundle.to_path_buf());
        Ok(cfg)
    }

    /// Das installierte Bundle (konfiguriert oder vom laufenden Programm abgeleitet).
    pub fn bundle(&self) -> Result<PathBuf> {
        if let Some(p) = &self.bundle_path {
            return Ok(p.clone());
        }
        let exe = std::env::current_exe().map_err(|e| Error::Config(format!("eigenes Programm nicht gefunden: {e}")))?;
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        bundle_of_exe(&exe).ok_or_else(|| {
            Error::Config(format!("{} liegt in keinem .app-Bundle – Updates gehen nur für gebündelte Apps", exe.display()))
        })
    }

    /// Ordner mit dem Update-Zustand dieser App.
    pub fn state_dir(&self) -> Result<PathBuf> {
        if let Some(d) = &self.state_dir {
            return Ok(d.clone());
        }
        if let Some(base) = std::env::var_os("VELT_UPDATE_STATE_DIR") {
            return Ok(PathBuf::from(base).join(&self.app_id));
        }
        let home = std::env::var_os("HOME").ok_or_else(|| Error::Config("HOME ist nicht gesetzt".into()))?;
        Ok(PathBuf::from(home).join("Library/Application Support").join(&self.app_id))
    }
}

/// Ein verfügbares, signaturgeprüftes Update.
#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub pub_date: String,
    /// Das vollständige (geprüfte) Manifest.
    pub manifest: Manifest,
    manifest_url: String,
}

/// Fortschritt beim Laden (nur Netzwerk-Bytes; lokale Klone kosten nichts).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

impl Progress {
    /// 0.0 … 1.0
    pub fn fraction(&self) -> f32 {
        if self.total == 0 { 1.0 } else { (self.done as f64 / self.total as f64).min(1.0) as f32 }
    }
}

/// Was ein Download gekostet hat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DownloadStats {
    /// Dateien im neuen Bundle.
    pub files: usize,
    /// Davon unverändert → lokal geklont.
    pub reused: usize,
    /// Davon per Patch aus der installierten Version rekonstruiert.
    pub patched: usize,
    /// Davon komplett geladen.
    pub downloaded: usize,
    /// Größe des neuen Bundles.
    pub bundle_bytes: u64,
    /// Größe aller geänderten Dateien (= Download ohne Delta).
    pub changed_bytes: u64,
    /// Tatsächlich übertragen (Patches + ganze Dateien).
    pub transferred_bytes: u64,
}

/// Lädt und installiert Updates. Blockierend – aus einem Hintergrund-Thread aufrufen.
pub struct Updater {
    cfg: Config,
    transport: Transport,
}

enum Step<'a> {
    Dir,
    Symlink,
    Reuse(PathBuf),
    Patch(PathBuf, &'a PatchEntry),
    Full,
}

impl Updater {
    pub fn new(cfg: Config) -> Updater {
        Updater { cfg, transport: Transport::new() }
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    /// Fragt das Manifest ab. `Some`, wenn eine neuere, gültig signierte Version für genau
    /// diese App bereitsteht (und nicht nach einem Rollback übersprungen wird).
    pub fn check(&self) -> Result<Option<UpdateInfo>> {
        let url = &self.cfg.manifest_url;
        let bytes = self.transport.get_bytes(url, MANIFEST_LIMIT)?;
        let sig = self
            .transport
            .get_bytes(&sig_url(url), 4096)
            .map_err(|e| Error::Signature(format!("manifest.json.sig nicht ladbar ({e})")))?;
        // Erst die Signatur über die exakten Bytes, dann parsen.
        self.cfg.public_key.verify(&bytes, &sig)?;
        let manifest = Manifest::parse(&bytes)?;
        if manifest.app_id != self.cfg.app_id {
            return Err(Error::Manifest(format!(
                "gehört zu „{}“, diese App ist „{}“",
                manifest.app_id, self.cfg.app_id
            )));
        }
        if !is_newer(&manifest.version, &self.cfg.current_version) {
            return Ok(None);
        }
        if load_state(&self.cfg).skipped_versions.contains(&manifest.version) {
            return Ok(None);
        }
        Ok(Some(UpdateInfo {
            version: manifest.version.clone(),
            notes: manifest.notes.clone(),
            pub_date: manifest.pub_date.clone(),
            manifest,
            manifest_url: url.clone(),
        }))
    }

    /// Baut das neue Bundle neben dem installierten auf (`<App>.app.velt-new`): unveränderte
    /// Dateien werden geklont, geänderte per Patch rekonstruiert oder ganz geladen. Jede Datei
    /// wird per SHA-256 geprüft. `progress` meldet die Netzwerk-Bytes.
    pub fn download(&self, info: &UpdateInfo, mut progress: impl FnMut(Progress)) -> Result<Staged> {
        let bundle = self.cfg.bundle()?;
        check_writable(&bundle)?;
        let installed = scan_bundle(&bundle)?;
        let mut local: HashMap<&str, PathBuf> = HashMap::new();
        for e in installed.iter().filter(|e| e.kind == EntryKind::File) {
            local.entry(e.sha256.as_str()).or_insert_with(|| join(&bundle, &e.path));
        }

        let mut stats = DownloadStats::default();
        let mut plan = Vec::with_capacity(info.manifest.files.len());
        for e in &info.manifest.files {
            let step = match e.kind {
                EntryKind::Dir => Step::Dir,
                EntryKind::Symlink => Step::Symlink,
                EntryKind::File => {
                    stats.files += 1;
                    stats.bundle_bytes += e.size;
                    if let Some(src) = local.get(e.sha256.as_str()) {
                        Step::Reuse(src.clone())
                    } else {
                        stats.changed_bytes += e.size;
                        let best = e.patches.iter().filter(|p| local.contains_key(p.from_sha256.as_str())).min_by_key(|p| p.size);
                        match best {
                            Some(p) if p.size * PATCH_WORTH_DEN <= e.size * PATCH_WORTH_NUM => {
                                Step::Patch(local[p.from_sha256.as_str()].clone(), p)
                            }
                            _ => Step::Full,
                        }
                    }
                }
            };
            plan.push((e, step));
        }
        let total: u64 = plan
            .iter()
            .map(|(e, s)| match s {
                Step::Patch(_, p) => p.size,
                Step::Full => e.size,
                _ => 0,
            })
            .sum();

        let staging = sibling(&bundle, ".velt-new");
        remove_tree(&staging)?;
        fs::create_dir(&staging).ctx("Update-Ordner anlegen", &staging)?;
        let mut done = 0u64;
        let mut tick = |n: u64| {
            done += n;
            progress(Progress { done, total });
        };
        let result = self.build_staging(info, &plan, &staging, &mut stats, &mut tick);
        if let Err(e) = result {
            let _ = remove_tree(&staging);
            return Err(e);
        }
        let root_mode = fs::metadata(&bundle).map(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions())).unwrap_or(0o755);
        set_mode(&staging, root_mode & 0o7777)?;
        Ok(Staged {
            cfg: self.cfg.clone(),
            bundle,
            staging,
            version: info.version.clone(),
            previous_version: self.cfg.current_version.clone(),
            stats,
        })
    }

    fn build_staging(
        &self,
        info: &UpdateInfo,
        plan: &[(&FileEntry, Step)],
        staging: &Path,
        stats: &mut DownloadStats,
        tick: &mut dyn FnMut(u64),
    ) -> Result<()> {
        for (e, step) in plan {
            let dst = join(staging, &e.path);
            match step {
                Step::Dir => fs::create_dir_all(&dst).ctx("Ordner anlegen", &dst)?,
                Step::Symlink => {
                    std::os::unix::fs::symlink(e.target.as_deref().unwrap_or_default(), &dst).ctx("Symlink anlegen", &dst)?
                }
                Step::Reuse(src) => {
                    clone_file(src, &dst).ctx("Datei klonen", &dst)?;
                    verify_file(&dst, e)?;
                    stats.reused += 1;
                }
                Step::Patch(src, p) => match self.apply_patch(info, src, p, e, &dst, tick) {
                    Ok(n) => {
                        stats.patched += 1;
                        stats.transferred_bytes += n;
                    }
                    Err(err @ Error::Network(_)) => return Err(err),
                    Err(err) => {
                        // Patch passt nicht (z. B. lokal veränderte Datei) → ganze Datei laden.
                        eprintln!("velt-update: Patch für {} nicht nutzbar ({err}) – lade ganze Datei", e.path);
                        let _ = fs::remove_file(&dst);
                        stats.transferred_bytes += self.fetch_full(info, e, &dst, tick)?;
                        stats.downloaded += 1;
                    }
                },
                Step::Full => {
                    stats.transferred_bytes += self.fetch_full(info, e, &dst, tick)?;
                    stats.downloaded += 1;
                }
            }
            if e.kind == EntryKind::File {
                set_mode(&dst, e.mode)?;
            }
        }
        // Ordner-Rechte zuletzt (von innen nach außen), damit nichts schreibgeschützt im Weg ist.
        for (e, _) in plan.iter().rev().filter(|(e, _)| e.kind == EntryKind::Dir) {
            set_mode(&join(staging, &e.path), e.mode)?;
        }
        Ok(())
    }

    /// Patch laden, prüfen, anwenden, Ergebnis prüfen und schreiben. Liefert die Netzwerk-Bytes.
    fn apply_patch(
        &self,
        info: &UpdateInfo,
        src: &Path,
        p: &PatchEntry,
        e: &FileEntry,
        dst: &Path,
        tick: &mut dyn FnMut(u64),
    ) -> Result<u64> {
        let url = resolve(&info.manifest_url, &p.url);
        let mut patch = Vec::with_capacity(p.size as usize);
        self.transport.fetch(&url, p.size, &mut patch, tick)?;
        if patch.len() as u64 != p.size || sha256_hex(&patch) != p.sha256 {
            return Err(Error::Integrity(format!("Patch für {} ist beschädigt", e.path)));
        }
        let old = fs::read(src).ctx("alte Datei lesen", src)?;
        let new = patch::apply(&old, &patch, e.size)?;
        if new.len() as u64 != e.size || sha256_hex(&new) != e.sha256 {
            return Err(Error::Integrity(format!("{} nach dem Patchen falsch", e.path)));
        }
        fs::write(dst, &new).ctx("Datei schreiben", dst)?;
        Ok(patch.len() as u64)
    }

    /// Ganze Datei streamen und dabei hashen.
    fn fetch_full(&self, info: &UpdateInfo, e: &FileEntry, dst: &Path, tick: &mut dyn FnMut(u64)) -> Result<u64> {
        let url = resolve(&info.manifest_url, e.url.as_deref().unwrap_or_default());
        let file = fs::File::create(dst).ctx("Datei anlegen", dst)?;
        let mut w = HashingWriter { inner: std::io::BufWriter::new(file), hasher: <sha2::Sha256 as sha2::Digest>::new() };
        let n = self.transport.fetch(&url, e.size, &mut w, tick)?;
        w.inner.flush().ctx("Datei schreiben", dst)?;
        let sha = util::hex(&sha2::Digest::finalize(w.hasher));
        if n != e.size || sha != e.sha256 {
            return Err(Error::Integrity(format!("{} ist beschädigt angekommen ({n} Bytes, erwartet {})", e.path, e.size)));
        }
        Ok(n)
    }
}

struct HashingWriter<W: Write> {
    inner: W,
    hasher: sha2::Sha256,
}

impl<W: Write> Write for HashingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        sha2::Digest::update(&mut self.hasher, &buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn verify_file(path: &Path, e: &FileEntry) -> Result<()> {
    let (sha, size) = util::sha256_file(path).ctx("Prüfsumme bilden", path)?;
    if sha != e.sha256 || size != e.size {
        return Err(Error::Integrity(format!("{} stimmt nach dem Kopieren nicht", e.path)));
    }
    Ok(())
}

/// Updates brauchen Schreibrechte im Ordner des Bundles – und kein „App Translocation“.
fn check_writable(bundle: &Path) -> Result<()> {
    let s = bundle.to_string_lossy();
    if s.contains("/AppTranslocation/") {
        return Err(Error::Install(
            "die App läuft aus einem Download-Ordner (App Translocation) – bitte erst in „Programme“ ziehen".into(),
        ));
    }
    let parent = bundle.parent().ok_or_else(|| Error::Config("Bundle hat keinen Eltern-Ordner".into()))?;
    let c = std::ffi::CString::new(parent.as_os_str().as_encoded_bytes()).map_err(|_| Error::Config("Pfad mit NUL".into()))?;
    // SAFETY: gültiger C-String.
    if unsafe { libc::access(c.as_ptr(), libc::W_OK) } != 0 {
        return Err(Error::Install(format!("keine Schreibrechte in {}", parent.display())));
    }
    Ok(())
}

/// Ein fertig aufgebautes, geprüftes neues Bundle – bereit zum Tausch.
pub struct Staged {
    cfg: Config,
    bundle: PathBuf,
    staging: PathBuf,
    /// Neue Version.
    pub version: String,
    /// Bisher installierte Version.
    pub previous_version: String,
    /// Was der Download gekostet hat.
    pub stats: DownloadStats,
}

impl Staged {
    /// Ordner des neuen Bundles (`<App>.app.velt-new`).
    pub fn path(&self) -> &Path {
        &self.staging
    }

    /// Tauscht das neue Bundle atomar an den Platz des alten; die alte Version bleibt als
    /// `<App>.app.velt-old`, bis [`mark_healthy`] sie löscht. Die laufende App bleibt
    /// unberührt – ab dem nächsten Start läuft die neue Version (auf Probe).
    pub fn install(self) -> Result<PathBuf> {
        if self.cfg.verify_codesign {
            verify_codesign(&self.staging)?;
        }
        let backup = sibling(&self.bundle, ".velt-old");
        remove_tree(&backup)?;
        // Zustand zuerst: stürzt etwas nach dem Tausch ab, gilt die Probezeit trotzdem.
        let mut st = load_state(&self.cfg);
        st.pending = Some(Pending {
            version: self.version.clone(),
            previous_version: self.previous_version.clone(),
            bundle: self.bundle.clone(),
            backup: backup.clone(),
            installed_at: util::now_unix(),
            boots: 0,
        });
        save_state(&self.cfg, &st)?;
        if let Err(e) = swap(&self.staging, &self.bundle) {
            st.pending = None;
            let _ = save_state(&self.cfg, &st);
            let _ = remove_tree(&self.staging);
            return Err(e);
        }
        // Unter `staging` liegt jetzt die alte Version → zum Backup machen.
        if let Err(e) = fs::rename(&self.staging, &backup) {
            eprintln!("velt-update: Backup bleibt unter {} ({e})", self.staging.display());
            if let Some(p) = &mut st.pending {
                p.backup = self.staging.clone();
            }
            save_state(&self.cfg, &st)?;
        }
        touch(&self.bundle);
        Ok(self.bundle)
    }

    /// [`install`](Self::install), dann die App neu starten: ein kleiner Helfer wartet, bis
    /// dieser Prozess beendet ist, und öffnet das Bundle erneut. Beendet den Prozess
    /// (`exit(0)`) – kehrt nur im Fehlerfall zurück.
    pub fn install_and_restart(self) -> Result<()> {
        let bundle = self.install()?;
        relaunch_after_exit(&bundle)?;
        std::process::exit(0);
    }

    /// Verwerfen (z. B. wenn der Nutzer „Später“ wählt und Platz frei werden soll).
    pub fn discard(self) -> Result<()> {
        remove_tree(&self.staging)
    }
}

/// Startet `bundle` neu, sobald dieser Prozess beendet ist (über LaunchServices / `open`).
/// Danach sollte die App sich selbst beenden.
pub fn relaunch_after_exit(bundle: &Path) -> Result<()> {
    let script = r#"while /bin/kill -0 "$1" 2>/dev/null; do /bin/sleep 0.2; done; exec /usr/bin/open "$2""#;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("velt-relaunch")
        .arg(std::process::id().to_string())
        .arg(bundle)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| Error::Install(format!("Neustart-Helfer startet nicht: {e}")))?;
    Ok(())
}

/// `codesign --verify --deep --strict` – das neue Bundle muss gültig signiert sein.
pub fn verify_codesign(bundle: &Path) -> Result<()> {
    let out = Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(bundle)
        .output()
        .map_err(|e| Error::Install(format!("codesign nicht aufrufbar: {e}")))?;
    if !out.status.success() {
        return Err(Error::Install(format!(
            "Codesignatur des neuen Bundles ungültig: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(())
}

/// Änderungszeit auffrischen, damit Finder/LaunchServices die neue Version bemerken.
fn touch(path: &Path) {
    if let Ok(c) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) {
        // SAFETY: gültiger C-String; NULL = „jetzt“.
        unsafe { libc::utimes(c.as_ptr(), std::ptr::null()) };
    }
}
