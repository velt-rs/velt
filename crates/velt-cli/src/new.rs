//! `velt new <name>` – legt ein Projekt an, das sofort baut und startet (`cargo run`):
//!
//! - **Woher kommt `velt`?** Nach dem crates.io-Release einfach `velt = "0.2"` (Vorgabe). Davor –
//!   oder zum Arbeiten an Velt selbst – ein lokaler Checkout oder Git:
//!   `--velt-path <ordner>`, `--velt-git <url> [--velt-branch|--velt-tag|--velt-rev …]`,
//!   `--velt-version <anforderung>` oder `VELT_SOURCE=path:<ordner> | git:<url>[#tag=v0.2.0] | crates[:0.2]`.
//! - Funktioniert in jedem Ordner, auch in fremden Cargo-Workspaces (dann eigenständig).
//! - Schreibt Cargo.toml, `src/main.rs`, README.md, .gitignore und alle Projekt-Extras
//!   (`templates/project-extras/`, siehe [`crate::extras`]: AGENTS.md, CLAUDE.md, .mcp.json,
//!   CI-Workflow, Dev Container) und legt ein Git-Repo an, wenn es git gibt.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{extras, plugin, registry};

pub const TEMPLATES: [&str; 4] = ["minimal", "dashboard", "ai-chat", "plugin"];

/// Umgebungsvariable mit der `velt`-Quelle für neue Projekte (siehe Moduldoku).
pub const SOURCE_ENV: &str = "VELT_SOURCE";

/// Namen, die mit Velt selbst kollidieren (Paket hinge von sich selbst ab) oder die Rust reserviert.
const RESERVED: [&str; 15] = [
    "velt",
    "velt-build",
    "velt-core",
    "velt-ui",
    "velt-kit",
    "velt-shell",
    "velt-render",
    "velt-text",
    "velt-update",
    "velt-cli",
    "std",
    "core",
    "alloc",
    "test",
    "proc_macro",
];

/// Woher ein neues Projekt die Crate `velt` bezieht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VeltSource {
    /// crates.io mit Versionsanforderung, z. B. `0.2`.
    Crates(String),
    /// Lokaler Checkout: Ordner der Crate `velt` (`…/crates/velt`), absolut.
    Path(PathBuf),
    /// Git-Repository (das ganze Velt-Repo; Cargo findet die Crate darin selbst).
    Git { url: String, reference: Option<GitRef> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitRef {
    Branch(String),
    Tag(String),
    Rev(String),
}

/// Versionsanforderung passend zu dieser CLI: `0.2.0` → `0.2`, Vorabversionen genau (`0.2.0-rc.1`).
pub fn version_req(version: &str) -> String {
    if version.contains('-') {
        return version.to_string();
    }
    let mut parts = version.split('.');
    match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) => format!("{major}.{minor}"),
        _ => version.to_string(),
    }
}

pub fn default_req() -> String {
    version_req(env!("CARGO_PKG_VERSION"))
}

/// velt-build erscheint mit Velt 0.2 auf crates.io; davor gibt es kein Paket, das `velt-build =
/// "0.1"` erfüllt. Bis zum Release legt eine CLI aus dem Checkout (Version 0.1.x) mit crates.io als
/// Quelle deshalb kein build.rs an.
const VELT_BUILD_SINCE: (u64, u64) = (0, 2);

/// Kann die Anforderung `req` (`0.2`, `=0.2.1`, `^1`, `0`) eine velt-build-Version treffen?
/// Was sich nicht lesen lässt, zählt als ja.
fn crates_has_velt_build(req: &str) -> bool {
    let first = req.split(',').next().unwrap_or("").trim().trim_start_matches(['=', '^', '~', '>', ' ']);
    let mut parts = first.split('.').map(|p| p.trim().parse::<u64>());
    match (parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor))) => (major, minor) >= VELT_BUILD_SINCE,
        _ => true,
    }
}

impl VeltSource {
    /// Liest `VELT_SOURCE`: `crates`, `crates:<anf>`, `path:<ordner>`, `git:<url>[#branch=…|#tag=…|#rev=…]`.
    pub fn parse(spec: &str, cwd: &Path) -> Result<VeltSource, String> {
        let spec = spec.trim();
        let (kind, rest) = spec.split_once(':').unwrap_or((spec, ""));
        match kind {
            "crates" | "crates.io" | "crates-io" | "version" => {
                Ok(VeltSource::Crates(if rest.trim().is_empty() { default_req() } else { rest.trim().to_string() }))
            }
            "path" if !rest.is_empty() => Ok(VeltSource::Path(velt_crate_dir(Path::new(rest), cwd)?)),
            "git" if !rest.is_empty() => {
                let (url, fragment) = rest.split_once('#').unwrap_or((rest, ""));
                let reference = match fragment.split_once('=') {
                    _ if fragment.is_empty() => None,
                    Some(("branch", v)) => Some(GitRef::Branch(v.to_string())),
                    Some(("tag", v)) => Some(GitRef::Tag(v.to_string())),
                    Some(("rev", v)) => Some(GitRef::Rev(v.to_string())),
                    Some((other, _)) => {
                        return Err(format!("{SOURCE_ENV}: unbekannt `#{other}=` (branch, tag oder rev)"));
                    }
                    // Nur `#abc123`: sieht es aus wie ein Commit, ist es eine rev, sonst ein Branch.
                    None if (7..=40).contains(&fragment.len()) && fragment.bytes().all(|b| b.is_ascii_hexdigit()) => {
                        Some(GitRef::Rev(fragment.to_string()))
                    }
                    None => Some(GitRef::Branch(fragment.to_string())),
                };
                Ok(VeltSource::Git { url: url.to_string(), reference })
            }
            _ => Err(format!(
                "{SOURCE_ENV}='{spec}' nicht verstanden – erlaubt: crates, crates:0.2, path:<ordner>, git:<url>[#tag=v0.2.0]"
            )),
        }
    }

    /// `velt = …` für ein App-Projekt.
    pub fn app_dep(&self) -> String {
        match self {
            VeltSource::Crates(req) => format!("velt = {}", toml_str(req)),
            _ => format!("velt = {{ {} }}", self.location()),
        }
    }

    /// `velt-build = …` für `[build-dependencies]`: Icon und Versionsinfo der Windows-`.exe`.
    /// `None` bei einem lokalen Checkout ohne `crates/velt-build` (älter als dieses velt) und bei
    /// einer crates.io-Anforderung, die keine veröffentlichte velt-build-Version treffen kann.
    pub fn build_dep(&self) -> Option<String> {
        match self {
            VeltSource::Crates(req) => crates_has_velt_build(req).then(|| format!("velt-build = {}", toml_str(req))),
            VeltSource::Path(p) => {
                let dir = p.parent()?.join("velt-build");
                dir.join("Cargo.toml")
                    .is_file()
                    .then(|| format!("velt-build = {{ path = {} }}", toml_str(&path_for_toml(&dir))))
            }
            VeltSource::Git { .. } => Some(format!("velt-build = {{ {} }}", self.location())),
        }
    }

    /// `path = "…"` bzw. `git = "…", tag = "…"` (leer bei crates.io).
    pub fn location(&self) -> String {
        match self {
            VeltSource::Crates(_) => String::new(),
            VeltSource::Path(p) => format!("path = {}", toml_str(&path_for_toml(p))),
            VeltSource::Git { url, reference } => {
                let r = match reference {
                    None => String::new(),
                    Some(GitRef::Branch(b)) => format!(", branch = {}", toml_str(b)),
                    Some(GitRef::Tag(t)) => format!(", tag = {}", toml_str(t)),
                    Some(GitRef::Rev(r)) => format!(", rev = {}", toml_str(r)),
                };
                format!("git = {}{r}", toml_str(url))
            }
        }
    }

    /// Versionsanforderung für Abhängigkeiten, die auch auf crates.io gelten müssen (Plugins).
    pub fn version_req(&self) -> String {
        match self {
            VeltSource::Crates(req) => req.clone(),
            _ => default_req(),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            VeltSource::Crates(req) => format!("crates.io (velt = \"{req}\")"),
            VeltSource::Path(p) => format!("lokaler Checkout {}", p.display()),
            VeltSource::Git { url, reference } => match reference {
                None => format!("Git {url}"),
                Some(GitRef::Branch(b)) => format!("Git {url} (Branch {b})"),
                Some(GitRef::Tag(t)) => format!("Git {url} (Tag {t})"),
                Some(GitRef::Rev(r)) => format!("Git {url} (Commit {r})"),
            },
        }
    }
}

/// TOML-Basisstring mit Escapes.
pub fn toml_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Pfad für Cargo.toml – unter Windows mit `/` statt `\` (versteht Cargo dort auch) und ohne `\\?\`.
fn path_for_toml(p: &Path) -> String {
    windows_path_for_toml(&p.to_string_lossy(), cfg!(windows))
}

fn windows_path_for_toml(s: &str, windows: bool) -> String {
    if !windows {
        return s.to_string();
    }
    let s = s.strip_prefix(r"\\?\").filter(|rest| rest.as_bytes().get(1) == Some(&b':')).unwrap_or(s);
    s.replace('\\', "/")
}

/// `name = "…"` aus dem `[package]`-Abschnitt einer Cargo.toml.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_pkg = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_pkg = line == "[package]";
        } else if in_pkg && let Some(rest) = line.strip_prefix("name") {
            let value = rest.trim_start().strip_prefix('=')?.trim();
            return value.strip_prefix('"').and_then(|v| v.split('"').next()).map(str::to_string);
        }
    }
    None
}

fn is_velt_crate(dir: &Path) -> bool {
    fs::read_to_string(dir.join("Cargo.toml")).ok().and_then(|m| package_name(&m)).as_deref() == Some("velt")
}

/// Ordner der Crate `velt` aus einer Angabe: die Crate selbst oder die Wurzel eines Checkouts.
pub fn velt_crate_dir(given: &Path, cwd: &Path) -> Result<PathBuf, String> {
    let expanded = match given.to_str().and_then(|s| s.strip_prefix("~/")) {
        Some(rest) => home_dir().map(|h| h.join(rest)).unwrap_or_else(|| given.to_path_buf()),
        None => given.to_path_buf(),
    };
    let abs = if expanded.is_absolute() { expanded } else { cwd.join(expanded) };
    let dir = [abs.clone(), abs.join("crates").join("velt")].into_iter().find(|d| is_velt_crate(d)).ok_or_else(|| {
        format!(
            "Kein Velt-Checkout unter {} – erwartet wird die Wurzel des Repos (mit crates/velt) oder crates/velt selbst",
            abs.display()
        )
    })?;
    Ok(fs::canonicalize(&dir).unwrap_or(dir))
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).filter(|h| !h.is_empty()).map(PathBuf::from)
}

/// Liegt `start` (oder ein Elternordner) in einem Velt-Checkout? Dann dessen `crates/velt`.
fn checkout_above(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|a| a.join("crates").join("velt"))
        .find(|d| is_velt_crate(d))
        .map(|d| fs::canonicalize(&d).unwrap_or(d))
}

/// Ergebnis der Quellen-Auswahl.
#[derive(Debug, PartialEq, Eq)]
pub struct Resolved {
    pub source: VeltSource,
    /// Woher die Wahl kommt (für die Ausgabe).
    pub origin: String,
    pub note: Option<String>,
}

/// Reihenfolge: Option > `VELT_SOURCE` > Velt-Checkout im aktuellen Ordner > Checkout, aus dem
/// diese CLI gebaut wurde (`install.sh --from-source`) > crates.io.
pub fn resolve_source(
    explicit: Option<VeltSource>,
    env_spec: Option<String>,
    cwd: &Path,
    built_from: Option<&str>,
) -> Result<Resolved, String> {
    if let Some(source) = explicit {
        return Ok(Resolved { source, origin: "per Option".into(), note: None });
    }
    if let Some(spec) = env_spec.filter(|s| !s.trim().is_empty()) {
        return Ok(Resolved {
            source: VeltSource::parse(&spec, cwd)?,
            origin: format!("aus {SOURCE_ENV}"),
            note: None,
        });
    }
    if let Some(dir) = checkout_above(cwd) {
        return Ok(Resolved { source: VeltSource::Path(dir), origin: "Velt-Checkout hier".into(), note: None });
    }
    let mut note = None;
    if let Some(checkout) = built_from.filter(|c| !c.is_empty()) {
        let dir = Path::new(checkout).join("crates").join("velt");
        if is_velt_crate(&dir) {
            return Ok(Resolved {
                source: VeltSource::Path(dir),
                origin: "Checkout dieser CLI (install.sh --from-source)".into(),
                note: None,
            });
        }
        note = Some(format!("Checkout {checkout} (install.sh --from-source) gibt es nicht mehr – nehme crates.io"));
    }
    Ok(Resolved { source: VeltSource::Crates(default_req()), origin: "Vorgabe".into(), note })
}

// ---------------------------------------------------------------- Argumente

#[derive(Debug, PartialEq, Eq)]
struct NewArgs {
    target: String,
    template: String,
    source: Option<VeltSource>,
    git: bool,
}

fn parse_args(args: &[String], cwd: &Path) -> Result<NewArgs, String> {
    let mut target: Option<String> = None;
    let mut template = "minimal".to_string();
    let mut path = None;
    let mut git_url = None;
    let mut git_ref = None;
    let mut version = None;
    let mut git = true;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        // `--flag=wert` und `--flag wert`
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (arg, None),
        };
        let mut value = || -> Result<String, String> {
            if let Some(v) = inline.clone() {
                return Ok(v);
            }
            i += 1;
            args.get(i).filter(|v| !v.starts_with('-')).cloned().ok_or_else(|| format!("`{flag}` braucht einen Wert"))
        };
        match flag {
            "--template" | "-t" => template = value()?,
            "--velt-path" => path = Some(value()?),
            "--velt-git" => git_url = Some(value()?),
            "--velt-branch" => git_ref = Some(GitRef::Branch(value()?)),
            "--velt-tag" => git_ref = Some(GitRef::Tag(value()?)),
            "--velt-rev" => git_ref = Some(GitRef::Rev(value()?)),
            "--velt-version" => version = Some(value()?),
            "--no-git" => git = false,
            f if f.starts_with('-') => {
                return Err(format!("Unbekannte Option '{f}' für `velt new` – Hilfe mit `velt new --help`"));
            }
            name if target.is_none() => target = Some(name.to_string()),
            extra => return Err(format!("Nur ein Projekt je Aufruf – '{extra}' ist zu viel")),
        }
        i += 1;
    }
    let target = target.ok_or("Bitte Projektnamen angeben: `velt new meine-app`")?;
    if !TEMPLATES.contains(&template.as_str()) {
        return Err(format!("Unbekanntes Template '{template}' (verfügbar: {})", TEMPLATES.join(", ")));
    }
    if [path.is_some(), git_url.is_some(), version.is_some()].iter().filter(|b| **b).count() > 1 {
        return Err("Nur eine Quelle: --velt-path, --velt-git oder --velt-version".into());
    }
    if git_ref.is_some() && git_url.is_none() {
        return Err("--velt-branch/--velt-tag/--velt-rev gehen nur zusammen mit --velt-git <url>".into());
    }
    let source = if let Some(p) = path {
        Some(VeltSource::Path(velt_crate_dir(Path::new(&p), cwd)?))
    } else if let Some(url) = git_url {
        Some(VeltSource::Git { url, reference: git_ref })
    } else {
        version.map(VeltSource::Crates)
    };
    Ok(NewArgs { target, template, source, git })
}

/// Cargo-Regeln: Kleinbuchstaben, Ziffern, `-`/`_`, beginnt mit einem Buchstaben.
fn check_name(name: &str, template: &str) -> Result<(), String> {
    let valid = name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !valid {
        let hint: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_string();
        return Err(format!(
            "Ungültiger Projektname '{name}': nur Kleinbuchstaben, Ziffern, - und _, beginnend mit einem Buchstaben{}",
            if hint.is_empty() { String::new() } else { format!(" – z. B. `velt new {hint}`") }
        ));
    }
    let effective = if template == "plugin" { plugin::crate_name(name) } else { name.to_string() };
    if RESERVED.contains(&effective.as_str()) || RESERVED.contains(&name) {
        return Err(format!(
            "Der Name '{effective}' ist reserviert (Velt selbst bzw. Rust) – bitte einen anderen wählen"
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------- Workspace

/// Wie liegt das neue Projekt zu einem übergeordneten Cargo-Workspace?
#[derive(Debug, PartialEq, Eq)]
pub enum Workspace {
    /// Kein Workspace darüber.
    None,
    /// Workspace darüber, das Projekt gehört nicht dazu → eigenes `[workspace]`, sonst bricht Cargo ab
    /// („current package believes it's in a workspace when it's not“).
    Foreign(PathBuf),
    /// Die `members` des Workspace schließen das Projekt ein (z. B. `examples/*` im Velt-Repo).
    Member(PathBuf),
}

pub fn workspace_situation(dir: &Path) -> Workspace {
    for ancestor in dir.ancestors().skip(1) {
        let Ok(manifest) = fs::read_to_string(ancestor.join("Cargo.toml")) else { continue };
        if !manifest.lines().any(|l| l.trim_start().starts_with("[workspace")) {
            continue;
        }
        let rel = dir.strip_prefix(ancestor).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        return if members_include(&manifest, &rel) {
            Workspace::Member(ancestor.to_path_buf())
        } else {
            Workspace::Foreign(ancestor.to_path_buf())
        };
    }
    Workspace::None
}

/// Einfache Auswertung von `members = [...]`: exakter Pfad oder `ordner/*`.
fn members_include(manifest: &str, rel: &str) -> bool {
    let Some(start) = manifest.find("members") else { return false };
    let rest = &manifest[start..];
    let (Some(open), Some(close)) = (rest.find('['), rest.find(']')) else { return false };
    if close < open {
        return false;
    }
    let parent = rel.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
    rest[open + 1..close].split(',').map(|m| m.trim().trim_matches(|c| c == '"' || c == '\'')).any(|m| {
        m == rel
            || m.strip_suffix("/*").is_some_and(|p| p == parent && !parent.is_empty())
            || (m == "*" && parent.is_empty())
    })
}

// ---------------------------------------------------------------- Dateien

const APP_GITIGNORE: &str =
    "/target\n/dist\n# update signing key (`velt keygen`) – never commit it\n/keys\n*.key\n.DS_Store\n";

const PROFILES: &str = r#"
# Fast first build and dev loop: everything at opt-level 0, only the glyph rasterizer gets level 1.
[profile.dev]
opt-level = 0
debug = "line-tables-only"

[profile.dev.package.swash]
opt-level = 1

[profile.release]
lto = "thin"
codegen-units = 4
strip = true
# "unwind": Velt catches panics in event handlers (error banner instead of a crash).
panic = "unwind"

# What `velt bundle` ships: whole-program LTO, about 15 % smaller and 8 % fewer instructions per
# frame than release, but about three times the build time. `cargo build --release` stays quick.
[profile.dist]
inherits = "release"
lto = "fat"
codegen-units = 1
"#;

pub fn app_cargo_toml(name: &str, source: &VeltSource, ws: &Workspace) -> String {
    // Dev-Dependency: dieselbe Quelle, dazu `testing` für tests/ui.rs (velt::testing).
    let at =
        if let VeltSource::Crates(req) = source { format!("version = {}", toml_str(req)) } else { source.location() };
    let mut out = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"{msrv}\"\n\n\
         [dependencies]\n{dep}\n\n[dev-dependencies]\nvelt = {{ {at}, features = [\"testing\"] }}\n",
        msrv = env!("CARGO_PKG_RUST_VERSION"),
        dep = source.app_dep()
    );
    if let Some(build) = source.build_dep() {
        out.push_str(&format!(
            "\n# Windows: icon and version info in the .exe (build.rs)\n[build-dependencies]\n{build}\n"
        ));
    }
    match ws {
        // Profile gelten nur in der Workspace-Wurzel – im Mitglied wären sie wirkungslos (mit Warnung).
        Workspace::Member(_) => {}
        Workspace::None => out.push_str(PROFILES),
        Workspace::Foreign(root) => {
            out.push_str(PROFILES);
            out.push_str(&format!(
                "\n# Standalone project, although {} is a Cargo workspace.\n[workspace]\n",
                root.display()
            ));
        }
    }
    out
}

/// build.rs neuer Apps (englisch wie die übrigen Projektdateien): Icon und Versionsinfo der
/// Windows-`.exe` über velt-build; `velt bundle` reicht Name, Version und Icon durch.
pub const APP_BUILD_RS: &str = "\
// Windows: puts the app icon and version info into the .exe – `velt bundle` passes name, version
// and icon through. Does nothing on macOS and Linux.
fn main() {
    velt_build::windows_resources().compile();
}
";

/// README des neuen Projekts – englisch wie die Projekt-Extras (AGENTS.md, CI).
fn app_readme(name: &str, template: &str) -> String {
    format!(
        r#"# {name}

A desktop app built with [Velt]({home}) – GPU-native UI in pure Rust, no WebView.

## Run

```bash
cargo test         # create reference trees, commit tests/snapshots/ for CI
cargo run          # build and start (the first build takes a few minutes)
velt dev           # with hot reload: spacing, colors and texts change live
```

## Next steps

```bash
velt add command-palette            # ready-made components into src/components/ (all: velt list)
velt add kit                        # optional kit: menus, toasts, date pickers and tables
velt docs --search "modal form"     # the Velt guide, offline (chapters: velt docs)
cargo run -- --screenshot app.png   # render headless – also for UI tests in CI
velt bundle                         # package for this OS: .app/.dmg, .zip/installer, .tar.gz/.deb
velt doctor                         # check the system when something does not build
```

The code is in `src/main.rs` (template `{template}`). Coding agents start with `AGENTS.md`;
`.mcp.json` connects MCP clients such as Claude Code to `velt mcp`.
"#,
        home = env!("CARGO_PKG_HOMEPAGE"),
    )
}

/// Was `git init` ergeben hat.
#[derive(Debug, PartialEq, Eq)]
pub enum GitInit {
    Created,
    /// Ordner liegt schon in einem Repo (z. B. Monorepo) – wie `cargo new` kein eigenes.
    InsideRepo,
    /// git nicht installiert – still übersprungen.
    NoGit,
    Failed(String),
}

pub fn git_init(dir: &Path) -> GitInit {
    let inside = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match inside {
        Err(_) => return GitInit::NoGit,
        Ok(out) if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "true" => {
            return GitInit::InsideRepo;
        }
        Ok(_) => {}
    }
    match Command::new("git").args(["init", "-q"]).current_dir(dir).stdin(Stdio::null()).output() {
        Ok(out) if out.status.success() => GitInit::Created,
        Ok(out) => GitInit::Failed(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        Err(_) => GitInit::NoGit,
    }
}

/// Zielordner anlegen; ein vorhandener leerer Ordner ist in Ordnung. `true` = neu angelegt.
fn prepare_dir(dir: &Path) -> Result<bool, String> {
    if dir.exists() {
        let empty = fs::read_dir(dir).map(|mut rd| rd.next().is_none()).unwrap_or(false);
        if !dir.is_dir() || !empty {
            return Err(format!("Ordner '{}' existiert bereits und ist nicht leer", dir.display()));
        }
        return Ok(false);
    }
    fs::create_dir_all(dir).map_err(|e| format!("{} anlegen: {e}", dir.display()))?;
    Ok(true)
}

fn write(path: &Path, body: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{} anlegen: {e}", parent.display()))?;
    }
    fs::write(path, body).map_err(|e| format!("{} schreiben: {e}", path.display()))
}

/// Was ein fertig angelegtes Projekt ausmacht (für Ausgabe und Tests).
#[derive(Debug)]
pub struct Created {
    pub package: String,
    pub extras: extras::Applied,
    pub git: Option<GitInit>,
    pub workspace: Workspace,
}

/// Legt das Projekt in `dir` an (Ordner existiert und ist leer).
pub fn create_project(
    dir: &Path,
    name: &str,
    template: &str,
    source: &VeltSource,
    init_git: bool,
) -> Result<Created, String> {
    let abs = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let workspace = workspace_situation(&abs);
    let package = if template == "plugin" {
        let krate = plugin::create(dir, name, source)?;
        if let Workspace::Foreign(root) = &workspace {
            let manifest = dir.join("Cargo.toml");
            let text = fs::read_to_string(&manifest).map_err(|e| format!("{} lesen: {e}", manifest.display()))?;
            let standalone = format!(
                "{text}\n# Standalone package, although {} is a Cargo workspace.\n[workspace]\n",
                root.display()
            );
            write(&manifest, &standalone)?;
        }
        krate
    } else {
        write(&dir.join("Cargo.toml"), &app_cargo_toml(name, source, &workspace))?;
        if source.build_dep().is_some() {
            write(&dir.join("build.rs"), APP_BUILD_RS)?;
        }
        write(&dir.join("src/main.rs"), &registry::template_main_rs(name, template))?;
        write(&dir.join("README.md"), &app_readme(name, template))?;
        write(&dir.join(".gitignore"), APP_GITIGNORE)?;
        name.to_string()
    };
    let crate_name = package.replace('-', "_");
    let vars = extras::Vars {
        name,
        package_name: &package,
        crate_name: &crate_name,
        velt_version: env!("CARGO_PKG_VERSION"),
        template,
        run: if template == "plugin" { "cargo run --example demo" } else { "cargo run" },
    };
    let extras = extras::apply(dir, extras::EXTRAS, &vars)?;
    let git = init_git.then(|| git_init(dir));
    Ok(Created { package, extras, git, workspace })
}

pub fn cmd_new(args: &[String]) -> Result<(), String> {
    let cwd = env::current_dir().map_err(|e| format!("Aktueller Ordner: {e}"))?;
    let opts = parse_args(args, &cwd)?;
    let dir = PathBuf::from(&opts.target);
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or(opts.target.as_str()).to_string();
    check_name(&name, &opts.template)?;
    let resolved = resolve_source(opts.source, env::var(SOURCE_ENV).ok(), &cwd, option_env!("VELT_BUILD_CHECKOUT"))?;
    if let Some(note) = &resolved.note {
        eprintln!("Hinweis: {note}");
    }
    let fresh = prepare_dir(&dir)?;
    let created = match create_project(&dir, &name, &opts.template, &resolved.source, opts.git) {
        Ok(c) => c,
        Err(e) => {
            // Halbfertige Projekte nicht liegen lassen – aber nur, was wir selbst angelegt haben.
            if fresh {
                let _ = fs::remove_dir_all(&dir);
            }
            return Err(e);
        }
    };

    let shown = opts.target.as_str();
    if opts.template == "plugin" {
        println!("✓ UI-Paket '{}' angelegt in {shown}", created.package);
    } else {
        println!("✓ Projekt '{name}' angelegt in {shown} (Template {})", opts.template);
    }
    println!("  velt:    {} – {}", resolved.source.describe(), resolved.origin);
    match &created.workspace {
        Workspace::Foreign(root) => {
            println!("  Cargo:   eigenständig (eigenes [workspace], obwohl {} ein Workspace ist)", root.display())
        }
        Workspace::Member(root) => println!("  Cargo:   Mitglied des Workspace {}", root.display()),
        Workspace::None => {}
    }
    match &created.git {
        Some(GitInit::Created) => println!("  Git:     neues Repository angelegt"),
        Some(GitInit::InsideRepo) => {
            println!("  Git:     liegt in einem bestehenden Repository – kein eigenes angelegt")
        }
        Some(GitInit::Failed(e)) => {
            println!("  Git:     `git init` fehlgeschlagen ({e}) – Projekt ist trotzdem fertig")
        }
        Some(GitInit::NoGit) | None => {}
    }
    if !created.extras.written.is_empty() {
        println!("  Extras:  {}", created.extras.written.join(", "));
    }
    if !created.extras.skipped.is_empty() {
        eprintln!(
            "  ⚠ Extras übersprungen (gehören dem Template): {} – bitte aus templates/project-extras entfernen",
            created.extras.skipped.join(", ")
        );
    }
    println!();
    println!("Weiter:");
    println!("  cd {shown}");
    if opts.template == "plugin" {
        println!("  cargo run --example demo   # Komponente ansehen (erster Build: ein paar Minuten)");
        println!(
            "  cargo publish              # veröffentlichen → `velt add {}`",
            created.package.trim_start_matches("velt-")
        );
    } else {
        println!("  cargo test                 # tests/snapshots/ erzeugen und für CI einchecken");
        println!("  cargo run                  # bauen & starten (erster Build: ein paar Minuten)");
        println!("  velt dev                   # mit Hot-Reload");
    }
    Ok(())
}

pub fn print_help() {
    println!(
        r#"velt new <name> – neues Velt-Projekt anlegen, das sofort mit `cargo run` startet

OPTIONEN:
  --template <t>           minimal (Vorgabe) | dashboard | ai-chat | plugin
                           (plugin = eigenes UI-Paket `velt-<name>` zum Veröffentlichen)
  --velt-path <ordner>     velt aus einem lokalen Checkout (Repo-Wurzel oder crates/velt)
  --velt-git <url>         velt aus Git, optional --velt-branch <b> | --velt-tag <t> | --velt-rev <sha>
  --velt-version <anf>     velt von crates.io mit dieser Versionsanforderung (Vorgabe: {req})
  --no-git                 kein Git-Repository anlegen

UMGEBUNG:
  {SOURCE_ENV}=path:<ordner> | git:<url>[#tag=v0.2.0] | crates[:<anf>]
                           Quelle für alle neuen Projekte (Optionen haben Vorrang)

Ohne Angabe: Velt-Checkout im aktuellen Ordner, sonst der Checkout, aus dem diese CLI gebaut
wurde (`install.sh --from-source`), sonst crates.io (velt = "{req}").

Angelegt werden Cargo.toml, src/main.rs (plugin: src/lib.rs + examples/demo.rs), README.md,
.gitignore und die Projekt-Extras: AGENTS.md und CLAUDE.md für KI-Agents, .mcp.json (`velt mcp`),
.github/workflows/ci.yml (Linux, headless Screenshots) und .devcontainer/devcontainer.json;
dazu `git init`, wenn git installiert ist.

BEISPIELE:
  velt new notizen
  velt new crm --template dashboard
  velt new demo --velt-path ~/velt        # gegen einen lokalen Velt-Checkout"#,
        req = default_req(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> TempDir {
            let dir = env::temp_dir().join(format!("velt-new-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(fs::canonicalize(&dir).unwrap())
        }
        fn path(&self, rel: &str) -> PathBuf {
            self.0.join(rel)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Minimaler „Velt-Checkout“: `crates/velt` als gültige (leere) Crate namens `velt`.
    fn fake_checkout(root: &Path) -> PathBuf {
        let krate = root.join("crates/velt");
        fs::create_dir_all(krate.join("src")).unwrap();
        fs::write(krate.join("Cargo.toml"), "[package]\nname = \"velt\"\nversion = \"0.0.0\"\nedition = \"2024\"\n")
            .unwrap();
        fs::write(krate.join("src/lib.rs"), "").unwrap();
        let build = root.join("crates/velt-build");
        fs::create_dir_all(build.join("src")).unwrap();
        fs::write(
            build.join("Cargo.toml"),
            "[package]\nname = \"velt-build\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
        )
        .unwrap();
        fs::write(build.join("src/lib.rs"), "").unwrap();
        krate
    }

    #[test]
    fn version_requirement_follows_the_cli() {
        assert_eq!(version_req("0.2.0"), "0.2");
        assert_eq!(version_req("1.4.2"), "1.4");
        assert_eq!(version_req("0.2.0-rc.1"), "0.2.0-rc.1");
        assert_eq!(default_req(), version_req(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn toml_strings_and_windows_paths() {
        assert_eq!(toml_str(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(toml_str("x\ty"), "\"x\\u0009y\"");
        assert_eq!(windows_path_for_toml(r"C:\Users\ada\velt\crates\velt", true), "C:/Users/ada/velt/crates/velt");
        assert_eq!(windows_path_for_toml(r"\\?\C:\velt\crates\velt", true), "C:/velt/crates/velt");
        assert_eq!(windows_path_for_toml(r"/home/ada/a\b", false), r"/home/ada/a\b", "unter Unix ist \\ ein Zeichen");
        // Selbst ein `\` im Pfad (unter Unix ein normales Zeichen) ergibt gültiges TOML.
        if !cfg!(windows) {
            assert_eq!(VeltSource::Path(PathBuf::from(r"/x/a\b")).app_dep(), r#"velt = { path = "/x/a\\b" }"#);
        }
    }

    #[test]
    fn dependency_lines() {
        assert_eq!(VeltSource::Crates("0.2".into()).app_dep(), r#"velt = "0.2""#);
        assert_eq!(VeltSource::Path("/x/crates/velt".into()).app_dep(), r#"velt = { path = "/x/crates/velt" }"#);
        let git = VeltSource::Git {
            url: "https://example.org/velt.git".into(),
            reference: Some(GitRef::Tag("v0.2.0".into())),
        };
        assert_eq!(git.app_dep(), r#"velt = { git = "https://example.org/velt.git", tag = "v0.2.0" }"#);
        assert_eq!(VeltSource::Git { url: "u".into(), reference: None }.app_dep(), r#"velt = { git = "u" }"#);
        // velt-build kommt aus derselben Quelle; ein Checkout ohne crates/velt-build bekommt keinen.
        assert_eq!(
            git.build_dep().unwrap(),
            r#"velt-build = { git = "https://example.org/velt.git", tag = "v0.2.0" }"#
        );
        assert_eq!(VeltSource::Crates("0.2".into()).build_dep().unwrap(), r#"velt-build = "0.2""#);
        // velt-build gibt es auf crates.io erst ab 0.2.
        assert_eq!(VeltSource::Crates("0.1".into()).build_dep(), None);
        assert_eq!(VeltSource::Crates("~0.1.5".into()).build_dep(), None);
        for req in ["=0.2.1", "^0.3", "1", "0", ">=0.2, <0.4"] {
            assert!(VeltSource::Crates(req.into()).build_dep().is_some(), "{req}");
        }
        assert_eq!(VeltSource::Path("/gibt/es/nicht/crates/velt".into()).build_dep(), None);
    }

    #[test]
    fn velt_source_env_spec() {
        let tmp = TempDir::new("spec");
        let krate = fake_checkout(&tmp.0);
        let cwd = tmp.0.as_path();
        assert_eq!(VeltSource::parse("crates", cwd).unwrap(), VeltSource::Crates(default_req()));
        assert_eq!(VeltSource::parse("crates:=0.2.1", cwd).unwrap(), VeltSource::Crates("=0.2.1".into()));
        // Repo-Wurzel, crates/velt selbst und relative Angaben führen zur selben Crate.
        assert_eq!(
            VeltSource::parse(&format!("path:{}", tmp.0.display()), cwd).unwrap(),
            VeltSource::Path(krate.clone())
        );
        assert_eq!(VeltSource::parse("path:crates/velt", cwd).unwrap(), VeltSource::Path(krate.clone()));
        assert_eq!(VeltSource::parse("path:.", cwd).unwrap(), VeltSource::Path(krate));
        assert!(VeltSource::parse("path:/gibt/es/nicht", cwd).is_err());
        let g = |s: &str| VeltSource::parse(s, cwd).unwrap();
        assert_eq!(g("git:https://h/v.git"), VeltSource::Git { url: "https://h/v.git".into(), reference: None });
        assert_eq!(
            g("git:https://h/v.git#tag=v0.2.0"),
            VeltSource::Git { url: "https://h/v.git".into(), reference: Some(GitRef::Tag("v0.2.0".into())) }
        );
        assert_eq!(
            g("git:https://h/v.git#main"),
            VeltSource::Git { url: "https://h/v.git".into(), reference: Some(GitRef::Branch("main".into())) }
        );
        assert_eq!(
            g("git:https://h/v.git#a1b2c3d"),
            VeltSource::Git { url: "https://h/v.git".into(), reference: Some(GitRef::Rev("a1b2c3d".into())) }
        );
        assert!(VeltSource::parse("git:https://h/v.git#foo=bar", cwd).is_err());
        assert!(VeltSource::parse("svn:irgendwas", cwd).is_err());
        assert!(VeltSource::parse("path:", cwd).is_err());
    }

    #[test]
    fn source_precedence() {
        let tmp = TempDir::new("prec");
        let checkout = tmp.path("checkout");
        let krate = fake_checkout(&checkout);
        let elsewhere = tmp.path("woanders");
        fs::create_dir_all(&elsewhere).unwrap();
        let crates = VeltSource::Crates(default_req());

        let r = resolve_source(None, None, &elsewhere, None).unwrap();
        assert_eq!((r.source, r.note), (crates.clone(), None), "Vorgabe: crates.io");
        let r = resolve_source(None, None, &checkout.join("examples"), None).unwrap();
        assert_eq!(r.source, VeltSource::Path(krate.clone()), "im Checkout (auch Unterordner)");
        let r = resolve_source(None, None, &elsewhere, Some(checkout.to_str().unwrap())).unwrap();
        assert_eq!(r.source, VeltSource::Path(krate.clone()), "Checkout, aus dem die CLI gebaut wurde");
        let r = resolve_source(None, None, &elsewhere, Some("/gibt/es/nicht")).unwrap();
        assert_eq!(r.source, crates);
        assert!(r.note.is_some(), "verschwundener Checkout wird gemeldet");
        let r = resolve_source(None, Some("crates:0.9".into()), &checkout, Some(checkout.to_str().unwrap())).unwrap();
        assert_eq!(r.source, VeltSource::Crates("0.9".into()), "VELT_SOURCE vor Checkout");
        let r =
            resolve_source(Some(VeltSource::Crates("1".into())), Some("crates:0.9".into()), &checkout, None).unwrap();
        assert_eq!(r.source, VeltSource::Crates("1".into()), "Option vor VELT_SOURCE");
        assert!(resolve_source(None, Some("  ".into()), &elsewhere, None).is_ok(), "leere Variable zählt nicht");
    }

    #[test]
    fn argument_parsing() {
        let cwd = env::temp_dir();
        let a = parse_args(&args(&["--template", "dashboard", "app", "--no-git"]), &cwd).unwrap();
        assert_eq!(a, NewArgs { target: "app".into(), template: "dashboard".into(), source: None, git: false });
        let a = parse_args(&args(&["app", "--template=ai-chat", "--velt-version", "=0.2.0"]), &cwd).unwrap();
        assert_eq!((a.template.as_str(), a.source), ("ai-chat", Some(VeltSource::Crates("=0.2.0".into()))));
        let a = parse_args(&args(&["app", "--velt-git", "https://h/v", "--velt-branch", "dev"]), &cwd).unwrap();
        assert_eq!(
            a.source,
            Some(VeltSource::Git { url: "https://h/v".into(), reference: Some(GitRef::Branch("dev".into())) })
        );
        for bad in [
            &["app", "--tempalte", "dashboard"][..],
            &["app", "--template"],
            &["app", "--template", "gibtsnicht"],
            &["app", "zwei"],
            &["--no-git"],
            &["app", "--velt-tag", "v1"],
            &["app", "--velt-git", "u", "--velt-version", "0.2"],
            &["app", "--velt-path", "/gibt/es/nicht"],
        ] {
            assert!(parse_args(&args(bad), &cwd).is_err(), "{bad:?} müsste scheitern");
        }
    }

    #[test]
    fn names_are_checked() {
        assert!(check_name("meine-app", "minimal").is_ok());
        assert!(check_name("MeineApp", "minimal").unwrap_err().contains("velt new meineapp"));
        assert!(check_name("1app", "minimal").is_err());
        assert!(check_name("velt", "minimal").is_err());
        assert!(check_name("kit", "plugin").is_err(), "velt-kit gibt es schon");
        assert!(check_name("kpi", "plugin").is_ok());
    }

    #[test]
    fn workspace_detection() {
        let tmp = TempDir::new("ws");
        assert_eq!(workspace_situation(&tmp.path("app")), Workspace::None);
        fs::write(
            tmp.path("Cargo.toml"),
            "[workspace]\nresolver = \"3\"\nmembers = [\n  \"crates/*\",\n  \"tools/x\",\n]\n",
        )
        .unwrap();
        assert_eq!(workspace_situation(&tmp.path("app")), Workspace::Foreign(tmp.0.clone()));
        assert_eq!(workspace_situation(&tmp.path("crates/app")), Workspace::Member(tmp.0.clone()));
        assert_eq!(workspace_situation(&tmp.path("tools/x")), Workspace::Member(tmp.0.clone()));
        assert_eq!(workspace_situation(&tmp.path("crates/a/b")), Workspace::Foreign(tmp.0.clone()));
        // Ein Paket ohne [workspace] dazwischen ändert nichts; nur Abschnitte mit `[workspace` zählen.
        fs::create_dir_all(tmp.path("sub")).unwrap();
        fs::write(tmp.path("sub/Cargo.toml"), "[package]\nname = \"sub\"\n").unwrap();
        assert_eq!(workspace_situation(&tmp.path("sub/app")), Workspace::Foreign(tmp.0.clone()));
        assert!(members_include("[workspace.package]\nversion = \"1\"\n[workspace]\nmembers = [\"*\"]", "app"));
    }

    fn cargo() -> String {
        env::var("CARGO").unwrap_or_else(|_| "cargo".into())
    }

    /// Cargo selbst liest das Manifest (ohne Netz, ohne Abhängigkeiten zu laden).
    fn cargo_reads_manifest(dir: &Path) -> Result<(), String> {
        let out = Command::new(cargo())
            .args(["metadata", "--no-deps", "--offline", "--format-version", "1", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).into_owned()) }
    }

    #[test]
    fn app_project_has_everything_and_cargo_accepts_it() {
        let tmp = TempDir::new("app");
        let krate = fake_checkout(&tmp.path("velt-checkout"));
        // Fremder Workspace darüber – ohne eigenes [workspace] bräche Cargo ab.
        fs::write(tmp.path("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        let dir = tmp.path("projekte/demo");
        assert!(prepare_dir(&dir).unwrap());
        let source = VeltSource::Path(krate.clone());
        let created = create_project(&dir, "demo", "dashboard", &source, true).unwrap();
        assert_eq!(created.package, "demo");
        assert_eq!(created.workspace, Workspace::Foreign(tmp.0.clone()));
        for f in [
            "Cargo.toml",
            "src/main.rs",
            "README.md",
            "AGENTS.md",
            "CLAUDE.md",
            ".gitignore",
            ".mcp.json",
            ".devcontainer/devcontainer.json",
            ".github/workflows/ci.yml",
        ] {
            assert!(dir.join(f).is_file(), "{f} fehlt");
        }
        assert!(!dir.join(".gitkeep").exists(), "Platzhalter landen nie im Projekt");
        // Genau eine AGENTS.md: die englische aus den Extras, Platzhalter ersetzt.
        let agents = fs::read_to_string(dir.join("AGENTS.md")).unwrap();
        assert!(agents.starts_with("# AGENTS.md — demo\n"), "{agents}");
        assert!(agents.contains("cargo run -- --screenshot") && !agents.contains("{{"), "{agents}");
        let ci = fs::read_to_string(dir.join(".github/workflows/ci.yml")).unwrap();
        assert!(ci.contains("cargo run -- --screenshot shots/demo-dark.png") && !ci.contains("{{"), "{ci}");
        assert!(fs::read_to_string(dir.join(".mcp.json")).unwrap().contains("\"mcp\""));
        let manifest = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        assert!(manifest.contains(&source.app_dep()), "{manifest}");
        let build_dep = format!("[build-dependencies]\n{}\n", source.build_dep().unwrap());
        assert!(manifest.contains(&build_dep) && build_dep.contains("crates/velt-build"), "{manifest}");
        assert_eq!(fs::read_to_string(dir.join("build.rs")).unwrap(), APP_BUILD_RS);
        assert!(manifest.contains(&format!("rust-version = \"{}\"", env!("CARGO_PKG_RUST_VERSION"))));
        assert!(manifest.trim_end().ends_with("[workspace]"));
        assert!(fs::read_to_string(dir.join(".gitignore")).unwrap().contains("/keys"));
        assert!(fs::read_to_string(dir.join("README.md")).unwrap().contains("cargo run"));
        cargo_reads_manifest(&dir).unwrap();
        if Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success()) {
            assert_eq!(created.git, Some(GitInit::Created));
            assert!(dir.join(".git").exists());
        }
        // Vorhandener, nicht leerer Ordner wird nie überschrieben; ein leerer ist in Ordnung.
        assert!(prepare_dir(&dir).is_err());
        fs::create_dir_all(tmp.path("leer")).unwrap();
        assert!(!prepare_dir(&tmp.path("leer")).unwrap());
    }

    #[test]
    fn crates_io_project_and_plugin() {
        let tmp = TempDir::new("crates");
        let app = tmp.path("demo");
        prepare_dir(&app).unwrap();
        let created = create_project(&app, "demo", "minimal", &VeltSource::Crates("0.2".into()), false).unwrap();
        assert_eq!(created.git, None, "--no-git");
        let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap();
        assert!(manifest.contains("\n[dependencies]\nvelt = \"0.2\"\n"), "{manifest}");
        assert!(manifest.contains("\n[dev-dependencies]\nvelt = { version = \"0.2\", features = [\"testing\"] }\n"));
        assert!(manifest.contains("\n[build-dependencies]\nvelt-build = \"0.2\"\n"), "{manifest}");
        assert!(app.join("build.rs").is_file());
        assert!(!manifest.contains("[workspace]"));
        cargo_reads_manifest(&app).unwrap();

        let plug = tmp.path("kpi");
        prepare_dir(&plug).unwrap();
        let created = create_project(&plug, "kpi", "plugin", &VeltSource::Crates("0.2".into()), false).unwrap();
        assert_eq!(created.package, "velt-kpi");
        let manifest = fs::read_to_string(plug.join("Cargo.toml")).unwrap();
        assert!(manifest.contains("velt = { version = \"0.2\", default-features = false"), "{manifest}");
        cargo_reads_manifest(&plug).unwrap();
        // Ein UI-Paket hat kein Binary: CI und AGENTS.md starten die Demo.
        let ci = fs::read_to_string(plug.join(".github/workflows/ci.yml")).unwrap();
        assert!(ci.contains("cargo run --example demo -- --screenshot shots/kpi-dark.png"), "{ci}");
        let ignore = fs::read_to_string(plug.join(".gitignore")).unwrap();
        assert!(ignore.contains("/Cargo.lock"), "{ignore}");
    }
}
