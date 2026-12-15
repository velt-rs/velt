//! # velt-update
//!
//! Signierte **Delta-Updates** mit **automatischem Rollback** für macOS-App-Bundles, unter
//! Windows Updates über den (still ausgeführten) Installer der neuen Version.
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
//!   Backup (`Demo.app.velt-old`). Kann das Dateisystem nicht atomar tauschen (z. B. exFAT),
//!   geht es über drei Umbenennungen mit Journal, das ein unterbrochener Tausch beim nächsten
//!   Start repariert.
//! - **Rollback:** Die neue Version ist auf Probe, bis [`mark_healthy`] sie bestätigt.
//!   Startet sie zweimal, ohne gesund zu werden, tauscht [`startup_guard`] das Backup zurück.
//!
//! ## Systeme
//!
//! | | macOS (`.app`-Bundle) | Windows (Installer aus `velt bundle`) | Linux, portable Windows-Kopie |
//! |---|---|---|---|
//! | Prüfen ([`Updater::check`]): signiertes Manifest, Version, Notes | ja | ja | ja |
//! | Laden und prüfen | Delta ([`Updater::download`]) | Installer ([`Updater::download_installer`]) | nein |
//! | Installieren | atomarer Tausch ([`Staged::install`]) | Installer still nach Programmende ([`StagedInstaller::run_after_exit`]) | nein |
//! | Rollback | ja | nein | – |
//!
//! Unter Windows steht im Manifest je Plattform ein Installer (`installers["windows-x86_64"]`,
//! siehe [`manifest`]); der Updater lädt ihn, prüft Größe und SHA-256 und führt ihn nach dem
//! Beenden der App still aus (pro Benutzer, ohne Administratorrechte) – Details in
//! [`installer`](crate::StagedInstaller). Unter Linux und in portablen Windows-Kopien meldet der
//! Updater neue Versionen nur; [`Updater::can_install`] sagt vorab, ob hier installiert werden
//! kann, und warum nicht.
//!
//! Konfiguration: [`Config::from_bundle`] liest die Info.plist (macOS), [`Config::embedded`] die
//! Werte, die `velt bundle --update-url … --update-key …` beim Bauen ins Programm einbettet
//! (alle Systeme), [`Config::new`] nimmt sie direkt.
//!
//! ## In der App
//!
//! ```ignore
//! use velt::prelude::*;
//!
//! fn main() {
//!     // URL, Schlüssel, Bundle-ID und Version: Info.plist bzw. beim Bauen eingebettet (`velt bundle`).
//!     let update = velt_update::Config::from_bundle().or_else(velt_update::Config::embedded);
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

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

mod bundle;
mod error;
mod health;
mod installer;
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
pub use health::{
    Crash, Pending, Rollback, Startup, State, install_crash_hook, load_state, mark_healthy, startup_guard,
};
pub use installer::{
    InstallMode, InstallerOutcome, StagedInstaller, inno_setup_args, install_mode, take_installer_outcome,
};
pub use keys::{PublicKey, SigningKey};
pub use manifest::{
    EntryKind, FORMAT, FileEntry, INSTALLER_INNO_SETUP, InstallerEntry, Manifest, PatchEntry, platform,
};
pub use patch::{apply as apply_patch_bytes, diff as diff_patch_bytes};
pub use util::{compare_versions, format_bytes, is_newer, plist_string, rfc3339, sha256_hex};

use bundle::{
    check_no_symlink_parents, clone_file, create_new_file, join, join_checked, mode_of, recover_swap, remove_tree,
    set_mode, sibling, swap,
};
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
    /// Ordner für `velt-update.json`. `None` = Zustandsordner der App, siehe [`Config::state_dir`]
    /// (oder `$VELT_UPDATE_STATE_DIR/<app_id>`, praktisch für Tests).
    pub state_dir: Option<PathBuf>,
    /// Starts ohne [`mark_healthy`], nach denen zurückgerollt wird (Vorgabe 2).
    pub max_unhealthy_boots: u32,
    /// Nach einem Rollback die alte Version sofort neu starten (Vorgabe `true`; Unix per
    /// `exec`, Windows durch Starten des Programms und Beenden dieses Prozesses).
    pub relaunch: bool,
    /// Vor dem Tausch `codesign --verify --deep --strict` auf das neue Bundle (Vorgabe `true`,
    /// nur macOS – andere Systeme haben kein `codesign`).
    pub verify_codesign: bool,
    /// Auch *ältere* Versionen als die laufende annehmen (Vorgabe `false`). Nur für einen
    /// bewussten Rückruf einschalten – sonst könnte ein abgefangenes, altes (aber gültig
    /// signiertes) Manifest eine bekannte Lücke wieder einspielen.
    pub allow_downgrade: bool,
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
            allow_downgrade: false,
        }
    }

    /// Liest alles aus der Info.plist des laufenden Bundles (`CFBundleIdentifier`,
    /// `CFBundleShortVersionString`, `VeltUpdateURL`, `VeltUpdatePublicKey` – die letzten beiden
    /// schreibt `velt bundle --update-url … --update-key …`). `None`, wenn die App nicht als
    /// Bundle läuft (z. B. `cargo run`) oder keine Updates konfiguriert sind.
    pub fn from_bundle() -> Option<Config> {
        let exe = std::env::current_exe().ok()?;
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        let bundle = bundle_of_exe(&exe)?;
        Config::from_bundle_path(&bundle).ok()
    }

    /// Beim Bauen eingebettet: `velt bundle --update-url … --update-key …` setzt
    /// `VELT_BUNDLE_APP_ID`, `VELT_BUNDLE_VERSION`, `VELT_BUNDLE_UPDATE_URL` und
    /// `VELT_BUNDLE_UPDATE_KEY` für den Release-Build. Gibt es auf allen Systemen – unter Windows
    /// und Linux ist das der Platz der Info.plist. `None`, wenn nicht alle vier gesetzt waren
    /// (z. B. `cargo build`) oder der Schlüssel ungültig ist.
    pub fn embedded() -> Option<Config> {
        Config::from_parts(
            option_env!("VELT_EMBEDDED_APP_ID"),
            option_env!("VELT_EMBEDDED_VERSION"),
            option_env!("VELT_EMBEDDED_UPDATE_URL"),
            option_env!("VELT_EMBEDDED_UPDATE_KEY"),
        )
    }

    /// Beim Bauen eingebettet: soll die App Updates selbst laden, beim Beenden installieren und
    /// Bescheid geben (`auto = true` unter `[package.metadata.velt.updates]`, von `velt bundle`
    /// als `VELT_BUNDLE_UPDATE_AUTO=1` übergeben)? `false` ohne diese Angabe.
    pub fn embedded_auto_update() -> bool {
        flag_set(option_env!("VELT_EMBEDDED_UPDATE_AUTO"))
    }

    fn from_parts(app_id: Option<&str>, version: Option<&str>, url: Option<&str>, key: Option<&str>) -> Option<Config> {
        fn some(v: Option<&str>) -> Option<&str> {
            v.map(str::trim).filter(|v| !v.is_empty())
        }
        let key = PublicKey::from_base64(some(key)?).ok()?;
        Some(Config::new(some(app_id)?, some(version)?, some(url)?, key))
    }

    /// Wie [`Config::from_bundle`], aber für ein beliebiges Bundle (Werkzeuge, Tests).
    pub fn from_bundle_path(bundle: &Path) -> Result<Config> {
        let plist = bundle.join("Contents/Info.plist");
        let xml = fs::read_to_string(&plist).ctx("reading Info.plist", &plist)?;
        let get = |k: &str| {
            plist_string(&xml, k)
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| Error::Config(format!("{k} missing in {}", plist.display())))
        };
        let key = PublicKey::from_base64(&get("VeltUpdatePublicKey")?)?;
        let mut cfg =
            Config::new(get("CFBundleIdentifier")?, get("CFBundleShortVersionString")?, get("VeltUpdateURL")?, key);
        cfg.bundle_path = Some(bundle.to_path_buf());
        Ok(cfg)
    }

    /// Das installierte Bundle (konfiguriert oder vom laufenden Programm abgeleitet).
    pub fn bundle(&self) -> Result<PathBuf> {
        if let Some(p) = &self.bundle_path {
            return Ok(p.clone());
        }
        let exe = std::env::current_exe().map_err(|e| Error::Config(format!("own executable not found: {e}")))?;
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        bundle_of_exe(&exe).ok_or_else(|| Error::Config(not_installable(&exe)))
    }

    /// Ordner mit dem Update-Zustand dieser App (gerätebezogen, wandert nicht mit dem Profil):
    /// macOS `~/Library/Application Support/<id>`, Windows `%LOCALAPPDATA%\<id>`, sonst
    /// `$XDG_STATE_HOME/<id>` bzw. `~/.local/state/<id>` – siehe [`velt_core::paths::state_dir`].
    pub fn state_dir(&self) -> Result<PathBuf> {
        if let Some(d) = &self.state_dir {
            return Ok(d.clone());
        }
        // Die Bundle-ID wird ein Ordnername – sie darf nirgendwohin sonst zeigen.
        if manifest::check_rel_path(&self.app_id).is_err() || self.app_id.contains('/') {
            return Err(Error::Config(format!("bundle ID {:?} cannot be used as a folder name", self.app_id)));
        }
        if let Some(base) = std::env::var_os("VELT_UPDATE_STATE_DIR") {
            return Ok(PathBuf::from(base).join(&self.app_id));
        }
        let base = velt_core::paths::state_dir()
            .ok_or_else(|| Error::Config("no user folder for the update state (HOME/USERPROFILE missing)".into()))?;
        Ok(base.join(&self.app_id))
    }
}

/// `1`, `true`, `yes` oder `on` (Groß-/Kleinschreibung egal) – sonst aus.
fn flag_set(v: Option<&str>) -> bool {
    v.map(|v| v.trim().to_ascii_lowercase()).is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on"))
}

/// Warum hier kein Bundle getauscht wird – ehrlich je System.
fn not_installable(exe: &Path) -> String {
    if cfg!(target_os = "macos") {
        format!(
            "{} is not inside an .app bundle – the updater only installs updates into bundled apps \
             (`velt bundle`)",
            exe.display()
        )
    } else if cfg!(windows) {
        "on Windows the updater installs through the installer of the new version \
         (Updater::download_installer), not through an .app bundle"
            .to_string()
    } else {
        "on Linux the updater only reports new versions – please install the new package \
         (.deb, AppImage, archive)"
            .to_string()
    }
}

/// Ein verfügbares, signaturgeprüftes Update. Entsteht nur über [`Updater::check`].
#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub pub_date: String,
    /// Das vollständige (geprüfte) Manifest – zum Anzeigen. [`Updater::download`] arbeitet
    /// nur mit dem unveränderten, signierten Stand und lehnt Änderungen daran ab.
    pub manifest: Manifest,
    /// Genau das Manifest, dessen Signatur geprüft wurde (nicht von außen änderbar).
    signed: Manifest,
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
            .map_err(|e| Error::Signature(format!("could not load manifest.json.sig ({e})")))?;
        // Erst die Signatur über die exakten Bytes, dann parsen.
        self.cfg.public_key.verify(&bytes, &sig)?;
        let manifest = Manifest::parse(&bytes)?;
        self.check_manifest_for_us(&manifest)?;
        if !self.version_acceptable(&manifest.version) {
            return Ok(None);
        }
        // Release ohne macOS-Bundle (nur Windows): für eine macOS-App gibt es nichts zu holen.
        if cfg!(target_os = "macos") && !manifest.has_bundle() {
            return Ok(None);
        }
        if load_state(&self.cfg).skipped_versions.contains(&manifest.version) {
            return Ok(None);
        }
        Ok(Some(UpdateInfo {
            version: manifest.version.clone(),
            notes: manifest.notes.clone(),
            pub_date: manifest.pub_date.clone(),
            signed: manifest.clone(),
            manifest,
            manifest_url: url.clone(),
        }))
    }

    fn check_manifest_for_us(&self, manifest: &Manifest) -> Result<()> {
        if manifest.app_id != self.cfg.app_id {
            return Err(Error::Manifest(format!(
                "belongs to \"{}\", this app is \"{}\"",
                manifest.app_id, self.cfg.app_id
            )));
        }
        Ok(())
    }

    /// Downgrade-Schutz: nur echt neuere Versionen – ältere nur mit [`Config::allow_downgrade`].
    fn version_acceptable(&self, version: &str) -> bool {
        match compare_versions(version, &self.cfg.current_version) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => self.cfg.allow_downgrade,
            std::cmp::Ordering::Equal => false,
        }
    }

    /// Kann dieses Update hier installiert werden? `Ok` im macOS-`.app`-Bundle (wenn das Release
    /// ein Bundle hat) und in einer mit dem Installer installierten Windows-App (wenn das Release
    /// einen Inno-Setup-Installer für diese Plattform hat). Sonst der Grund in Klartext – die App
    /// meldet die Version dann nur.
    pub fn can_install(&self, info: &UpdateInfo) -> Result<()> {
        if cfg!(windows) {
            let exe = std::env::current_exe().map_err(|e| Error::Config(format!("own executable not found: {e}")))?;
            if self.installer_for(info).is_none() {
                return Err(Error::Config(format!(
                    "release {} has no installer for {} – please install the new version by hand",
                    info.version,
                    platform()
                )));
            }
            return match install_mode(&exe) {
                InstallMode::InnoSetup { .. } => Ok(()),
                InstallMode::Portable => Err(Error::Install(installer::portable_hint())),
            };
        }
        self.cfg.bundle()?;
        if !info.signed.has_bundle() {
            return Err(Error::Config(format!("release {} has no macOS bundle", info.version)));
        }
        Ok(())
    }

    /// Prüfungen vor jedem Download: unverändert seit der Signaturprüfung, passende App, kein
    /// Downgrade, Struktur gültig. Liefert das signierte Manifest.
    fn checked_signed<'a>(&self, info: &'a UpdateInfo) -> Result<&'a Manifest> {
        if info.manifest != info.signed || info.version != info.signed.version {
            return Err(Error::Manifest("was modified after the signature check – update aborted".into()));
        }
        let manifest = &info.signed;
        self.check_manifest_for_us(manifest)?;
        if !self.version_acceptable(&manifest.version) {
            return Err(Error::Manifest(format!(
                "version {} is not newer than the running {} – downgrade refused",
                manifest.version, self.cfg.current_version
            )));
        }
        manifest.validate()?;
        Ok(manifest)
    }

    /// Baut das neue Bundle neben dem installierten auf (`<App>.app.velt-new`): unveränderte
    /// Dateien werden geklont, geänderte per Patch rekonstruiert oder ganz geladen. Jede Datei
    /// wird per SHA-256 geprüft. `progress` meldet die Netzwerk-Bytes.
    pub fn download(&self, info: &UpdateInfo, mut progress: impl FnMut(Progress)) -> Result<Staged> {
        // Alle Prüfungen, *bevor* irgendetwas geschrieben wird.
        let manifest = self.checked_signed(info)?;
        if !manifest.has_bundle() {
            return Err(Error::Config(format!("release {} has no macOS bundle", manifest.version)));
        }
        let bundle = self.cfg.bundle()?;
        check_writable(&bundle)?;
        let installed = scan_bundle(&bundle)?;
        let mut local: HashMap<&str, PathBuf> = HashMap::new();
        for e in installed.iter().filter(|e| e.kind == EntryKind::File) {
            local.entry(e.sha256.as_str()).or_insert_with(|| join(&bundle, &e.path));
        }

        let mut stats = DownloadStats::default();
        let mut plan = Vec::with_capacity(manifest.files.len());
        for e in &manifest.files {
            let step = match e.kind {
                EntryKind::Dir => Step::Dir,
                EntryKind::Symlink => Step::Symlink,
                EntryKind::File => {
                    stats.files += 1;
                    stats.bundle_bytes = stats.bundle_bytes.saturating_add(e.size);
                    if let Some(src) = local.get(e.sha256.as_str()) {
                        Step::Reuse(src.clone())
                    } else {
                        stats.changed_bytes = stats.changed_bytes.saturating_add(e.size);
                        let best = e
                            .patches
                            .iter()
                            .filter(|p| local.contains_key(p.from_sha256.as_str()))
                            .min_by_key(|p| p.size);
                        match best {
                            Some(p)
                                if (p.size as u128) * (PATCH_WORTH_DEN as u128)
                                    <= (e.size as u128) * (PATCH_WORTH_NUM as u128) =>
                            {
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
            .fold(0u64, |total, n| total.saturating_add(n));

        let staging = sibling(&bundle, ".velt-new");
        remove_tree(&staging)?;
        fs::create_dir(&staging).ctx("creating update folder", &staging)?;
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
        let root_mode = fs::metadata(&bundle).map(|m| mode_of(&m)).unwrap_or(0o755);
        set_mode(&staging, root_mode & 0o777)?;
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
            // Pfad nochmals prüfen und sicherstellen, dass kein Symlink im Weg liegt: geschrieben
            // wird nur in frisch angelegte, echte Ordner unterhalb von `staging`.
            let dst = join_checked(staging, &e.path)?;
            check_no_symlink_parents(staging, &dst)?;
            match step {
                Step::Dir => fs::create_dir(&dst).ctx("creating folder", &dst)?,
                Step::Symlink => {
                    bundle::symlink(e.target.as_deref().unwrap_or_default(), &dst).ctx("creating symlink", &dst)?
                }
                Step::Reuse(src) => {
                    clone_file(src, &dst).ctx("cloning file", &dst)?;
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
                        eprintln!("velt-update: patch for {} not usable ({err}) – downloading the whole file", e.path);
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
                set_mode(&dst, safe_mode(e.mode))?;
            }
        }
        // Ordner-Rechte zuletzt (von innen nach außen), damit nichts schreibgeschützt im Weg ist.
        for (e, _) in plan.iter().rev().filter(|(e, _)| e.kind == EntryKind::Dir) {
            set_mode(&join(staging, &e.path), safe_mode(e.mode))?;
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
        let cap = usize::try_from(p.size).unwrap_or(0);
        let mut patch = Vec::with_capacity(cap);
        self.transport.fetch(&url, p.size, &mut patch, tick)?;
        if patch.len() as u64 != p.size || sha256_hex(&patch) != p.sha256 {
            return Err(Error::Integrity(format!("patch for {} is damaged", e.path)));
        }
        let old = fs::read(src).ctx("reading old file", src)?;
        let new = patch::apply(&old, &patch, e.size)?;
        if new.len() as u64 != e.size || sha256_hex(&new) != e.sha256 {
            return Err(Error::Integrity(format!("{} is wrong after patching", e.path)));
        }
        create_new_file(dst).and_then(|mut f| f.write_all(&new)).ctx("writing file", dst)?;
        Ok(patch.len() as u64)
    }

    /// Ganze Datei streamen und dabei hashen.
    fn fetch_full(&self, info: &UpdateInfo, e: &FileEntry, dst: &Path, tick: &mut dyn FnMut(u64)) -> Result<u64> {
        let url = resolve(&info.manifest_url, e.url.as_deref().unwrap_or_default());
        let file = create_new_file(dst).ctx("creating file", dst)?;
        let mut w =
            HashingWriter { inner: std::io::BufWriter::new(file), hasher: <sha2::Sha256 as sha2::Digest>::new() };
        let n = self.transport.fetch(&url, e.size, &mut w, tick)?;
        w.inner.flush().ctx("writing file", dst)?;
        let sha = util::hex(&sha2::Digest::finalize(w.hasher));
        if n != e.size || sha != e.sha256 {
            return Err(Error::Integrity(format!("{} arrived damaged ({n} bytes, expected {})", e.path, e.size)));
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

/// Rechte aus dem Manifest ohne setuid/setgid/sticky – ein App-Bundle braucht die nie.
fn safe_mode(mode: u32) -> u32 {
    mode & 0o777
}

fn verify_file(path: &Path, e: &FileEntry) -> Result<()> {
    let (sha, size) = util::sha256_file(path).ctx("computing checksum", path)?;
    if sha != e.sha256 || size != e.size {
        return Err(Error::Integrity(format!("{} does not match after copying", e.path)));
    }
    Ok(())
}

/// Updates brauchen Schreibrechte im Ordner des Bundles – und kein „App Translocation“.
fn check_writable(bundle: &Path) -> Result<()> {
    let s = bundle.to_string_lossy();
    if s.contains("/AppTranslocation/") {
        return Err(Error::Install(
            "the app runs from a download folder (App Translocation) – please move it to Applications first".into(),
        ));
    }
    let parent = bundle.parent().ok_or_else(|| Error::Config("bundle has no parent folder".into()))?;
    if !dir_writable(parent)? {
        return Err(Error::Install(format!("no write permission in {}", parent.display())));
    }
    Ok(())
}

#[cfg(unix)]
fn dir_writable(dir: &Path) -> Result<bool> {
    let c = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes())
        .map_err(|_| Error::Config("path contains NUL".into()))?;
    // SAFETY: gültiger C-String.
    Ok(unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
}

/// Ohne `access(2)`: eine Probedatei anlegen und gleich wieder löschen.
#[cfg(not(unix))]
fn dir_writable(dir: &Path) -> Result<bool> {
    let probe = dir.join(format!(".velt-update-probe-{}", std::process::id()));
    match create_new_file(&probe) {
        Ok(f) => {
            drop(f);
            let _ = fs::remove_file(&probe);
            Ok(true)
        }
        Err(_) => Ok(false),
    }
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
        // Rest eines früheren Tauschs ohne Systemunterstützung, dessen Rücknahme scheiterte
        // (Probezeit gab es dann keine, startup_guard repariert ihn also nicht): jetzt aufräumen,
        // solange `.velt-old` noch nicht die neue Version enthält – danach wäre unklar, was wohin gehört.
        recover_swap(&self.bundle)?;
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
        // Neue Version erst unter den Backup-Namen, dann tauschen: danach liegt sie am Platz des
        // Bundles und die alte unter `.velt-old` – ohne einen Schritt danach, nach dem eine
        // Unterbrechung oder ein Fehler das Backup unter einem anderen Namen liegen ließe.
        let swapped = fs::rename(&self.staging, &backup)
            .ctx("staging update", &self.staging)
            .and_then(|()| swap(&backup, &self.bundle));
        if let Err(e) = swapped {
            st.pending = None;
            let _ = save_state(&self.cfg, &st);
            // Nicht getauscht: die neue Version liegt noch unter `staging` oder `backup`.
            let _ = remove_tree(&self.staging);
            let _ = remove_tree(&backup);
            return Err(e);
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

/// Startet `bundle` neu, sobald dieser Prozess beendet ist (macOS über LaunchServices /
/// `open`, andere Unix-Systeme direkt über das Programm im Bundle). Danach sollte die App
/// sich selbst beenden. Unter Windows wird das neue Programm sofort gestartet.
pub fn relaunch_after_exit(bundle: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        // `$2` = Bundle (macOS: `open`) bzw. Programm (sonst: direkt starten).
        let (script, target) = if cfg!(target_os = "macos") {
            (
                r#"while /bin/kill -0 "$1" 2>/dev/null; do /bin/sleep 0.2; done; exec /usr/bin/open "$2""#,
                bundle.to_path_buf(),
            )
        } else {
            let exe = bundle::bundle_executable(bundle)
                .ok_or_else(|| Error::Install(format!("executable in {} not found", bundle.display())))?;
            (r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; exec "$2""#, exe)
        };
        Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .arg("velt-relaunch")
            .arg(std::process::id().to_string())
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| Error::Install(format!("restart helper does not start: {e}")))?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        // Kein `exec` und kein Warte-Skript nötig: das neue Programm liegt schon an seinem
        // Platz, der aufrufende Prozess beendet sich direkt danach.
        let exe = bundle::bundle_executable(bundle)
            .ok_or_else(|| Error::Install(format!("executable in {} not found", bundle.display())))?;
        let mut cmd = Command::new(&exe);
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
            cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        }
        cmd.spawn().map_err(|e| Error::Install(format!("restarting {} failed: {e}", exe.display())))?;
        Ok(())
    }
}

/// `codesign --verify --deep --strict` – das neue Bundle muss gültig signiert sein.
/// Nur macOS; auf anderen Systemen gibt es keine Bundle-Signatur zu prüfen.
#[cfg(not(target_os = "macos"))]
pub fn verify_codesign(_bundle: &Path) -> Result<()> {
    Ok(())
}

/// `codesign --verify --deep --strict` – das neue Bundle muss gültig signiert sein.
#[cfg(target_os = "macos")]
pub fn verify_codesign(bundle: &Path) -> Result<()> {
    let out = Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(bundle)
        .output()
        .map_err(|e| Error::Install(format!("cannot run codesign: {e}")))?;
    if !out.status.success() {
        return Err(Error::Install(format!(
            "code signature of the new bundle is invalid: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(())
}

/// Änderungszeit auffrischen, damit Finder/LaunchServices die neue Version bemerken.
#[cfg(unix)]
fn touch(path: &Path) {
    if let Ok(c) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) {
        // SAFETY: gültiger C-String; NULL = „jetzt“.
        unsafe { libc::utimes(c.as_ptr(), std::ptr::null()) };
    }
}

/// Ohne Finder/LaunchServices nicht nötig.
#[cfg(not(unix))]
fn touch(_path: &Path) {}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// Frischer Testordner mit altem Bundle (v1.0.0), Release-Ordner und Zustandsordner.
    struct Fixture {
        root: PathBuf,
        bundle: PathBuf,
        release: PathBuf,
        key: SigningKey,
    }

    impl Fixture {
        fn new(name: &str) -> Fixture {
            let root = std::env::temp_dir().join(format!("velt-update-e2e-{name}-{}", std::process::id()));
            let _ = remove_tree(&root);
            let bundle = root.join("Apps/Demo.app");
            fs::create_dir_all(bundle.join("Contents/MacOS")).unwrap();
            fs::write(bundle.join("Contents/MacOS/demo"), b"programm v1").unwrap();
            fs::write(bundle.join("Contents/Info.plist"), b"<plist>v1</plist>").unwrap();
            let release = root.join("release");
            fs::create_dir_all(release.join("files")).unwrap();
            Fixture { root, bundle, release, key: SigningKey::from_seed([7; 32]) }
        }

        fn cfg(&self, current: &str) -> Config {
            let url = crate::transport::path_to_file_url(&self.release.join("manifest.json"));
            let mut cfg = Config::new("com.example.demo", current, url, self.key.public_key());
            cfg.bundle_path = Some(self.bundle.clone());
            cfg.state_dir = Some(self.root.join("state"));
            cfg.verify_codesign = false;
            cfg.relaunch = false;
            cfg
        }

        /// Manifest mit den gegebenen Dateien (Pfad, Inhalt) – alle Elternordner davor.
        fn manifest(&self, version: &str, files: &[(&str, &[u8])]) -> Manifest {
            let mut entries: Vec<FileEntry> = Vec::new();
            for (path, body) in files {
                let mut parent = String::new();
                for part in path.split('/').collect::<Vec<_>>().split_last().unwrap().1 {
                    parent = if parent.is_empty() { part.to_string() } else { format!("{parent}/{part}") };
                    if !entries.iter().any(|e| e.path == parent) {
                        entries.push(FileEntry::dir(parent.clone(), 0o755));
                    }
                }
                let sha = sha256_hex(body);
                fs::write(self.release.join("files").join(&sha), body).unwrap();
                let mut f = FileEntry::file(*path, 0o755, body.len() as u64, sha.clone());
                f.url = Some(format!("files/{sha}"));
                entries.push(f);
            }
            entries.sort_by(|a, b| a.path.cmp(&b.path));
            Manifest {
                format: FORMAT,
                app_id: "com.example.demo".into(),
                version: version.into(),
                pub_date: rfc3339(0),
                notes: String::new(),
                bundle: "Demo.app".into(),
                files: entries,
                installers: Default::default(),
            }
        }

        /// Schreibt `manifest.json` + Signatur – auch für absichtlich bösartige Manifeste
        /// (Fall „Signierschlüssel kompromittiert“: dann muss die Strukturprüfung greifen).
        fn publish(&self, m: &Manifest) {
            let json = serde_json::to_vec_pretty(m).unwrap();
            fs::write(self.release.join("manifest.json"), &json).unwrap();
            fs::write(self.release.join("manifest.json.sig"), self.key.sign_to_file_contents(&json)).unwrap();
        }

        fn staging(&self) -> PathBuf {
            sibling(&self.bundle, ".velt-new")
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = remove_tree(&self.root);
        }
    }

    #[test]
    fn update_happy_path() {
        let fx = Fixture::new("ok");
        fx.publish(&fx.manifest(
            "1.1.0",
            &[("Contents/MacOS/demo", b"programm v2"), ("Contents/Info.plist", b"<plist>v2</plist>")],
        ));
        let up = Updater::new(fx.cfg("1.0.0"));
        let info = up.check().unwrap().expect("Update erwartet");
        assert_eq!(info.version, "1.1.0");
        let staged = up.download(&info, |_| {}).unwrap();
        assert_eq!(staged.stats.files, 2);
        staged.install().unwrap();
        assert_eq!(fs::read(fx.bundle.join("Contents/MacOS/demo")).unwrap(), b"programm v2");
        assert!(sibling(&fx.bundle, ".velt-old").join("Contents").is_dir(), "Backup fehlt");
        assert!(!fx.staging().exists());
        // Erster Start der neuen Version auf Probe, dann gesund: das Backup verschwindet.
        let v2 = fx.cfg("1.1.0");
        assert_eq!(startup_guard(&v2), Startup::Probation { boot: 1, max: 2 });
        mark_healthy(&v2).unwrap();
        assert!(!sibling(&fx.bundle, ".velt-old").exists());
        assert_eq!(load_state(&v2).healthy_version.as_deref(), Some("1.1.0"));
    }

    /// GitHub-Releases als Feed (`velt publish`): flache Dateien je Tag, das Manifest unter
    /// `releases/latest/download/` mit absoluten URLs auf `releases/download/<tag>/` – auch wenn
    /// „latest“ inzwischen woanders liegt, kommen die Dateien aus dem Release des Manifests.
    #[test]
    fn update_from_flat_github_style_release() {
        let fx = Fixture::new("flat");
        let gh = fx.root.join("gh/releases");
        let tag_dir = gh.join("download/v1.1.0");
        let latest = gh.join("latest/download");
        fs::create_dir_all(&tag_dir).unwrap();
        fs::create_dir_all(&latest).unwrap();
        let mut m = fx.manifest(
            "1.1.0",
            &[("Contents/MacOS/demo", b"programm v2"), ("Contents/Info.plist", b"<plist>v2</plist>")],
        );
        let base = crate::transport::path_to_file_url(&tag_dir);
        for f in m.files.iter_mut().filter(|f| f.kind == EntryKind::File) {
            let name = format!("update-{}", f.sha256);
            fs::copy(fx.release.join("files").join(&f.sha256), tag_dir.join(&name)).unwrap();
            f.url = Some(format!("{base}/{name}"));
        }
        fs::remove_dir_all(fx.release.join("files")).unwrap();
        let json = m.to_json();
        fs::write(latest.join("manifest.json"), &json).unwrap();
        fs::write(latest.join("manifest.json.sig"), fx.key.sign_to_file_contents(&json)).unwrap();

        let mut cfg = fx.cfg("1.0.0");
        cfg.manifest_url = crate::transport::path_to_file_url(&latest.join("manifest.json"));
        let up = Updater::new(cfg);
        let info = up.check().unwrap().expect("Update erwartet");
        // „latest“ zeigt jetzt schon auf ein neueres Release: die Dateien kommen trotzdem aus v1.1.0.
        fs::remove_dir_all(&latest).unwrap();
        up.download(&info, |_| {}).unwrap().install().unwrap();
        assert_eq!(fs::read(fx.bundle.join("Contents/MacOS/demo")).unwrap(), b"programm v2");
    }

    /// Fixture mit installierter v1.1.0 auf Probe; Backup v1.0.0 unter `.velt-old`.
    fn installed_v2(name: &str) -> Fixture {
        let fx = Fixture::new(name);
        fx.publish(&fx.manifest(
            "1.1.0",
            &[("Contents/MacOS/demo", b"programm v2"), ("Contents/Info.plist", b"<plist>v2</plist>")],
        ));
        let up = Updater::new(fx.cfg("1.0.0"));
        let info = up.check().unwrap().expect("Update erwartet");
        up.download(&info, |_| {}).unwrap().install().unwrap();
        fx
    }

    #[test]
    fn unhealthy_update_rolls_back() {
        let fx = installed_v2("rollback");
        let v2 = fx.cfg("1.1.0");
        assert_eq!(startup_guard(&v2), Startup::Probation { boot: 1, max: 2 });
        assert_eq!(startup_guard(&v2), Startup::Probation { boot: 2, max: 2 });
        // Zweimal ohne mark_healthy gestartet: beim dritten Start kommt die alte Version zurück.
        assert_eq!(startup_guard(&v2), Startup::RolledBack { from: "1.1.0".into(), to: "1.0.0".into() });
        assert_eq!(fs::read(fx.bundle.join("Contents/MacOS/demo")).unwrap(), b"programm v1");
        assert!(!sibling(&fx.bundle, ".velt-old").exists(), "kaputte Version gelöscht");
        let st = load_state(&v2);
        assert_eq!((st.pending, st.skipped_versions), (None, vec!["1.1.0".to_string()]));
    }

    /// Tausch ohne Systemunterstützung, Prozess endet nach dem zweiten von drei Schritten: die
    /// neue Version liegt schon am Platz, die alte unter dem Zwischennamen. Der nächste Start
    /// bringt sie als Backup an ihren Platz – Rollback bleibt möglich.
    #[test]
    fn interrupted_install_is_repaired_at_next_start() {
        let fx = installed_v2("cut");
        let backup = sibling(&fx.bundle, ".velt-old");
        // Zurück auf den Stand direkt vor dem Tausch (neu unter `.velt-old`, alt am Platz) …
        bundle::swap(&backup, &fx.bundle).unwrap();
        // … und ohne atomaren Tausch noch einmal, mit „Absturz“ nach dem zweiten Schritt.
        let mut n = 0;
        let cut = bundle::swap_journaled(&backup, &fx.bundle, &mut |from, to| {
            n += 1;
            if n <= 2 { fs::rename(from, to) } else { Err(std::io::Error::other("Prozess beendet")) }
        });
        assert!(cut.is_err());
        assert!(!backup.exists(), "Backup liegt unter dem Zwischennamen");
        let v2 = fx.cfg("1.1.0");
        assert_eq!(startup_guard(&v2), Startup::Probation { boot: 1, max: 2 });
        assert_eq!(fs::read(backup.join("Contents/MacOS/demo")).unwrap(), b"programm v1");
        assert_eq!(fs::read(fx.bundle.join("Contents/MacOS/demo")).unwrap(), b"programm v2");
        let names: Vec<String> = fs::read_dir(fx.bundle.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().all(|n| n == "Demo.app" || n == "Demo.app.velt-old"), "{names:?}");
    }

    /// Doppelfehler im Tausch ohne Systemunterstützung: der dritte Schritt und seine Rücknahme
    /// scheitern, `install` meldet den Fehler und keine Probezeit (pending = None). Der Rest unter
    /// dem Zwischennamen darf das nächste Update nicht blockieren.
    #[test]
    fn swap_leftover_does_not_block_the_next_install() {
        let fx = installed_v2("leftover");
        let backup = sibling(&fx.bundle, ".velt-old");
        let mut n = 0;
        let cut = bundle::swap_journaled(&backup, &fx.bundle, &mut |from, to| {
            n += 1;
            if n <= 2 { fs::rename(from, to) } else { Err(std::io::Error::other("Umbenennen verweigert")) }
        });
        assert!(cut.is_err());
        assert!(sibling(&fx.bundle, ".velt-swap").is_dir() && !backup.exists());
        let v2 = fx.cfg("1.1.0");
        let mut st = load_state(&v2);
        st.pending = None;
        save_state(&v2, &st).unwrap();

        fx.publish(&fx.manifest("1.2.0", &[("Contents/MacOS/demo", b"programm v3")]));
        let up = Updater::new(v2.clone());
        let info = up.check().unwrap().expect("Update erwartet");
        up.download(&info, |_| {}).unwrap().install().unwrap();
        assert_eq!(fs::read(fx.bundle.join("Contents/MacOS/demo")).unwrap(), b"programm v3");
        assert!(!sibling(&fx.bundle, ".velt-swap").exists() && !sibling(&fx.bundle, ".velt-swap.json").exists());
        assert_eq!(fs::read(backup.join("Contents/MacOS/demo")).unwrap(), b"programm v1", "Backup = Stand davor");
    }

    #[test]
    fn tampered_manifest_is_rejected_before_anything_is_written() {
        let fx = Fixture::new("sig");
        fx.publish(&fx.manifest("1.1.0", &[("Contents/MacOS/demo", b"programm v2")]));
        let path = fx.release.join("manifest.json");
        let mut json = fs::read(&path).unwrap();
        let at = json.windows(5).position(|w| w == b"1.1.0").unwrap();
        json[at] = b'9';
        fs::write(&path, &json).unwrap();
        let up = Updater::new(fx.cfg("1.0.0"));
        assert!(matches!(up.check(), Err(Error::Signature(_))));
        assert!(!fx.staging().exists(), "vor der Signaturprüfung darf nichts geschrieben werden");
    }

    #[test]
    fn traversal_paths_are_rejected_even_when_signed() {
        let fx = Fixture::new("trav");
        let outside = fx.root.join("Apps/pwned");
        let up = Updater::new(fx.cfg("1.0.0"));
        for evil in
            ["../pwned", "Contents/../../pwned", "/tmp/velt-pwned", "..\\pwned", "C:\\pwned", "Contents/x:stream"]
        {
            let mut m = fx.manifest("1.1.0", &[("Contents/MacOS/demo", b"v2")]);
            let sha = sha256_hex(b"boese");
            let mut f = FileEntry::file(evil, 0o755, 5, sha.clone());
            f.url = Some(format!("files/{sha}"));
            m.files.push(f);
            fx.publish(&m);
            assert!(matches!(up.check(), Err(Error::Manifest(_))), "{evil:?} wurde nicht abgelehnt");
        }
        // Symlink, der aus dem Bundle zeigt.
        let mut m = fx.manifest("1.1.0", &[("Contents/MacOS/demo", b"v2")]);
        m.files.push(FileEntry::symlink("Contents/raus", "../../.."));
        fx.publish(&m);
        assert!(matches!(up.check(), Err(Error::Manifest(_))));
        assert!(!outside.exists());
        assert!(!fx.staging().exists());
    }

    #[test]
    fn downgrade_needs_explicit_opt_in() {
        let fx = Fixture::new("down");
        fx.publish(&fx.manifest("0.9.0", &[("Contents/MacOS/demo", b"alt")]));
        assert!(Updater::new(fx.cfg("1.0.0")).check().unwrap().is_none());
        fx.publish(&fx.manifest("1.0.0", &[("Contents/MacOS/demo", b"gleich")]));
        assert!(Updater::new(fx.cfg("1.0.0")).check().unwrap().is_none(), "gleiche Version ist kein Update");

        fx.publish(&fx.manifest("0.9.0", &[("Contents/MacOS/demo", b"alt")]));
        let mut cfg = fx.cfg("1.0.0");
        cfg.allow_downgrade = true;
        let up = Updater::new(cfg);
        let info = up.check().unwrap().expect("Downgrade ausdrücklich erlaubt");
        assert_eq!(info.version, "0.9.0");

        // Ein so gefundenes Downgrade darf ein Updater ohne Erlaubnis nicht laden.
        let strict = Updater::new(fx.cfg("1.0.0"));
        assert!(matches!(strict.download(&info, |_| {}), Err(Error::Manifest(_))));
        assert!(!fx.staging().exists());
    }

    #[test]
    fn manifest_changed_after_check_is_rejected() {
        let fx = Fixture::new("mut");
        fx.publish(&fx.manifest("1.1.0", &[("Contents/MacOS/demo", b"v2")]));
        let up = Updater::new(fx.cfg("1.0.0"));
        let mut info = up.check().unwrap().unwrap();
        info.manifest.files.push(FileEntry::symlink("Contents/raus", "../../../.."));
        assert!(matches!(up.download(&info, |_| {}), Err(Error::Manifest(_))));
        let mut info = up.check().unwrap().unwrap();
        info.manifest.files[2].sha256 = sha256_hex(b"anders");
        assert!(matches!(up.download(&info, |_| {}), Err(Error::Manifest(_))));
        assert!(!fx.staging().exists());
    }

    #[test]
    fn hash_mismatch_aborts_and_cleans_up() {
        let fx = Fixture::new("hash");
        let m = fx.manifest("1.1.0", &[("Contents/MacOS/demo", b"programm v2")]);
        fx.publish(&m);
        // Datei auf dem Server nachträglich vertauscht.
        let f = m.files.iter().find(|e| e.kind == EntryKind::File).unwrap();
        fs::write(fx.release.join("files").join(&f.sha256), b"programm vX").unwrap();
        let up = Updater::new(fx.cfg("1.0.0"));
        let info = up.check().unwrap().unwrap();
        assert!(matches!(up.download(&info, |_| {}), Err(Error::Integrity(_))));
        assert!(!fx.staging().exists(), "halbfertiges Update muss weg");
        assert_eq!(fs::read(fx.bundle.join("Contents/MacOS/demo")).unwrap(), b"programm v1");
    }

    #[test]
    fn never_writes_through_symlinks() {
        let fx = Fixture::new("link");
        let root = fx.root.join("stage");
        let outside = fx.root.join("draussen");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("x")).unwrap();
        assert!(bundle::check_no_symlink_parents(&root, &root.join("x/datei")).is_err());
        assert!(bundle::check_no_symlink_parents(&root, &root.join("datei")).is_ok());
        // Ein Symlink an der Zielstelle wird nicht verfolgt (O_EXCL).
        std::os::unix::fs::symlink(outside.join("ziel"), root.join("y")).unwrap();
        assert!(create_new_file(&root.join("y")).is_err());
        assert!(clone_file(&fx.bundle.join("Contents/Info.plist"), &root.join("y")).is_err());
        assert!(!outside.join("ziel").exists());
        // Manifest-Pfade werden beim Auflösen nochmals geprüft.
        assert!(join_checked(&root, "a/../../b").is_err());
        assert!(join_checked(&root, "a\\..\\b").is_err());
        assert_eq!(join_checked(&root, "a/b").unwrap(), root.join("a").join("b"));
    }

    #[test]
    fn app_id_cannot_escape_state_dir() {
        let key = SigningKey::from_seed([1; 32]).public_key();
        for id in ["../evil", "a/b", "..", "", "C:\\x"] {
            assert!(Config::new(id, "1.0.0", "file:///x", key).state_dir().is_err(), "{id:?}");
        }
    }
}

#[cfg(test)]
mod embedded_tests {
    use super::*;

    #[test]
    fn embedded_config_needs_all_four_values() {
        let key = SigningKey::from_seed([7; 32]).public_key().to_base64();
        let cfg = Config::from_parts(
            Some("com.example.notes"),
            Some("1.2.0"),
            Some("https://u.example/manifest.json"),
            Some(&format!(" {key}\n")),
        )
        .unwrap();
        assert_eq!((cfg.app_id.as_str(), cfg.current_version.as_str()), ("com.example.notes", "1.2.0"));
        assert_eq!(cfg.manifest_url, "https://u.example/manifest.json");
        assert_eq!(cfg.public_key.to_base64(), key);
        assert!(Config::from_parts(None, Some("1"), Some("u"), Some(&key)).is_none());
        assert!(Config::from_parts(Some("a"), Some(" "), Some("u"), Some(&key)).is_none());
        assert!(Config::from_parts(Some("a"), Some("1"), Some("u"), Some("kein-schlüssel")).is_none());
        // Ohne `velt bundle --update-url …` ist nichts eingebettet.
        if option_env!("VELT_EMBEDDED_UPDATE_URL").is_none() {
            assert!(Config::embedded().is_none());
        }
        if option_env!("VELT_EMBEDDED_UPDATE_AUTO").is_none() {
            assert!(!Config::embedded_auto_update());
        }
        for (v, on) in [("1", true), (" TRUE ", true), ("yes", true), ("0", false), ("", false), ("nein", false)] {
            assert_eq!(flag_set(Some(v)), on, "{v:?}");
        }
        assert!(!flag_set(None));
    }

    #[test]
    fn plain_binaries_get_an_honest_error() {
        let key = SigningKey::from_seed([7; 32]).public_key();
        let e = Config::new("a", "1", "u", key).bundle().expect_err("Testprogramm liegt in keinem .app-Bundle");
        let text = e.to_string();
        if cfg!(target_os = "macos") {
            assert!(text.contains(".app bundle"), "{text}");
        } else if cfg!(windows) {
            assert!(text.contains("installer"), "{text}");
        } else {
            assert!(text.contains("reports") && text.contains("package"), "{text}");
        }
    }
}
