//! `velt bundle` / `velt install` – Release bauen und für das System verpacken, auf dem `velt`
//! gerade läuft (kein Cross-Bundling):
//!
//! - macOS ([`macos`]): `.app` (+ `.dmg`), ad-hoc oder Developer-ID-Signatur, Notarisierung
//! - Windows ([`windows`]): portables `.zip`, mit Inno Setup (`iscc`) zusätzlich `-setup.exe`;
//!   Icon und Versionsinfo kommen beim Bauen über `velt-build` (build.rs) in die `.exe`
//! - Linux ([`linux`]): `.tar.gz` mit install.sh/uninstall.sh, `.deb` (reines Rust) und mit
//!   `appimagetool` ein AppImage
//!
//! Gemeinsam: Optionen ([`Options`]), Paketdaten aus `cargo metadata` ([`Project`]), der
//! Release-Build mit JSON-Meldungen (findet das Programm auch in Workspaces und mit `build-dir`),
//! das Icon ([`icon`]) und die Update-Konfiguration, die `velt bundle` beim Bauen einbettet
//! (`VELT_BUNDLE_*`, gelesen von `velt_update::Config::embedded`). Archive: [`archive`].
//!
//! Vorgaben aus `[package.metadata.velt]` der Cargo.toml ([`crate::appmeta`]): `id`, `name` und
//! der Update-Feed samt Public Key – Flags haben Vorrang.

pub mod archive;
pub mod icon;
mod linux;
mod macos;
mod windows;

use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use velt_update::format_bytes;

pub use macos::{ENT_ENV, NOTARY_ENV, SIGN_ENV};
pub use windows::iscc_candidates;

/// Umgebungsvariablen, über die `velt bundle` die Update-Konfiguration in die App einbettet
/// (velt-update liest sie beim Kompilieren, siehe `velt_update::Config::embedded`).
pub const UPDATE_ENV: [&str; 5] = [
    "VELT_BUNDLE_APP_ID",
    "VELT_BUNDLE_VERSION",
    "VELT_BUNDLE_UPDATE_URL",
    "VELT_BUNDLE_UPDATE_KEY",
    "VELT_BUNDLE_UPDATE_AUTO",
];

/// Für `velt-build` (Windows-Ressourcen): Anzeigename und Icon (`.ico`); Version siehe oben.
pub const RESOURCE_ENV: [&str; 2] = ["VELT_BUNDLE_NAME", "VELT_BUNDLE_ICON"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostOs {
    Macos,
    Windows,
    Linux,
}

impl HostOs {
    pub fn current() -> Option<HostOs> {
        if cfg!(target_os = "macos") {
            Some(HostOs::Macos)
        } else if cfg!(windows) {
            Some(HostOs::Windows)
        } else if cfg!(target_os = "linux") {
            Some(HostOs::Linux)
        } else {
            None
        }
    }
}

// ====================================================================== Optionen

/// Kommandozeile von `velt bundle` / `velt install`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub bin: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub id: Option<String>,
    pub icon: Option<PathBuf>,
    pub update: Option<UpdateConfig>,
    pub url_scheme: Option<String>,
    pub dmg: bool,
    /// Rohwerte für die macOS-Signatur (`SignPlan::resolve` liest sie selbst).
    pub args: Vec<String>,
}

/// Feed und Schlüssel für den eingebauten Updater.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateConfig {
    pub url: String,
    pub key: String,
}

const WITH_VALUE: &[&str] = &[
    "--bin",
    "--name",
    "--version",
    "--id",
    "--icon",
    "--update-url",
    "--update-key",
    "--url-scheme",
    "--sign",
    "--notarize",
    "--entitlements",
];
const SWITCHES: &[&str] = &["--dmg"];
const MACOS_ONLY: &[&str] = &["--dmg", "--sign", "--notarize", "--entitlements"];

impl Options {
    /// Liest und prüft die Optionen. `host` entscheidet nur, welche macOS-Optionen erlaubt sind.
    pub fn parse(args: &[String], host: HostOs) -> Result<Options, String> {
        let mut o = Options { args: args.to_vec(), ..Options::default() };
        let mut i = 0;
        while i < args.len() {
            let a = args[i].as_str();
            if SWITCHES.contains(&a) {
                o.dmg |= a == "--dmg";
                i += 1;
            } else if WITH_VALUE.contains(&a) {
                let v = args
                    .get(i + 1)
                    .filter(|v| !v.starts_with("--") && !v.trim().is_empty())
                    .ok_or_else(|| format!("`{a}` braucht einen Wert – Hilfe mit `velt bundle --help`"))?
                    .clone();
                match a {
                    "--bin" => o.bin = Some(v),
                    "--name" => o.name = Some(v),
                    "--version" => o.version = Some(v),
                    "--id" => o.id = Some(v),
                    "--icon" => o.icon = Some(PathBuf::from(v)),
                    "--update-url" => {
                        o.update.get_or_insert(UpdateConfig { url: String::new(), key: String::new() }).url = v
                    }
                    "--update-key" => {
                        o.update.get_or_insert(UpdateConfig { url: String::new(), key: String::new() }).key = v
                    }
                    "--url-scheme" => o.url_scheme = Some(check_url_scheme(&v)?),
                    _ => {} // Signatur-Optionen: SignPlan
                }
                i += 2;
            } else {
                // Tippfehler wie `--sing` sollen nicht still zu einer unsignierten App führen.
                return Err(format!("Unbekannte Option '{a}' – Hilfe mit `velt bundle --help`"));
            }
        }
        if host != HostOs::Macos
            && let Some(flag) = MACOS_ONLY.iter().find(|f| args.iter().any(|a| a == **f))
        {
            let here = if host == HostOs::Windows {
                ".zip und Installer – signiert wird danach mit `signtool sign …`"
            } else {
                ".tar.gz, .deb und AppImage"
            };
            return Err(format!(
                "`{flag}` gibt es nur unter macOS (`.dmg`, codesign, Notarisierung). Hier baut `velt bundle` {here}"
            ));
        }
        if let Some(u) = &o.update {
            check_update(u)?;
        }
        if let Some(id) = &o.id {
            check_app_id(id)?;
        }
        if let Some(v) = &o.version {
            check_version(v)?;
        }
        Ok(o)
    }
}

/// URL-Schema wie `os::register_url_scheme` (velt-shell `checked_scheme`): Kleinbuchstaben,
/// Buchstabe zuerst, dann `a-z 0-9 + - .`, mindestens zwei Zeichen; nicht http/https/file.
pub fn check_url_scheme(scheme: &str) -> Result<String, String> {
    let s = scheme.trim().trim_end_matches("://").trim_end_matches(':').to_ascii_lowercase();
    // Dieselben Regeln wie `checked_scheme` in velt-shell (deep_link.rs), auch die Länge.
    let valid = (2..=64).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '+' | '-' | '.'));
    if !valid {
        return Err(format!(
            "--url-scheme: „{scheme}“ ist kein gültiges URL-Schema (Buchstabe, dann a-z 0-9 + - ., mind. 2 Zeichen)"
        ));
    }
    if matches!(s.as_str(), "http" | "https" | "file") {
        return Err(format!(
            "--url-scheme: „{s}“ gehört dem Browser bzw. dem Dateimanager und ist kein Deep-Link-Schema"
        ));
    }
    Ok(s)
}

fn check_update(u: &UpdateConfig) -> Result<(), String> {
    match (u.url.is_empty(), u.key.is_empty()) {
        (true, _) => return Err("--update-key braucht auch --update-url (die Feed-URL der manifest.json)".into()),
        (_, true) => {
            return Err("--update-url braucht auch --update-key (den Public Key aus `velt keygen`, Base64)".into());
        }
        _ => {}
    }
    let lower = u.url.to_ascii_lowercase();
    if lower.starts_with("http://") {
        eprintln!(
            "Hinweis: --update-url mit http:// – die Signatur schützt den Inhalt, für Auslieferungen besser https://"
        );
    } else if !lower.starts_with("https://") && !lower.starts_with("file://") {
        return Err(format!("--update-url muss mit https:// (oder file:// zum Testen) beginnen: {}", u.url));
    }
    velt_update::PublicKey::from_base64(u.key.trim())
        .map_err(|e| format!("--update-key ist kein Ed25519-Public-Key aus `velt keygen` ({e})"))?;
    Ok(())
}

/// Reverse-DNS-Kennung: Buchstaben, Ziffern, `.`, `-`, `_`; kein Punkt am Rand, kein `..`.
pub(crate) fn check_app_id(id: &str) -> Result<(), String> {
    let ok = !id.is_empty()
        && id.len() <= 155
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !id.starts_with('.')
        && !id.ends_with('.')
        && !id.contains("..");
    if ok { Ok(()) } else { Err(format!("--id „{id}“: erlaubt sind a-z A-Z 0-9 . - _ (z. B. com.firma.app)")) }
}

/// Versionen wie Cargo: beginnt mit einer Ziffer, nur `0-9 a-z A-Z . - +`.
fn check_version(v: &str) -> Result<(), String> {
    let ok = v.starts_with(|c: char| c.is_ascii_digit())
        && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'));
    if ok { Ok(()) } else { Err(format!("--version „{v}“: erwartet z. B. 1.2.0 oder 1.2.0-beta.1")) }
}

// ====================================================================== Projekt

/// Das Paket, das gebündelt wird – aus `cargo metadata`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    pub package: String,
    pub bin: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    pub license: Option<String>,
    pub homepage: Option<String>,
    /// Ordner mit der Cargo.toml des Pakets.
    pub dir: PathBuf,
    pub workspace_root: PathBuf,
    /// Baut das Paket über `velt-build` Icon und Versionsinfo in die Windows-`.exe`?
    pub uses_velt_build: bool,
    /// `[package.metadata.velt]` (roh aus `cargo metadata`, `Null` wenn nicht da).
    pub velt_meta: serde_json::Value,
}

/// Paket und Programm wählen: `--bin` (Paket- oder Programmname), sonst das Paket im aktuellen Ordner.
pub fn select_project(meta: &serde_json::Value, cwd: &Path, bin: Option<&str>) -> Result<Project, String> {
    let members: Vec<&str> =
        meta["workspace_members"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
    let packages: Vec<&serde_json::Value> = meta["packages"]
        .as_array()
        .map(|a| a.iter().filter(|p| p["id"].as_str().is_some_and(|id| members.contains(&id))).collect())
        .unwrap_or_default();
    let dir_of = |p: &serde_json::Value| {
        Path::new(p["manifest_path"].as_str().unwrap_or_default()).parent().map(Path::to_path_buf).unwrap_or_default()
    };
    let bins_of = |p: &serde_json::Value| -> Vec<String> {
        p["targets"]
            .as_array()
            .map(|ts| {
                ts.iter()
                    .filter(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k == "bin")))
                    .filter_map(|t| t["name"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    // Näher am aktuellen Ordner zuerst (Paket im Ordner selbst, dann Eltern). Beide Pfade
    // kanonisch vergleichen: unter Windows kommt der aktuelle Ordner oft mit 8.3-Kurznamen
    // (`C:\Users\RUNNER~1\…\Temp`), `cargo metadata` aber mit langen Namen – ohne das findet
    // `velt bundle` sein eigenes Projekt nicht. Existiert ein Pfad nicht, bleibt er wie er ist.
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let cwd = canon(cwd);
    let depth = |p: &serde_json::Value| {
        let d = canon(&dir_of(p));
        if cwd.starts_with(&d) { d.components().count() } else { 0 }
    };
    let pkg = match bin {
        Some(b) => packages
            .iter()
            .find(|p| p["name"] == b)
            .or_else(|| packages.iter().filter(|p| bins_of(p).iter().any(|n| n == b)).max_by_key(|p| depth(p)))
            .copied()
            .ok_or_else(|| format!("Kein Paket und kein Programm namens „{b}“ in diesem Workspace"))?,
        None => packages.iter().filter(|p| depth(p) > 0).max_by_key(|p| depth(p)).copied().ok_or_else(|| {
            let names: Vec<&str> =
                packages.iter().filter(|p| !bins_of(p).is_empty()).filter_map(|p| p["name"].as_str()).collect();
            format!(
                "Kein Paket in diesem Ordner – im Projektordner starten oder `--bin <name>` angeben ({})",
                names.join(", ")
            )
        })?,
    };
    let name = pkg["name"].as_str().unwrap_or_default().to_string();
    let bins = bins_of(pkg);
    let bin_name = match bin.filter(|b| bins.iter().any(|n| n == b)) {
        Some(b) => b.to_string(),
        None if bins.len() == 1 => bins[0].clone(),
        None if bins.contains(&name) => name.clone(),
        None if bins.is_empty() => {
            return Err(format!("Paket „{name}“ hat kein Programm (kein [[bin]], keine src/main.rs)"));
        }
        None => {
            return Err(format!(
                "Paket „{name}“ hat mehrere Programme – eins wählen: --bin {}",
                bins.join(" | --bin ")
            ));
        }
    };
    let opt = |k: &str| pkg[k].as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    Ok(Project {
        package: name,
        bin: bin_name,
        version: opt("version").unwrap_or_else(|| "0.1.0".into()),
        description: opt("description").unwrap_or_default(),
        authors: pkg["authors"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default(),
        license: opt("license"),
        homepage: opt("homepage").or_else(|| opt("repository")),
        dir: dir_of(pkg),
        workspace_root: PathBuf::from(meta["workspace_root"].as_str().unwrap_or_default()),
        uses_velt_build: pkg["dependencies"]
            .as_array()
            .is_some_and(|d| d.iter().any(|d| d["name"] == "velt-build" && d["kind"] == "build")),
        velt_meta: pkg["metadata"]["velt"].clone(),
    })
}

pub fn load_project(bin: Option<&str>) -> Result<Project, String> {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo metadata: {e} – ist Rust installiert? (velt doctor)"))?;
    if !out.status.success() {
        return Err("Kein Cargo-Projekt hier (cargo metadata schlug fehl) – im Projektordner starten".into());
    }
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata unlesbar: {e}"))?;
    let cwd = env::current_dir().map_err(|e| e.to_string())?;
    let cwd = fs::canonicalize(&cwd).unwrap_or(cwd);
    select_project(&meta, &cwd, bin)
}

// ====================================================================== App-Daten

/// Alles, was die Verpackung je System braucht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    /// Anzeigename, z. B. `Notes`.
    pub name: String,
    /// Programmname (Cargo-Binary), z. B. `notes`.
    pub bin: String,
    pub version: String,
    /// Reverse-DNS-Kennung, z. B. `com.example.notes`.
    pub id: String,
    pub description: String,
    pub authors: Vec<String>,
    pub license: Option<String>,
    pub homepage: Option<String>,
    pub url_scheme: Option<String>,
    pub update: Option<UpdateConfig>,
    /// `auto = true` aus `[package.metadata.velt.updates]`: die App lädt und installiert selbst.
    pub auto_update: bool,
    /// Lizenz- und Lies-mich-Dateien des Projekts: (Dateiname, Inhalt).
    pub docs: Vec<(String, Vec<u8>)>,
    /// Rust-Architektur des Programms: `x86_64`, `aarch64` …
    pub arch: String,
}

impl Meta {
    /// Name für Dateien: Leerraum → `-`, ohne Zeichen, die Windows in Dateinamen verbietet.
    pub fn file_name(&self) -> String {
        let s: String = self
            .name
            .chars()
            .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') && !c.is_control())
            .map(|c| if c.is_whitespace() { '-' } else { c })
            .collect();
        let s = s.trim_matches(['-', '.']).to_string();
        if s.is_empty() { self.bin.clone() } else { s }
    }
}

/// Lizenz- und Lies-mich-Dateien (`LICENSE*`, `LICENCE*`, `COPYING*`, `README*`) aus `dir`.
fn project_docs(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| {
                    let u = n.to_ascii_uppercase();
                    ["LICENSE", "LICENCE", "COPYING", "README"].iter().any(|p| u.starts_with(p))
                })
                .filter_map(|n| fs::read(dir.join(&n)).ok().map(|d| (n, d)))
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

pub fn title_case(s: &str) -> String {
    s.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            match ch.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), ch.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Was jedes System beim Verpacken bekommt.
pub struct Ctx<'a> {
    pub meta: &'a Meta,
    /// Das gebaute Programm.
    pub exe: &'a Path,
    pub icon: &'a icon::AppIcon,
    /// Ausgabeordner (`dist/`).
    pub dist: &'a Path,
    pub install: bool,
    pub mtime: u64,
}

// ====================================================================== Ablauf

pub fn cmd_bundle(args: &[String], install: bool) -> Result<(), String> {
    run(args, install).map(|_| ())
}

/// Was `velt bundle` gebaut hat – für `velt publish`.
pub struct Bundled {
    pub meta: Meta,
    /// Alles in `dist/`: macOS `.app` (+ `.dmg`), Windows `.zip` (+ `-setup.exe`), Linux `.tar.gz`,
    /// `.deb` (+ AppImage).
    pub outputs: Vec<PathBuf>,
}

/// `velt bundle` / `velt install`: bauen, verpacken, (installieren). Liefert, was entstanden ist.
pub fn run(args: &[String], install: bool) -> Result<Bundled, String> {
    let host = HostOs::current()
        .ok_or("`velt bundle` verpackt für macOS, Windows und Linux – dieses System wird nicht unterstützt")?;
    let opts = Options::parse(args, host)?;
    let sign = if host == HostOs::Macos { Some(macos::SignPlan::resolve(args, |k| env::var(k).ok())?) } else { None };
    let project = load_project(opts.bin.as_deref())?;
    let app_meta = crate::appmeta::parse(&project.velt_meta)?;
    let (update, auto_update) = update_from(&opts, &app_meta);

    let id = match opts.id.as_ref().or(app_meta.id.as_ref()) {
        Some(id) => id.clone(),
        None if sign.as_ref().is_some_and(|s| s.identity.is_some()) => {
            return Err("Zum Signieren/Notarisieren braucht die App eine eigene Kennung: `--id com.deinefirma.app` \
                 (oder id = \"…\" unter [package.metadata.velt] in der Cargo.toml)"
                .into());
        }
        None => {
            let id = format!("com.example.{}", project.bin.replace('_', "-"));
            eprintln!(
                "Hinweis: keine `--id` angegeben – nutze {id} (vor der Veröffentlichung eigene Kennung setzen: \
                 --id oder id = \"…\" unter [package.metadata.velt])"
            );
            id
        }
    };
    let mut docs = project_docs(&project.dir);
    if docs.is_empty() && project.workspace_root != project.dir {
        docs = project_docs(&project.workspace_root);
    }
    let meta = Meta {
        name: opts.name.clone().or_else(|| app_meta.name.clone()).unwrap_or_else(|| title_case(&project.bin)),
        bin: project.bin.clone(),
        version: opts.version.clone().unwrap_or_else(|| project.version.clone()),
        id,
        description: project.description.clone(),
        authors: project.authors.clone(),
        license: project.license.clone(),
        homepage: project.homepage.clone(),
        url_scheme: opts.url_scheme.clone(),
        update,
        auto_update,
        docs,
        arch: env::consts::ARCH.to_string(),
    };

    // Icon: --icon, sonst aus dem Projekt (assets/, brand/ …), sonst das Velt-Icon.
    let icon = match &opts.icon {
        Some(p) => icon::load(p)?,
        None => match icon::find_project_icon(&[project.dir.clone(), project.workspace_root.clone()]) {
            Some(p) => icon::load(&p).unwrap_or_else(|e| {
                eprintln!("Hinweis: {e} – nehme das Velt-Standard-Icon");
                icon::builtin()
            }),
            None => icon::builtin(),
        },
    };

    let dist = PathBuf::from("dist");
    fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    let mtime = archive::mtime();

    // Windows: das .ico vor dem Bauen schreiben – velt-build bettet es in die .exe ein.
    let mut env_vars: Vec<(&str, Option<String>)> = Vec::new();
    if host == HostOs::Windows {
        let ico = windows::write_ico(&dist, &meta, &icon)?;
        env_vars.push(("VELT_BUNDLE_NAME", Some(meta.name.clone())));
        env_vars.push(("VELT_BUNDLE_ICON", Some(ico.display().to_string())));
        if !project.uses_velt_build {
            eprintln!(
                "Hinweis: {} nutzt velt-build nicht – die .exe bekommt kein Icon und keine Versionsinfo.\n  \
                 build.rs mit `velt_build::windows_resources().compile();` und velt-build unter \
                 [build-dependencies] anlegen (velt new macht das schon; siehe `velt docs packaging`).",
                project.package
            );
        }
    } else {
        env_vars.extend(RESOURCE_ENV.iter().map(|k| (*k, None)));
    }
    match &meta.update {
        Some(u) => {
            env_vars.push(("VELT_BUNDLE_APP_ID", Some(meta.id.clone())));
            env_vars.push(("VELT_BUNDLE_VERSION", Some(meta.version.clone())));
            env_vars.push(("VELT_BUNDLE_UPDATE_URL", Some(u.url.clone())));
            env_vars.push(("VELT_BUNDLE_UPDATE_KEY", Some(u.key.trim().to_string())));
            env_vars.push(("VELT_BUNDLE_UPDATE_AUTO", meta.auto_update.then(|| "1".to_string())));
        }
        None => {
            let version = (host == HostOs::Windows).then(|| meta.version.clone());
            env_vars.extend(
                UPDATE_ENV.iter().map(|k| (*k, if *k == "VELT_BUNDLE_VERSION" { version.clone() } else { None })),
            );
        }
    }

    let root_manifest = fs::read_to_string(project.workspace_root.join("Cargo.toml")).unwrap_or_default();
    let profile = build_profile(&root_manifest);
    println!("1/3 Release bauen (`{}`, Programm `{}`, Profil `{profile}`) …", project.package, project.bin);
    let exe = build_release(&project, profile, &env_vars)?;
    if let Some(u) = &meta.update {
        let bytes = fs::read(&exe).map_err(|e| format!("{}: {e}", exe.display()))?;
        if !contains(&bytes, u.url.as_bytes()) {
            eprintln!(
                "  ⚠ {} liest keine Update-Konfiguration: velt ohne Feature `updater`. Feed und Schlüssel \
                 (--update-url/--update-key bzw. [package.metadata.velt.updates]) wirken erst mit \
                 velt = {{ …, features = [\"updater\"] }}.",
                project.package
            );
        }
    }

    let ctx = Ctx { meta: &meta, exe: &exe, icon: &icon, dist: &dist, install, mtime };
    let outputs = match host {
        HostOs::Macos => macos::bundle(&ctx, sign.as_ref().expect("macOS"), opts.dmg)?,
        HostOs::Windows => windows::bundle(&ctx)?,
        HostOs::Linux => linux::bundle(&ctx)?,
    };
    println!();
    println!("Fertig ({}, {} {}, Icon: {}):", meta.name, meta.version, meta.arch, icon.origin);
    for p in &outputs {
        let size = if p.is_dir() { dir_size(p) } else { fs::metadata(p).map(|m| m.len()).unwrap_or(0) };
        println!("  {:<48} {}", p.display(), format_bytes(size));
    }
    if let Some(u) = &meta.update {
        let auto = if meta.auto_update { ", Automatik an" } else { "" };
        println!("  Updates: {}{auto}", u.url);
    }
    Ok(Bundled { meta, outputs })
}

/// Update-Konfiguration: Flags (`--update-url`/`--update-key`), sonst `[package.metadata.velt.updates]`.
/// Zweiter Wert: die Automatik (`auto = true`).
fn update_from(opts: &Options, app_meta: &crate::appmeta::AppMeta) -> (Option<UpdateConfig>, bool) {
    let auto = app_meta.updates.as_ref().is_some_and(|u| u.auto);
    if let Some(u) = &opts.update {
        return (Some(u.clone()), auto);
    }
    let Some(u) = &app_meta.updates else { return (None, false) };
    match &u.public_key {
        Some(key) => (Some(UpdateConfig { url: u.feed.manifest_url(), key: key.clone() }), auto),
        None => {
            eprintln!(
                "Hinweis: [package.metadata.velt.updates] ohne public-key – keine Updates eingebettet \
                 (`velt updates init` trägt ihn ein)"
            );
            (None, false)
        }
    }
}

/// Bauprofil: `dist`, wenn die Cargo.toml im Workspace-Wurzelordner es anlegt (`velt new` tut das:
/// Fat-LTO, eine Codegen-Einheit – kleiner und schneller, baut aber länger), sonst `release`.
/// Cargo liest Profile nur aus der Wurzel-Cargo.toml.
pub fn build_profile(root_manifest: &str) -> &'static str {
    if root_manifest.lines().any(|l| l.trim() == "[profile.dist]") { "dist" } else { "release" }
}

/// `cargo build --profile <profile>` mit JSON-Meldungen; liefert den Pfad des fertigen Programms.
fn build_release(project: &Project, profile: &str, env_vars: &[(&str, Option<String>)]) -> Result<PathBuf, String> {
    let mut cmd = Command::new("cargo");
    cmd.args([
        "build",
        "--profile",
        profile,
        "-p",
        &project.package,
        "--bin",
        &project.bin,
        "--message-format=json-render-diagnostics",
    ]);
    for (k, v) in env_vars {
        match v {
            Some(v) => cmd.env(k, v),
            None => cmd.env_remove(k),
        };
    }
    let mut child = cmd.stdout(Stdio::piped()).spawn().map_err(|e| format!("cargo build: {e}"))?;
    let mut exe = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(path) = artifact_executable(&line, &project.bin) {
                exe = Some(path);
            }
        }
    }
    let status = child.wait().map_err(|e| format!("cargo build: {e}"))?;
    if !status.success() {
        return Err("Release-Build fehlgeschlagen".into());
    }
    exe.ok_or_else(|| format!("cargo hat kein Programm `{}` gemeldet", project.bin))
}

/// `"reason":"compiler-artifact"` eines Programms namens `bin` → `executable`.
pub fn artifact_executable(line: &str, bin: &str) -> Option<PathBuf> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    if v["reason"] != "compiler-artifact" || v["target"]["name"] != bin {
        return None;
    }
    if !v["target"]["kind"].as_array().is_some_and(|k| k.iter().any(|k| k == "bin")) {
        return None;
    }
    v["executable"].as_str().map(PathBuf::from)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

pub fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    let mut sum = 0;
    for e in rd.flatten() {
        let path = e.path();
        if let Ok(md) = fs::symlink_metadata(&path) {
            sum += if md.is_dir() { dir_size(&path) } else { md.len() };
        }
    }
    sum
}

/// Ein Programm im PATH (Windows: mit `.exe`).
pub fn find_in_path(names: &[&str]) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path).find_map(|dir| {
        names.iter().find_map(|n| {
            let p = dir.join(n);
            let exe = dir.join(format!("{n}.exe"));
            if p.is_file() {
                Some(p)
            } else if cfg!(windows) && exe.is_file() {
                Some(exe)
            } else {
                None
            }
        })
    })
}

/// Schreibt eine Datei und legt Elternordner an.
pub fn write(path: &Path, data: impl AsRef<[u8]>) -> Result<(), String> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn print_help(cmd: &str) {
    let install = if cmd == "install" {
        "\n\nvelt install = velt bundle, danach installieren: macOS nach /Applications (bzw. ~/Applications),\n\
         Linux für diesen Benutzer (install.sh: ~/.local), Windows mit dem Installer (sonst nach\n\
         %LOCALAPPDATA%\\Programs\\<Name>)."
    } else {
        ""
    };
    println!(
        r#"velt {cmd} – Release bauen und für dieses Betriebssystem verpacken{install}

AUFRUF:
  velt {cmd} [optionen]          im Projektordner (Cargo.toml); gebaut wird für das System, auf dem
                                 velt läuft – für alle drei Systeme z. B. per CI-Matrix
                                 Profil: `dist`, wenn die Cargo.toml im Workspace-Wurzelordner
                                 [profile.dist] hat (velt new legt es an: Fat-LTO), sonst `release`

ERGEBNIS (in dist/):
  macOS    <Name>.app                       ad-hoc signiert (läuft auf diesem Mac) oder mit --sign
           <Name>-<version>.dmg             mit --dmg: gestyltes Disk-Image
  Windows  <Name>-<version>-windows-<arch>.zip   portabel: <Name>\<bin>.exe + LICENSE/README
           <Name>-<version>-windows-<arch>-setup.exe   Installer (Inno Setup 6.3+, pro Benutzer, ohne
                                            Admin) – nur wenn `iscc` da ist; sonst Hinweis.
                                            Skript: dist\windows\<Name>.iss
  Linux    <Name>-<version>-linux-<arch>.tar.gz   Programm, .desktop, Icons, install.sh/uninstall.sh
           <paket>_<version>_<arch>.deb     Debian/Ubuntu-Paket (ohne dpkg-deb gebaut)
           <Name>-<version>-<arch>.AppImage nur wenn `appimagetool` im PATH ist; sonst Hinweis

OPTIONEN:
  --bin <name>             Paket oder Programm (Vorgabe: das Paket im aktuellen Ordner)
  --name <Titel>           App-Name (Vorgabe: aus dem Programmnamen, z. B. notes → Notes)
  --version <1.2.0>        Version (Vorgabe: version aus Cargo.toml)
  --id <com.firma.app>     Kennung: CFBundleIdentifier, .desktop-Datei, Installer-AppId – dieselbe wie
                           App::app_id (Pflicht mit --sign; sonst Vorgabe com.example.<bin>)
  --icon <png|icns|ico>    App-Icon (am besten PNG, 1024×1024). Vorgabe: assets/icon.png, brand/app-icon-1024.png
                           … im Projekt bzw. Workspace, sonst das Velt-Icon
  --update-url <url>       Feed (manifest.json) für den eingebauten Updater – nur mit --update-key.
                           macOS: Info.plist (VeltUpdateURL); alle Systeme: beim Bauen ins Programm
                           eingebettet (App mit Feature `updater`)
  --update-key <base64>    Public Key aus `velt keygen` (VeltUpdatePublicKey)
  --url-scheme <schema>    Deep Links <schema>://… : macOS CFBundleURLTypes, Linux MimeType im
                           .desktop-Eintrag, Windows im Installer (die App meldet es zusätzlich mit
                           os::register_url_scheme beim Start an)

NUR macOS:
  --dmg                    Zusätzlich ein gestyltes .dmg bauen
  --sign <Identität>       Mit echter Identität signieren (Hardened Runtime + Zeitstempel),
                           z. B. "Developer ID Application: Firma GmbH (TEAMID1234)"
                           Umgebung: {SIGN_ENV}
  --entitlements <datei>   Entitlements-Plist für codesign (nur mit --sign)
                           Umgebung: {ENT_ENV}
  --notarize <profil>      Bei Apple notarisieren (xcrun notarytool, Profil aus dem Schlüsselbund)
                           und Ticket anheften (stapler) – braucht --sign
                           Umgebung: {NOTARY_ENV}

Ohne --sign wird nur ad-hoc signiert: Das läuft auf diesem Mac, auf anderen Macs blockiert
Gatekeeper die App. Notar-Profil einmalig anlegen:
  xcrun notarytool store-credentials <profil> --apple-id <mail> --team-id <TEAMID>
Prüfen: spctl -a -vv "dist/<Titel>.app"

Welche Werkzeuge da sind (iconutil, iscc, appimagetool …), zeigt `velt doctor`."#
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    const KEY: &str = "11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=";

    #[test]
    fn options_parse_and_validate() {
        let o = Options::parse(
            &args(&[
                "--bin",
                "notes",
                "--icon",
                "a.png",
                "--update-url",
                "https://x.example/m.json",
                "--update-key",
                KEY,
                "--url-scheme",
                "Notes://",
                "--dmg",
            ]),
            HostOs::Macos,
        )
        .unwrap();
        assert_eq!(o.bin.as_deref(), Some("notes"));
        assert_eq!(o.url_scheme.as_deref(), Some("notes"));
        assert_eq!(o.update.as_ref().unwrap().url, "https://x.example/m.json");
        assert!(o.dmg);
        assert!(Options::parse(&args(&["--sing", "x"]), HostOs::Macos).is_err(), "Tippfehler");
        assert!(Options::parse(&args(&["demo"]), HostOs::Macos).is_err());
        assert!(Options::parse(&args(&["--icon"]), HostOs::Linux).is_err(), "Wert fehlt");
        assert!(Options::parse(&args(&["--icon", "--dmg"]), HostOs::Macos).is_err());
        // Update: beides oder nichts, gültiger Schlüssel, https/file.
        assert!(Options::parse(&args(&["--update-url", "https://x/m.json"]), HostOs::Linux).is_err());
        assert!(Options::parse(&args(&["--update-key", KEY]), HostOs::Linux).is_err());
        assert!(
            Options::parse(&args(&["--update-url", "https://x/m.json", "--update-key", "abc"]), HostOs::Linux).is_err()
        );
        assert!(
            Options::parse(&args(&["--update-url", "ftp://x/m.json", "--update-key", KEY]), HostOs::Linux).is_err()
        );
        assert!(
            Options::parse(&args(&["--update-url", "file:///tmp/m.json", "--update-key", KEY]), HostOs::Linux).is_ok()
        );
        // macOS-Optionen anderswo: klare Fehlermeldung statt still ignorieren.
        for flag in ["--dmg", "--sign", "--notarize", "--entitlements"] {
            let mut a = args(&[flag]);
            if flag != "--dmg" {
                a.push("x".into());
            }
            let e = Options::parse(&a, HostOs::Windows).unwrap_err();
            assert!(e.contains(flag) && e.contains("macOS"), "{e}");
        }
        assert!(Options::parse(&args(&["--id", "com.example.notes"]), HostOs::Linux).is_ok());
        assert!(Options::parse(&args(&["--id", "com example"]), HostOs::Linux).is_err());
        assert!(Options::parse(&args(&["--id", ".com.x"]), HostOs::Linux).is_err());
        assert!(Options::parse(&args(&["--version", "1.2.0-beta.1"]), HostOs::Linux).is_ok());
        assert!(Options::parse(&args(&["--version", "v1"]), HostOs::Linux).is_err());
    }

    #[test]
    fn url_schemes_like_the_shell() {
        assert_eq!(check_url_scheme("MyApp").unwrap(), "myapp");
        assert_eq!(check_url_scheme("velt-demo://").unwrap(), "velt-demo");
        assert_eq!(check_url_scheme("x-my.app+1:").unwrap(), "x-my.app+1");
        for bad in ["https", "file", "c", "1app", "my app", "ä-app", ""] {
            assert!(check_url_scheme(bad).is_err(), "{bad:?}");
        }
        assert!(check_url_scheme(&"a".repeat(64)).is_ok());
        assert!(check_url_scheme(&"a".repeat(65)).is_err());
    }

    fn metadata() -> serde_json::Value {
        serde_json::json!({
            "workspace_members": ["hello 0.1.0 (path+file:///ws/examples/hello)", "tool 0.1.0 (path+file:///ws/tool)", "lib 0.1.0 (path+file:///ws/lib)"],
            "workspace_root": "/ws",
            "packages": [
                {
                    "id": "hello 0.1.0 (path+file:///ws/examples/hello)", "name": "hello", "version": "0.3.1",
                    "description": "Zähler", "authors": ["Ada <ada@example.com>"], "license": "MIT",
                    "homepage": null, "repository": "https://github.com/x/y",
                    "manifest_path": "/ws/examples/hello/Cargo.toml",
                    "targets": [{"kind": ["bin"], "name": "hello"}, {"kind": ["test"], "name": "ui"}],
                    "dependencies": [{"name": "velt", "kind": null}, {"name": "velt-build", "kind": "build"}]
                },
                {
                    "id": "tool 0.1.0 (path+file:///ws/tool)", "name": "tool", "version": "1.0.0",
                    "manifest_path": "/ws/tool/Cargo.toml",
                    "targets": [{"kind": ["bin"], "name": "tool-a"}, {"kind": ["bin"], "name": "tool-b"}],
                    "dependencies": []
                },
                {
                    "id": "lib 0.1.0 (path+file:///ws/lib)", "name": "lib", "version": "1.0.0",
                    "manifest_path": "/ws/lib/Cargo.toml",
                    "targets": [{"kind": ["lib"], "name": "lib"}], "dependencies": []
                },
                { "id": "fremd", "name": "fremd", "manifest_path": "/x/Cargo.toml", "targets": [] }
            ]
        })
    }

    #[test]
    fn project_from_cargo_metadata() {
        let m = metadata();
        let p = select_project(&m, Path::new("/ws/examples/hello/src"), None).unwrap();
        assert_eq!((p.package.as_str(), p.bin.as_str(), p.version.as_str()), ("hello", "hello", "0.3.1"));
        assert_eq!(p.dir, PathBuf::from("/ws/examples/hello"));
        assert_eq!(p.homepage.as_deref(), Some("https://github.com/x/y"), "repository als Ersatz");
        assert!(p.uses_velt_build);
        // --bin über den Programmnamen in einem Paket mit mehreren Programmen
        let t = select_project(&m, Path::new("/ws"), Some("tool-b")).unwrap();
        assert_eq!((t.package.as_str(), t.bin.as_str()), ("tool", "tool-b"));
        assert!(!t.uses_velt_build);
        let e = select_project(&m, Path::new("/ws/tool"), None).unwrap_err();
        assert!(e.contains("--bin tool-a"), "{e}");
        assert!(select_project(&m, Path::new("/ws/lib"), None).unwrap_err().contains("kein Programm"));
        assert!(select_project(&m, Path::new("/anderswo"), None).unwrap_err().contains("hello"));
        assert!(select_project(&m, Path::new("/ws"), Some("fremd")).is_err(), "nur Workspace-Pakete");
    }

    #[test]
    fn dist_profile_when_the_workspace_defines_it() {
        let dist =
            "[package]\nname = \"a\"\n\n[profile.release]\nlto = \"thin\"\n\n[profile.dist]\ninherits = \"release\"\n";
        assert_eq!(build_profile(dist), "dist");
        assert_eq!(build_profile("[profile.release]\nlto = \"thin\"\n"), "release");
        assert_eq!(build_profile("# [profile.dist]\n[profile.distx]\n"), "release", "Kommentar, anderes Profil");
        assert_eq!(build_profile(""), "release", "keine Cargo.toml lesbar");
    }

    #[test]
    fn executable_from_cargo_json() {
        let line = r#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"hello"},"executable":"/t/release/hello"}"#;
        assert_eq!(artifact_executable(line, "hello"), Some(PathBuf::from("/t/release/hello")));
        assert_eq!(artifact_executable(line, "other"), None);
        let lib = r#"{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"hello"},"executable":null}"#;
        assert_eq!(artifact_executable(lib, "hello"), None);
        assert_eq!(artifact_executable("Compiling …", "hello"), None);
    }

    #[test]
    fn file_names_are_safe() {
        let meta = Meta {
            name: "My: Notes?".into(),
            bin: "notes".into(),
            version: "1.0.0".into(),
            id: "com.example.notes".into(),
            description: String::new(),
            authors: vec![],
            license: None,
            homepage: None,
            url_scheme: None,
            update: None,
            auto_update: false,
            docs: vec![],
            arch: "x86_64".into(),
        };
        assert_eq!(meta.file_name(), "My-Notes");
        assert_eq!(Meta { name: "***".into(), ..meta }.file_name(), "notes");
        assert_eq!(title_case("my_cool-app"), "My Cool App");
    }
}
