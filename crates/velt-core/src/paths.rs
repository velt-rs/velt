//! Benutzerordner je Betriebssystem und atomares Schreiben – nur `std` und Umgebungsvariablen.
//!
//! | Funktion | macOS | Windows | Linux/BSD |
//! |---|---|---|---|
//! | [`config_dir`] | `~/Library/Application Support` | `%APPDATA%` | `$XDG_CONFIG_HOME`, sonst `~/.config` |
//! | [`data_dir`] | `~/Library/Application Support` | `%APPDATA%` | `$XDG_DATA_HOME`, sonst `~/.local/share` |
//! | [`state_dir`] | `~/Library/Application Support` | `%LOCALAPPDATA%` | `$XDG_STATE_HOME`, sonst `~/.local/state` |
//! | [`cache_dir`] | `~/Library/Caches` | `%LOCALAPPDATA%` | `$XDG_CACHE_HOME`, sonst `~/.cache` |
//!
//! Die `app_*`-Varianten hängen die App-ID als Ordner an (`<Basis>/<app_id>`; der Cache unter
//! Windows liegt in `%LOCALAPPDATA%\<app_id>\cache`, damit er nicht mit dem Zustand zusammenfällt).
//! XDG-Variablen zählen nur mit absolutem Pfad, wie es die Spezifikation verlangt; fehlt
//! `%APPDATA%`/`%LOCALAPPDATA%`, gilt `%USERPROFILE%\AppData\Roaming` bzw. `\Local`.
//!
//! Die Logik steckt in [`resolve`] mit frei wählbarem System und Umgebung – Tests prüfen damit alle
//! drei Systeme auf jedem Rechner, ohne globale Umgebungsvariablen zu verändern.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Betriebssystem-Familie für die Ordnerwahl.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Windows,
    /// Linux und die BSDs (XDG-Basisverzeichnisse).
    Unix,
}

impl Os {
    /// Das System, für das gerade übersetzt wird.
    pub const fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::MacOs
        } else if cfg!(windows) {
            Os::Windows
        } else {
            Os::Unix
        }
    }
}

/// Art des Benutzerordners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Einstellungen (klein, darf unter Windows mit dem Profil wandern).
    Config,
    /// Daten der App (Datenbanken, Dokumente der App).
    Data,
    /// Gerätebezogener Zustand (Fensterposition, Update-Zustand, Verlauf).
    State,
    /// Wegwerfbares (darf jederzeit gelöscht werden).
    Cache,
}

/// Benutzerordner (`$HOME`, unter Windows `%USERPROFILE%`).
pub fn home_dir() -> Option<PathBuf> {
    home_from(Os::current(), &real_env).or_else(std_home)
}

/// Basisordner für Einstellungen (siehe Tabelle im Modul).
pub fn config_dir() -> Option<PathBuf> {
    resolve_current(Kind::Config)
}

/// Basisordner für App-Daten.
pub fn data_dir() -> Option<PathBuf> {
    resolve_current(Kind::Data)
}

/// Basisordner für gerätebezogenen Zustand.
pub fn state_dir() -> Option<PathBuf> {
    resolve_current(Kind::State)
}

/// Basisordner für Caches.
pub fn cache_dir() -> Option<PathBuf> {
    resolve_current(Kind::Cache)
}

/// `<config_dir>/<app_id>`
pub fn app_config_dir(app_id: &str) -> Option<PathBuf> {
    app_dir(Kind::Config, app_id)
}

/// `<data_dir>/<app_id>`
pub fn app_data_dir(app_id: &str) -> Option<PathBuf> {
    app_dir(Kind::Data, app_id)
}

/// `<state_dir>/<app_id>`
pub fn app_state_dir(app_id: &str) -> Option<PathBuf> {
    app_dir(Kind::State, app_id)
}

/// `<cache_dir>/<app_id>` (Windows: `%LOCALAPPDATA%\<app_id>\cache`).
pub fn app_cache_dir(app_id: &str) -> Option<PathBuf> {
    app_dir(Kind::Cache, app_id)
}

/// App-Ordner der Art `kind` auf diesem System.
pub fn app_dir(kind: Kind, app_id: &str) -> Option<PathBuf> {
    app_dir_for(kind, Os::current(), &real_env, app_id)
}

/// Wie [`app_dir`], aber für ein beliebiges System und eine eigene Umgebung (Tests, Werkzeuge).
pub fn app_dir_for(kind: Kind, os: Os, env: &dyn Fn(&str) -> Option<OsString>, app_id: &str) -> Option<PathBuf> {
    let dir = resolve(kind, os, env)?.join(app_folder_name(app_id));
    Some(if os == Os::Windows && kind == Kind::Cache { dir.join("cache") } else { dir })
}

/// Basisordner der Art `kind` für `os`; Umgebungsvariablen kommen aus `env`.
pub fn resolve(kind: Kind, os: Os, env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let var = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    match os {
        Os::MacOs => {
            let home = home_from(os, env)?.join("Library");
            Some(if kind == Kind::Cache { home.join("Caches") } else { home.join("Application Support") })
        }
        Os::Windows => {
            let (name, sub) = match kind {
                Kind::Config | Kind::Data => ("APPDATA", "Roaming"),
                Kind::State | Kind::Cache => ("LOCALAPPDATA", "Local"),
            };
            var(name).or_else(|| Some(home_from(os, env)?.join("AppData").join(sub)))
        }
        Os::Unix => {
            let (name, fallback): (&str, &[&str]) = match kind {
                Kind::Config => ("XDG_CONFIG_HOME", &[".config"]),
                Kind::Data => ("XDG_DATA_HOME", &[".local", "share"]),
                Kind::State => ("XDG_STATE_HOME", &[".local", "state"]),
                Kind::Cache => ("XDG_CACHE_HOME", &[".cache"]),
            };
            // Relative XDG-Pfade sind laut Spezifikation ungültig und werden übergangen.
            var(name).filter(|p| p.to_string_lossy().starts_with('/')).or_else(|| {
                let home = home_from(os, env)?;
                Some(fallback.iter().fold(home, |p, c| p.join(c)))
            })
        }
    }
}

/// Benutzerordner aus der Umgebung: `HOME` (macOS/Unix), `USERPROFILE` bzw. `HOMEDRIVE`+`HOMEPATH`
/// (Windows – `HOME` zeigt dort oft in eine MSYS-/Git-Bash-Welt).
pub fn home_from(os: Os, env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let var = |k: &str| env(k).filter(|v| !v.is_empty());
    match os {
        Os::Windows => var("USERPROFILE").map(PathBuf::from).or_else(|| {
            let mut p = var("HOMEDRIVE")?;
            p.push(var("HOMEPATH")?);
            Some(PathBuf::from(p))
        }),
        _ => var("HOME").map(PathBuf::from),
    }
}

/// App-ID als harmloser Ordnername: keine Pfadtrenner, kein `..`, keine Steuerzeichen.
pub fn app_folder_name(app_id: &str) -> String {
    let clean: String =
        app_id
            .trim()
            .chars()
            .map(|c| {
                if matches!(c, '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*') || c.is_control() {
                    '_'
                } else {
                    c
                }
            })
            .collect();
    let clean = clean.trim_end_matches(['.', ' ']);
    if clean.is_empty() || clean.chars().all(|c| c == '.') { "_".to_string() } else { clean.to_string() }
}

/// Schreibt `contents` atomar nach `path`: Temp-Datei im selben Ordner, `flush` + `sync_all`, dann
/// `rename` (ersetzt auch unter Windows eine vorhandene Datei). Leser sehen den alten oder den
/// neuen Inhalt, nie einen halben – auch nach einem Absturz mitten im Schreiben. Fehlende Ordner
/// werden angelegt.
pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let name = path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let dir = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(dir)?;
    let mut tmp_name = OsString::from(".");
    tmp_name.push(name);
    tmp_name.push(format!(".{}-{}.tmp", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
    let tmp = dir.join(tmp_name);
    let written = (|| {
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(&tmp)?;
        f.write_all(contents)?;
        f.flush()?;
        f.sync_all()?;
        drop(f);
        rename_replacing(&tmp, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written?;
    // Den Ordnereintrag selbst auch auf die Platte bringen (nur Unix kann Ordner öffnen).
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

/// `rename`, das ein vorhandenes Ziel ersetzt. Windows meldet kurz „Zugriff verweigert“, solange
/// ein anderer Prozess (Virenscanner, Indexer) die Zieldatei offen hält – dann kurz nachfassen.
fn rename_replacing(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 0;
    loop {
        match std::fs::rename(from, to) {
            Err(e) if cfg!(windows) && e.kind() == io::ErrorKind::PermissionDenied && attempt < 5 => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(10 * attempt));
            }
            result => return result,
        }
    }
}

fn real_env(k: &str) -> Option<OsString> {
    std::env::var_os(k)
}

fn resolve_current(kind: Kind) -> Option<PathBuf> {
    resolve(kind, Os::current(), &real_env).or_else(|| {
        // Ohne HOME/USERPROFILE in der Umgebung (Dienste, Cron): Benutzerordner vom System.
        let os = Os::current();
        let home = std_home()?;
        let env = move |k: &str| match (os, k) {
            (Os::Windows, "USERPROFILE") | (Os::MacOs | Os::Unix, "HOME") => Some(home.clone().into_os_string()),
            _ => real_env(k),
        };
        resolve(kind, os, &env)
    })
}

#[allow(deprecated)]
fn std_home() -> Option<PathBuf> {
    std::env::home_dir().filter(|h| !h.as_os_str().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_of(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
        move |k| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| OsString::from(v))
    }

    fn p(parts: &[&str]) -> PathBuf {
        parts.iter().collect()
    }

    #[test]
    fn macos_uses_library_folders() {
        let env = env_of(&[("HOME", "/Users/ada"), ("XDG_CONFIG_HOME", "/tmp/ignored")]);
        let support = p(&["/Users/ada", "Library", "Application Support"]);
        assert_eq!(resolve(Kind::Config, Os::MacOs, &env), Some(support.clone()));
        assert_eq!(resolve(Kind::Data, Os::MacOs, &env), Some(support.clone()));
        assert_eq!(resolve(Kind::State, Os::MacOs, &env), Some(support.clone()));
        assert_eq!(resolve(Kind::Cache, Os::MacOs, &env), Some(p(&["/Users/ada", "Library", "Caches"])));
        assert_eq!(app_dir_for(Kind::Config, Os::MacOs, &env, "dev.velt.notes"), Some(support.join("dev.velt.notes")));
        assert_eq!(resolve(Kind::Config, Os::MacOs, &env_of(&[])), None, "ohne HOME kein Ordner");
    }

    #[test]
    fn windows_uses_appdata_and_localappdata() {
        let env = env_of(&[
            ("APPDATA", r"C:\Users\Ada\AppData\Roaming"),
            ("LOCALAPPDATA", r"C:\Users\Ada\AppData\Local"),
            ("USERPROFILE", r"C:\Users\Ada"),
            ("HOME", "/c/msys/home/ada"),
        ]);
        let roaming = PathBuf::from(r"C:\Users\Ada\AppData\Roaming");
        let local = PathBuf::from(r"C:\Users\Ada\AppData\Local");
        assert_eq!(resolve(Kind::Config, Os::Windows, &env), Some(roaming.clone()));
        assert_eq!(resolve(Kind::Data, Os::Windows, &env), Some(roaming.clone()));
        assert_eq!(resolve(Kind::State, Os::Windows, &env), Some(local.clone()));
        assert_eq!(resolve(Kind::Cache, Os::Windows, &env), Some(local.clone()));
        assert_eq!(app_dir_for(Kind::Config, Os::Windows, &env, "notes"), Some(roaming.join("notes")));
        assert_eq!(app_dir_for(Kind::Cache, Os::Windows, &env, "notes"), Some(local.join("notes").join("cache")));
        assert_eq!(home_from(Os::Windows, &env), Some(PathBuf::from(r"C:\Users\Ada")), "HOME (MSYS) zählt nicht");
        // Ohne APPDATA/LOCALAPPDATA: aus dem Benutzerprofil ableiten.
        let bare = env_of(&[("USERPROFILE", r"C:\Users\Bo")]);
        let profile = PathBuf::from(r"C:\Users\Bo");
        assert_eq!(resolve(Kind::Config, Os::Windows, &bare), Some(profile.join("AppData").join("Roaming")));
        assert_eq!(resolve(Kind::Cache, Os::Windows, &bare), Some(profile.join("AppData").join("Local")));
        let drive = env_of(&[("HOMEDRIVE", "D:"), ("HOMEPATH", r"\Users\Cy")]);
        assert_eq!(home_from(Os::Windows, &drive), Some(PathBuf::from(r"D:\Users\Cy")));
        assert_eq!(resolve(Kind::Config, Os::Windows, &env_of(&[])), None);
    }

    #[test]
    fn unix_follows_xdg_with_home_fallbacks() {
        let xdg = env_of(&[
            ("HOME", "/home/ada"),
            ("XDG_CONFIG_HOME", "/cfg"),
            ("XDG_DATA_HOME", "/data"),
            ("XDG_STATE_HOME", "/state"),
            ("XDG_CACHE_HOME", "/cache"),
        ]);
        assert_eq!(resolve(Kind::Config, Os::Unix, &xdg), Some(PathBuf::from("/cfg")));
        assert_eq!(resolve(Kind::Data, Os::Unix, &xdg), Some(PathBuf::from("/data")));
        assert_eq!(resolve(Kind::State, Os::Unix, &xdg), Some(PathBuf::from("/state")));
        assert_eq!(resolve(Kind::Cache, Os::Unix, &xdg), Some(PathBuf::from("/cache")));
        assert_eq!(app_dir_for(Kind::Config, Os::Unix, &xdg, "notes"), Some(p(&["/cfg", "notes"])));
        // Ungesetzt, leer oder relativ → Standardordner unter HOME.
        let plain = env_of(&[("HOME", "/home/ada"), ("XDG_CONFIG_HOME", ""), ("XDG_DATA_HOME", "rel/data")]);
        assert_eq!(resolve(Kind::Config, Os::Unix, &plain), Some(p(&["/home/ada", ".config"])));
        assert_eq!(resolve(Kind::Data, Os::Unix, &plain), Some(p(&["/home/ada", ".local", "share"])));
        assert_eq!(resolve(Kind::State, Os::Unix, &plain), Some(p(&["/home/ada", ".local", "state"])));
        assert_eq!(resolve(Kind::Cache, Os::Unix, &plain), Some(p(&["/home/ada", ".cache"])));
        assert_eq!(resolve(Kind::Config, Os::Unix, &env_of(&[])), None);
    }

    #[test]
    fn app_ids_cannot_escape_their_folder() {
        assert_eq!(app_folder_name("dev.velt.notes"), "dev.velt.notes");
        assert_eq!(app_folder_name("../../etc"), ".._.._etc");
        assert_eq!(app_folder_name(".."), "_");
        assert_eq!(app_folder_name(""), "_");
        assert_eq!(app_folder_name(r"C:\evil"), "C__evil");
        assert_eq!(app_folder_name("name. "), "name");
        for id in ["../x", "/abs", r"..\x", "a/b"] {
            let dir = app_dir_for(Kind::Config, Os::Unix, &env_of(&[("HOME", "/h")]), id).unwrap();
            assert_eq!(dir.parent(), Some(p(&["/h", ".config"]).as_path()), "{id:?} → {dir:?}");
        }
    }

    #[test]
    fn current_system_has_folders() {
        // Auf jedem CI-Rechner gibt es einen Benutzerordner.
        assert!(home_dir().is_some());
        assert!(config_dir().is_some() && cache_dir().is_some());
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("velt-paths-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn write_atomic_creates_replaces_and_cleans_up() {
        let dir = scratch("atomic");
        let file = dir.join("sub").join("prefs.json");
        write_atomic(&file, b"{\"a\":1}").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{\"a\":1}");
        write_atomic(&file, b"{}").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{}", "vorhandene Datei wird ersetzt");
        let left: Vec<_> = std::fs::read_dir(file.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, vec![OsString::from("prefs.json")], "keine Temp-Dateien übrig");
        // Ein (nicht leerer) Ordner als Ziel scheitert sauber – die Temp-Datei daneben verschwindet.
        assert!(write_atomic(file.parent().unwrap(), b"x").is_err());
        let beside: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(beside, vec![OsString::from("sub")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn readers_never_see_half_written_files() {
        let dir = scratch("race");
        let file = dir.join("state.json");
        let versions: Vec<Vec<u8>> = (0..4u8).map(|i| vec![b'a' + i; 64 * 1024]).collect();
        write_atomic(&file, &versions[0]).unwrap();
        std::thread::scope(|s| {
            for v in &versions {
                let file = &file;
                s.spawn(move || {
                    for _ in 0..20 {
                        let written = write_atomic(file, v);
                        // Windows: gleichzeitiges Ersetzen derselben Datei darf scheitern, nur nie halb.
                        if !cfg!(windows) {
                            written.unwrap();
                        }
                    }
                });
            }
            for _ in 0..200 {
                // Windows: Öffnen genau im Moment des Ersetzens kann scheitern – dann einfach weiter.
                if let Ok(got) = std::fs::read(&file) {
                    assert!(versions.contains(&got), "halbe Datei gelesen ({} Bytes)", got.len());
                }
            }
        });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
