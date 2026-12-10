//! Updates über den Installer der neuen Version – Windows (Inno Setup aus `velt bundle`).
//!
//! Ablauf:
//! 1. [`Updater::download_installer`] lädt den Installer aus dem *signaturgeprüften* Manifest
//!    (`installers["windows-x86_64"]`) in den Zustandsordner (`<state>/update/`) und prüft Größe
//!    und SHA-256. Downgrades und gleiche Versionen werden wie beim Bundle-Update abgelehnt.
//! 2. [`StagedInstaller::run_after_exit`] startet einen kleinen, unsichtbaren Helfer
//!    (Windows PowerShell), der wartet, bis die App beendet ist, die Prüfsumme noch einmal
//!    prüft, den Installer still ausführt (`/VERYSILENT … /CURRENTUSER`, ohne Admin-Abfrage bei
//!    Installationen pro Benutzer) und – auf Wunsch – die neue Version startet.
//! 3. Beim nächsten Start meldet [`take_installer_outcome`], ob der Installer durchlief.
//!
//! Der Helfer bekommt alle Werte über Umgebungsvariablen, das Skript selbst ist konstant –
//! nichts aus dem Manifest landet in einer Kommandozeile.
//!
//! Erkannt wird eine Installer-Installation am Deinstallationsprogramm von Inno Setup
//! (`unins000.exe`) neben der `.exe`. Portable Kopien (aus dem `.zip`) aktualisiert der Updater
//! nicht – er meldet dort die neue Version und sagt bei `install`, warum er nicht installiert.
//! Ein automatischer Rollback wie beim macOS-Bundle fehlt: der Installer ersetzt die Dateien.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::{Error, IoContext, Result};
use crate::manifest::{INSTALLER_INNO_SETUP, InstallerEntry, platform};
use crate::transport::resolve;
use crate::util::{self, sha256_file};
use crate::{Config, HashingWriter, UpdateInfo, Updater};

/// Wie die laufende App installiert ist (nur Windows von Belang).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallMode {
    /// Mit dem Inno-Setup-Installer installiert (`unins000.exe` neben der `.exe`).
    /// `per_user`: der Programmordner ist ohne Administratorrechte beschreibbar
    /// (`%LOCALAPPDATA%\Programs\…`) – das Update läuft dann ohne UAC-Abfrage.
    InnoSetup { per_user: bool },
    /// Portable Kopie (z. B. aus dem `.zip`) oder `cargo run` – kein Installer zuständig.
    Portable,
}

/// Erkennt anhand des Programmordners, ob die App mit Inno Setup installiert wurde.
pub fn install_mode(exe: &Path) -> InstallMode {
    let Some(dir) = exe.parent() else { return InstallMode::Portable };
    let uninstaller = fs::read_dir(dir).ok().into_iter().flatten().flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_ascii_lowercase();
        n.starts_with("unins") && n.ends_with(".exe") && n.len() == "unins000.exe".len()
    });
    if !uninstaller {
        return InstallMode::Portable;
    }
    InstallMode::InnoSetup { per_user: crate::dir_writable(dir).unwrap_or(false) }
}

/// Ordner für geladene Installer und das Ergebnis des letzten Laufs.
fn update_dir(cfg: &Config) -> Result<PathBuf> {
    Ok(cfg.state_dir()?.join("update"))
}

const RESULT_FILE: &str = "installer-result.txt";

/// Ein geladener und geprüfter Installer der neuen Version.
#[derive(Clone, Debug)]
pub struct StagedInstaller {
    cfg: Config,
    /// Der Installer auf der Platte (im Zustandsordner der App).
    pub path: PathBuf,
    /// Neue Version.
    pub version: String,
    /// Bisher installierte Version.
    pub previous_version: String,
    /// Art laut Manifest ([`INSTALLER_INNO_SETUP`]).
    pub kind: String,
    /// Geladene Bytes (= Größe des Installers).
    pub size: u64,
    sha256: String,
}

impl Updater {
    /// Der Installer dieses Releases für die laufende Plattform, falls es einen ausführbaren gibt.
    pub fn installer_for<'a>(&self, info: &'a UpdateInfo) -> Option<&'a InstallerEntry> {
        info.signed.installer(&platform()).filter(|i| i.kind == INSTALLER_INNO_SETUP)
    }

    /// Lädt den Installer der Version aus `info` für die laufende Plattform, prüft Größe und
    /// SHA-256 gegen das signierte Manifest und legt ihn im Zustandsordner ab. `progress` meldet
    /// die geladenen Bytes. Gestartet wird noch nichts – siehe [`StagedInstaller::run_after_exit`].
    pub fn download_installer(
        &self,
        info: &UpdateInfo,
        progress: impl FnMut(crate::Progress),
    ) -> Result<StagedInstaller> {
        self.download_installer_for(info, &platform(), progress)
    }

    pub(crate) fn download_installer_for(
        &self,
        info: &UpdateInfo,
        platform: &str,
        mut progress: impl FnMut(crate::Progress),
    ) -> Result<StagedInstaller> {
        // Dieselben Prüfungen wie beim Bundle, bevor etwas geschrieben wird.
        let manifest = self.checked_signed(info)?;
        let entry = manifest.installer(platform).ok_or_else(|| {
            Error::Config(format!(
                "Release {} enthält keinen Installer für {platform} – neue Version bitte von Hand installieren",
                manifest.version
            ))
        })?;
        if entry.kind != INSTALLER_INNO_SETUP {
            return Err(Error::Config(format!(
                "Installer-Art „{}“ für {platform} kennt dieser Updater nicht (nur {INSTALLER_INNO_SETUP})",
                entry.kind
            )));
        }
        let dir = update_dir(&self.cfg)?;
        fs::create_dir_all(&dir).ctx("Update-Ordner anlegen", &dir)?;
        clean_update_dir(&dir);
        let path = dir.join(format!("setup-{}.exe", &entry.sha256[..16]));
        let part = dir.join(format!("setup-{}.exe.part", &entry.sha256[..16]));
        let _ = fs::remove_file(&part);

        let url = resolve(&info.manifest_url, &entry.url);
        let total = entry.size;
        let mut done = 0u64;
        let mut tick = |n: u64| {
            done += n;
            progress(crate::Progress { done, total });
        };
        let fetched = (|| {
            let file = crate::bundle::create_new_file(&part).ctx("Installer anlegen", &part)?;
            let mut w =
                HashingWriter { inner: std::io::BufWriter::new(file), hasher: <sha2::Sha256 as sha2::Digest>::new() };
            let n = self.transport.fetch(&url, entry.size, &mut w, &mut tick)?;
            w.inner.flush().ctx("Installer schreiben", &part)?;
            let file = w.inner.into_inner().map_err(|e| Error::Io {
                context: format!("Installer schreiben: {}", part.display()),
                source: e.into_error(),
            })?;
            file.sync_all().ctx("Installer schreiben", &part)?;
            let sha = util::hex(&sha2::Digest::finalize(w.hasher));
            if n != entry.size || sha != entry.sha256 {
                return Err(Error::Integrity(format!(
                    "Installer {} ist beschädigt angekommen ({n} Bytes, erwartet {}; SHA-256 {})",
                    entry.url,
                    entry.size,
                    if sha == entry.sha256 { "passt" } else { "falsch" }
                )));
            }
            Ok(())
        })();
        if let Err(e) = fetched {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
        let _ = fs::remove_file(&path);
        fs::rename(&part, &path).ctx("Installer bereitlegen", &path)?;
        Ok(StagedInstaller {
            cfg: self.cfg.clone(),
            path,
            version: manifest.version.clone(),
            previous_version: self.cfg.current_version.clone(),
            kind: entry.kind.clone(),
            size: entry.size,
            sha256: entry.sha256.clone(),
        })
    }
}

/// Alte Installer und halbe Downloads weg (das Ergebnis des letzten Laufs bleibt).
fn clean_update_dir(dir: &Path) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with("setup-") && (n.ends_with(".exe") || n.ends_with(".part")) {
            let _ = fs::remove_file(e.path());
        }
    }
}

/// Kommandozeile für den stillen Inno-Setup-Lauf. Pro Benutzer mit `/CURRENTUSER` (nie eine
/// UAC-Abfrage), für alle Benutzer mit `/ALLUSERS` (Windows fragt dann nach Administratorrechten).
pub fn inno_setup_args(per_user: bool, log: &Path) -> String {
    let scope = if per_user { "/CURRENTUSER" } else { "/ALLUSERS" };
    format!(
        "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /NOCANCEL /SP- /CLOSEAPPLICATIONS /NORESTARTAPPLICATIONS {scope} \
         /LOG=\"{}\"",
        log.display()
    )
}

/// PowerShell-Skript des Helfers. Konstant; alle Werte kommen aus `VELT_UPD_*`-Variablen.
/// Nur einfache Anführungszeichen – so übersteht es jede Kommandozeilen-Maskierung.
#[cfg_attr(not(windows), allow(dead_code))]
const HELPER_PS1: &str = "\
$ErrorActionPreference = 'Continue'; \
$r = $env:VELT_UPD_RESULT; \
try { Wait-Process -Id ([int]$env:VELT_UPD_PID) -Timeout 120 -ErrorAction Stop } catch { }; \
$h = (Get-FileHash -LiteralPath $env:VELT_UPD_INSTALLER -Algorithm SHA256).Hash; \
if ($h -ne $env:VELT_UPD_SHA256) { Set-Content -LiteralPath $r -Value ($env:VELT_UPD_VERSION + ' hash') } \
else { \
  try { \
    $p = Start-Process -FilePath $env:VELT_UPD_INSTALLER -ArgumentList $env:VELT_UPD_ARGS -Wait -PassThru -ErrorAction Stop; \
    Set-Content -LiteralPath $r -Value ($env:VELT_UPD_VERSION + ' ' + $p.ExitCode) \
  } catch { Set-Content -LiteralPath $r -Value ($env:VELT_UPD_VERSION + ' start') } \
}; \
if ($env:VELT_UPD_RELAUNCH) { Start-Process -FilePath $env:VELT_UPD_RELAUNCH }";

impl StagedInstaller {
    /// SHA-256 des Installers laut signiertem Manifest.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// Startet den unsichtbaren Helfer: er wartet, bis dieser Prozess beendet ist, führt den
    /// Installer still aus und startet danach `relaunch` (die `.exe` der App), falls angegeben.
    /// Danach sollte die App sich zügig beenden. Nur Windows; prüft vorher die Installationsart
    /// und die Prüfsumme noch einmal.
    pub fn run_after_exit(&self, relaunch: Option<&Path>) -> Result<()> {
        let exe =
            std::env::current_exe().map_err(|e| Error::Config(format!("eigenes Programm nicht gefunden: {e}")))?;
        let InstallMode::InnoSetup { per_user } = install_mode(&exe) else {
            return Err(Error::Install(portable_hint()));
        };
        let (sha, size) = sha256_file(&self.path).ctx("Installer prüfen", &self.path)?;
        if sha != self.sha256 || size != self.size {
            return Err(Error::Integrity("Installer wurde nach dem Laden verändert".into()));
        }
        let dir = update_dir(&self.cfg)?;
        let result = dir.join(RESULT_FILE);
        let _ = fs::remove_file(&result);
        let args = inno_setup_args(per_user, &dir.join("installer.log"));
        spawn_helper(&[
            ("VELT_UPD_PID", std::process::id().to_string()),
            ("VELT_UPD_INSTALLER", self.path.display().to_string()),
            ("VELT_UPD_SHA256", self.sha256.to_ascii_uppercase()),
            ("VELT_UPD_ARGS", args),
            ("VELT_UPD_VERSION", self.version.clone()),
            ("VELT_UPD_RESULT", result.display().to_string()),
            ("VELT_UPD_RELAUNCH", relaunch.map(|p| p.display().to_string()).unwrap_or_default()),
        ])
    }

    /// Wie [`run_after_exit`](Self::run_after_exit) mit Neustart der App, dann `exit(0)`.
    /// Kehrt nur im Fehlerfall zurück.
    pub fn install_and_restart(self) -> Result<()> {
        let exe =
            std::env::current_exe().map_err(|e| Error::Config(format!("eigenes Programm nicht gefunden: {e}")))?;
        self.run_after_exit(Some(&exe))?;
        std::process::exit(0);
    }

    /// Verwerfen: den geladenen Installer löschen.
    pub fn discard(self) -> Result<()> {
        fs::remove_file(&self.path).ctx("Installer löschen", &self.path)
    }
}

/// Warum eine portable Kopie nicht aktualisiert wird.
pub(crate) fn portable_hint() -> String {
    "diese Kopie ist portabel (ohne Installer installiert) – der Updater aktualisiert nur Installationen \
     aus dem Setup (-setup.exe). Die neue Version bitte herunterladen und entpacken bzw. installieren"
        .to_string()
}

#[cfg(windows)]
fn spawn_helper(env: &[(&str, String)]) -> Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // Fester Pfad statt PATH-Suche: kein fremdes `powershell.exe` aus dem Arbeitsordner.
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let ps = root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let spawn = |flags: u32| {
        let mut cmd = Command::new(&ps);
        cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", HELPER_PS1])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(flags);
        for (k, v) in env {
            cmd.env(k, v);
        }
        cmd.spawn()
    };
    // Aus einem Job ausbrechen (sonst endet der Helfer mit der App, z. B. unter manchen
    // Terminals); erlaubt der Job das nicht, ohne.
    let base = CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
    spawn(base | CREATE_BREAKAWAY_FROM_JOB)
        .or_else(|_| spawn(base))
        .map(drop)
        .map_err(|e| Error::Install(format!("Update-Helfer (PowerShell) startet nicht: {e}")))
}

#[cfg(not(windows))]
fn spawn_helper(_env: &[(&str, String)]) -> Result<()> {
    Err(Error::Config("Installer ausführen kann der Updater nur unter Windows".into()))
}

/// Ergebnis des letzten Installer-Laufs (siehe [`take_installer_outcome`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallerOutcome {
    /// Version, die installiert werden sollte.
    pub version: String,
    /// `None` = Installer lief durch (Exit-Code 0). Sonst der Grund in Klartext.
    pub error: Option<String>,
}

/// Liest (und löscht) das Ergebnis des letzten Installer-Laufs – einmal beim Start aufrufen.
/// Nach einem erfolgreichen Lauf wird auch der geladene Installer gelöscht. `None`, wenn seit
/// dem letzten Aufruf kein Installer lief.
pub fn take_installer_outcome(cfg: &Config) -> Option<InstallerOutcome> {
    let dir = update_dir(cfg).ok()?;
    let path = dir.join(RESULT_FILE);
    let text = fs::read_to_string(&path).ok()?;
    let _ = fs::remove_file(&path);
    let text = text.trim_start_matches('\u{feff}').trim();
    let (version, code) = text.rsplit_once(' ').unwrap_or((text, ""));
    let error = match code.trim() {
        "0" => None,
        "hash" => Some("Installer war vor dem Start verändert (Prüfsumme falsch) – nicht ausgeführt".to_string()),
        "start" => Some("Installer ließ sich nicht starten".to_string()),
        // Inno Setup: 1 Start gescheitert, 2 abgebrochen, 5 Vorbereitung, 6 beendet, 7/8 Vorbereitung.
        c => Some(format!("Installer endete mit Code {c} (Protokoll: {})", dir.join("installer.log").display())),
    };
    if error.is_none() {
        clean_update_dir(&dir);
    }
    Some(InstallerOutcome { version: version.trim().to_string(), error })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{FORMAT, Manifest};
    use crate::{SigningKey, sha256_hex};

    struct Fx {
        root: PathBuf,
        release: PathBuf,
        key: SigningKey,
    }

    impl Fx {
        fn new(name: &str) -> Fx {
            let root = std::env::temp_dir().join(format!("velt-update-inst-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let release = root.join("release");
            fs::create_dir_all(release.join("installers")).unwrap();
            Fx { root, release, key: SigningKey::from_seed([9; 32]) }
        }

        fn cfg(&self, current: &str) -> Config {
            let url = crate::transport::path_to_file_url(&self.release.join("manifest.json"));
            let mut cfg = Config::new("com.example.demo", current, url, self.key.public_key());
            cfg.state_dir = Some(self.root.join("state"));
            cfg
        }

        /// Release mit Installer (Inhalt `body`) für windows-x86_64. Ein macOS-Bundle mit einer
        /// Datei gehört dazu, damit `check` auf jedem System ein Update meldet.
        fn publish(&self, version: &str, body: &[u8], kind: &str) -> Manifest {
            let sha = sha256_hex(body);
            fs::write(self.release.join("installers/Demo-setup.exe"), body).unwrap();
            fs::create_dir_all(self.release.join("files")).unwrap();
            fs::write(self.release.join("files").join(sha256_hex(b"bin")), b"bin").unwrap();
            let mut f = crate::FileEntry::file("Contents/MacOS/demo", 0o755, 3, sha256_hex(b"bin"));
            f.url = Some(format!("files/{}", sha256_hex(b"bin")));
            let mut m = Manifest {
                format: FORMAT,
                app_id: "com.example.demo".into(),
                version: version.into(),
                pub_date: crate::rfc3339(0),
                notes: String::new(),
                bundle: "Demo.app".into(),
                files: vec![
                    crate::FileEntry::dir("Contents", 0o755),
                    crate::FileEntry::dir("Contents/MacOS", 0o755),
                    f,
                ],
                installers: Default::default(),
            };
            m.installers.insert(
                "windows-x86_64".into(),
                InstallerEntry {
                    kind: kind.into(),
                    url: "installers/Demo-setup.exe".into(),
                    sha256: sha,
                    size: body.len() as u64,
                },
            );
            let json = m.to_json();
            fs::write(self.release.join("manifest.json"), &json).unwrap();
            fs::write(self.release.join("manifest.json.sig"), self.key.sign_to_file_contents(&json)).unwrap();
            m
        }

        fn update_files(&self) -> Vec<String> {
            let dir = self.root.join("state/update");
            let mut v: Vec<String> = fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            v.sort();
            v
        }
    }

    impl Drop for Fx {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn downloads_and_verifies_the_installer() {
        let fx = Fx::new("ok");
        fx.publish("1.1.0", b"MZ setup v1.1.0", INSTALLER_INNO_SETUP);
        let up = Updater::new(fx.cfg("1.0.0"));
        let info = up.check().unwrap().expect("Update erwartet");
        let mut last = crate::Progress::default();
        let staged = up.download_installer_for(&info, "windows-x86_64", |p| last = p).unwrap();
        assert_eq!(fs::read(&staged.path).unwrap(), b"MZ setup v1.1.0");
        assert_eq!((staged.version.as_str(), staged.previous_version.as_str()), ("1.1.0", "1.0.0"));
        assert_eq!(last, crate::Progress { done: 15, total: 15 });
        assert_eq!(fx.update_files().len(), 1, "nur der fertige Installer, keine .part-Reste");
    }

    #[test]
    fn wrong_hash_or_size_is_rejected_and_cleaned_up() {
        let fx = Fx::new("hash");
        fx.publish("1.1.0", b"MZ setup v1.1.0", INSTALLER_INNO_SETUP);
        let up = Updater::new(fx.cfg("1.0.0"));
        let info = up.check().unwrap().unwrap();
        // Gleich lang, anderer Inhalt: SHA-256 falsch.
        fs::write(fx.release.join("installers/Demo-setup.exe"), b"MZ setup EVIL!!").unwrap();
        let err = up.download_installer_for(&info, "windows-x86_64", |_| {}).unwrap_err();
        assert!(matches!(err, Error::Integrity(_)), "{err}");
        assert!(fx.update_files().is_empty(), "{:?}", fx.update_files());
        // Länger als angekündigt: bricht beim Laden ab.
        fs::write(fx.release.join("installers/Demo-setup.exe"), b"MZ setup v1.1.0 und mehr").unwrap();
        assert!(matches!(up.download_installer_for(&info, "windows-x86_64", |_| {}), Err(Error::Integrity(_))));
        // Kürzer als angekündigt.
        fs::write(fx.release.join("installers/Demo-setup.exe"), b"MZ").unwrap();
        assert!(matches!(up.download_installer_for(&info, "windows-x86_64", |_| {}), Err(Error::Integrity(_))));
        assert!(fx.update_files().is_empty());
    }

    #[test]
    fn downgrade_and_same_version_are_refused() {
        let fx = Fx::new("down");
        fx.publish("1.0.0", b"MZ setup v1.0.0", INSTALLER_INNO_SETUP);
        assert!(Updater::new(fx.cfg("1.0.0")).check().unwrap().is_none(), "gleiche Version ist kein Update");
        fx.publish("0.9.0", b"MZ setup v0.9.0", INSTALLER_INNO_SETUP);
        assert!(Updater::new(fx.cfg("1.0.0")).check().unwrap().is_none());
        // Ein mit allow_downgrade gefundenes Update darf ein strenger Updater nicht laden.
        let mut cfg = fx.cfg("1.0.0");
        cfg.allow_downgrade = true;
        let info = Updater::new(cfg).check().unwrap().expect("Downgrade ausdrücklich erlaubt");
        let strict = Updater::new(fx.cfg("1.0.0"));
        let err = strict.download_installer_for(&info, "windows-x86_64", |_| {}).unwrap_err();
        assert!(err.to_string().contains("Downgrade"), "{err}");
        assert!(fx.update_files().is_empty());
    }

    #[test]
    fn missing_or_unknown_installer_is_an_honest_error() {
        let fx = Fx::new("none");
        fx.publish("1.1.0", b"MZ", "msi");
        let up = Updater::new(fx.cfg("1.0.0"));
        let info = up.check().unwrap().unwrap();
        assert!(up.download_installer_for(&info, "windows-x86_64", |_| {}).unwrap_err().to_string().contains("msi"));
        let err = up.download_installer_for(&info, "windows-aarch64", |_| {}).unwrap_err();
        assert!(err.to_string().contains("keinen Installer für windows-aarch64"), "{err}");
    }

    #[test]
    fn manifest_changed_after_check_is_rejected() {
        let fx = Fx::new("mut");
        fx.publish("1.1.0", b"MZ setup v1.1.0", INSTALLER_INNO_SETUP);
        let up = Updater::new(fx.cfg("1.0.0"));
        let mut info = up.check().unwrap().unwrap();
        info.manifest.installers.get_mut("windows-x86_64").unwrap().sha256 = sha256_hex(b"anders");
        assert!(matches!(up.download_installer_for(&info, "windows-x86_64", |_| {}), Err(Error::Manifest(_))));
    }

    #[test]
    fn outcome_is_read_once() {
        let fx = Fx::new("outcome");
        let cfg = fx.cfg("1.1.0");
        let dir = fx.root.join("state/update");
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(take_installer_outcome(&cfg), None);
        fs::write(dir.join("setup-0123456789abcdef.exe"), b"MZ").unwrap();
        // PowerShell 5 schreibt mit BOM und Zeilenumbruch.
        fs::write(dir.join(RESULT_FILE), "\u{feff}1.1.0 0\r\n").unwrap();
        assert_eq!(take_installer_outcome(&cfg), Some(InstallerOutcome { version: "1.1.0".into(), error: None }));
        assert_eq!(take_installer_outcome(&cfg), None);
        assert!(!dir.join("setup-0123456789abcdef.exe").exists(), "nach Erfolg aufgeräumt");
        fs::write(dir.join(RESULT_FILE), "1.2.0 hash\n").unwrap();
        assert!(take_installer_outcome(&cfg).unwrap().error.unwrap().contains("Prüfsumme"));
        fs::write(dir.join(RESULT_FILE), "1.2.0 5\n").unwrap();
        assert!(take_installer_outcome(&cfg).unwrap().error.unwrap().contains("Code 5"));
    }

    #[test]
    fn install_mode_needs_the_inno_uninstaller() {
        let fx = Fx::new("mode");
        let app = fx.root.join("Programs/Demo");
        fs::create_dir_all(&app).unwrap();
        let exe = app.join("demo.exe");
        fs::write(&exe, b"MZ").unwrap();
        assert_eq!(install_mode(&exe), InstallMode::Portable);
        fs::write(app.join("unins000.exe"), b"MZ").unwrap();
        assert_eq!(install_mode(&exe), InstallMode::InnoSetup { per_user: true });
    }

    #[test]
    fn silent_args() {
        let a = inno_setup_args(true, Path::new("C:/x y/installer.log"));
        for flag in ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER", "/LOG=\"C:/x y/installer.log\""]
        {
            assert!(a.contains(flag), "{a}");
        }
        assert!(inno_setup_args(false, Path::new("l")).contains("/ALLUSERS"));
        assert!(!HELPER_PS1.contains('"'), "Helfer-Skript nur mit einfachen Anführungszeichen");
    }
}
