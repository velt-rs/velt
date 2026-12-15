//! Gesundheitsprüfung & automatischer Rollback.
//!
//! Nach einer Installation steht die neue Version „auf Probe“ (`pending`). Jeder Start
//! zählt den Boot-Zähler hoch; erst [`mark_healthy`] bestätigt die Version und löscht das
//! Backup. Startet sie [`Config::max_unhealthy_boots`] mal, ohne gesund gemeldet zu werden
//! (Absturz, Hänger, Panic vor dem ersten Frame …), tauscht [`startup_guard`] beim nächsten
//! Start das Backup zurück und startet die alte Version per `exec` neu.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Config;
use crate::bundle::{bundle_executable, recover_swap, remove_tree, sibling, swap};
use crate::error::{Error, IoContext, Result};
use crate::util::now_unix;

/// Inhalt von `velt-update.json` im Zustandsordner der App.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// Frisch installierte Version, die sich noch bewähren muss.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Pending>,
    /// Zuletzt als gesund bestätigte Version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub healthy_version: Option<String>,
    /// Versionen, die zurückgerollt wurden – werden nicht erneut angeboten.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped_versions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_rollback: Option<Rollback>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_crash: Option<Crash>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub version: String,
    pub previous_version: String,
    /// Installiertes Bundle (enthält jetzt die neue Version).
    pub bundle: PathBuf,
    /// Backup der vorherigen Version (`<App>.app.velt-old`).
    pub backup: PathBuf,
    pub installed_at: u64,
    /// Starts der neuen Version ohne `mark_healthy()`.
    pub boots: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Rollback {
    pub from: String,
    pub to: String,
    pub at: u64,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Crash {
    pub version: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    pub at: u64,
}

/// Ergebnis von [`startup_guard`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Startup {
    /// Nichts zu tun – normale Version.
    Normal,
    /// Neue Version auf Probe: `boot` von höchstens `max` Starts ohne Gesund-Meldung.
    Probation { boot: u32, max: u32 },
    /// Zurückgerollt. Kommt nur zurück, wenn der Neustart abgeschaltet ist
    /// ([`Config::relaunch`]) oder `exec` scheiterte – sonst läuft schon die alte Version.
    RolledBack { from: String, to: String },
}

pub(crate) fn state_file(cfg: &Config) -> Result<PathBuf> {
    Ok(cfg.state_dir()?.join("velt-update.json"))
}

/// Zustand lesen (fehlend oder kaputt → leerer Zustand).
pub fn load_state(cfg: &Config) -> State {
    const MAX_STATE_BYTES: u64 = 1 << 20;
    let Ok(path) = state_file(cfg) else { return State::default() };
    let Ok(file) = fs::File::open(&path) else { return State::default() };
    if file.metadata().map(|m| m.len() > MAX_STATE_BYTES).unwrap_or(true) {
        eprintln!("velt-update: Zustand {} ist zu groß – ignoriert", path.display());
        return State::default();
    }
    let mut bytes = Vec::new();
    {
        use std::io::Read;
        if file.take(MAX_STATE_BYTES + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > MAX_STATE_BYTES {
            eprintln!("velt-update: Zustand {} unlesbar – fange neu an", path.display());
            return State::default();
        }
    }
    serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        eprintln!("velt-update: Zustand {} unlesbar ({e}) – fange neu an", path.display());
        State::default()
    })
}

/// `pending` muss auf das eigene Bundle und dessen `.velt-old`-Nachbarn zeigen – eine
/// manipulierte Zustandsdatei darf keine beliebigen Pfade tauschen/löschen lassen.
fn pending_paths_valid(cfg: &Config, p: &Pending) -> bool {
    let Ok(bundle) = cfg.bundle() else { return false };
    p.bundle == bundle && p.backup == sibling(&bundle, ".velt-old")
}

/// Zustand atomar schreiben (temporäre Datei + rename + fsync).
pub(crate) fn save_state(cfg: &Config, st: &State) -> Result<()> {
    let path = state_file(cfg)?;
    let dir = path.parent().expect("Zustandsdatei hat einen Ordner");
    fs::create_dir_all(dir).ctx("Zustandsordner anlegen", dir)?;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), nanos));
    let mut json = serde_json::to_vec_pretty(st).expect("Zustand serialisierbar");
    json.push(b'\n');
    {
        use std::io::Write;
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp).ctx("Zustand schreiben", &tmp)?;
        f.write_all(&json).ctx("Zustand schreiben", &tmp)?;
        f.sync_all().ctx("Zustand schreiben", &tmp)?;
    }
    if let Err(e) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        return Err(e).ctx("Zustand schreiben", &path);
    }
    Ok(())
}

/// **Als Erstes in `main` aufrufen.** Zählt Starts einer frisch installierten Version und
/// rollt nach [`Config::max_unhealthy_boots`] Starts ohne [`mark_healthy`] automatisch
/// zurück: Backup zurücktauschen, Version überspringen, alte Version per `exec` starten.
///
/// Fehler hier dürfen die App nie am Start hindern – sie werden nur protokolliert.
pub fn startup_guard(cfg: &Config) -> Startup {
    match guard(cfg) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("velt-update: Start-Prüfung übersprungen: {e}");
            Startup::Normal
        }
    }
}

fn guard(cfg: &Config) -> Result<Startup> {
    let mut st = load_state(cfg);
    let Some(p) = st.pending.clone() else { return Ok(Startup::Normal) };
    if !pending_paths_valid(cfg, &p) {
        eprintln!("velt-update: Zustand enthält fremde Bundle-Pfade – Probezeit verworfen");
        st.pending = None;
        save_state(cfg, &st)?;
        return Ok(Startup::Normal);
    }
    // Ein Tausch ohne Systemunterstützung (exFAT, Netzlaufwerk …), der mitten in der
    // Installation oder im Rollback endete, wird zuerst zu Ende gebracht oder zurückgenommen.
    if let Err(e) = recover_swap(&p.bundle) {
        eprintln!("velt-update: {e}");
    }
    if p.version != cfg.current_version {
        // Wir laufen gar nicht als die neue Version (manuell ersetzt, Rollback schon passiert …).
        st.pending = None;
        save_state(cfg, &st)?;
        return Ok(Startup::Normal);
    }
    let max = cfg.max_unhealthy_boots.max(1);
    if p.boots < max {
        let boot = p.boots + 1;
        st.pending = Some(Pending { boots: boot, ..p });
        save_state(cfg, &st)?;
        return Ok(Startup::Probation { boot, max });
    }

    // Die neue Version ist `max` mal gestartet, ohne gesund zu werden → zurück.
    eprintln!(
        "velt-update: Version {} wurde {} mal gestartet, ohne gesund gemeldet zu werden – rolle zurück auf {}",
        p.version, p.boots, p.previous_version
    );
    let reason = format!("{} Starts ohne mark_healthy()", p.boots);
    if let Err(e) = restore_backup(&p) {
        // Kein Backup mehr da o. Ä.: nicht in einer Schleife hängen bleiben.
        st.pending = None;
        save_state(cfg, &st)?;
        return Err(e);
    }
    st.pending = None;
    if !st.skipped_versions.contains(&p.version) {
        st.skipped_versions.push(p.version.clone());
    }
    st.last_rollback =
        Some(Rollback { from: p.version.clone(), to: p.previous_version.clone(), at: now_unix(), reason });
    save_state(cfg, &st)?;

    if cfg.relaunch {
        relaunch_in_place(&p.bundle);
    }
    Ok(Startup::RolledBack { from: p.version, to: p.previous_version })
}

/// Backup zurück an den Platz des Bundles tauschen und die kaputte Version löschen.
fn restore_backup(p: &Pending) -> Result<()> {
    if !p.backup.join("Contents").is_dir() {
        return Err(Error::Install(format!("kein Backup unter {} – Rollback unmöglich", p.backup.display())));
    }
    swap(&p.backup, &p.bundle)?;
    // Unter `backup` liegt jetzt die kaputte Version.
    if let Err(e) = remove_tree(&p.backup) {
        eprintln!("velt-update: kaputte Version nicht gelöscht: {e}");
    }
    Ok(())
}

/// Ersetzt den laufenden Prozess durch das (zurückgetauschte) Programm im Bundle
/// (Unix: `exec`). Kehrt nur zurück, wenn das scheitert.
fn relaunch_in_place(bundle: &Path) {
    let Some(exe) = bundle_executable(bundle) else {
        eprintln!("velt-update: Programm in {} nicht gefunden – bitte neu starten", bundle.display());
        return;
    };
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = std::process::Command::new(&exe).args(std::env::args_os().skip(1)).exec();
        eprintln!("velt-update: Neustart von {} fehlgeschlagen: {err}", exe.display());
    }
    #[cfg(not(unix))]
    {
        // Kein `exec` unter Windows: neues Programm mit denselben Argumenten starten und
        // diesen Prozess beenden.
        match std::process::Command::new(&exe).args(std::env::args_os().skip(1)).spawn() {
            Ok(_) => std::process::exit(0),
            Err(err) => eprintln!("velt-update: Neustart von {} fehlgeschlagen: {err}", exe.display()),
        }
    }
}

/// Die laufende Version ist gesund (z. B. 5 s nach dem ersten Frame, siehe
/// `App::on_healthy`). Beendet die Probezeit und löscht das Backup der Vorversion.
/// Ohne laufende Probezeit passiert nichts (billig: eine kleine Datei lesen).
pub fn mark_healthy(cfg: &Config) -> Result<()> {
    let mut st = load_state(cfg);
    let Some(p) = st.pending.clone() else { return Ok(()) };
    if p.version != cfg.current_version {
        return Ok(());
    }
    if !pending_paths_valid(cfg, &p) {
        st.pending = None;
        save_state(cfg, &st)?;
        return Err(Error::Install("Zustand enthält fremde Bundle-Pfade – Backup nicht gelöscht".into()));
    }
    remove_tree(&p.backup)?;
    st.pending = None;
    st.healthy_version = Some(p.version);
    save_state(cfg, &st)
}

/// Optional: Panics der laufenden Version im Zustand vermerken (`last_crash`), z. B. für
/// einen Absturzbericht beim nächsten Start. Ruft danach den bisherigen Hook auf.
pub fn install_crash_hook(cfg: &Config) {
    let cfg = cfg.clone();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "Panic".into());
        let location = info.location().map(|l| format!("{}:{}", l.file(), l.line()));
        let mut st = load_state(&cfg);
        st.last_crash = Some(Crash { version: cfg.current_version.clone(), message, location, at: now_unix() });
        let _ = save_state(&cfg, &st);
        previous(info);
    }));
}
