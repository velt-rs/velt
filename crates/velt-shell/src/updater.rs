//! Eingebauter Auto-Updater für Velt-Apps (`App::updater(app_id, version, url, public_key)`).
//!
//! - Startet beim App-Start automatisch den Rollback-Guard + Crash-Hook.
//! - Markiert die App nach dem ersten erfolgreichen Frame als gesund.
//! - Prüft nach Wunsch automatisch im Hintergrund auf signierte Ed25519-Releases
//!   und lädt auf Wunsch bsdiff-Deltas direkt im Hintergrund (`auto_download`).
//! - Atomarer Bundle-Tausch (`renamex_np`) + Ein-Klick-Neustart (`relaunch_app()`).
//! - Windows: lädt den Installer der neuen Version (Inno Setup aus `velt bundle`), prüft ihn und
//!   führt ihn nach dem Beenden der App still aus – bei `relaunch_app()` mit Neustart, beim
//!   normalen Beenden ohne.
//!
//! Konfiguration: `App::updater(..)`, sonst die Info.plist des `.app`-Bundles, sonst die Werte,
//! die `velt bundle` beim Bauen einbettet (Flags oder `[package.metadata.velt.updates]`, alle
//! Systeme).
//!
//! **Automatik** (`App::auto_update()` oder `auto = true` in der Cargo.toml, eingebettet von
//! `velt bundle`): prüfen, im Hintergrund laden, beim Beenden installieren (macOS: das Bundle ist
//! dann schon getauscht, Windows: der Installer läuft nach dem Beenden) und – wenn die App selbst
//! keinen Update-Status zeigt (`update_status()` nie gelesen) – eine Systemmitteilung (Feature
//! `notifications`). Ohne die Automatik bleibt alles beim Alten: nur prüfen und melden.
//! Installiert wird im macOS-`.app`-Bundle und in Windows-Apps aus dem Installer; unter Linux und
//! in portablen Windows-Kopien meldet der Updater neue Versionen nur (`UpdateStatus::Available`),
//! `install_update()` endet dort mit einem Fehler, der das sagt.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Aktueller Update-Status (jederzeit aus der View lesbar via `update_status()`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate {
        checked_at: String,
    },
    Available {
        version: String,
        current: String,
        notes: String,
        pub_date: String,
        bundle_bytes: u64,
        delta_bytes: u64,
    },
    Downloading {
        version: String,
        percent: u8,
        done_bytes: u64,
        total_bytes: u64,
    },
    Verifying {
        version: String,
    },
    ReadyToRestart {
        version: String,
        saved_pct: u8,
        transferred_bytes: u64,
    },
    Error(String),
}

#[derive(Clone)]
pub(crate) struct UpdaterConfig {
    pub manifest_url: String,
    pub public_key: String,
    pub app_id: String,
    pub current_version: String,
    pub auto_check: bool,
    pub auto_download: bool,
    /// Automatik: laden, beim Beenden installieren, Bescheid geben (siehe Modul-Doku).
    pub auto_update: bool,
}

/// Was `App::auto_check_updates`, `auto_download_updates` und `auto_update` festlegen – gilt für
/// jede Konfiguration, auch die eingebettete (`None` = Vorgabe der Konfiguration).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Overrides {
    pub auto_check: Option<bool>,
    pub auto_download: Option<bool>,
    pub auto_update: Option<bool>,
}

impl Overrides {
    fn apply(self, cfg: &mut UpdaterConfig) {
        if let Some(a) = self.auto_update {
            cfg.auto_update = a;
        }
        if cfg.auto_update {
            cfg.auto_check = true;
            cfg.auto_download = true;
        }
        if let Some(c) = self.auto_check {
            cfg.auto_check = c;
        }
        if let Some(d) = self.auto_download {
            cfg.auto_download = d;
        }
    }
}

impl UpdaterConfig {
    fn to_velt_config(&self) -> Result<velt_update::Config, String> {
        let pk = velt_update::PublicKey::from_base64(&self.public_key).map_err(|e| e.to_string())?;
        Ok(velt_update::Config::new(&self.app_id, &self.current_version, &self.manifest_url, pk))
    }
}

struct GlobalUpdater {
    cfg: Mutex<Option<UpdaterConfig>>,
    status: Mutex<UpdateStatus>,
    auto_download: AtomicBool,
    /// Windows: geladener, geprüfter Installer – läuft bei `relaunch_app()` oder beim Beenden.
    staged_installer: Mutex<Option<velt_update::StagedInstaller>>,
    /// Der letzte Installer-Lauf ist gescheitert: in dieser Sitzung nicht automatisch neu laden.
    installer_failed: AtomicBool,
    /// Automatik an (siehe Modul-Doku).
    auto_update: AtomicBool,
    /// Die App liest `update_status()` – sie zeigt den Stand selbst, keine Systemmitteilung.
    own_ui: AtomicBool,
    /// Mitteilung, die der UI-Thread beim nächsten Weckruf zeigt (Texte in der UI-Sprache).
    notice: Mutex<Option<Notice>>,
    /// Versionen, über die diese Sitzung schon Bescheid gegeben hat.
    noticed: Mutex<Vec<String>>,
}

/// Worüber die Automatik Bescheid gibt.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Notice {
    /// Geladen und geprüft: installiert beim Beenden (Windows) bzw. schon getauscht (macOS).
    Ready(String),
    /// Hier nicht installierbar (Linux, portable Kopie): nur melden.
    Available(String),
}

static STATE: OnceLock<GlobalUpdater> = OnceLock::new();

fn state() -> &'static GlobalUpdater {
    STATE.get_or_init(|| GlobalUpdater {
        cfg: Mutex::new(None),
        status: Mutex::new(UpdateStatus::Idle),
        auto_download: AtomicBool::new(false),
        staged_installer: Mutex::new(None),
        installer_failed: AtomicBool::new(false),
        auto_update: AtomicBool::new(false),
        own_ui: AtomicBool::new(false),
        notice: Mutex::new(None),
        noticed: Mutex::new(Vec::new()),
    })
}

fn set_status(st: UpdateStatus) {
    if let Ok(mut guard) = state().status.lock() {
        *guard = st;
    }
    crate::wake_ui();
}

fn now_hms() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let rfc = velt_update::rfc3339(secs);
    rfc.split('T').nth(1).map(|t| t.trim_end_matches('Z').to_string()).unwrap_or(rfc)
}

/// Aktueller Status des eingebauten Auto-Updaters.
///
/// Wer ihn liest, zeigt den Update-Stand selbst: die Automatik (`App::auto_update`) gibt dann
/// keine eigene Systemmitteilung mehr.
pub fn update_status() -> UpdateStatus {
    state().own_ui.store(true, Ordering::Relaxed);
    current_status()
}

fn current_status() -> UpdateStatus {
    state().status.lock().map(|g| g.clone()).unwrap_or_default()
}

/// Ist ein Updater konfiguriert (`App::updater`, Info.plist oder beim Bauen eingebettet)?
pub fn update_configured() -> bool {
    state().cfg.lock().map(|g| g.is_some()).unwrap_or(false)
}

/// Konfigurierte App-Version (oder `"0.1.0"`).
pub fn update_current_version() -> String {
    state()
        .cfg
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|c| c.current_version.clone()))
        .unwrap_or_else(|| "0.1.0".into())
}

/// Lädt der Updater verfügbare Updates automatisch im Hintergrund?
pub fn auto_download_enabled() -> bool {
    state().auto_download.load(Ordering::Relaxed)
}

/// Schaltet automatisches Hintergrund-Laden von Updates um.
pub fn set_auto_download(enabled: bool) {
    if state().auto_download.swap(enabled, Ordering::Relaxed) != enabled {
        crate::wake_ui();
    }
}

/// Schließt ein Update-Banner / setzt Fehlerzustand auf `Idle` zurück.
pub fn dismiss_update() {
    set_status(UpdateStatus::Idle);
}

pub(crate) fn configure(mut cfg: UpdaterConfig) {
    // Optionales Env-Override für lokales Testen (`VELT_UPDATE_URL=file:///…/manifest.json`).
    if let Ok(url) = std::env::var("VELT_UPDATE_URL")
        && !url.trim().is_empty()
    {
        cfg.manifest_url = url;
    }
    // Den Vertrauensanker (öffentlicher Schlüssel) per Umgebung zu tauschen, geht nur in
    // Debug-Builds: sonst könnte jeder, der die Umgebung der App setzen kann (z. B. per
    // `launchctl setenv`), eigene „Updates“ signieren. Die URL darf weiter überschrieben
    // werden – das Manifest muss ja trotzdem mit dem eingebauten Schlüssel signiert sein.
    if let Ok(pk) = std::env::var("VELT_UPDATE_PUBKEY")
        && !pk.trim().is_empty()
        && pk.trim() != cfg.public_key.trim()
    {
        if cfg!(debug_assertions) {
            cfg.public_key = pk;
        } else {
            eprintln!("velt-update: VELT_UPDATE_PUBKEY wird in Release-Builds ignoriert (eingebauter Schlüssel gilt)");
        }
    }
    state().auto_download.store(cfg.auto_download, Ordering::Relaxed);
    state().auto_update.store(cfg.auto_update, Ordering::Relaxed);
    if let Ok(mut g) = state().cfg.lock() {
        *g = Some(cfg.clone());
    }
    if let Ok(vcfg) = cfg.to_velt_config()
        && std::env::current_exe().ok().and_then(|e| velt_update::bundle_of_exe(&e)).is_some()
    {
        velt_update::install_crash_hook(&vcfg);
        let _ = velt_update::startup_guard(&vcfg);
    }
    // Windows: wie lief der Installer beim letzten Beenden? Ein Fehler bleibt sichtbar, statt
    // dass die App still bei der alten Version bleibt.
    if cfg!(windows)
        && let Ok(vcfg) = cfg.to_velt_config()
        && let Some(outcome) = velt_update::take_installer_outcome(&vcfg)
    {
        match outcome.error {
            Some(err) => {
                state().installer_failed.store(true, Ordering::Relaxed);
                eprintln!("velt-update: Update auf {} gescheitert: {err}", outcome.version);
                set_status(UpdateStatus::Error(format!("Update auf {} gescheitert: {err}", outcome.version)));
            }
            None => eprintln!("velt-update: Installer für {} lief durch", outcome.version),
        }
    }
}

/// Konfiguriert aus `App::updater(..)` (`explicit`), sonst aus der `Info.plist` des laufenden
/// `.app`-Bundles oder aus den Werten, die `velt bundle` beim Bauen eingebettet hat. `overrides`
/// (`App::auto_update()` & Co.) gelten in jedem Fall.
pub(crate) fn configure_app(explicit: Option<UpdaterConfig>, overrides: Overrides) {
    let cfg = explicit.or_else(|| {
        if update_configured() {
            return None;
        }
        let vcfg = velt_update::Config::from_bundle().or_else(velt_update::Config::embedded)?;
        let auto_update = velt_update::Config::embedded_auto_update();
        Some(UpdaterConfig {
            app_id: vcfg.app_id,
            current_version: vcfg.current_version,
            manifest_url: vcfg.manifest_url,
            public_key: vcfg.public_key.to_base64(),
            auto_check: true,
            auto_download: auto_update,
            auto_update,
        })
    });
    if let Some(mut cfg) = cfg {
        overrides.apply(&mut cfg);
        configure(cfg);
    }
}

/// Automatik: Mitteilung vormerken (einmal je Version) und den UI-Thread wecken, der sie in der
/// UI-Sprache zeigt ([`pump_ui`]).
fn queue_notice(n: Notice) {
    if !state().auto_update.load(Ordering::Relaxed) {
        return;
    }
    let version = match &n {
        Notice::Ready(v) | Notice::Available(v) => v.clone(),
    };
    let key = format!("{n:?}");
    if let Ok(mut seen) = state().noticed.lock() {
        if seen.contains(&key) {
            return;
        }
        seen.push(key);
    }
    eprintln!(
        "velt-update: Version {version} – {}",
        if matches!(n, Notice::Ready(_)) { "bereit" } else { "verfügbar" }
    );
    if let Ok(mut g) = state().notice.lock() {
        *g = Some(n);
    }
    crate::wake_ui();
}

/// UI-Thread (Weckruf): eine vorgemerkte Mitteilung der Automatik zeigen – außer die App zeigt den
/// Update-Stand selbst (`update_status()` gelesen).
pub(crate) fn pump_ui() {
    let Some(n) = state().notice.lock().ok().and_then(|mut g| g.take()) else { return };
    if state().own_ui.load(Ordering::Relaxed) {
        return;
    }
    let (title, body, ready) = notice_texts(&n, &crate::desktop::app_name());
    show_notice(&title, &body, ready);
}

/// Titel und Text der Mitteilung in der UI-Sprache (Deutsch/Englisch eingebaut, überschreibbar
/// mit `i18n::add_translations`); `true` = mit Knopf „Neu starten“.
fn notice_texts(n: &Notice, app: &str) -> (String, String, bool) {
    thread_local! {
        static LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !LOADED.with(|l| l.replace(true)) {
        let _ = velt_ui::i18n::load_default_translations(
            "en",
            "update.ready.title = Update ready\n\
             update.ready.on_quit = Version {version} installs when you quit {app}.\n\
             update.ready.next_start = Version {version} starts the next time you open {app}.\n\
             update.ready.restart = Restart now\n\
             update.available.title = Update available\n\
             update.available.body = {app} {version} is available.",
        );
        let _ = velt_ui::i18n::load_default_translations(
            "de",
            "update.ready.title = Update bereit\n\
             update.ready.on_quit = Version {version} wird beim Beenden von {app} installiert.\n\
             update.ready.next_start = Version {version} startet beim nächsten Öffnen von {app}.\n\
             update.ready.restart = Jetzt neu starten\n\
             update.available.title = Update verfügbar\n\
             update.available.body = {app} {version} ist erschienen.",
        );
    }
    let tr = |k: &str, version: &str| {
        velt_ui::i18n::tr_args(k, &[("version", version.to_string()), ("app", app.to_string())])
    };
    match n {
        // macOS tauscht das Bundle sofort; Windows installiert nach dem Beenden.
        Notice::Ready(v) if cfg!(target_os = "macos") => {
            (tr("update.ready.title", v), tr("update.ready.next_start", v), true)
        }
        Notice::Ready(v) => (tr("update.ready.title", v), tr("update.ready.on_quit", v), true),
        Notice::Available(v) => (tr("update.available.title", v), tr("update.available.body", v), false),
    }
}

#[cfg(feature = "notifications")]
fn show_notice(title: &str, body: &str, ready: bool) {
    let mut n = crate::notify::Notification::new(title).body(body);
    if ready {
        n = n.action(velt_ui::i18n::tr("update.ready.restart"), relaunch_app);
    }
    if let Err(e) = n.show() {
        eprintln!("velt-update: Mitteilung nicht gezeigt: {e}");
    }
}

#[cfg(not(feature = "notifications"))]
fn show_notice(title: &str, body: &str, _ready: bool) {
    eprintln!(
        "velt-update: {title} – {body} (Systemmitteilung braucht das Feature `notifications`: \
         velt = {{ …, features = [\"updater\", \"notifications\"] }})"
    );
}

pub(crate) fn mark_app_healthy() {
    let cfg = state().cfg.lock().ok().and_then(|g| g.clone());
    if let Some(c) = cfg
        && let Ok(vcfg) = c.to_velt_config()
    {
        let _ = velt_update::mark_healthy(&vcfg);
        // Nach einem gescheiterten Installer-Lauf bleibt dessen Fehler stehen, statt gleich
        // wieder „verfügbar“ zu melden – der Nutzer startet das Update selbst neu.
        if c.auto_check && !state().installer_failed.load(Ordering::Relaxed) {
            // Kurze Pause nach dem ersten Frame, damit der App-Start 0 ms Overhead hat.
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1200));
                check_for_updates();
            });
        }
    }
}

fn estimate_sizes(vcfg: &velt_update::Config, info: &velt_update::UpdateInfo) -> (u64, u64) {
    // Windows: geladen wird der ganze Installer.
    if cfg!(windows)
        && let Some(i) = velt_update::Updater::new(vcfg.clone()).installer_for(info)
    {
        return (i.size, i.size);
    }
    let bundle_bytes: u64 =
        info.manifest.files.iter().filter(|f| f.kind == velt_update::EntryKind::File).map(|f| f.size).sum();
    let Ok(bundle) = vcfg.bundle() else {
        let patch_sum: u64 = info
            .manifest
            .files
            .iter()
            .filter(|f| f.kind == velt_update::EntryKind::File)
            .map(|f| f.patches.iter().map(|p| p.size).min().unwrap_or(f.size))
            .sum();
        return (bundle_bytes, patch_sum);
    };
    let Ok(installed) = velt_update::scan_bundle(&bundle) else {
        return (bundle_bytes, bundle_bytes);
    };
    let local_hashes: std::collections::HashSet<&str> =
        installed.iter().filter(|e| e.kind == velt_update::EntryKind::File).map(|e| e.sha256.as_str()).collect();
    let mut delta = 0u64;
    for f in info.manifest.files.iter().filter(|f| f.kind == velt_update::EntryKind::File) {
        if local_hashes.contains(f.sha256.as_str()) {
            continue;
        }
        let best = f.patches.iter().filter(|p| local_hashes.contains(p.from_sha256.as_str())).map(|p| p.size).min();
        delta += best.unwrap_or(f.size).min(f.size);
    }
    (bundle_bytes, delta)
}

fn downloading(ver: &str, p: velt_update::Progress) {
    let pct = (p.fraction() * 100.0).clamp(0.0, 100.0) as u8;
    set_status(UpdateStatus::Downloading {
        version: ver.to_string(),
        percent: pct,
        done_bytes: p.done,
        total_bytes: p.total,
    });
}

/// Windows: Installer laden und prüfen; gestartet wird er erst beim Beenden bzw. `relaunch_app()`.
fn run_download_installer(updater: velt_update::Updater, info: velt_update::UpdateInfo) {
    let ver = info.version.clone();
    match updater.download_installer(&info, |p| downloading(&ver, p)) {
        Ok(staged) => {
            set_status(UpdateStatus::Verifying { version: ver.clone() });
            let transferred_bytes = staged.size;
            if let Ok(mut g) = state().staged_installer.lock() {
                *g = Some(staged);
            }
            set_status(UpdateStatus::ReadyToRestart { version: ver.clone(), saved_pct: 0, transferred_bytes });
            queue_notice(Notice::Ready(ver));
        }
        Err(e) => set_status(UpdateStatus::Error(e.to_string())),
    }
}

fn run_download_and_install(vcfg: velt_update::Config, info: velt_update::UpdateInfo) {
    let ver = info.version.clone();
    let updater = velt_update::Updater::new(vcfg);
    // Ehrlich vorab: portable Windows-Kopie, Linux, Release ohne passenden Installer/Bundle …
    if let Err(e) = updater.can_install(&info) {
        set_status(UpdateStatus::Error(e.to_string()));
        return;
    }
    set_status(UpdateStatus::Downloading { version: ver.clone(), percent: 0, done_bytes: 0, total_bytes: 0 });
    if cfg!(windows) {
        run_download_installer(updater, info);
        return;
    }
    match updater.download(&info, |p| downloading(&ver, p)) {
        Ok(staged) => {
            let stats = staged.stats.clone();
            set_status(UpdateStatus::Verifying { version: ver.clone() });
            match staged.install() {
                Ok(_) => {
                    let saved_pct = if stats.bundle_bytes > 0 && stats.transferred_bytes < stats.bundle_bytes {
                        (((stats.bundle_bytes - stats.transferred_bytes) as f64 / stats.bundle_bytes as f64) * 100.0)
                            .round()
                            .clamp(0.0, 99.0) as u8
                    } else {
                        0
                    };
                    set_status(UpdateStatus::ReadyToRestart {
                        version: ver.clone(),
                        saved_pct,
                        transferred_bytes: stats.transferred_bytes,
                    });
                    queue_notice(Notice::Ready(ver));
                }
                Err(e) => set_status(UpdateStatus::Error(e.to_string())),
            }
        }
        Err(e) => set_status(UpdateStatus::Error(e.to_string())),
    }
}

/// Prüft im Hintergrund-Thread auf ein neues signiertes Release.
/// Ist `auto_download_enabled()` aktiv, wird das Delta-Update direkt geladen & vorbereitet.
pub fn check_for_updates() {
    let cfg = state().cfg.lock().ok().and_then(|g| g.clone());
    let Some(cfg) = cfg else {
        set_status(UpdateStatus::Error("Updater nicht konfiguriert (App::updater fehlt)".into()));
        return;
    };
    set_status(UpdateStatus::Checking);
    std::thread::spawn(move || {
        let vcfg = match cfg.to_velt_config() {
            Ok(c) => c,
            Err(e) => {
                set_status(UpdateStatus::Error(e));
                return;
            }
        };
        let updater = velt_update::Updater::new(vcfg.clone());
        match updater.check() {
            Ok(Some(info)) => {
                // Automatisch laden nur, wo installiert werden kann (macOS-.app, Windows-Installation
                // aus dem Setup). Unter Linux, in portablen Kopien und ohne Bundle bleibt es bei
                // `Available` statt eines Fehlers – ebenso nach einem gescheiterten Installer-Lauf.
                if auto_download_enabled()
                    && !state().installer_failed.load(Ordering::Relaxed)
                    && updater.can_install(&info).is_ok()
                {
                    run_download_and_install(vcfg, info);
                } else {
                    let (bundle_bytes, delta_bytes) = estimate_sizes(&vcfg, &info);
                    queue_notice(Notice::Available(info.version.clone()));
                    set_status(UpdateStatus::Available {
                        version: info.version,
                        current: cfg.current_version,
                        notes: info.notes,
                        pub_date: info.pub_date,
                        bundle_bytes,
                        delta_bytes,
                    });
                }
            }
            Ok(None) => set_status(UpdateStatus::UpToDate { checked_at: now_hms() }),
            Err(e) => set_status(UpdateStatus::Error(e.to_string())),
        }
    });
}

/// Lädt das verfügbare Update herunter und verifiziert Ed25519 + SHA-256. macOS: Delta-Update,
/// atomar installiert. Windows: der Installer der neuen Version, der bei [`relaunch_app`] (oder
/// beim Beenden der App) still läuft.
pub fn install_update() {
    let cfg = state().cfg.lock().ok().and_then(|g| g.clone());
    let Some(cfg) = cfg else { return };
    set_status(UpdateStatus::Checking);
    std::thread::spawn(move || {
        let vcfg = match cfg.to_velt_config() {
            Ok(c) => c,
            Err(e) => {
                set_status(UpdateStatus::Error(e));
                return;
            }
        };
        let updater = velt_update::Updater::new(vcfg.clone());
        match updater.check() {
            Ok(Some(info)) => run_download_and_install(vcfg, info),
            Ok(None) => set_status(UpdateStatus::UpToDate { checked_at: now_hms() }),
            Err(e) => set_status(UpdateStatus::Error(e.to_string())),
        }
    });
}

/// Windows: liegt ein geladener Installer bereit, den Helfer starten, der ihn nach dem Ende
/// dieses Prozesses still ausführt (und mit `relaunch` die App danach neu startet).
/// `Ok(false)` = kein Installer bereit.
fn launch_staged_installer(relaunch: Option<&std::path::Path>) -> Result<bool, String> {
    let staged = state().staged_installer.lock().ok().and_then(|mut g| g.take());
    let Some(staged) = staged else { return Ok(false) };
    staged.run_after_exit(relaunch).map(|()| true).map_err(|e| e.to_string())
}

/// Die App endet (Ereignisschleife zu Ende): ein bereitliegender Installer läuft jetzt still,
/// ohne die App danach neu zu starten – wie „beim Beenden installieren“.
pub(crate) fn app_exiting() {
    if cfg!(windows)
        && let Err(e) = launch_staged_installer(None)
    {
        eprintln!("velt-update: Installer nicht gestartet: {e}");
    }
}

/// Startet die aktualisierte App sauber neu (auf macOS über `open -n <App.app>`). Unter Windows
/// beendet sie sich, der Installer der neuen Version läuft still, danach startet die neue Version.
pub fn relaunch_app() {
    if cfg!(windows)
        && let Ok(exe) = std::env::current_exe()
    {
        match launch_staged_installer(Some(&exe)) {
            Ok(true) => {
                crate::desktop::exiting();
                std::process::exit(0);
            }
            Ok(false) => {}
            Err(e) => {
                // Nichts beenden: die App läuft mit der alten Version weiter.
                set_status(UpdateStatus::Error(e));
                return;
            }
        }
    }
    // Fensterzustand sichern, Tray-Symbol weg, Single-Instance freigeben – sonst reicht die neue
    // Instanz ihren Start an diese weiter, die gerade endet.
    crate::desktop::exiting();
    if let Ok(exe) = std::env::current_exe() {
        #[cfg(target_os = "macos")]
        if let Some(bundle) = velt_update::bundle_of_exe(&exe) {
            let _ = std::process::Command::new("open").arg("-n").arg(&bundle).spawn();
            std::process::exit(0);
        }
        let _ = std::process::Command::new(exe).spawn();
        std::process::exit(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> UpdaterConfig {
        UpdaterConfig {
            manifest_url: "https://x.example/manifest.json".into(),
            public_key: String::new(),
            app_id: "com.example.notes".into(),
            current_version: "1.0.0".into(),
            auto_check: true,
            auto_download: false,
            auto_update: false,
        }
    }

    #[test]
    fn auto_update_implies_download_but_explicit_choices_win() {
        let mut c = cfg();
        Overrides::default().apply(&mut c);
        assert!(c.auto_check && !c.auto_download && !c.auto_update, "ohne Angaben: wie bisher");

        let mut c = cfg();
        Overrides { auto_update: Some(true), ..Default::default() }.apply(&mut c);
        assert!(c.auto_check && c.auto_download && c.auto_update);

        // Eingebettet `auto = true`, die App will aber selbst fragen.
        let mut c = UpdaterConfig { auto_update: true, auto_download: true, ..cfg() };
        Overrides { auto_download: Some(false), ..Default::default() }.apply(&mut c);
        assert!(c.auto_update && !c.auto_download);

        // `auto_download_updates(true)` wirkt jetzt auch ohne `App::updater(..)`.
        let mut c = cfg();
        Overrides { auto_download: Some(true), auto_check: Some(false), ..Default::default() }.apply(&mut c);
        assert!(c.auto_download && !c.auto_check && !c.auto_update);
    }

    #[test]
    fn notice_texts_in_both_languages() {
        velt_ui::i18n::set_locale("en");
        let (title, body, restart) = notice_texts(&Notice::Ready("1.1.0".into()), "Notes");
        assert_eq!(title, "Update ready");
        assert!(restart);
        if cfg!(target_os = "macos") {
            assert_eq!(body, "Version 1.1.0 starts the next time you open Notes.");
        } else {
            assert_eq!(body, "Version 1.1.0 installs when you quit Notes.");
        }
        let (title, body, restart) = notice_texts(&Notice::Available("2.0.0".into()), "Notes");
        assert_eq!((title.as_str(), body.as_str(), restart), ("Update available", "Notes 2.0.0 is available.", false));
        velt_ui::i18n::set_locale("de");
        let (title, _, _) = notice_texts(&Notice::Ready("1.1.0".into()), "Notes");
        assert_eq!(title, "Update bereit");
    }
}
