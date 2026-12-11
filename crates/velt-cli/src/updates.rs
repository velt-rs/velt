//! `velt updates init`: Updates in einem Schritt einrichten – Signierschlüssel (falls es keinen
//! gibt), `[package.metadata.velt]` mit Kennung, Feed und Public Key in die Cargo.toml, die
//! Features `updater` und `notifications` an der velt-Abhängigkeit und für GitHub Releases ein
//! Workflow (`.github/workflows/release.yml`), der bei jedem Tag `v*` macOS, Windows und Linux
//! baut, signiert und veröffentlicht (`velt publish`). Danach fehlen nur das Secret und ein Tag.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use velt_update::SigningKey;

use crate::appmeta::{self, Feed, toml_str};
use crate::bundle;
use crate::{flag_val, has_flag};

pub fn print_help() {
    println!(
        r#"velt updates – Updates für die App einrichten (wie electron-builder publish + electron-updater)

AUFRUF:
  velt updates init [--github owner/repo | --url <https://…/manifest.json>] [optionen]

Ein Befehl im Projektordner:
  - Signierschlüssel keys/velt-signing.key anlegen, falls es ihn nicht gibt (keys/ bleibt aus Git)
  - in die Cargo.toml: [package.metadata.velt] id/name und [package.metadata.velt.updates] mit
    Feed (github = "owner/repo" oder url = "…"), public-key und auto = true
  - velt-Features `updater` und `notifications` einschalten
  - mit GitHub: .github/workflows/release.yml – bei jedem Tag v* bauen macOS, Windows und Linux,
    `velt publish` signiert mit dem Secret VELT_SIGNING_KEY und veröffentlicht im Release
Die App braucht danach keinen Code: sie prüft im Hintergrund, lädt das Update, installiert es
beim Beenden und sagt mit einer Systemmitteilung Bescheid (außer sie liest update_status() selbst).

OPTIONEN:
  --github <owner/repo>    GitHub Releases als Feed (Vorgabe: aus `git remote get-url origin`)
  --url <url>              eigener Host: URL der manifest.json (dann ohne Workflow)
  --id <com.firma.app>     App-Kennung (Vorgabe: vorhandene, sonst io.github.<owner>.<repo>)
  --name <Titel>           Anzeigename (Vorgabe: aus dem Programmnamen)
  --bin <paket>            Paket im Workspace (Vorgabe: das im aktuellen Ordner)
  --key <datei>            Schlüsseldatei (Vorgabe: keys/velt-signing.key im Workspace)
  --no-auto                keine Automatik (auto = false): die App prüft nur und zeigt eigene UI
  --ui                     zusätzlich `velt add updater-ui` (fertiger Update-Dialog)
  --platforms <liste>      Systeme im Workflow (Vorgabe: macos,windows,linux)
  --no-workflow            keinen Workflow schreiben
  --set-secret             Secret VELT_SIGNING_KEY gleich mit `gh secret set` hinterlegen
  --force                  vorhandenen Workflow überschreiben

Erneut aufrufen ist harmlos: vorhandene Werte und der Schlüssel bleiben (ein anderer Schlüssel
als der in der Cargo.toml wird abgelehnt – ausgelieferte Apps vertrauen nur dem alten).

BEISPIEL:
  velt updates init --github acme/notes
  gh secret set VELT_SIGNING_KEY < keys/velt-signing.key
  git tag v0.1.0 && git push origin v0.1.0"#
    );
}

pub fn cmd_updates(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("init") => cmd_init(&args[1..]),
        None => Err("`velt updates init` – Hilfe mit `velt updates --help`".into()),
        Some(other) => Err(format!("Unbekannt: velt updates {other} (nur `init`) – Hilfe mit `velt updates --help`")),
    }
}

const WITH_VALUE: &[&str] = &["--github", "--url", "--id", "--name", "--bin", "--key", "--platforms"];
const SWITCHES: &[&str] = &["--no-auto", "--ui", "--no-workflow", "--set-secret", "--force"];

/// Systeme des Workflows, in Reihenfolge: das erste legt Release und Manifest an.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Macos,
    Windows,
    Linux,
}

fn parse_platforms(s: &str) -> Result<Vec<Platform>, String> {
    let mut out = Vec::new();
    for p in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let p = match p.to_ascii_lowercase().as_str() {
            "macos" | "mac" => Platform::Macos,
            "windows" | "win" => Platform::Windows,
            "linux" => Platform::Linux,
            other => return Err(format!("--platforms: unbekanntes System „{other}“ (macos, windows, linux)")),
        };
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out.sort_by_key(|p| *p as u8);
    if out.is_empty() { Err("--platforms: mindestens ein System".into()) } else { Ok(out) }
}

fn cmd_init(args: &[String]) -> Result<(), String> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if WITH_VALUE.contains(&a) {
            if args.get(i + 1).is_none_or(|v| v.starts_with("--")) {
                return Err(format!("`{a}` braucht einen Wert – Hilfe mit `velt updates --help`"));
            }
            i += 2;
        } else if SWITCHES.contains(&a) {
            i += 1;
        } else {
            return Err(format!("Unbekannte Option '{a}' – Hilfe mit `velt updates --help`"));
        }
    }
    let platforms = parse_platforms(&flag_val(args, "--platforms").unwrap_or_else(|| "macos,windows,linux".into()))?;
    let project = bundle::load_project(flag_val(args, "--bin").as_deref())?;
    let current = appmeta::parse(&project.velt_meta)?;
    let manifest_path = project.dir.join("Cargo.toml");

    // Feed: Flag, sonst vorhanden, sonst aus dem Git-Remote.
    let feed = match (flag_val(args, "--github"), flag_val(args, "--url")) {
        (Some(_), Some(_)) => return Err("--github oder --url, nicht beides".into()),
        (Some(g), None) => {
            let (owner, repo) = appmeta::github_slug(&g).ok_or(format!("--github {g}: erwartet owner/repo"))?;
            Feed::GitHub { owner, repo }
        }
        (None, Some(u)) => {
            appmeta::check_feed_url(&u).map_err(|e| format!("--url: {e}"))?;
            Feed::Url(u)
        }
        (None, None) => match current.updates.as_ref().map(|u| u.feed.clone()).or_else(|| git_remote(&project.dir)) {
            Some(f) => f,
            None => {
                return Err("Woher kommen die Updates? `--github owner/repo` (GitHub Releases) oder \
                            `--url https://…/manifest.json` (eigener Host) – kein GitHub-Remote `origin` gefunden"
                    .into());
            }
        },
    };
    if let Some(old) = &current.updates {
        let github = |f: &Feed| matches!(f, Feed::GitHub { .. });
        if github(&old.feed) != github(&feed) {
            let key = if github(&old.feed) { "github" } else { "url" };
            return Err(format!(
                "Die Cargo.toml hat schon {key} = … unter [package.metadata.velt.updates] – die Zeile \
                 erst entfernen, dann erneut `velt updates init`"
            ));
        }
    }
    let id = match flag_val(args, "--id").or(current.id.clone()) {
        Some(id) => id,
        None => default_id(&feed, &project.bin),
    };
    bundle::check_app_id(&id)?;

    // Schlüssel: vorhandenen nehmen, sonst anlegen. Nie still einen anderen als den eingetragenen.
    let key_path = flag_val(args, "--key")
        .map(PathBuf::from)
        .unwrap_or_else(|| project.workspace_root.join("keys/velt-signing.key"));
    let registered = current.updates.as_ref().and_then(|u| u.public_key.clone());
    if let Some(old) = &registered
        && !key_path.exists()
    {
        return Err(format!(
            "{} fehlt, die Cargo.toml nennt aber schon public-key = \"{old}\". Ausgelieferte Apps vertrauen nur \
             diesem Schlüssel – die passende Datei mit --key angeben (oder nach keys/velt-signing.key legen)",
            key_path.display()
        ));
    }
    let (key, created) = load_or_create_key(&key_path, &id)?;
    let public_key = key.public_key().to_base64();
    if let Some(old) = registered
        && old != public_key
    {
        return Err(format!(
            "{} passt nicht zum public-key in der Cargo.toml ({old}). Ausgelieferte Apps vertrauen nur dem \
             eingetragenen Schlüssel – den richtigen mit --key angeben",
            key_path.display()
        ));
    }
    let gitignore = ensure_gitignored(&project.workspace_root, &key_path)?;

    // Cargo.toml schreiben.
    let auto = !has_flag(args, "--no-auto");
    let mut src = fs::read_to_string(&manifest_path).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let mut top = vec![("id", toml_str(&id))];
    if let Some(n) = flag_val(args, "--name") {
        top.push(("name", toml_str(&n)));
    }
    src = appmeta::set_keys(&src, "package.metadata.velt", &top)?;
    let feed_kv = match &feed {
        Feed::GitHub { owner, repo } => ("github", toml_str(&format!("{owner}/{repo}"))),
        Feed::Url(u) => ("url", toml_str(u)),
    };
    src = appmeta::set_keys(
        &src,
        "package.metadata.velt.updates",
        &[feed_kv, ("public-key", toml_str(&public_key)), ("auto", auto.to_string())],
    )?;
    fs::write(&manifest_path, &src).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let features = match crate::registry::ensure_velt_features(&project.dir, &["updater", "notifications"]) {
        Ok(()) => "updater, notifications".to_string(),
        Err(e) => format!("⚠ {e}"),
    };

    if has_flag(args, "--ui") {
        let here = std::env::current_dir().ok().and_then(|d| fs::canonicalize(d).ok());
        if here.as_deref() == fs::canonicalize(&project.dir).ok().as_deref() {
            crate::registry::cmd_add(&["updater-ui".to_string()])?;
        } else {
            eprintln!("Hinweis: --ui nur im Paketordner – dort `velt add updater-ui` ausführen");
        }
    }

    // Workflow (nur GitHub).
    let git_root = git_toplevel(&project.workspace_root).unwrap_or_else(|| project.workspace_root.clone());
    let mut workflow_path = None;
    if let (Feed::GitHub { .. }, false) = (&feed, has_flag(args, "--no-workflow")) {
        let bin_arg = (fs::canonicalize(&project.dir).ok() != fs::canonicalize(&project.workspace_root).ok())
            .then(|| project.package.clone());
        let workdir = project
            .workspace_root
            .strip_prefix(&git_root)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .filter(|p| !p.is_empty());
        let text = workflow(&WorkflowOpts {
            app: flag_val(args, "--name").or(current.name.clone()).unwrap_or_else(|| bundle::title_case(&project.bin)),
            feed_url: feed.manifest_url(),
            bin: bin_arg,
            workdir,
            platforms: platforms.clone(),
            velt_version: env!("CARGO_PKG_VERSION").to_string(),
        });
        match write_workflow(&git_root, &text, has_flag(args, "--force")) {
            Ok(p) => workflow_path = Some(p),
            Err(e) => eprintln!("Hinweis: {e}"),
        }
    }

    // Secret gleich setzen?
    let mut secret_set = false;
    if let (Feed::GitHub { owner, repo }, true) = (&feed, has_flag(args, "--set-secret")) {
        let file = fs::File::open(&key_path).map_err(|e| format!("{}: {e}", key_path.display()))?;
        // Ohne Debug-/Trace-Variablen: `gh` soll beim Übertragen des Geheimnisses nichts mitloggen.
        let ok = Command::new("gh")
            .args(["secret", "set", "VELT_SIGNING_KEY", "--repo", &format!("{owner}/{repo}")])
            .env_remove("GH_DEBUG")
            .env_remove("DEBUG")
            .env_remove("GIT_TRACE")
            .env_remove("GIT_CURL_VERBOSE")
            .stdin(Stdio::from(file))
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            eprintln!("⚠ `gh secret set` hat nicht geklappt (GitHub CLI installiert und angemeldet?) – siehe unten");
        }
        secret_set = ok;
    }

    // Zusammenfassung und nächste Schritte.
    let rel = |p: &Path| p.strip_prefix(&git_root).unwrap_or(p).display().to_string();
    println!("✓ Updates eingerichtet für {id}");
    println!("  Feed:        {}", feed.manifest_url());
    println!(
        "  Cargo.toml:  [package.metadata.velt] + [package.metadata.velt.updates]{}",
        if auto { " (auto = true)" } else { " (auto = false)" }
    );
    println!("  velt:        Features {features}");
    println!(
        "  Schlüssel:   {}{}",
        rel(&key_path),
        if created { " – NEU: sichern (Passwortmanager), nie einchecken" } else { " (vorhanden)" }
    );
    if gitignore {
        println!("  .gitignore:  /keys ergänzt");
    }
    if let Some(p) = &workflow_path {
        println!("  Workflow:    {}", rel(p));
    }
    println!();
    println!("Nächste Schritte:");
    let mut n = 1;
    if let Feed::GitHub { owner, repo } = &feed {
        if !secret_set {
            println!("  {n}. Geheimen Schlüssel als Actions-Secret hinterlegen:");
            println!("       gh secret set VELT_SIGNING_KEY --repo {owner}/{repo} < {}", rel(&key_path));
            println!("     (oder github.com/{owner}/{repo}/settings/secrets/actions → New repository secret,");
            println!("      Name VELT_SIGNING_KEY, Inhalt der Schlüsseldatei)");
            n += 1;
        }
        let wf = workflow_path.as_deref().map(|p| format!(" {}", rel(p))).unwrap_or_default();
        println!("  {n}. Einchecken: git add Cargo.toml{wf} && git commit -m \"Updates über GitHub Releases\"");
        n += 1;
        println!("  {n}. Veröffentlichen – der Tag nennt die version aus der Cargo.toml (jetzt {}):", project.version);
        println!("       git tag v{v} && git push origin HEAD v{v}", v = project.version);
        println!("     Der Workflow baut und veröffentlicht; ab der nächsten Version aktualisieren sich");
        println!("     installierte Apps selbst. Lokal ansehen ohne Hochladen: velt publish --dry-run");
    } else {
        println!("  {n}. Bei jeder Version: velt publish – baut dist/publish-<version>/; hochladen nach");
        println!("     {} (oder upload = \"…{{dir}}…\" unter [package.metadata.velt.updates])", feed.manifest_url());
    }
    Ok(())
}

/// `io.github.<owner>.<repo>` (GitHub) bzw. `com.example.<bin>` – nur Zeichen, die eine
/// Bundle-ID verträgt.
fn default_id(feed: &Feed, bin: &str) -> String {
    let clean = |s: &str| -> String {
        let t: String = s
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' })
            .collect();
        let t = t.trim_matches('-').to_string();
        if t.is_empty() { "app".into() } else { t }
    };
    match feed {
        Feed::GitHub { owner, repo } => format!("io.github.{}.{}", clean(owner), clean(repo)),
        Feed::Url(_) => format!("com.example.{}", clean(bin)),
    }
}

fn load_or_create_key(path: &Path, app_id: &str) -> Result<(SigningKey, bool), String> {
    if path.exists() {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        return SigningKey::from_key_file(&text).map(|k| (k, false)).map_err(|e| format!("{}: {e}", path.display()));
    }
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let key = SigningKey::generate().map_err(|e| e.to_string())?;
    write_secret_file(path, &key.to_key_file(app_id)).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((key, true))
}

/// Schreibt eine geheime Datei (Signierschlüssel) neu an: unter Unix gleich mit Modus 0600 angelegt –
/// kein Moment, in dem andere Benutzer sie lesen könnten. Existiert die Datei schon, schlägt das
/// fehl (`AlreadyExists`); wer ersetzen will, löscht sie vorher.
pub(crate) fn write_secret_file(path: &Path, contents: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(path)?;
    f.write_all(contents.as_bytes())?;
    f.sync_all()
}

/// Liegt der Schlüssel unter `keys/` im Workspace und ignoriert die .gitignore das nicht, kommt
/// `/keys` dazu. `true` = ergänzt.
fn ensure_gitignored(root: &Path, key: &Path) -> Result<bool, String> {
    let Ok(rel) = key.strip_prefix(root) else { return Ok(false) };
    if !rel.starts_with("keys") {
        return Ok(false);
    }
    let path = root.join(".gitignore");
    let src = fs::read_to_string(&path).unwrap_or_default();
    let covered = src.lines().map(str::trim).any(|l| matches!(l, "/keys" | "keys" | "keys/" | "/keys/" | "*.key"));
    if covered {
        return Ok(false);
    }
    let mut out = src;
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("# Signierschlüssel für Updates (velt updates init) – geheim, nie einchecken\n/keys\n");
    fs::write(&path, out).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(true)
}

fn git_output(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).stderr(Stdio::null()).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}

fn git_remote(dir: &Path) -> Option<Feed> {
    let url = git_output(dir, &["remote", "get-url", "origin"])?;
    let (owner, repo) = appmeta::github_slug(&url)?;
    Some(Feed::GitHub { owner, repo })
}

fn git_toplevel(dir: &Path) -> Option<PathBuf> {
    git_output(dir, &["rev-parse", "--show-toplevel"]).map(PathBuf::from).and_then(|p| fs::canonicalize(p).ok())
}

/// Kennzeile: Workflows mit ihr hat `velt updates init` geschrieben (darf sie ersetzen).
const MARK: &str = "# Generated by `velt updates init`";

/// `.github/workflows/release.yml` – gibt es dort schon einen fremden, dann `velt-release.yml`.
fn write_workflow(git_root: &Path, text: &str, force: bool) -> Result<PathBuf, String> {
    let dir = git_root.join(".github/workflows");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for name in ["release.yml", "velt-release.yml"] {
        let p = dir.join(name);
        match fs::read_to_string(&p) {
            Err(_) => {}
            Ok(old) if old == text => return Ok(p),
            Ok(old) if old.contains(MARK) && !force => {
                return Err(format!(
                    "{} ist von einem früheren `velt updates init` und weicht vom neuen ab – bleibt, wie es ist \
                     (mit --force neu schreiben)",
                    p.display()
                ));
            }
            Ok(old) if !old.contains(MARK) => continue, // fremder Workflow: nie anfassen
            Ok(_) => {}
        }
        fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        return Ok(p);
    }
    Err(format!(
        "{} hat schon eigene release.yml und velt-release.yml – Workflow mit --no-workflow weglassen",
        dir.display()
    ))
}

pub struct WorkflowOpts {
    pub app: String,
    pub feed_url: String,
    /// `--bin <paket>`, wenn das Paket nicht die Workspace-Wurzel ist.
    pub bin: Option<String>,
    /// Workspace relativ zum Git-Repo, wenn nicht die Wurzel.
    pub workdir: Option<String>,
    pub platforms: Vec<Platform>,
    /// Die velt-CLI, die im Workflow veröffentlicht (dieselbe wie jetzt).
    pub velt_version: String,
}

/// Der Release-Workflow. Das erste System legt das Release (als Entwurf) und das Manifest an,
/// die anderen warten darauf und ergänzen; zum Schluss wird das Release veröffentlicht – erst
/// dann sehen die Apps die neue Version.
pub fn workflow(o: &WorkflowOpts) -> String {
    let bin = o.bin.as_ref().map(|b| format!(" --bin {b}")).unwrap_or_default();
    let first = o.platforms[0];
    let job = |p: Platform| match p {
        Platform::Macos => "macos",
        Platform::Windows => "windows",
        Platform::Linux => "linux",
    };
    let mut y = String::new();
    y.push_str(&format!(
        r#"# Releases for {app}: push a tag v<version> (the version in Cargo.toml) and this workflow builds
# the app, signs the update with the secret VELT_SIGNING_KEY (the contents of keys/velt-signing.key)
# and publishes everything to the GitHub release of that tag. Installed apps read
# {feed}
# The release stays a draft until every system is done, so apps never see half a release.
{MARK} (velt {ver}) – edit freely; `velt updates init --force` rewrites it.
name: Release

on:
  push:
    tags: ["v*"]

permissions:
  contents: write

concurrency:
  group: release-${{{{ github.ref }}}}
  cancel-in-progress: false

env:
  CARGO_TERM_COLOR: always
  # The velt CLI that bundles and publishes.
  VELT_VERSION: "{ver}"
"#,
        app = o.app,
        feed = o.feed_url,
        ver = o.velt_version,
    ));
    if let Some(dir) = &o.workdir {
        y.push_str(&format!("\ndefaults:\n  run:\n    working-directory: {dir}\n"));
    }
    y.push_str("\njobs:\n");
    let publish_env = r#"        env:
          VELT_SIGNING_KEY: ${{ secrets.VELT_SIGNING_KEY }}
          GITHUB_TOKEN: ${{ github.token }}
"#;
    let common = "      - uses: actions/checkout@v4\n      - uses: dtolnay/rust-toolchain@stable\n      - uses: Swatinem/rust-cache@v2\n";
    let install_sh = "      - name: velt CLI\n        run: curl -fsSL \"https://github.com/velt-rs/velt/releases/download/v$VELT_VERSION/install.sh\" | VELT_NO_MODIFY_PATH=1 VELT_NO_DOCTOR=1 sh -s -- -y --version \"$VELT_VERSION\"\n";
    for &p in &o.platforms {
        let needs = if p == first { String::new() } else { format!("    needs: {}\n", job(first)) };
        match p {
            Platform::Macos => {
                y.push_str(&format!(
                    "  macos:\n    name: macOS\n{needs}    runs-on: macos-latest\n    steps:\n{common}{install_sh}"
                ));
                y.push_str(
                    "      # Without a Developer ID the app is only ad-hoc signed and Gatekeeper warns on other Macs.\n      \
                     # To sign, import your certificate into a keychain in a step before this one and add\n      \
                     # VELT_SIGN_IDENTITY (and VELT_NOTARY_PROFILE) to its env – see `velt docs packaging`.\n",
                );
                y.push_str(&format!(
                    "      - name: Publish\n{publish_env}        run: velt publish --draft --dmg{bin}\n"
                ));
            }
            Platform::Windows => {
                y.push_str(&format!(
                    "  windows:\n    name: Windows\n{needs}    runs-on: windows-latest\n    steps:\n{common}"
                ));
                y.push_str(
                    "      - name: Inno Setup (the installer the app updates with)\n        \
                     run: choco upgrade innosetup -y --no-progress\n      \
                     - name: velt CLI\n        shell: pwsh\n        run: |\n          \
                     $env:VELT_YES = '1'; $env:VELT_NO_MODIFY_PATH = '1'; $env:VELT_NO_DOCTOR = '1'\n          \
                     irm \"https://github.com/velt-rs/velt/releases/download/v$env:VELT_VERSION/install.ps1\" | iex\n",
                );
                y.push_str(&format!("      - name: Publish\n{publish_env}        run: velt publish --draft{bin}\n"));
            }
            Platform::Linux => {
                y.push_str(&format!(
                    "  linux:\n    name: Linux\n{needs}    # The binary needs the glibc it was built with: use the oldest Ubuntu you support.\n    runs-on: ubuntu-22.04\n    steps:\n{common}"
                ));
                y.push_str(
                    "      - name: System packages\n        run: |\n          sudo apt-get update\n          \
                     sudo apt-get install -y libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev \\\n            \
                     libxi-dev libdbus-1-dev pkg-config\n",
                );
                y.push_str(install_sh);
                y.push_str(&format!("      - name: Publish\n{publish_env}        run: velt publish --draft{bin}\n"));
            }
        }
        y.push('\n');
    }
    let all: Vec<&str> = o.platforms.iter().map(|p| job(*p)).collect();
    y.push_str(&format!(
        r#"  release:
    name: Publish the release
    needs: [{}]
    runs-on: ubuntu-latest
    steps:
      - name: Make the release visible to the apps
        env:
          GH_TOKEN: ${{{{ github.token }}}}
        run: gh release edit "$GITHUB_REF_NAME" --draft=false --repo "$GITHUB_REPOSITORY"
"#,
        all.join(", ")
    ));
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> WorkflowOpts {
        WorkflowOpts {
            app: "Notes".into(),
            feed_url: "https://github.com/acme/notes/releases/latest/download/manifest.json".into(),
            bin: None,
            workdir: None,
            platforms: vec![Platform::Macos, Platform::Windows, Platform::Linux],
            velt_version: "9.9.9".into(),
        }
    }

    /// Der Schlüssel entsteht gleich mit 0600 und überschreibt nie still eine vorhandene Datei.
    #[test]
    fn secret_file_is_private_and_never_overwritten() {
        let d = std::env::temp_dir().join(format!("velt-secret-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let f = d.join("k.key");
        let _ = fs::remove_file(&f);
        write_secret_file(&f, "geheim").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "geheim");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o600);
        }
        let err = write_secret_file(&f, "anders").unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&f).unwrap(), "geheim");
        fs::remove_dir_all(&d).unwrap();
    }

    /// Schnappschuss des erzeugten Workflows (`VELT_UPDATE_SNAPSHOTS=1` schreibt ihn neu).
    #[test]
    fn workflow_snapshot() {
        let text = workflow(&opts());
        let snap = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/snapshots/release-workflow.yml");
        if std::env::var_os("VELT_UPDATE_SNAPSHOTS").is_some() {
            fs::create_dir_all(snap.parent().unwrap()).unwrap();
            fs::write(&snap, &text).unwrap();
        }
        let want = fs::read_to_string(&snap).unwrap().replace("\r\n", "\n");
        assert_eq!(text, want, "Workflow geändert – mit VELT_UPDATE_SNAPSHOTS=1 neu schreiben und prüfen");
    }

    #[test]
    fn workflow_jobs_and_order() {
        let y = workflow(&opts());
        assert!(y.contains("tags: [\"v*\"]") && y.contains("contents: write"));
        assert!(y.contains("  macos:\n    name: macOS\n    runs-on: macos-latest"), "macOS legt an, ohne needs");
        assert!(y.contains("  windows:\n    name: Windows\n    needs: macos\n"));
        assert!(y.contains("  linux:\n    name: Linux\n    needs: macos\n"));
        assert!(y.contains("needs: [macos, windows, linux]"));
        assert_eq!(y.matches("velt publish --draft").count(), 3);
        assert!(y.contains("velt publish --draft --dmg\n"));
        assert!(y.contains("${{ secrets.VELT_SIGNING_KEY }}") && y.contains("GITHUB_TOKEN: ${{ github.token }}"));
        assert!(y.contains("gh release edit \"$GITHUB_REF_NAME\" --draft=false"));
        assert!(y.contains("choco upgrade innosetup"));
        assert!(!y.contains('\t'), "YAML ohne Tabs");
        for line in y.lines() {
            assert!(line.len() <= 200 && !line.ends_with(' '), "{line:?}");
        }

        // Nur Windows und Linux, Paket in einem Unterordner eines größeren Repos.
        let y = workflow(&WorkflowOpts {
            bin: Some("notes-app".into()),
            workdir: Some("apps/notes".into()),
            platforms: vec![Platform::Windows, Platform::Linux],
            ..opts()
        });
        assert!(!y.contains("macos"));
        assert!(y.contains("  windows:\n    name: Windows\n    runs-on: windows-latest"));
        assert!(y.contains("  linux:\n    name: Linux\n    needs: windows\n"));
        assert!(y.contains("velt publish --draft --bin notes-app\n"));
        assert!(y.contains("defaults:\n  run:\n    working-directory: apps/notes\n"));
        assert!(y.contains("needs: [windows, linux]"));
    }

    #[test]
    fn platforms_and_ids() {
        assert_eq!(parse_platforms("linux, mac").unwrap(), vec![Platform::Macos, Platform::Linux]);
        assert!(parse_platforms("beos").is_err() && parse_platforms("").is_err());
        let gh = Feed::GitHub { owner: "Acme_Inc".into(), repo: "My.Notes".into() };
        assert_eq!(default_id(&gh, "x"), "io.github.acme-inc.my-notes");
        assert_eq!(default_id(&Feed::Url("https://x/m.json".into()), "notes_app"), "com.example.notes-app");
        bundle::check_app_id(&default_id(&gh, "x")).unwrap();
    }

    #[test]
    fn key_and_gitignore() {
        let d = std::env::temp_dir().join(format!("velt-updates-init-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let key = d.join("keys/velt-signing.key");
        let (k1, created) = load_or_create_key(&key, "a.b").unwrap();
        assert!(created);
        let (k2, created) = load_or_create_key(&key, "a.b").unwrap();
        assert!(!created && k1.public_key() == k2.public_key(), "vorhandener Schlüssel bleibt");
        fs::write(d.join(".gitignore"), "/target").unwrap();
        assert!(ensure_gitignored(&d, &key).unwrap());
        assert!(fs::read_to_string(d.join(".gitignore")).unwrap().ends_with(
            "/target\n# Signierschlüssel für Updates (velt updates init) – geheim, nie einchecken\n/keys\n"
        ));
        assert!(!ensure_gitignored(&d, &key).unwrap(), "nur einmal");
        assert!(!ensure_gitignored(&d, Path::new("/elsewhere/x.key")).unwrap());

        // Workflow: fremden release.yml nicht anfassen, eigenen ersetzen nur mit --force.
        let wf = d.join(".github/workflows");
        fs::create_dir_all(&wf).unwrap();
        fs::write(wf.join("release.yml"), "name: Mein Release\n").unwrap();
        let text = workflow(&opts());
        assert_eq!(write_workflow(&d, &text, false).unwrap(), wf.join("velt-release.yml"));
        assert_eq!(fs::read_to_string(wf.join("release.yml")).unwrap(), "name: Mein Release\n");
        assert_eq!(write_workflow(&d, &text, false).unwrap(), wf.join("velt-release.yml"), "gleich: nichts zu tun");
        let changed = text.replace("9.9.9", "9.9.10");
        assert!(write_workflow(&d, &changed, false).unwrap_err().contains("--force"));
        fs::remove_dir_all(&d).unwrap();
    }
}
