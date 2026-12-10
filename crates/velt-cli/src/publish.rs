//! `velt publish`: ein Befehl je Betriebssystem, der verpackt, das signierte Update baut und es
//! veröffentlicht – wie `electron-builder --publish always`.
//!
//! Konfiguration aus `[package.metadata.velt.updates]` (`velt updates init`):
//!
//! - `github = "owner/repo"`: GitHub Releases. Alles landet als flache Assets im Release des Tags
//!   `v<version>`; das Manifest zeigt mit absoluten URLs auf genau dieses Release
//!   (`…/releases/download/v1.1.0/<datei>`), die App liest es über
//!   `…/releases/latest/download/manifest.json`. Die Vorversion für die bsdiff-Patches kommt aus
//!   dem letzten veröffentlichten Release – niemand hebt alte `.app` auf. Jedes System ergänzt
//!   seinen Teil im *selben* signierten Manifest (macOS: Dateien, Windows: Installer; Linux lädt
//!   nur Pakete hoch): vorhandenes Manifest laden, Signatur prüfen, ergänzen, neu signieren.
//!   Ein neues Release ist zuerst ein Entwurf (für Apps unsichtbar) und wird am Ende
//!   veröffentlicht – mit `--draft` erst später (CI: nach dem letzten System).
//! - `url = "https://…/manifest.json"`: eigener Host. `velt publish` baut den Ordner im üblichen
//!   Layout (`files/`, `patches/`, `installers/`), die Vorversion kommt vom Feed selbst, und ein
//!   optionaler `upload`-Befehl lädt hoch – sonst steht da, was wohin gehört.
//!
//! `--dry-run` schreibt alles nach `dist/publish-<version>/` und lädt nichts hoch;
//! `--mirror <ordner>` veröffentlicht in einen lokalen Ordner mit dem Aufbau von GitHub (Tests,
//! Proben ohne Netz).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use velt_update::{FORMAT, Manifest, SigningKey, compare_versions, format_bytes, rfc3339};

use crate::appmeta::{self, Feed};
use crate::bundle::{self, HostOs};
use crate::github::{self, GitHub, Host, Mirror, Release};
use crate::release::{self, Layout, Prev};

pub fn print_help() {
    println!(
        r#"velt publish – verpacken, signiertes Update bauen und veröffentlichen (einmal je System)

AUFRUF:
  velt publish [optionen] [optionen von velt bundle]

Liest [package.metadata.velt] aus der Cargo.toml (`velt updates init` legt es an):
  github = "owner/repo"   GitHub Releases: lädt alles ins Release v<version> (legt es an), das
                          Manifest zeigt auf genau dieses Release; die App liest
                          https://github.com/<owner>/<repo>/releases/latest/download/manifest.json
  url = "https://…"       eigener Host: baut dist/publish-<version>/ (files/, patches/, installers/)
                          und lädt mit `upload = "<befehl mit {{dir}}>"` hoch – sonst Hinweis

Je System: macOS die .app als Delta-Update (Patches gegen das letzte veröffentlichte Release,
das dafür geladen wird) und das .dmg bzw. ein .zip; Windows der Installer (Inno Setup) im selben
Manifest – vorhandenes Manifest laden, Signatur prüfen, ergänzen, neu signieren – und das .zip;
Linux .tar.gz, .deb und AppImage zum Herunterladen (Linux-Apps melden neue Versionen nur).

OPTIONEN:
  --notes <text>           Release-Notes (Vorgabe: der Text eines schon angelegten Releases)
  --draft                  Release als Entwurf lassen (für Apps unsichtbar) – in CI für alle
                           Systeme außer dem letzten; danach `gh release edit v<version> --draft=false`
  --dry-run                nichts hochladen: alles nach dist/publish-<version>/ schreiben und zeigen,
                           was passieren würde (liest öffentliche Releases, wenn möglich)
  --key <datei>            geheimer Schlüssel (Vorgabe: Umgebung VELT_SIGNING_KEY mit dem Inhalt
                           der Datei, sonst keys/velt-signing.key)
  --app <App.app>          fertiges .app veröffentlichen statt zu bauen (z. B. selbst signiert)
  --windows-installer <setup.exe>
                           fertigen Installer veröffentlichen statt zu bauen
  --out <ordner>           Arbeitsordner (Vorgabe: dist/publish-<version>)
  --mirror <ordner>        statt GitHub in einen lokalen Ordner mit GitHubs Aufbau veröffentlichen
                           (releases/download/<tag>/, releases/latest/download/) – zum Testen

Alle anderen Optionen gehen an `velt bundle` (--bin, --version, --dmg, --sign, --notarize, …).
Die Version kommt aus der Cargo.toml; in GitHub Actions muss der Tag v<version> heißen.

ANMELDUNG (GitHub): GITHUB_TOKEN oder GH_TOKEN (in Actions: `permissions: contents: write`),
sonst `gh auth token`. Upload über die REST-API mit curl.

BEISPIELE:
  velt publish --dmg                          # macOS: bauen, Release anlegen, veröffentlichen
  velt publish --dry-run                      # nur ansehen
  velt publish --draft                        # in CI: erst nach dem letzten System veröffentlichen"#
    );
}

/// Nicht von `velt bundle`: (Name, braucht Wert).
const OWN: &[(&str, bool)] = &[
    ("--notes", true),
    ("--draft", false),
    ("--dry-run", false),
    ("--key", true),
    ("--app", true),
    ("--windows-installer", true),
    ("--out", true),
    ("--mirror", true),
];

#[derive(Debug, Default)]
struct Args {
    notes: Option<String>,
    draft: bool,
    dry_run: bool,
    key: Option<PathBuf>,
    app: Option<PathBuf>,
    installer: Option<PathBuf>,
    out: Option<PathBuf>,
    mirror: Option<PathBuf>,
    /// Für `velt bundle`.
    bundle: Vec<String>,
}

impl Args {
    fn parse(args: &[String]) -> Result<Args, String> {
        let mut a = Args::default();
        let mut i = 0;
        while i < args.len() {
            let arg = args[i].as_str();
            match OWN.iter().find(|(n, _)| *n == arg) {
                Some((_, true)) => {
                    let v = args
                        .get(i + 1)
                        .filter(|v| !v.starts_with("--"))
                        .ok_or_else(|| format!("`{arg}` braucht einen Wert – Hilfe mit `velt publish --help`"))?
                        .clone();
                    match arg {
                        "--notes" => a.notes = Some(v),
                        "--key" => a.key = Some(PathBuf::from(v)),
                        "--app" => a.app = Some(PathBuf::from(v)),
                        "--windows-installer" => a.installer = Some(PathBuf::from(v)),
                        "--out" => a.out = Some(PathBuf::from(v)),
                        _ => a.mirror = Some(PathBuf::from(v)),
                    }
                    i += 2;
                }
                Some((_, false)) => {
                    a.draft |= arg == "--draft";
                    a.dry_run |= arg == "--dry-run";
                    i += 1;
                }
                None => {
                    a.bundle.push(args[i].clone());
                    i += 1;
                }
            }
        }
        for f in ["--update-url", "--update-key"] {
            if a.bundle.iter().any(|x| x == f) {
                return Err(format!(
                    "{f} passt nicht zu velt publish – Feed und Schlüssel stehen in [package.metadata.velt.updates]"
                ));
            }
        }
        // Optionen von `velt bundle` früh prüfen – nicht erst nach dem Laden der Releases.
        let host = HostOs::current().unwrap_or(HostOs::Linux);
        bundle::Options::parse(&a.bundle, host)?;
        Ok(a)
    }
}

/// Wohin veröffentlicht wird.
pub enum Target {
    /// GitHub oder der lokale Spiegel. `upload = false`: `--dry-run`.
    Host { host: Box<dyn Host>, upload: bool },
    /// Eigener Host (`url = …`), optional mit Upload-Befehl.
    Static { feed_url: String, upload: Option<String>, run_upload: bool },
}

/// Alles, was feststeht, bevor gebaut wird.
pub struct Plan {
    pub app_id: String,
    /// Anzeigename (Titel des GitHub-Releases).
    pub name: String,
    pub version: String,
    pub notes: Option<String>,
    pub draft: bool,
    pub key: SigningKey,
    pub target: Target,
    pub out: PathBuf,
}

impl Plan {
    fn tag(&self) -> String {
        format!("v{}", self.version)
    }

    fn prerelease(&self) -> bool {
        self.version.contains('-')
    }
}

/// Was veröffentlicht wird: macOS-App, Windows-Installer, Downloads für Menschen.
#[derive(Debug, Default)]
pub struct Artifacts {
    pub app: Option<PathBuf>,
    pub installer: Option<PathBuf>,
    pub downloads: Vec<PathBuf>,
}

/// Ergebnis für die Zusammenfassung (und Tests).
#[derive(Debug)]
pub struct Report {
    pub manifest: Option<Manifest>,
    pub uploaded: Vec<String>,
    pub skipped: Vec<String>,
    pub deleted: Vec<String>,
    pub published: bool,
    /// (Vollgröße, Delta) des macOS-Teils.
    pub delta: Option<(u64, u64)>,
    pub prev_version: Option<String>,
}

pub fn cmd_publish(args: &[String]) -> Result<(), String> {
    let a = Args::parse(args)?;
    let flag = |n: &str| crate::flag_val(&a.bundle, n);
    let project = bundle::load_project(flag("--bin").as_deref())?;
    let app_meta = appmeta::parse(&project.velt_meta)?;
    let updates = app_meta.updates.clone().ok_or(
        "Keine Update-Konfiguration: [package.metadata.velt.updates] fehlt in der Cargo.toml – \
         einmal `velt updates init --github owner/repo` (oder --url https://…/manifest.json) ausführen",
    )?;
    let public_key = updates.public_key.clone().ok_or(
        "[package.metadata.velt.updates] ohne public-key – `velt updates init` trägt ihn ein (oder `velt keygen`)",
    )?;
    let version = flag("--version").unwrap_or_else(|| project.version.clone());
    check_ci_tag(&version, std::env::var("GITHUB_REF_TYPE").ok(), std::env::var("GITHUB_REF_NAME").ok())?;
    let app_id = flag("--id").or(app_meta.id.clone()).ok_or(
        "Keine App-Kennung: id = \"com.firma.app\" unter [package.metadata.velt] eintragen (velt updates init)",
    )?;
    let key = signing_key(a.key.as_deref(), &[project.workspace_root.clone(), project.dir.clone(), PathBuf::new()])?;
    if key.public_key().to_base64() != public_key.trim() {
        return Err(format!(
            "Der Signierschlüssel passt nicht zum public-key in der Cargo.toml – mit ihm signierte Updates \
             würden die Apps ablehnen. Richtigen Schlüssel nehmen (--key, VELT_SIGNING_KEY) oder public-key \
             prüfen (Schlüssel hat Public Key {})",
            key.public_key().to_base64()
        ));
    }
    let target = match (&updates.feed, &a.mirror) {
        (Feed::GitHub { .. }, Some(dir)) => Target::Host { host: Box::new(Mirror::new(dir)?), upload: !a.dry_run },
        (Feed::GitHub { owner, repo }, None) => {
            let token = github::token();
            if token.is_none() && !a.dry_run {
                return Err("Kein GitHub-Token: GITHUB_TOKEN oder GH_TOKEN setzen (oder `gh auth login`); \
                            ausprobieren ohne Hochladen: `velt publish --dry-run`"
                    .into());
            }
            Target::Host { host: Box::new(GitHub::new(owner, repo, token)), upload: !a.dry_run }
        }
        (Feed::Url(u), None) => {
            Target::Static { feed_url: u.clone(), upload: updates.upload.clone(), run_upload: !a.dry_run }
        }
        (Feed::Url(_), Some(_)) => return Err("--mirror gilt nur für github = … (GitHub Releases)".into()),
    };
    let plan = Plan {
        app_id,
        name: flag("--name").or(app_meta.name.clone()).unwrap_or_else(|| bundle::title_case(&project.bin)),
        out: a.out.clone().unwrap_or_else(|| PathBuf::from(format!("dist/publish-{version}"))),
        version,
        notes: a.notes.clone(),
        draft: a.draft,
        key,
        target,
    };
    let bundle_args = a.bundle.clone();
    let (app, installer) = (a.app.clone(), a.installer.clone());
    let report = execute(&plan, move || {
        if app.is_some() || installer.is_some() {
            return Ok(Artifacts { app, installer, downloads: Vec::new() });
        }
        artifacts_from_bundle(&bundle_args)
    })?;
    print_report(&plan, &report, a.dry_run);
    Ok(())
}

/// In GitHub Actions (Tag-Push) muss der Tag zur Version passen – sonst landet v1.1.0 im Release
/// v1.2.0 oder umgekehrt.
fn check_ci_tag(version: &str, ref_type: Option<String>, ref_name: Option<String>) -> Result<(), String> {
    if ref_type.as_deref() == Some("tag")
        && let Some(name) = ref_name
        && name != format!("v{version}")
    {
        return Err(format!(
            "Tag {name} passt nicht zur Version {version} aus der Cargo.toml – version = \"{}\" setzen \
             (oder den Tag v{version} pushen)",
            name.trim_start_matches('v')
        ));
    }
    Ok(())
}

/// Signierschlüssel: `--key`, sonst `VELT_SIGNING_KEY` (Inhalt der Schlüsseldatei, z. B. ein
/// Actions-Secret), sonst `keys/velt-signing.key` im Workspace, im Paket oder hier.
fn signing_key(flag: Option<&Path>, dirs: &[PathBuf]) -> Result<SigningKey, String> {
    if let Some(p) = flag {
        let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        return SigningKey::from_key_file(&text).map_err(|e| format!("{}: {e}", p.display()));
    }
    if let Ok(text) = std::env::var("VELT_SIGNING_KEY")
        && !text.trim().is_empty()
    {
        return SigningKey::from_key_file(&text).map_err(|e| format!("VELT_SIGNING_KEY: {e}"));
    }
    for d in dirs {
        let p = d.join("keys/velt-signing.key");
        if let Ok(text) = fs::read_to_string(&p) {
            return SigningKey::from_key_file(&text).map_err(|e| format!("{}: {e}", p.display()));
        }
    }
    Err("Kein Signierschlüssel: keys/velt-signing.key fehlt, VELT_SIGNING_KEY ist leer (in Actions: \
         Secret VELT_SIGNING_KEY anlegen) – oder --key <datei>"
        .into())
}

/// `velt bundle` mit den übrigen Optionen; sortiert, was entstanden ist.
fn artifacts_from_bundle(args: &[String]) -> Result<Artifacts, String> {
    let b = bundle::run(args, false)?;
    let mut arts = Artifacts::default();
    for p in &b.outputs {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if name.ends_with(".app") && p.is_dir() {
            arts.app = Some(p.clone());
        } else if name.ends_with("-setup.exe") {
            arts.installer = Some(p.clone()); // auch der Download für Menschen – ein Asset
        } else if p.is_file() {
            arts.downloads.push(p.clone());
        }
    }
    // Ohne .dmg: die App als .zip zum Herunterladen (ditto behält Rechte, Symlinks, Signatur).
    if let Some(app) = &arts.app
        && !arts.downloads.iter().any(|d| d.extension().is_some_and(|e| e == "dmg"))
    {
        let zip = app.with_file_name(format!("{}-{}-macos-{}.zip", b.meta.file_name(), b.meta.version, b.meta.arch));
        let _ = fs::remove_file(&zip);
        let ok = Command::new("ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(app)
            .arg(&zip)
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            arts.downloads.push(zip);
        } else {
            eprintln!(
                "  Hinweis: ditto fehlgeschlagen – kein .zip der App zum Herunterladen (mit --dmg gibt es ein .dmg)"
            );
        }
    }
    Ok(arts)
}

/// Was schon veröffentlicht ist: Release dieses Tags, sein Manifest (Basis zum Ergänzen) und die
/// Vorversion (für die Patches).
struct Remote {
    release: Option<Release>,
    base: Option<Manifest>,
    prev: Option<Prev>,
}

/// Manifest + Signatur prüfen (mit dem eigenen Schlüssel) und lesen.
fn verified(json: &[u8], sig: &[u8], key: &SigningKey, what: &str) -> Result<Manifest, String> {
    key.public_key()
        .verify(json, sig)
        .map_err(|e| format!("{what}: Signatur passt nicht zu diesem Schlüssel ({e}) – nichts überschrieben"))?;
    Manifest::parse(json).map_err(|e| format!("{what}: {e}"))
}

fn remote_github(plan: &Plan, host: &dyn Host, dry_run: bool) -> Result<Remote, String> {
    let tag = plan.tag();
    let releases = match host.releases() {
        Ok(r) => r,
        Err(e) if dry_run => {
            eprintln!("Hinweis: Releases von {} nicht lesbar ({e}) – Probelauf ohne Vorversion", host.label());
            Vec::new()
        }
        Err(e) => return Err(e),
    };
    let release = releases.iter().find(|r| r.tag == tag).cloned();
    let mut base = None;
    if let Some(r) = &release
        && let (Some(m), Some(s)) = (r.asset("manifest.json"), r.asset("manifest.json.sig"))
    {
        let what = format!("manifest.json im Release {tag}");
        let m = verified(&host.download(r, m)?, &host.download(r, s)?, &plan.key, &what)?;
        if m.version != plan.version || m.app_id != plan.app_id {
            return Err(format!(
                "{what} gehört zu {} {}, nicht zu {} {}",
                m.app_id, m.version, plan.app_id, plan.version
            ));
        }
        base = Some(m);
    }
    let older = |r: &&Release| {
        r.tag != tag
            && !r.draft
            && (!r.prerelease || plan.prerelease())
            && r.asset("manifest.json").is_some()
            && r.asset("manifest.json.sig").is_some()
            && compare_versions(r.tag.trim_start_matches('v'), &plan.version).is_lt()
    };
    let prev_rel = releases
        .iter()
        .filter(older)
        .max_by(|a, b| compare_versions(a.tag.trim_start_matches('v'), b.tag.trim_start_matches('v')));
    let prev = match prev_rel {
        None => None,
        Some(r) => {
            let what = format!("manifest.json im Release {}", r.tag);
            let load = || -> Result<Manifest, String> {
                let json = host.download(r, r.asset("manifest.json").expect("geprüft"))?;
                let sig = host.download(r, r.asset("manifest.json.sig").expect("geprüft"))?;
                verified(&json, &sig, &plan.key, &what)
            };
            match load() {
                Ok(m) => Some(Prev::from_manifest(&m, &format!("{}/manifest.json", host.download_base(&r.tag)))),
                Err(e) => {
                    eprintln!("Hinweis: Vorversion {} nicht nutzbar ({e}) – ohne Patches", r.tag);
                    None
                }
            }
        }
    };
    Ok(Remote { release, base, prev })
}

fn remote_static(plan: &Plan, feed_url: &str) -> Result<Remote, String> {
    let Some(json) = github::http_get(feed_url)? else {
        return Ok(Remote { release: None, base: None, prev: None });
    };
    let sig = github::http_get(&format!("{feed_url}.sig"))?.ok_or(format!("{feed_url}.sig fehlt"))?;
    let m = verified(&json, &sig, &plan.key, feed_url)?;
    if m.app_id != plan.app_id {
        return Err(format!("{feed_url} gehört zu {}, nicht zu {}", m.app_id, plan.app_id));
    }
    match compare_versions(&m.version, &plan.version) {
        std::cmp::Ordering::Equal => {
            eprintln!("Hinweis: der Feed hat schon {} – dieser Lauf ergänzt es", m.version);
            Ok(Remote { release: None, base: Some(m), prev: None })
        }
        std::cmp::Ordering::Less => {
            Ok(Remote { release: None, base: None, prev: Some(Prev::from_manifest(&m, feed_url)) })
        }
        std::cmp::Ordering::Greater => Err(format!(
            "Der Feed hat schon Version {} – version in der Cargo.toml erhöhen (jetzt {})",
            m.version, plan.version
        )),
    }
}

/// Inhaltsadressierte Assets (`update-<sha>`, `patch-<alt>-to-<neu>.bsdiff`): gleicher Name =
/// gleicher Inhalt, also nicht noch einmal hochladen; nicht mehr gebrauchte werden aufgeräumt.
fn content_addressed(name: &str) -> bool {
    name.starts_with("update-") || (name.starts_with("patch-") && name.ends_with(".bsdiff"))
}

/// Der ganze Ablauf ohne Cargo: Stand laden, `build` (bauen oder fertige Dateien), Manifest
/// ergänzen und signieren, hochladen.
/// Lädt eine Datei der Vorversion (URL → Bytes).
type Fetch<'a> = dyn Fn(&str) -> Result<Vec<u8>, String> + 'a;

pub fn execute(plan: &Plan, build: impl FnOnce() -> Result<Artifacts, String>) -> Result<Report, String> {
    let tag = plan.tag();
    let dry_run = match &plan.target {
        Target::Host { upload, .. } => !upload,
        Target::Static { run_upload, .. } => !run_upload,
    };
    let remote = match &plan.target {
        Target::Host { host, .. } => remote_github(plan, host.as_ref(), dry_run)?,
        Target::Static { feed_url, .. } => remote_static(plan, feed_url)?,
    };
    let (layout, fetch): (Layout, Box<Fetch<'_>>) = match &plan.target {
        Target::Host { host, .. } => (Layout::Flat(host.download_base(&tag)), Box::new(|u: &str| host.fetch(u))),
        Target::Static { .. } => {
            (Layout::Dirs, Box::new(|u: &str| github::http_get(u)?.ok_or_else(|| format!("{u}: nicht gefunden"))))
        }
    };

    let arts = build()?;
    let _ = fs::remove_dir_all(&plan.out);
    fs::create_dir_all(&plan.out).map_err(|e| format!("{}: {e}", plan.out.display()))?;

    let now = rfc3339(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
    let mut m = remote.base.clone().unwrap_or_else(|| Manifest {
        format: FORMAT,
        app_id: plan.app_id.clone(),
        version: plan.version.clone(),
        pub_date: now,
        notes: String::new(),
        bundle: String::new(),
        files: Vec::new(),
        installers: Default::default(),
    });
    if let Some(n) = &plan.notes {
        m.notes = n.clone();
    } else if m.notes.is_empty()
        && let Some(r) = &remote.release
    {
        m.notes = r.body.trim().to_string();
    }
    let mut touched = remote.base.is_none(); // ein neues Manifest wird immer geschrieben
    let mut delta = None;
    if let Some(app) = &arts.app {
        let (bundle_name, files, sizes) =
            release::bundle_entries(app, remote.prev.as_ref(), &plan.out, &layout, &fetch)?;
        m.bundle = bundle_name;
        m.files = files;
        delta = Some(sizes);
        touched = true;
    }
    if let Some(inst) = &arts.installer {
        let (platform, entry) = release::copy_installer(&plan.out, inst, None, &plan.version, false, &layout)?;
        m.installers.insert(platform, entry);
        touched = true;
    }
    // Downloads für Menschen: nur bei GitHub Teil des Releases (beim eigenen Host Sache des Hosts).
    let mut extra = Vec::new();
    if matches!(plan.target, Target::Host { .. }) {
        for d in &arts.downloads {
            let name = release::url_safe_name(d.file_name().and_then(|n| n.to_str()).unwrap_or("download"));
            fs::copy(d, plan.out.join(&name)).map_err(|e| format!("{}: {e}", d.display()))?;
            extra.push(name);
        }
    }
    if touched {
        release::write_signed(&plan.out, &m, &plan.key)?;
    }

    let mut report = Report {
        manifest: touched.then(|| m.clone()),
        uploaded: Vec::new(),
        skipped: Vec::new(),
        deleted: Vec::new(),
        published: false,
        delta,
        prev_version: remote.prev.as_ref().filter(|p| !p.is_empty()).map(|p| p.version.clone()),
    };
    match &plan.target {
        Target::Host { host, upload: true } => {
            upload_release(plan, host.as_ref(), remote.release, &m, touched, &mut report)?
        }
        Target::Host { upload: false, .. } => {}
        Target::Static { upload: Some(cmd), run_upload: true, .. } => run_upload_hook(cmd, &plan.out)?,
        Target::Static { .. } => {}
    }
    Ok(report)
}

/// Dateien des Arbeitsordners ins Release: zuerst alles außer dem Manifest, dann das Manifest –
/// eine App sieht die neue Version erst, wenn alles da ist.
fn upload_release(
    plan: &Plan,
    host: &dyn Host,
    existing: Option<Release>,
    m: &Manifest,
    touched: bool,
    report: &mut Report,
) -> Result<(), String> {
    let tag = plan.tag();
    let rel = match existing {
        Some(r) => r,
        None => {
            println!("Release {tag} anlegen (Entwurf) auf {} …", host.label());
            host.create_release(&tag, &format!("{} {}", plan.name, plan.version), &m.notes, plan.prerelease())?
        }
    };
    let mut names: Vec<String> = fs::read_dir(&plan.out)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort_by_key(|n| (n.starts_with("manifest.json"), n.clone()));
    for name in &names {
        let path = plan.out.join(name);
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if let Some(a) = rel.asset(name) {
            if content_addressed(name) && a.size == size {
                report.skipped.push(name.clone());
                continue;
            }
            host.delete_asset(&rel, a)?;
        }
        println!("  ↑ {name} ({})", format_bytes(size));
        host.upload(&rel, name, &path)?;
        report.uploaded.push(name.clone());
    }
    // Patches und Dateien, auf die das Manifest nicht mehr zeigt (z. B. aus einem abgebrochenen Lauf).
    if touched {
        let used: Vec<&str> = m
            .files
            .iter()
            .flat_map(|f| f.url.iter().map(String::as_str).chain(f.patches.iter().map(|p| p.url.as_str())))
            .collect();
        for a in rel.assets.iter().filter(|a| content_addressed(&a.name) && !names.contains(&a.name)) {
            if !used.iter().any(|u| u.rsplit('/').next() == Some(a.name.as_str())) {
                host.delete_asset(&rel, a)?;
                report.deleted.push(a.name.clone());
            }
        }
    }
    if !plan.draft && rel.draft {
        host.publish(&rel)?;
        report.published = true;
    }
    Ok(())
}

/// `upload = "rsync -a {dir}/ host:/srv/notes/"` – mit `sh -c` (Windows `cmd /C`); `{dir}` und
/// die Umgebung `VELT_RELEASE_DIR` sind der fertige Ordner.
fn run_upload_hook(cmd: &str, dir: &Path) -> Result<(), String> {
    let d = dir.display().to_string();
    let line = cmd.replace("{dir}", &d);
    println!("Hochladen: {line}");
    let mut c = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", &line]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", &line]);
        c
    };
    let ok = c.env("VELT_RELEASE_DIR", &d).status().is_ok_and(|s| s.success());
    if ok { Ok(()) } else { Err(format!("Upload-Befehl fehlgeschlagen: {line}")) }
}

fn print_report(plan: &Plan, r: &Report, dry_run: bool) {
    println!();
    let tag = plan.tag();
    match &plan.target {
        Target::Host { host, upload } => {
            if *upload {
                let state = if r.published {
                    "veröffentlicht"
                } else if plan.draft {
                    "Entwurf (für Apps noch unsichtbar)"
                } else {
                    "aktualisiert"
                };
                println!("✓ {} {} auf {}: Release {tag} {state}", plan.name, plan.version, host.label());
                println!(
                    "  {} hochgeladen, {} schon da, {} aufgeräumt",
                    r.uploaded.len(),
                    r.skipped.len(),
                    r.deleted.len()
                );
                if plan.draft {
                    println!("  Veröffentlichen, wenn alle Systeme fertig sind: gh release edit {tag} --draft=false");
                }
            } else {
                println!("✓ Probelauf ({}) – nichts hochgeladen. Für das Release {tag}:", host.label());
                println!("  {}", plan.out.display());
            }
        }
        Target::Static { feed_url, upload, .. } => {
            println!("✓ {} {}: Release-Ordner {}", plan.name, plan.version, plan.out.display());
            if upload.is_none() || dry_run {
                let base = feed_url.rsplit_once('/').map_or(feed_url.as_str(), |(b, _)| b);
                println!("  Hochladen: den Inhalt dieses Ordners nach {base}/ – Dateien ergänzen, nichts löschen;");
                println!("  manifest.json und manifest.json.sig zuletzt (oder upload = \"…\" in der Cargo.toml).");
            }
        }
    }
    if let Some((full, delta)) = r.delta {
        match &r.prev_version {
            Some(v) => {
                let saved = if full > 0 { 100.0 * (1.0 - delta as f64 / full as f64) } else { 0.0 };
                println!(
                    "  macOS: {} – Delta von {v}: {} ({saved:.1} % gespart)",
                    format_bytes(full),
                    format_bytes(delta)
                );
            }
            None => println!("  macOS: {} (keine Vorversion – ganze Dateien)", format_bytes(full)),
        }
    }
    if let Some(m) = &r.manifest {
        for (p, i) in &m.installers {
            println!("  {p}: {} ({})", i.url.rsplit('/').next().unwrap_or(&i.url), format_bytes(i.size));
        }
        println!("  Manifest signiert (Ed25519), Feed: {}", feed_hint(plan));
    }
}

fn feed_hint(plan: &Plan) -> String {
    match &plan.target {
        Target::Host { host, .. } => {
            let base = host.download_base("TAG");
            base.trim_end_matches("/download/TAG").to_string() + "/latest/download/manifest.json"
        }
        Target::Static { feed_url, .. } => feed_url.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("velt-publish-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Ein `.app` mit großem Programm (damit sich ein Patch lohnt), Info.plist und einer
    /// unveränderten Ressource.
    fn app(dir: &Path, version: &str, program: &[u8]) -> PathBuf {
        let app = dir.join(format!("{version}/Notes.app"));
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        fs::write(app.join("Contents/MacOS/notes"), program).unwrap();
        fs::write(app.join("Contents/Resources/icon.txt"), b"unverandert").unwrap();
        fs::write(
            app.join("Contents/Info.plist"),
            format!(
                "<plist><dict><key>CFBundleIdentifier</key><string>com.example.notes</string>\
                 <key>CFBundleShortVersionString</key><string>{version}</string></dict></plist>"
            ),
        )
        .unwrap();
        app
    }

    fn program(seed: u8) -> Vec<u8> {
        let mut v: Vec<u8> = (0..200_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        v[1000] = seed;
        v[150_000] = seed;
        v
    }

    fn plan(version: &str, target: Target, out: &Path, draft: bool) -> Plan {
        Plan {
            app_id: "com.example.notes".into(),
            name: "Notes".into(),
            version: version.into(),
            notes: Some(format!("Neu in {version}")),
            draft,
            key: SigningKey::from_seed([11; 32]),
            target,
            out: out.join(format!("publish-{version}")),
        }
    }

    fn mirror_target(root: &Path) -> Target {
        Target::Host { host: Box::new(Mirror::new(root).unwrap()), upload: true }
    }

    fn arts(
        app: Option<PathBuf>,
        installer: Option<PathBuf>,
        downloads: Vec<PathBuf>,
    ) -> impl FnOnce() -> Result<Artifacts, String> {
        move || Ok(Artifacts { app, installer, downloads })
    }

    /// Wie die App: Manifest über `latest`, Signatur prüfen.
    fn latest_manifest(root: &Path) -> Manifest {
        let dir = root.join("releases/latest/download");
        let json = fs::read(dir.join("manifest.json")).unwrap();
        let sig = fs::read(dir.join("manifest.json.sig")).unwrap();
        SigningKey::from_seed([11; 32]).public_key().verify(&json, &sig).expect("gültig signiert");
        Manifest::parse(&json).unwrap()
    }

    /// Der ganze Weg wie im erzeugten Workflow, gegen einen lokalen Ordner mit GitHubs Aufbau:
    /// v1.0.0 veröffentlichen; v1.1.0 als Entwurf von „macOS“ (Delta gegen v1.0.0, die Vorversion
    /// kommt aus dem Release), „Windows“ ergänzt den Installer im selben Manifest, „Linux“ lädt nur
    /// ein Paket hoch, dann veröffentlichen – und eine installierte v1.0.0 holt sich v1.1.0 über
    /// `releases/latest/download/manifest.json`.
    #[test]
    fn github_flow_end_to_end_against_a_local_mirror() {
        let d = tmp("e2e");
        let gh = d.join("gh");
        let v1 = app(&d, "1.0.0", &program(1));
        let v2 = app(&d, "1.1.0", &program(2));

        // v1.0.0: ein Lauf, sofort veröffentlicht.
        let r = execute(&plan("1.0.0", mirror_target(&gh), &d, false), arts(Some(v1.clone()), None, vec![])).unwrap();
        assert!(r.published && r.prev_version.is_none());
        assert_eq!(latest_manifest(&gh).version, "1.0.0");

        // v1.1.0, macOS: Entwurf – die Apps sehen weiter v1.0.0.
        let dmg = d.join("Notes-1.1.0.dmg");
        fs::write(&dmg, b"dmg").unwrap();
        let r = execute(&plan("1.1.0", mirror_target(&gh), &d, true), arts(Some(v2.clone()), None, vec![dmg])).unwrap();
        assert!(!r.published);
        assert_eq!(r.prev_version.as_deref(), Some("1.0.0"));
        let (full, delta) = r.delta.unwrap();
        assert!(delta < full / 4, "Delta {delta} statt {full}");
        assert_eq!(latest_manifest(&gh).version, "1.0.0", "Entwurf ist unsichtbar");
        let tag_dir = gh.canonicalize().unwrap().join("releases/download/v1.1.0");
        assert!(tag_dir.join("Notes-1.1.0.dmg").is_file());

        // Windows: Installer ins selbe Manifest (Signatur geprüft, ergänzt, neu signiert).
        let setup = d.join("Notes-1.1.0-windows-x64-setup.exe");
        fs::write(&setup, b"MZ setup 1.1.0").unwrap();
        let r = execute(&plan("1.1.0", mirror_target(&gh), &d, true), arts(None, Some(setup), vec![])).unwrap();
        let m = r.manifest.unwrap();
        assert!(m.has_bundle(), "macOS-Teil bleibt");
        assert_eq!(m.notes, "Neu in 1.1.0");
        let inst = m.installer("windows-x86_64").unwrap();
        let base = github::path_to_file_url(&tag_dir);
        assert_eq!(inst.url, format!("{base}/Notes-1.1.0-windows-x64-setup.exe"));

        // Linux: nur ein Paket, das Manifest bleibt, wie es ist.
        let deb = d.join("notes_1.1.0_amd64.deb");
        fs::write(&deb, b"deb").unwrap();
        let before = fs::read(tag_dir.join("manifest.json")).unwrap();
        let r = execute(&plan("1.1.0", mirror_target(&gh), &d, false), arts(None, None, vec![deb])).unwrap();
        assert!(r.manifest.is_none() && r.published);
        assert_eq!(fs::read(tag_dir.join("manifest.json")).unwrap(), before);

        // Was die App liest: absolute URLs genau dieses Tags, flache Namen.
        let m = latest_manifest(&gh);
        assert_eq!(m.version, "1.1.0");
        for f in m.files.iter().filter(|f| f.kind == velt_update::EntryKind::File) {
            let url = f.url.as_deref().unwrap();
            assert!(url.starts_with(&format!("{base}/update-")), "{url}");
            for p in &f.patches {
                assert!(p.url.starts_with(&format!("{base}/patch-")), "{}", p.url);
            }
        }
        let names: BTreeMap<String, ()> =
            fs::read_dir(&tag_dir).unwrap().flatten().map(|e| (e.file_name().into_string().unwrap(), ())).collect();
        assert!(names.keys().all(|n| !n.contains('/')), "flach");

        // Eine installierte v1.0.0 aktualisiert sich (Patch für das Programm, Rest geklont).
        let installed = d.join("Apps/Notes.app");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        velt_update::copy_tree(&v1, &installed).unwrap();
        let feed = github::path_to_file_url(&gh.canonicalize().unwrap().join("releases/latest/download/manifest.json"));
        let mut cfg =
            velt_update::Config::new("com.example.notes", "1.0.0", feed, SigningKey::from_seed([11; 32]).public_key());
        cfg.bundle_path = Some(installed.clone());
        cfg.state_dir = Some(d.join("state"));
        cfg.verify_codesign = false;
        cfg.relaunch = false;
        let up = velt_update::Updater::new(cfg);
        let info = up.check().unwrap().expect("Update auf 1.1.0");
        assert_eq!((info.version.as_str(), info.notes.as_str()), ("1.1.0", "Neu in 1.1.0"));
        let staged = up.download(&info, |_| {}).unwrap();
        assert!(staged.stats.patched >= 1, "{:?}", staged.stats); // das Programm als Patch
        assert!(staged.stats.reused >= 1, "{:?}", staged.stats);
        staged.install().unwrap();
        assert_eq!(fs::read(installed.join("Contents/MacOS/notes")).unwrap(), program(2));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn rerun_skips_known_files_and_cleans_up_stale_ones() {
        let d = tmp("rerun");
        let gh = d.join("gh");
        let v1 = app(&d, "1.0.0", &program(1));
        execute(&plan("1.0.0", mirror_target(&gh), &d, true), arts(Some(v1), None, vec![])).unwrap();
        // Zweiter Lauf mit anderem Programm (nicht reproduzierbarer Build): altes update-… verschwindet.
        let v1b = app(&d.join("b"), "1.0.0", &program(9));
        let r = execute(&plan("1.0.0", mirror_target(&gh), &d, false), arts(Some(v1b), None, vec![])).unwrap();
        assert_eq!(r.deleted.len(), 1, "{r:?}");
        assert!(r.deleted[0].starts_with("update-"));
        assert!(r.skipped.iter().all(|n| n.starts_with("update-")) && r.skipped.len() == 2, "{r:?}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn refuses_foreign_manifests_and_wrong_versions() {
        let d = tmp("foreign");
        let gh = d.join("gh");
        let v1 = app(&d, "1.0.0", &program(1));
        execute(&plan("1.0.0", mirror_target(&gh), &d, true), arts(Some(v1.clone()), None, vec![])).unwrap();
        // Anderer Schlüssel: das vorhandene Manifest wird nicht überschrieben.
        let mut p = plan("1.0.0", mirror_target(&gh), &d, true);
        p.key = SigningKey::from_seed([12; 32]);
        let e = execute(&p, arts(Some(v1.clone()), None, vec![])).unwrap_err();
        assert!(e.contains("Signatur"), "{e}");
        // Installer mit falscher Version im Namen.
        let setup = d.join("Notes-0.9.0-windows-x64-setup.exe");
        fs::write(&setup, b"MZ").unwrap();
        let e = execute(&plan("1.0.0", mirror_target(&gh), &d, true), arts(None, Some(setup), vec![])).unwrap_err();
        assert!(e.contains("1.0.0"), "{e}");
        fs::remove_dir_all(&d).unwrap();
    }

    /// Eigener Host (`url = …`): klassisches Layout, die Vorversion kommt vom Feed selbst.
    #[test]
    fn static_feed_takes_the_previous_version_from_the_feed() {
        let d = tmp("static");
        let feed_dir = d.join("feed");
        fs::create_dir_all(&feed_dir).unwrap();
        let feed_url = github::path_to_file_url(&feed_dir.join("manifest.json"));
        let target = || Target::Static { feed_url: feed_url.clone(), upload: None, run_upload: true };
        let upload = |out: &Path| {
            // „Hochladen“ wie rsync -a ohne --delete.
            for e in walk(out) {
                let rel = e.strip_prefix(out).unwrap();
                let dst = feed_dir.join(rel);
                fs::create_dir_all(dst.parent().unwrap()).unwrap();
                fs::copy(&e, dst).unwrap();
            }
        };
        let v1 = app(&d, "1.0.0", &program(1));
        let p = plan("1.0.0", target(), &d, false);
        execute(&p, arts(Some(v1), None, vec![])).unwrap();
        upload(&p.out);
        let v2 = app(&d, "1.1.0", &program(2));
        let p = plan("1.1.0", target(), &d, false);
        let r = execute(&p, arts(Some(v2), None, vec![])).unwrap();
        assert_eq!(r.prev_version.as_deref(), Some("1.0.0"));
        let m = r.manifest.unwrap();
        assert!(m.files.iter().any(|f| f.patches.iter().any(|p| p.url.starts_with("patches/"))));
        assert!(m.files.iter().filter_map(|f| f.url.as_deref()).all(|u| u.starts_with("files/")));
        upload(&p.out);
        // Ein älterer Stand als der Feed wird abgelehnt.
        let v0 = app(&d.join("alt"), "0.9.0", &program(3));
        let e = execute(&plan("0.9.0", target(), &d, false), arts(Some(v0), None, vec![])).unwrap_err();
        assert!(e.contains("1.1.0"), "{e}");
        fs::remove_dir_all(&d).unwrap();
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { out.extend(walk(&p)) } else { out.push(p) }
        }
        out
    }

    #[test]
    fn args_and_tags() {
        let a = Args::parse(&["--dry-run".into(), "--notes".into(), "Hallo".into(), "--dmg".into()]);
        // `--dmg` gibt es nur auf macOS – anderswo lehnt `velt bundle` es ab.
        if cfg!(target_os = "macos") {
            let a = a.unwrap();
            assert!(a.dry_run && !a.draft);
            assert_eq!((a.notes.as_deref(), a.bundle.as_slice()), (Some("Hallo"), &["--dmg".to_string()][..]));
        }
        assert!(Args::parse(&["--update-url".into(), "https://x".into()]).unwrap_err().contains("metadata"));
        assert!(Args::parse(&["--sing".into()]).is_err(), "Tippfehler fallen auf");
        assert!(check_ci_tag("1.1.0", Some("tag".into()), Some("v1.1.0".into())).is_ok());
        assert!(check_ci_tag("1.1.0", Some("branch".into()), Some("main".into())).is_ok());
        assert!(check_ci_tag("1.1.0", None, None).is_ok());
        let e = check_ci_tag("1.0.0", Some("tag".into()), Some("v1.1.0".into())).unwrap_err();
        assert!(e.contains("version = \"1.1.0\""), "{e}");
        assert!(content_addressed("update-abc") && content_addressed("patch-a-to-b.bsdiff"));
        assert!(!content_addressed("Notes-1.0.0.dmg") && !content_addressed("manifest.json"));
    }

    #[test]
    fn signing_key_sources() {
        let d = tmp("key");
        fs::create_dir_all(d.join("keys")).unwrap();
        let k = SigningKey::from_seed([5; 32]);
        fs::write(d.join("keys/velt-signing.key"), k.to_key_file("x")).unwrap();
        // Ohne --key und ohne VELT_SIGNING_KEY: der Ordner (Test ändert die Umgebung nicht).
        if std::env::var("VELT_SIGNING_KEY").is_err() {
            assert_eq!(signing_key(None, std::slice::from_ref(&d)).unwrap().public_key(), k.public_key());
            assert!(signing_key(None, &[d.join("leer")]).err().unwrap().contains("VELT_SIGNING_KEY"));
        }
        let f = d.join("keys/velt-signing.key");
        assert_eq!(signing_key(Some(&f), &[]).unwrap().public_key(), k.public_key());
        fs::remove_dir_all(&d).unwrap();
    }
}
