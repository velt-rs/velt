//! `velt self-update` – holt die neueste `velt`-CLI auf demselben Weg, auf dem diese kam:
//!
//! - **Installer** (vorgebautes Binary aus den GitHub Releases): startet `install.sh` bzw.
//!   `install.ps1` erneut, Ziel ist der Ordner dieser `velt`.
//! - **`cargo install velt-cli`**: `cargo install velt-cli --locked`.
//! - **Checkout** (`install.sh --from-source`, `cargo install --path`): nennt nur den Befehl –
//!   ein Checkout kann eigene Änderungen haben.
//!
//! Repo und Download-Ort wie beim Installer: `VELT_REPO`, `VELT_INSTALL_BASE` (Spiegel/Probe).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// `owner/name` aus `repository` in Cargo.toml – die eine Stelle für den Repo-Namen.
pub fn default_repo() -> String {
    repo_slug(env!("CARGO_PKG_REPOSITORY"))
}

fn repo_slug(url: &str) -> String {
    let trimmed = url.trim_end_matches('/').trim_end_matches(".git");
    let mut parts = trimmed.rsplit('/');
    match (parts.next(), parts.next()) {
        (Some(name), Some(owner)) if !owner.contains(':') => format!("{owner}/{name}"),
        _ => trimmed.to_string(),
    }
}

/// Basis-URL der Release-Dateien (install.sh, Archive, SHA256SUMS, VERSION).
pub fn release_base(install_base: Option<&str>, repo: &str, version: Option<&str>) -> String {
    match (install_base.filter(|b| !b.is_empty()), version) {
        (Some(base), _) => base.trim_end_matches('/').to_string(),
        (None, Some(v)) => format!("https://github.com/{repo}/releases/download/v{}", v.trim_start_matches('v')),
        (None, None) => format!("https://github.com/{repo}/releases/latest/download"),
    }
}

/// Wie diese `velt` installiert wurde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    /// Aus einem Checkout gebaut (Wurzel des Repos).
    Checkout(PathBuf),
    /// `cargo install velt-cli` von crates.io.
    Cargo,
    /// `cargo install --git <url> velt-cli`.
    CargoGit(String),
    /// Vorgebautes Binary über install.sh / install.ps1.
    Installer,
}

/// Erkennt den Weg aus dem Bau-Checkout (install.sh --from-source) und `$CARGO_HOME/.crates2.json`.
pub fn detect(exe: &Path, cargo_home: &Path, crates2: Option<&str>, built_from: Option<&str>) -> Method {
    if let Some(dir) = built_from.filter(|d| !d.is_empty()) {
        return Method::Checkout(PathBuf::from(dir));
    }
    let in_cargo_bin = exe.parent().is_some_and(|d| same_dir(d, &cargo_home.join("bin")));
    if in_cargo_bin && let Some(json) = crates2 {
        let parsed: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
        let key = parsed["installs"].as_object().and_then(|m| m.keys().find(|k| k.starts_with("velt-cli ")).cloned());
        if let Some(key) = key {
            let source = key.split_once('(').map(|(_, s)| s.trim_end_matches(')')).unwrap_or("");
            if let Some(path) = source.strip_prefix("path+file://") {
                // …/crates/velt-cli → Wurzel des Checkouts
                let crate_dir = PathBuf::from(path);
                let root = crate_dir.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or(crate_dir);
                return Method::Checkout(root);
            }
            if let Some(git) = source.strip_prefix("git+") {
                return Method::CargoGit(git.split(['?', '#']).next().unwrap_or(git).to_string());
            }
            return Method::Cargo;
        }
    }
    Method::Installer
}

fn same_dir(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    canon(a) == canon(b)
}

fn cargo_home() -> PathBuf {
    // Wie cargo selbst: unter Windows `%USERPROFILE%\.cargo`, auch wenn Git-Bash/MSYS `HOME` setzt.
    env::var_os("CARGO_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| velt_core::paths::home_dir().unwrap_or_default().join(".cargo"))
}

/// `(major, minor, patch, vorab?)` – Vorabversionen zählen weniger als die fertige Version.
fn version_key(v: &str) -> Option<(u64, u64, u64, bool)> {
    let v = v.trim().trim_start_matches('v');
    let (core, pre) = match v.split_once('-') {
        Some((c, _)) => (c, true),
        None => (v, false),
    };
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((it.next()??, it.next()??, it.next()??, !pre))
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    matches!((version_key(candidate), version_key(current)), (Some(a), Some(b)) if a > b)
}

/// Neueste Version laut `<base>/VERSION` (Release-Datei), sonst laut crates.io-Index.
fn latest_version(base: &str, use_crates_io: bool) -> Option<String> {
    let fetch = |url: &str| -> Option<String> {
        let out = Command::new("curl")
            .args(["-fsSL", "--max-time", "20", "-A", "velt-self-update", url])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    if let Some(v) =
        fetch(&format!("{base}/VERSION")).map(|s| s.trim().to_string()).filter(|s| version_key(s).is_some())
    {
        return Some(v);
    }
    if !use_crates_io {
        return None;
    }
    // Sparse-Index: eine JSON-Zeile je Version, neueste zuletzt.
    let index = fetch("https://index.crates.io/ve/lt/velt-cli")?;
    index
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["yanked"] != true)
        .filter_map(|v| v["vers"].as_str().map(str::to_string))
        .filter(|v| !v.contains('-'))
        .max_by_key(|v| version_key(v))
}

/// Unter Windows lässt sich eine laufende .exe nicht überschreiben, aber umbenennen.
#[cfg(windows)]
fn move_running_exe_aside(exe: &Path) -> Option<PathBuf> {
    let old = exe.with_extension("exe.old");
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old).ok().map(|_| old)
}

#[cfg(not(windows))]
fn move_running_exe_aside(_exe: &Path) -> Option<PathBuf> {
    None
}

fn run(cmd: &mut Command, what: &str) -> Result<(), String> {
    let status = cmd.status().map_err(|e| format!("{what}: nicht startbar ({e})"))?;
    if status.success() { Ok(()) } else { Err(format!("{what} fehlgeschlagen ({status})")) }
}

struct Opts {
    check: bool,
    dry_run: bool,
    force: bool,
    version: Option<String>,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts { check: false, dry_run: false, force: false, version: None };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--check" => o.check = true,
            "--dry-run" => o.dry_run = true,
            "--force" | "-f" => o.force = true,
            "--version" => o.version = Some(it.next().ok_or("`--version` braucht einen Wert, z. B. 0.2.0")?.clone()),
            other => return Err(format!("Unbekannte Option '{other}' – Hilfe mit `velt self-update --help`")),
        }
    }
    Ok(o)
}

pub fn cmd_self_update(args: &[String]) -> Result<(), String> {
    let opts = parse(args)?;
    let current = env!("CARGO_PKG_VERSION");
    let exe = env::current_exe().map_err(|e| format!("Pfad dieser velt unbekannt: {e}"))?;
    let exe = fs::canonicalize(&exe).unwrap_or(exe);
    let home = cargo_home();
    let crates2 = fs::read_to_string(home.join(".crates2.json")).ok();
    let method = detect(&exe, &home, crates2.as_deref(), option_env!("VELT_BUILD_CHECKOUT"));
    let repo = env::var("VELT_REPO").ok().filter(|r| !r.is_empty()).unwrap_or_else(default_repo);
    let install_base = env::var("VELT_INSTALL_BASE").ok();
    let base = release_base(install_base.as_deref(), &repo, opts.version.as_deref());

    let latest =
        if opts.version.is_some() { opts.version.clone() } else { latest_version(&base, install_base.is_none()) };
    match &latest {
        Some(v) if !opts.force && opts.version.is_none() && !is_newer(v, current) => {
            println!("velt {current} ist aktuell (neueste: {v}).");
            return Ok(());
        }
        Some(v) => println!("velt {current} → {v}"),
        None if opts.check => {
            println!("velt {current} – neueste Version nicht abrufbar (offline oder noch kein Release unter {base})");
        }
        None => println!("velt {current} – neueste Version nicht abrufbar (offline?); versuche es trotzdem."),
    }
    if opts.check {
        return Ok(());
    }

    let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut cmd = match &method {
        Method::Checkout(root) => {
            let script = if cfg!(windows) { r".\install.ps1 -FromSource" } else { "./install.sh --from-source" };
            println!("Diese velt ist aus dem Checkout {} gebaut. Aktualisieren mit:", root.display());
            println!("  cd {} && git pull && {script}", root.display());
            return Ok(());
        }
        Method::Cargo | Method::CargoGit(_) => {
            let mut c = Command::new("cargo");
            c.args(["install", "velt-cli", "--locked", "--force"]);
            if let Method::CargoGit(url) = &method {
                c.args(["--git", url]);
            } else if let Some(v) = &opts.version {
                c.args(["--version", v.trim_start_matches('v')]);
            }
            c
        }
        Method::Installer if cfg!(windows) => {
            let mut c = Command::new("powershell");
            c.args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "$env:VELT_YES='1'; irm $env:VELT_INSTALLER_URL | iex",
            ]);
            c.env("VELT_INSTALLER_URL", format!("{base}/install.ps1"));
            c
        }
        Method::Installer => {
            let mut c = Command::new("sh");
            c.args(["-c", "curl -fsSL \"$VELT_INSTALLER_URL\" | sh -s -- -y"]);
            c.env("VELT_INSTALLER_URL", format!("{base}/install.sh"));
            c
        }
    };
    if method == Method::Installer {
        cmd.env("VELT_INSTALL_DIR", &dir).env("VELT_REPO", &repo).env("VELT_NO_DOCTOR", "1");
        if let Some(v) = latest.as_ref().filter(|_| opts.version.is_some()) {
            cmd.env("VELT_VERSION", v.trim_start_matches('v'));
        }
        if let Some(b) = install_base.as_ref().filter(|b| !b.is_empty()) {
            cmd.env("VELT_INSTALL_BASE", b);
        }
    }
    let shown = format!(
        "{} {} {}",
        cmd.get_envs()
            .filter_map(|(k, v)| Some(format!("{}={}", k.to_string_lossy(), v?.to_string_lossy())))
            .collect::<Vec<_>>()
            .join(" "),
        cmd.get_program().to_string_lossy(),
        cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
    );
    let shown = shown.trim_start();
    if opts.dry_run {
        println!("Würde ausführen: {shown}");
        return Ok(());
    }
    println!("→ {shown}");
    let aside = move_running_exe_aside(&exe);
    let result = run(&mut cmd, "Aktualisieren");
    if let (Err(_), Some(old)) = (&result, &aside)
        && !exe.exists()
    {
        let _ = fs::rename(old, &exe);
    }
    result?;
    println!("✓ Aktualisiert. Prüfen: velt --version");
    Ok(())
}

pub fn print_help() {
    println!(
        r#"velt self-update – velt auf die neueste Version bringen (auf demselben Weg wie installiert)

OPTIONEN:
  --check            nur prüfen, ob es eine neuere Version gibt
  --version <v>      genau diese Version installieren (z. B. 0.2.0)
  --force            auch installieren, wenn schon aktuell
  --dry-run          nur zeigen, was ausgeführt würde

Installiert über den Installer → install.sh/install.ps1 erneut (Ziel: Ordner dieser velt),
über `cargo install` → `cargo install velt-cli --locked`, aus einem Checkout → zeigt den Befehl.
Umgebung: VELT_REPO (Vorgabe {repo}), VELT_INSTALL_BASE (Spiegel statt GitHub Releases)."#,
        repo = default_repo()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_comes_from_cargo_toml() {
        assert_eq!(repo_slug("https://github.com/velt-rs/velt"), "velt-rs/velt");
        assert_eq!(repo_slug("https://github.com/acme/velt.git/"), "acme/velt");
        assert!(!default_repo().is_empty());
    }

    #[test]
    fn release_urls() {
        assert_eq!(release_base(None, "o/r", None), "https://github.com/o/r/releases/latest/download");
        assert_eq!(release_base(None, "o/r", Some("v0.2.0")), "https://github.com/o/r/releases/download/v0.2.0");
        assert_eq!(release_base(Some("http://127.0.0.1:8000/"), "o/r", Some("0.2.0")), "http://127.0.0.1:8000");
        assert_eq!(release_base(Some(""), "o/r", None), "https://github.com/o/r/releases/latest/download");
    }

    #[test]
    fn versions() {
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(is_newer("0.10.0", "0.9.0"));
        assert!(is_newer("0.2.0", "0.2.0-rc.1"), "fertige Version schlägt Vorabversion");
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(!is_newer("kaputt", "0.2.0"));
    }

    #[test]
    fn install_method_detection() {
        let home = env::temp_dir().join(format!("velt-selfupdate-{}", std::process::id()));
        fs::create_dir_all(home.join("bin")).unwrap();
        let exe = home.join("bin").join("velt");
        let crates2 = |src: &str| format!(r#"{{"installs":{{"velt-cli 0.2.0 ({src})":{{"bins":["velt"]}}}}}}"#);

        assert_eq!(detect(&exe, &home, None, Some("/src/velt")), Method::Checkout("/src/velt".into()));
        assert_eq!(detect(&exe, &home, None, None), Method::Installer, "keine .crates2.json → Installer");
        let reg = crates2("registry+https://github.com/rust-lang/crates.io-index");
        assert_eq!(detect(&exe, &home, Some(&reg), None), Method::Cargo);
        let path = crates2("path+file:///src/velt/crates/velt-cli");
        assert_eq!(detect(&exe, &home, Some(&path), None), Method::Checkout("/src/velt".into()));
        let git = crates2("git+https://github.com/o/velt?branch=main#abc");
        assert_eq!(detect(&exe, &home, Some(&git), None), Method::CargoGit("https://github.com/o/velt".into()));
        // Eine andere velt (nicht in $CARGO_HOME/bin) kam nicht über cargo install.
        assert_eq!(detect(Path::new("/opt/velt/velt"), &home, Some(&reg), None), Method::Installer);
        let _ = fs::remove_dir_all(&home);
    }
}
