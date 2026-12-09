//! `velt` – Ein-Werkzeug-CLI für Velt Desktop-Apps:
//!
//! - `velt new <name>`            Neues Velt + shadcn/ui Projekt anlegen
//! - `velt dev [--bin <name>]`    Live-Watch & Auto-Rebuild beim Speichern
//! - `velt bundle [Optionen]`     Release bauen, macOS `.app`-Bundle + Icon + Signatur
//!   (+ `--dmg`, `--sign "Developer ID Application: …"`, `--notarize <profil>`)
//! - `velt install [Optionen]`    Bauen & direkt in `/Applications` (bzw. `~/Applications`) installieren
//! - `velt keygen [--out <pfad>]` Ed25519-Signierschlüssel für Delta-Updates erzeugen
//! - `velt release [Optionen]`    Signiertes Update-Verzeichnis (`manifest.json`, `.sig`, `bsdiff`-Patches) bauen
//! - `velt doctor`                Prüft Rust, macOS-Signing-Tools & Umgebung
//! - `velt devtools <befehl>`     Laufende App sehen & steuern (tree, screenshot, click, logs …)
//! - `velt mcp`                   MCP-Server für KI-Agents (stdio)

use std::collections::HashMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use velt_core::hot::{DiffResult, PatchEntry as HotPatchEntry, diff_file, encode_patches};

use velt_update::{
    EntryKind, FORMAT, FileEntry, Manifest, PatchEntry, SigningKey, diff_patch_bytes, format_bytes, plist_string,
    rfc3339, scan_bundle, sha256_hex,
};

mod devtools_cli;
mod mcp;
mod plugin;
mod registry;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if matches!(args[0].as_str(), "-V" | "--version" | "version") {
        println!("velt {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    // `velt <befehl> --help` zeigt nur Hilfe – und startet nie einen Build o. Ä.
    if args[1..].iter().any(|a| a == "-h" || a == "--help") {
        print_command_help(&args[0]);
        return ExitCode::SUCCESS;
    }
    let res = match args[0].as_str() {
        "new" => cmd_new(&args[1..]),
        "add" => registry::cmd_add(&args[1..]),
        "list" => registry::cmd_list(),
        "search" => registry::cmd_search(&args[1..]),
        "docs" => registry::cmd_docs(&args[1..]),
        "dev" => cmd_dev(&args[1..]),
        "bundle" => cmd_bundle(&args[1..], false),
        "install" => cmd_bundle(&args[1..], true),
        "keygen" => cmd_keygen(&args[1..]),
        "release" => cmd_release(&args[1..]),
        "doctor" => cmd_doctor(),
        "devtools" => return devtools_cli::run(&args[1..]),
        "mcp" => return mcp::run(&args[1..]),
        other => Err(format!("Unbekannter Befehl '{other}'. Hilfe mit `velt --help`.")),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("velt fehler: {e}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        r#"velt – GPU-native Desktop-Apps in Rust (shadcn/ui, 120 FPS, Delta-Updates)

BEFEHLE:
  velt new <name> [--template minimal|dashboard|ai-chat|plugin]
                                        Neues Velt-Projekt + AGENTS.md anlegen
                                        (plugin = eigenes UI-Paket `velt-<name>` zum Veröffentlichen)
  velt add <paket…> [--force]           Fertige UI-Pakete installieren/aktualisieren (eigene Änderungen
                                        bleiben erhalten; --force sichert sie als .bak und überschreibt)
  velt add kit                          Komponenten-Kit (Paket velt-kit) aktivieren
  velt add <name>                       Plugin `velt-<name>` von crates.io installieren (wie npm install)
  velt search <begriff>                 Velt-Plugins auf crates.io suchen
  velt add --crate <crate…>             Beliebige Cargo-Crates hinzufügen (cargo add)
  velt list                             Alle installierbaren Velt-Pakete & Templates
  velt docs [thema]                     Kompakte API-Referenz (auch für KI-Agents)
  velt dev [--bin <name>]               Starten & bei Dateiänderungen automatisch neu bauen
  velt bundle [--bin <name>] [--name <Titel>] [--version <0.1.0>] [--id <bundle.id>] [--dmg]
              [--sign <Identität>] [--entitlements <datei>] [--notarize <profil>]
                                        Release-Binary als macOS .app-Bundle (+ optional .dmg) bauen,
                                        signieren & notarisieren (Details: `velt bundle --help`)
  velt install [--bin <name>] [--name <Titel>]
                                        Als macOS .app-Bundle bauen & direkt installieren
  velt keygen [--out <pfad>] [--force]  Ed25519-Schlüsselpaar für signierte Updates erzeugen
                                        (überschreibt einen vorhandenen nur mit --force)
  velt release --app <Neu.app> --version <v> --key <key> --out <dir> [--prev <Alt.app>]
                                        Signiertes Delta-Release (bsdiff + Ed25519) bauen
  velt doctor                           Prüft Rust, codesign, iconutil, hdiutil & Umgebung
  velt devtools <befehl>                Laufende App sehen & steuern: tree, screenshot, click, type,
                                        logs … (Details: `velt devtools --help`)
  velt mcp                              MCP-Server für KI-Agents (bauen, starten, sehen, klicken)"#
    );
}

fn print_command_help(cmd: &str) {
    match cmd {
        "bundle" | "install" => println!(
            r#"velt {cmd} – Release bauen und als macOS .app-Bundle verpacken{install}

OPTIONEN:
  --bin <name>             Binary/Paket (Vorgabe: `[package] name` aus ./Cargo.toml)
  --name <Titel>           App-Name (Vorgabe: aus --bin)
  --version <0.1.0>        CFBundleShortVersionString
  --id <bundle.id>         CFBundleIdentifier, z. B. com.deinefirma.app (Pflicht mit --sign/--notarize;
                           sonst Vorgabe com.example.<bin>)
  --dmg                    Zusätzlich ein gestyltes .dmg bauen
  --sign <Identität>       Mit echter Identität signieren (Hardened Runtime + Zeitstempel),
                           z. B. "Developer ID Application: Firma GmbH (TEAMID1234)"
                           Umgebung: {SIGN_ENV}
  --entitlements <datei>   Entitlements-Plist für codesign (nur mit --sign)
                           Umgebung: {ENT_ENV}
  --notarize <profil>      Bei Apple notarisieren (xcrun notarytool, Profil aus dem
                           Schlüsselbund) und Ticket anheften (stapler) – braucht --sign
                           Umgebung: {NOTARY_ENV}

Ohne --sign wird nur ad-hoc signiert: Das läuft auf diesem Mac, auf anderen Macs blockiert
Gatekeeper die App. Notar-Profil einmalig anlegen:
  xcrun notarytool store-credentials <profil> --apple-id <mail> --team-id <TEAMID>
Prüfen: spctl -a -vv "dist/<Titel>.app""#,
            install = if cmd == "install" { " und nach /Applications (bzw. ~/Applications) installieren" } else { "" },
        ),
        "devtools" => devtools_cli::print_help(),
        "mcp" => mcp::print_help(),
        _ => print_help(),
    }
}

fn flag_val(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

// ====================================================================== new

fn cmd_new(args: &[String]) -> Result<(), String> {
    let name =
        args.first().filter(|a| !a.starts_with("--")).ok_or("Bitte Projektnamen angeben: `velt new meine-app`")?;
    let template = flag_val(args, "--template").unwrap_or_else(|| "minimal".to_string());
    const TEMPLATES: [&str; 4] = ["minimal", "dashboard", "ai-chat", "plugin"];
    if !TEMPLATES.contains(&template.as_str()) {
        return Err(format!("Unbekanntes Template '{template}' (verfügbar: {})", TEMPLATES.join(", ")));
    }
    let dir = PathBuf::from(name);
    if dir.exists() {
        return Err(format!("Ordner '{}' existiert bereits", dir.display()));
    }
    let proj_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or(name.as_str());
    // Cargo-Regeln: Kleinbuchstaben, Ziffern, `-`/`_`, beginnt mit einem Buchstaben.
    let valid = proj_name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && proj_name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !valid {
        let hint: String = proj_name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_string();
        return Err(format!(
            "Ungültiger Projektname '{proj_name}': nur Kleinbuchstaben, Ziffern, - und _, beginnend mit einem Buchstaben{}",
            if hint.is_empty() { String::new() } else { format!(" – z. B. `velt new {hint}`") }
        ));
    }
    // Namen, die mit Velt selbst kollidieren (Paket hinge von sich selbst ab) oder die Rust reserviert.
    const RESERVED: [&str; 14] = [
        "velt",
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
    let effective = if template == "plugin" { plugin::crate_name(proj_name) } else { proj_name.to_string() };
    if RESERVED.contains(&effective.as_str()) || RESERVED.contains(&proj_name) {
        return Err(format!(
            "Der Name '{effective}' ist reserviert (Velt selbst bzw. Rust) – bitte einen anderen wählen"
        ));
    }
    let velt_path = find_velt_crate_dir();
    if template == "plugin" {
        let krate = plugin::create(&dir, proj_name, velt_path)?;
        println!("✓ UI-Paket '{krate}' erstellt in {}", dir.display());
        println!("  cd {name} && cargo run --example demo     # Komponente ansehen");
        println!(
            "  cargo publish                            # veröffentlichen → `velt add {}`",
            krate.trim_start_matches("velt-")
        );
        return Ok(());
    }
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
    let velt_dep = match velt_path {
        Some(p) => format!("velt = {{ path = \"{}\" }}", p.display()),
        None => "velt = \"0.1\"".to_string(),
    };
    let cargo = format!(
        r#"[package]
name = "{proj_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
{velt_dep}

[profile.dev]
opt-level = 0
debug = "line-tables-only"

[profile.dev.package.swash]
opt-level = 1

[profile.release]
lto = "thin"
codegen-units = 4
strip = true
# "unwind": Velt fängt Panics in Handlern ab (Fehlerhinweis statt Absturz).
panic = "unwind"
"#
    );
    let main_rs = registry::template_main_rs(proj_name, &template);
    let agents = registry::agents_md(proj_name, &template);
    fs::write(dir.join("Cargo.toml"), cargo).map_err(|e| e.to_string())?;
    fs::write(dir.join("src/main.rs"), main_rs).map_err(|e| e.to_string())?;
    fs::write(dir.join("AGENTS.md"), agents).map_err(|e| e.to_string())?;
    // keys/ enthält den geheimen Update-Signierschlüssel (`velt keygen`) – nie einchecken.
    fs::write(dir.join(".gitignore"), "/target\n/dist\n/keys\n*.key\n").map_err(|e| e.to_string())?;
    println!("✓ Projekt '{proj_name}' (Template: {template}) erstellt in {}", dir.display());
    println!("  ✓ AGENTS.md für KI-Agents erzeugt");
    println!("  cd {name} && velt dev        # starten, Änderungen erscheinen live");
    Ok(())
}

fn find_velt_crate_dir() -> Option<PathBuf> {
    if let Ok(cwd) = env::current_dir() {
        let direct = cwd.join("crates/velt");
        if direct.join("Cargo.toml").exists() {
            return Some(direct);
        }
    }
    let workspace_velt = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?.join("velt");
    if workspace_velt.join("Cargo.toml").exists() {
        return Some(workspace_velt);
    }
    None
}

// ====================================================================== dev

fn cmd_dev(args: &[String]) -> Result<(), String> {
    let bin = flag_val(args, "--bin");
    let watch_root = env::current_dir().map_err(|e| e.to_string())?;
    let patch_path = env::temp_dir().join(format!("velt-hot-{}.patch", std::process::id()));
    let _ = fs::write(&patch_path, "");

    println!(
        "velt dev: beobachte {} (Live Hot-Patch ohne Neustart für Abstände/Texte/Styles · Strg+C zum Beenden)",
        watch_root.display()
    );

    let t0 = Instant::now();
    if !build_dev(bin.as_deref())? {
        return Err("Erstbuild fehlgeschlagen".into());
    }
    println!("velt dev: Erstbuild bereit in {:.2} s", t0.elapsed().as_secs_f32());

    let mut baseline = collect_rs_sources(&watch_root);
    let mut last_seen = collect_watch_stamps(&watch_root);
    let mut child: Option<Child> = Some(spawn_dev_app(&watch_root, bin.as_deref(), &patch_path)?);

    loop {
        std::thread::sleep(Duration::from_millis(60));
        let now_stamps = collect_watch_stamps(&watch_root);
        let changed_files: Vec<PathBuf> = now_stamps
            .iter()
            .filter(|(p, stamp)| last_seen.get(*p) != Some(*stamp))
            .map(|(p, _)| p.clone())
            .chain(last_seen.keys().filter(|p| !now_stamps.contains_key(*p)).cloned())
            .collect();

        if changed_files.is_empty() {
            continue;
        }
        last_seen = now_stamps;

        let all_rs = changed_files.iter().all(|p| p.extension().and_then(|s| s.to_str()) == Some("rs") && p.exists());

        if all_rs {
            let patch_t0 = Instant::now();
            let mut needs_rebuild = false;
            let mut combined: Vec<HotPatchEntry> = Vec::new();

            for (rel_path, base_src) in &baseline {
                let abs = watch_root.join(rel_path);
                let Ok(cur_src) = fs::read_to_string(&abs) else {
                    needs_rebuild = true;
                    break;
                };
                if &cur_src == base_src {
                    continue;
                }
                let rel_str = rel_path.to_string_lossy();
                match diff_file(&rel_str, base_src, &cur_src) {
                    DiffResult::Unchanged => {}
                    DiffResult::Patched(mut ps) => combined.append(&mut ps),
                    DiffResult::NeedsRebuild => {
                        needs_rebuild = true;
                        break;
                    }
                }
            }

            if !needs_rebuild {
                // Neue .rs-Datei außerhalb der Baseline? → Rebuild nötig.
                if changed_files
                    .iter()
                    .any(|abs| abs.strip_prefix(&watch_root).map(|r| !baseline.contains_key(r)).unwrap_or(true))
                {
                    needs_rebuild = true;
                }
            }

            if !needs_rebuild {
                write_atomic(&patch_path, &encode_patches(&combined))?;
                println!(
                    "⚡ Hot-Patch in {:.1} ms ({} Anpassungen – Dialog, Eingaben & Fokus bleiben erhalten)",
                    patch_t0.elapsed().as_secs_f32() * 1000.0,
                    combined.len()
                );
                continue;
            }
        }

        println!("velt dev: Strukturänderung erkannt – baue im Hintergrund neu (Fenster bleibt offen) …");
        let build_t0 = Instant::now();
        if build_dev(bin.as_deref())? {
            baseline = collect_rs_sources(&watch_root);
            let _ = write_atomic(&patch_path, "");
            if let Some(mut c) = child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            child = Some(spawn_dev_app(&watch_root, bin.as_deref(), &patch_path)?);
            println!("✓ Neu gebaut & gestartet in {:.2} s", build_t0.elapsed().as_secs_f32());
        } else {
            eprintln!("velt dev: Build fehlgeschlagen – bestehendes Fenster läuft weiter bis zum nächsten Speichern.");
        }
    }
}

fn build_dev(bin: Option<&str>) -> Result<bool, String> {
    let mut build = Command::new("cargo");
    build.arg("build");
    if let Some(b) = bin {
        build.args(["-p", b]);
    }
    let status = build.status().map_err(|e| format!("cargo build: {e}"))?;
    Ok(status.success())
}

fn infer_package_name(watch_root: &Path) -> Option<String> {
    let cargo = fs::read_to_string(watch_root.join("Cargo.toml")).ok()?;
    let mut in_pkg = false;
    for raw in cargo.lines() {
        let t = raw.trim();
        if t.starts_with('[') {
            in_pkg = t == "[package]";
            continue;
        }
        if in_pkg && let Some(rest) = t.strip_prefix("name") {
            let val = rest.trim_start().strip_prefix('=')?.trim().trim_matches('"');
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn spawn_dev_app(watch_root: &Path, bin: Option<&str>, patch_path: &Path) -> Result<Child, String> {
    let exe_name = bin.map(str::to_string).or_else(|| infer_package_name(watch_root));
    if let Some(name) = &exe_name {
        let candidate =
            watch_root.join("target/debug").join(if cfg!(windows) { format!("{name}.exe") } else { name.clone() });
        if candidate.exists() {
            return Command::new(&candidate)
                .env("VELT_HOT_PATCH", patch_path)
                .spawn()
                .map_err(|e| format!("{}: {e}", candidate.display()));
        }
    }
    let mut run = Command::new("cargo");
    run.arg("run").env("VELT_HOT_PATCH", patch_path);
    if let Some(b) = bin {
        run.args(["-p", b]);
    }
    run.spawn().map_err(|e| format!("cargo run: {e}"))
}

fn write_atomic(path: &Path, body: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn walk_sources(dir: &Path, exts: &[&str], out: &mut Vec<(PathBuf, SystemTime)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name();
        if matches!(name.to_str(), Some("target" | ".git" | "dist" | "docs")) {
            continue;
        }
        if p.is_dir() {
            walk_sources(&p, exts, out);
        } else if p.extension().and_then(|s| s.to_str()).is_some_and(|e| exts.contains(&e))
            && let Ok(m) = entry.metadata().and_then(|m| m.modified())
        {
            out.push((p, m));
        }
    }
}

fn collect_rs_sources(watch_root: &Path) -> HashMap<PathBuf, String> {
    let mut files = Vec::new();
    walk_sources(watch_root, &["rs"], &mut files);
    let mut map = HashMap::with_capacity(files.len());
    for (abs, _) in files {
        if let (Ok(rel), Ok(src)) = (abs.strip_prefix(watch_root), fs::read_to_string(&abs)) {
            map.insert(rel.to_path_buf(), src);
        }
    }
    map
}

fn collect_watch_stamps(watch_root: &Path) -> HashMap<PathBuf, SystemTime> {
    let mut files = Vec::new();
    walk_sources(watch_root, &["rs", "toml", "wgsl", "css"], &mut files);
    files.into_iter().collect()
}

// ====================================================================== bundle & install

// ====================================================================== Signieren & Notarisieren

/// Umgebungsvariablen als Alternative zu `--sign`, `--notarize`, `--entitlements` (z. B. in CI).
const SIGN_ENV: &str = "VELT_SIGN_IDENTITY";
const NOTARY_ENV: &str = "VELT_NOTARY_PROFILE";
const ENT_ENV: &str = "VELT_ENTITLEMENTS";

/// Wie `velt bundle` signiert: ad-hoc (Vorgabe) oder mit echter Identität, optional notarisiert.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SignPlan {
    /// `None` = ad-hoc (`codesign --sign -`).
    identity: Option<String>,
    entitlements: Option<PathBuf>,
    /// Schlüsselbund-Profil für `xcrun notarytool --keychain-profile`.
    notary_profile: Option<String>,
}

impl SignPlan {
    /// Aus Kommandozeile (hat Vorrang) und Umgebung. Leere Werte zählen als „nicht gesetzt“.
    fn resolve(args: &[String], env: impl Fn(&str) -> Option<String>) -> Result<SignPlan, String> {
        let pick = |flag: &str, var: &str| -> Result<Option<String>, String> {
            if has_flag(args, flag) {
                let v = flag_val(args, flag).filter(|v| !v.starts_with("--") && !v.trim().is_empty());
                return v.map(Some).ok_or_else(|| format!("`{flag}` braucht einen Wert"));
            }
            Ok(env(var).filter(|v| !v.trim().is_empty()))
        };
        let identity = pick("--sign", SIGN_ENV)?;
        let notary_profile = pick("--notarize", NOTARY_ENV)?;
        let entitlements = pick("--entitlements", ENT_ENV)?.map(PathBuf::from);
        if identity.as_deref() == Some("-") {
            return Err("`--sign -` ist ad-hoc – dafür einfach --sign weglassen".into());
        }
        if notary_profile.is_some() && identity.is_none() {
            return Err(format!(
                "Notarisieren braucht eine echte Signatur: `--sign \"Developer ID Application: …\"` (oder {SIGN_ENV}) angeben"
            ));
        }
        if let Some(ent) = &entitlements {
            if identity.is_none() {
                return Err("`--entitlements` wirkt nur zusammen mit --sign".into());
            }
            if !ent.is_file() {
                return Err(format!("Entitlements-Datei nicht gefunden: {}", ent.display()));
            }
        }
        Ok(SignPlan { identity, entitlements, notary_profile })
    }

    /// Argumente für `codesign` auf das `.app`-Bundle.
    fn codesign_app_args(&self, app: &Path) -> Vec<OsString> {
        let mut a: Vec<OsString> = Vec::new();
        match &self.identity {
            None => a.extend(["--force", "--deep", "--sign", "-"].map(OsString::from)),
            Some(id) => {
                // Hardened Runtime + sicherer Zeitstempel: Pflicht für die Notarisierung.
                a.extend(["--force", "--options", "runtime", "--timestamp", "--sign"].map(OsString::from));
                a.push(id.into());
                if let Some(ent) = &self.entitlements {
                    a.push("--entitlements".into());
                    a.push(ent.into());
                }
            }
        }
        a.push(app.into());
        a
    }

    /// Argumente für `codesign` auf das `.dmg` (nur mit echter Identität).
    fn codesign_dmg_args(&self, dmg: &Path) -> Option<Vec<OsString>> {
        let id = self.identity.as_ref()?;
        Some(vec!["--force".into(), "--timestamp".into(), "--sign".into(), id.into(), dmg.into()])
    }

    /// Argumente für `xcrun notarytool submit … --wait`.
    fn notarize_args(&self, file: &Path) -> Option<Vec<OsString>> {
        let profile = self.notary_profile.as_ref()?;
        Some(vec![
            "notarytool".into(),
            "submit".into(),
            file.into(),
            "--keychain-profile".into(),
            profile.into(),
            "--wait".into(),
        ])
    }
}

fn ditto_zip_args(app: &Path, zip: &Path) -> Vec<OsString> {
    vec!["-c".into(), "-k".into(), "--keepParent".into(), app.into(), zip.into()]
}

fn staple_args(file: &Path) -> Vec<OsString> {
    vec!["stapler".into(), "staple".into(), file.into()]
}

/// Führt ein Werkzeug aus; Fehler mit dessen Ausgabe als Klartext.
fn run_tool(tool: &str, args: &[OsString], what: &str) -> Result<(), String> {
    let status =
        Command::new(tool).args(args).status().map_err(|e| format!("{what}: `{tool}` nicht startbar ({e})"))?;
    if status.success() { Ok(()) } else { Err(format!("{what} fehlgeschlagen (`{tool}` beendet mit {status})")) }
}

/// Notarisieren (`notarytool submit --wait`) und das Ticket anheften (`stapler staple`).
/// `.app`-Bundles werden dafür als ZIP hochgeladen (`ditto -c -k --keepParent`).
fn notarize_and_staple(plan: &SignPlan, target: &Path) -> Result<(), String> {
    if plan.notary_profile.is_none() {
        return Ok(());
    }
    let is_app = target.extension().is_some_and(|e| e == "app");
    let upload = if is_app {
        let zip = target.with_extension("notarize.zip");
        let _ = fs::remove_file(&zip);
        run_tool("ditto", &ditto_zip_args(target, &zip), "ZIP für die Notarisierung")?;
        zip
    } else {
        target.to_path_buf()
    };
    println!("  Notarisierung bei Apple läuft (kann einige Minuten dauern) – {} …", target.display());
    let res = run_tool("xcrun", &plan.notarize_args(&upload).expect("Profil gesetzt"), "Notarisierung");
    if is_app {
        let _ = fs::remove_file(&upload);
    }
    res.map_err(|e| format!("{e} – Details: `xcrun notarytool log <submission-id> --keychain-profile <profil>`"))?;
    run_tool("xcrun", &staple_args(target), "Ticket anheften (stapler)")?;
    println!("  ✓ Notarisiert & Ticket angeheftet: {}", target.display());
    Ok(())
}

/// Bekannte Optionen von `velt bundle`/`velt install` – Tippfehler wie `--sing` sollen nicht
/// still zu einer unsignierten App führen.
fn check_bundle_flags(args: &[String]) -> Result<(), String> {
    const WITH_VALUE: &[&str] = &["--bin", "--name", "--version", "--id", "--sign", "--notarize", "--entitlements"];
    const SWITCHES: &[&str] = &["--dmg"];
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if WITH_VALUE.contains(&a) {
            i += 2;
        } else if SWITCHES.contains(&a) {
            i += 1;
        } else {
            return Err(format!("Unbekannte Option '{a}' – Hilfe mit `velt bundle --help`"));
        }
    }
    Ok(())
}

/// Name und Version aus `[package]` der Cargo.toml im aktuellen Ordner.
fn project_package() -> Option<(String, Option<String>)> {
    let src = std::fs::read_to_string("Cargo.toml").ok()?;
    let mut in_pkg = false;
    let (mut name, mut version) = (None, None);
    for line in src.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_pkg = l == "[package]";
            continue;
        }
        if !in_pkg {
            continue;
        }
        let val = |key: &str| {
            let rest = l.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim();
            rest.strip_prefix('"').and_then(|r| r.split('"').next()).map(String::from)
        };
        if let Some(v) = val("name") {
            name = Some(v);
        } else if let Some(v) = val("version") {
            version = Some(v);
        }
    }
    name.map(|n| (n, version))
}

fn cmd_bundle(args: &[String], install: bool) -> Result<(), String> {
    check_bundle_flags(args)?;
    let sign = SignPlan::resolve(args, |k| env::var(k).ok())?;
    let pkg = project_package();
    let bin = match flag_val(args, "--bin").or_else(|| pkg.as_ref().map(|p| p.0.clone())) {
        Some(b) => b,
        None => return Err(
            "Kein `[package]` in ./Cargo.toml gefunden – bitte im Projektordner starten oder `--bin <name>` angeben"
                .into(),
        ),
    };
    let app_name = flag_val(args, "--name").unwrap_or_else(|| title_case(&bin));
    let version = flag_val(args, "--version")
        .or_else(|| pkg.as_ref().and_then(|p| p.1.clone()))
        .unwrap_or_else(|| "0.1.0".to_string());
    let bundle_id = match flag_val(args, "--id") {
        Some(id) => id,
        None if has_flag(args, "--sign") || has_flag(args, "--notarize") => {
            return Err(
                "Zum Signieren/Notarisieren braucht die App eine eigene Kennung: `--id com.deinefirma.app`".into()
            );
        }
        None => {
            let id = format!("com.example.{}", bin.replace('_', "-"));
            eprintln!("Hinweis: keine `--id` angegeben – nutze {id} (vor der Veröffentlichung eigene Kennung setzen)");
            id
        }
    };
    let make_dmg = has_flag(args, "--dmg");

    println!("1/4 Release bauen (`{bin}`) …");
    let status = Command::new("cargo")
        .args(["build", "--release", "-p", &bin])
        .status()
        .map_err(|e| format!("cargo build: {e}"))?;
    if !status.success() {
        return Err("Release-Build fehlgeschlagen".into());
    }

    let target_dir = env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "target".into());
    let bin_path = PathBuf::from(target_dir).join("release").join(&bin);
    if !bin_path.exists() {
        return Err(format!("Binary nicht gefunden: {}", bin_path.display()));
    }

    let dist = PathBuf::from("dist");
    let app_dir = dist.join(format!("{app_name}.app"));
    if app_dir.exists() {
        fs::remove_dir_all(&app_dir).map_err(|e| e.to_string())?;
    }
    let macos_dir = app_dir.join("Contents/MacOS");
    let res_dir = app_dir.join("Contents/Resources");
    fs::create_dir_all(&macos_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&res_dir).map_err(|e| e.to_string())?;

    println!("2/4 macOS Bundle erzeugen ({}) …", app_dir.display());
    fs::copy(&bin_path, macos_dir.join(&bin)).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(macos_dir.join(&bin), fs::Permissions::from_mode(0o755));
    }

    let has_icon = generate_icns(&res_dir.join("AppIcon.icns")).is_ok();
    let icon_entry = if has_icon { "    <key>CFBundleIconFile</key>\n    <string>AppIcon</string>\n" } else { "" };
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>{app_name}</string>
    <key>CFBundleDisplayName</key>
    <string>{app_name}</string>
    <key>CFBundleIdentifier</key>
    <string>{bundle_id}</string>
    <key>CFBundleVersion</key>
    <string>{version}</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>CFBundleExecutable</key>
    <string>{bin}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
{icon_entry}    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
"#
    );
    fs::write(app_dir.join("Contents/Info.plist"), plist).map_err(|e| e.to_string())?;

    match &sign.identity {
        None => {
            println!("3/4 Ad-hoc Signatur (codesign) …");
            let sign_ok = Command::new("codesign")
                .args(sign.codesign_app_args(&app_dir))
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !sign_ok {
                eprintln!("  Hinweis: codesign nicht verfügbar oder übersprungen");
            }
            eprintln!(
                "  ⚠ Nur ad-hoc signiert: Auf diesem Mac läuft die App, auf anderen Macs blockiert Gatekeeper sie"
            );
            eprintln!("    („… kann nicht geöffnet werden, da der Entwickler nicht verifiziert werden kann“).");
            eprintln!("    Zum Weitergeben mit Developer-ID signieren und notarisieren:");
            eprintln!("      velt bundle --sign \"Developer ID Application: Name (TEAMID)\" --notarize <profil>");
            eprintln!("    (oder {SIGN_ENV} / {NOTARY_ENV} setzen; Profil einmalig mit");
            eprintln!("     `xcrun notarytool store-credentials <profil> --apple-id … --team-id …` anlegen)");
        }
        Some(id) => {
            println!("3/4 Signieren mit „{id}“ (Hardened Runtime, Zeitstempel) …");
            run_tool("codesign", &sign.codesign_app_args(&app_dir), "Signieren")?;
            let verify: Vec<OsString> = vec![
                "--verify".into(),
                "--deep".into(),
                "--strict".into(),
                "--verbose=2".into(),
                app_dir.clone().into(),
            ];
            run_tool("codesign", &verify, "Signatur prüfen")?;
            if sign.notary_profile.is_some() {
                notarize_and_staple(&sign, &app_dir)?;
            } else {
                eprintln!("  ⚠ Signiert, aber nicht notarisiert – Gatekeeper lässt die App auf anderen Macs erst");
                eprintln!("    nach `--notarize <profil>` (oder {NOTARY_ENV}) ohne Warnung starten.");
            }
        }
    }

    let size_bytes = dir_size(&app_dir);
    println!("✓ Bundle fertig: {} ({})", app_dir.display(), format_bytes(size_bytes));

    if make_dmg {
        println!("4/4 Gestylten macOS DMG-Installer bauen …");
        let dmg_stage = dist.join("_dmg_stage");
        let _ = fs::remove_dir_all(&dmg_stage);
        fs::create_dir_all(dmg_stage.join(".background")).map_err(|e| e.to_string())?;
        let bg_png = dmg_stage.join(".background/bg.png");
        write_dmg_background_png(&bg_png, 640, 400)?;
        let _ = fs::copy(&bg_png, dist.join("dmg-preview.png"));

        let cp = Command::new("cp").args(["-R"]).arg(&app_dir).arg(&dmg_stage).status().map_err(|e| e.to_string())?;
        if !cp.success() {
            return Err("Kopieren ins DMG-Staging fehlgeschlagen".into());
        }
        #[cfg(unix)]
        let _ = std::os::unix::fs::symlink("/Applications", dmg_stage.join("Applications"));

        let rw_dmg = dist.join(format!("_{app_name}-rw.dmg"));
        let dmg_path = dist.join(format!("{app_name}-{version}.dmg"));
        let _ = fs::remove_file(&rw_dmg);
        let _ = fs::remove_file(&dmg_path);

        // 1) Beschreibbares UDRW-Image anlegen, mounten & Finder-Layout setzen.
        let hdi_rw = Command::new("hdiutil")
            .args(["create", "-volname", &app_name, "-srcfolder"])
            .arg(&dmg_stage)
            .args(["-ov", "-format", "UDRW", "-fs", "HFS+"])
            .arg(&rw_dmg)
            .status()
            .map_err(|e| format!("hdiutil UDRW: {e}"))?;
        let _ = fs::remove_dir_all(&dmg_stage);
        if !hdi_rw.success() {
            return Err("hdiutil UDRW-Erzeugung fehlgeschlagen".into());
        }

        // Mounten & Finder-Fenster (640×400, dunkler Hintergrund, exakte Icon-Positionen) setzen.
        let mount_out = Command::new("hdiutil")
            .args(["attach", "-readwrite", "-noverify", "-noautoopen"])
            .arg(&rw_dmg)
            .output()
            .map_err(|e| format!("hdiutil attach: {e}"))?;
        if mount_out.status.success() {
            let stdout = String::from_utf8_lossy(&mount_out.stdout);
            let device = stdout.lines().find(|l| l.contains("/Volumes/")).and_then(|l| l.split_whitespace().next());
            let app_bundle_file = format!("{app_name}.app");
            let script = format!(
                r#"tell application "Finder"
    tell disk "{app_name}"
        open
        set current view of container window to icon view
        set toolbar visible of container window to false
        set statusbar visible of container window to false
        set the bounds of container window to {{200, 140, 840, 540}}
        set viewOptions to the icon view options of container window
        set arrangement of viewOptions to not arranged
        set icon size of viewOptions to 108
        set text size of viewOptions to 13
        set background picture of viewOptions to file ".background:bg.png"
        set position of item "{app_bundle_file}" to {{175, 195}}
        set position of item "Applications" to {{465, 195}}
        close
        open
        update without registering applications
        delay 1
        close
    end tell
end tell"#
            );
            let _ = Command::new("osascript").args(["-e", &script]).status();
            let _ = Command::new("sync").status();
            if let Some(dev) = device {
                let _ = Command::new("hdiutil").args(["detach", dev, "-quiet"]).status();
            }
        }

        // 2) In finales komprimiertes UDZO-DMG konvertieren.
        let hdi_conv = Command::new("hdiutil")
            .args(["convert"])
            .arg(&rw_dmg)
            .args(["-format", "UDZO", "-imagekey", "zlib-level=9", "-o"])
            .arg(&dmg_path)
            .status()
            .map_err(|e| format!("hdiutil convert: {e}"))?;
        let _ = fs::remove_file(&rw_dmg);
        if !hdi_conv.success() {
            return Err("hdiutil UDZO-Komprimierung fehlgeschlagen".into());
        }
        if let Some(dmg_args) = sign.codesign_dmg_args(&dmg_path) {
            run_tool("codesign", &dmg_args, "DMG signieren")?;
            notarize_and_staple(&sign, &dmg_path)?;
        }
        let dmg_size = fs::metadata(&dmg_path).map(|m| m.len()).unwrap_or(0);
        println!("✓ Gestyltes DMG fertig: {} ({})", dmg_path.display(), format_bytes(dmg_size));
    }

    if install {
        println!("4/4 Installiere {app_name}.app …");
        let dst_dir = if Path::new("/Applications").exists() && can_write_dir(Path::new("/Applications")) {
            PathBuf::from("/Applications")
        } else {
            let home_apps = PathBuf::from(env::var("HOME").unwrap_or_default()).join("Applications");
            fs::create_dir_all(&home_apps).map_err(|e| e.to_string())?;
            home_apps
        };
        let target = dst_dir.join(format!("{app_name}.app"));
        if target.exists() {
            fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
        }
        let cp = Command::new("cp").args(["-R"]).arg(&app_dir).arg(&target).status().map_err(|e| e.to_string())?;
        if !cp.success() {
            return Err(format!("Installation nach {} fehlgeschlagen", target.display()));
        }
        println!("✓ Installiert: {} (direkt per Spotlight oder `open {:?}` startbar)", target.display(), target);
    }

    Ok(())
}

fn can_write_dir(dir: &Path) -> bool {
    let probe = dir.join(format!(".velt-probe-{}", std::process::id()));
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn title_case(s: &str) -> String {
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

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    let mut sum = 0;
    for e in rd.flatten() {
        let path = e.path();
        if let Ok(md) = fs::symlink_metadata(&path) {
            if md.is_dir() {
                sum += dir_size(&path);
            } else {
                sum += md.len();
            }
        }
    }
    sum
}

/// Erzeugt ein cleanes minimalistisches shadcn/Velt App-Icon (Squircle + V-Blitz) als `.icns`.
fn generate_icns(dst: &Path) -> Result<(), String> {
    let tmp = env::temp_dir().join(format!("velt-icon-{}.iconset", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    for (size, name) in [
        (16, "icon_16x16.png"),
        (32, "icon_16x16@2x.png"),
        (32, "icon_32x32.png"),
        (64, "icon_32x32@2x.png"),
        (128, "icon_128x128.png"),
        (256, "icon_128x128@2x.png"),
        (256, "icon_256x256.png"),
        (512, "icon_256x256@2x.png"),
        (512, "icon_512x512.png"),
    ] {
        write_icon_png(&tmp.join(name), size)?;
    }
    let ok = Command::new("iconutil")
        .args(["-c", "icns", "-o"])
        .arg(dst)
        .arg(&tmp)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let _ = fs::remove_dir_all(&tmp);
    if ok { Ok(()) } else { Err("iconutil fehlgeschlagen".into()) }
}

fn write_icon_png(path: &Path, size: u32) -> Result<(), String> {
    let mut px = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let half = s * 0.5;
    let margin = s * 0.09;
    let box_half = half - margin;
    let rad = s * 0.22;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5 - half;
            let fy = y as f32 + 0.5 - half;
            // Squircle-SDF (n = 4)
            let qx = fx.abs() - box_half + rad;
            let qy = fy.abs() - box_half + rad;
            let mx = qx.max(0.0);
            let my = qy.max(0.0);
            let outer = (mx.powi(4) + my.powi(4)).powf(0.25);
            let d = outer + qx.max(qy).min(0.0) - rad;
            let alpha = (0.5 - d).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            // Dunkle Zinc-Fläche (#141418 → #09090b) + subtiler Top-Rand
            let grad = ((y as f32) / s).clamp(0.0, 1.0);
            let mut r = 24.0 - grad * 13.0;
            let mut g = 24.0 - grad * 13.0;
            let mut b = 27.0 - grad * 14.0;
            // Feine helle Innenkante
            if d > -s * 0.015 {
                r += 32.0;
                g += 32.0;
                b += 36.0;
            }
            // Sauberes weißes "V"-Monogramm in der Mitte
            let nx = fx / s;
            let ny = fy / s;
            let in_v = ny > -0.22 && ny < 0.24 && {
                let target_x = (0.22 - ny) * 0.52;
                (nx.abs() - target_x).abs() < 0.055
            };
            if in_v {
                r = 250.0;
                g = 250.0;
                b = 252.0;
            }
            let idx = ((y * size + x) * 4) as usize;
            px[idx] = r.clamp(0.0, 255.0) as u8;
            px[idx + 1] = g.clamp(0.0, 255.0) as u8;
            px[idx + 2] = b.clamp(0.0, 255.0) as u8;
            px[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    let f = fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), size, size);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().and_then(|mut w| w.write_image_data(&px)).map_err(|e| e.to_string())
}

/// Erzeugt ein dunkles shadcn-Retina-Hintergrundbild für das macOS-DMG-Installationsfenster:
/// dezentes Punkt-Raster, zwei abgerundete Drop-Karten (links App, rechts Programme) und
/// ein gestochen scharfer Pfeil in der Mitte.
fn write_dmg_background_png(path: &Path, w: u32, h: u32) -> Result<(), String> {
    let mut px = vec![0u8; (w * h * 4) as usize];
    let (wf, hf) = (w as f32, h as f32);

    let sd_round_box = |px: f32, py: f32, cx: f32, cy: f32, bx: f32, by: f32, rad: f32| -> f32 {
        let qx = (px - cx).abs() - bx + rad;
        let qy = (py - cy).abs() - by + rad;
        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad
    };

    let sd_seg = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| -> f32 {
        let (pax, pay) = (px - ax, py - ay);
        let (bax, bay) = (bx - ax, by - ay);
        let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(1e-5)).clamp(0.0, 1.0);
        (pax - bax * h).hypot(pay - bay * h)
    };

    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // Sanftes radiales Licht im Zinc-Dunkel (#121216 → #09090b)
            let dx = (fx - wf * 0.5) / (wf * 0.65);
            let dy = (fy - hf * 0.42) / (hf * 0.7);
            let glow = (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0).powf(2.0);
            let mut r = 10.0 + glow * 13.0;
            let mut g = 10.0 + glow * 13.0;
            let mut b = 12.0 + glow * 16.0;

            // Dezentes Punkt-Raster alle 24 pt
            if x % 24 == 12 && y % 24 == 12 {
                r += 16.0;
                g += 16.0;
                b += 20.0;
            }

            // Zwei feine Drop-Zone-Karten: links (App) & rechts (Applications)
            for cx in [175.0f32, 465.0f32] {
                let d = sd_round_box(fx, fy, cx, 195.0, 82.0, 86.0, 18.0);
                let fill_a = (0.5 - d).clamp(0.0, 1.0);
                if fill_a > 0.0 {
                    r += fill_a * 9.0;
                    g += fill_a * 9.0;
                    b += fill_a * 11.0;
                }
                let border_a = (1.0 - (d.abs() - 0.5).max(0.0)).clamp(0.0, 1.0);
                if border_a > 0.0 {
                    r += border_a * 26.0;
                    g += border_a * 26.0;
                    b += border_a * 32.0;
                }
            }

            // Sauberer Pfeil in der Mitte (286 → 354, y = 195)
            let d_shaft = sd_seg(fx, fy, 286.0, 195.0, 352.0, 195.0) - 1.6;
            let d_top = sd_seg(fx, fy, 336.0, 180.0, 353.0, 195.0) - 1.6;
            let d_bot = sd_seg(fx, fy, 336.0, 210.0, 353.0, 195.0) - 1.6;
            let d_arrow = d_shaft.min(d_top).min(d_bot);
            let arrow_a = (0.6 - d_arrow).clamp(0.0, 1.0);
            if arrow_a > 0.0 {
                r = r * (1.0 - arrow_a) + 228.0 * arrow_a;
                g = g * (1.0 - arrow_a) + 228.0 * arrow_a;
                b = b * (1.0 - arrow_a) + 234.0 * arrow_a;
            }

            let idx = ((y * w + x) * 4) as usize;
            px[idx] = r.clamp(0.0, 255.0) as u8;
            px[idx + 1] = g.clamp(0.0, 255.0) as u8;
            px[idx + 2] = b.clamp(0.0, 255.0) as u8;
            px[idx + 3] = 255;
        }
    }

    let f = fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().and_then(|mut wr| wr.write_image_data(&px)).map_err(|e| e.to_string())
}

// ====================================================================== keygen & release

fn cmd_keygen(args: &[String]) -> Result<(), String> {
    let out = PathBuf::from(flag_val(args, "--out").unwrap_or_else(|| "keys/velt-signing.key".into()));
    let app_id = flag_val(args, "--id")
        .or_else(|| project_package().map(|p| format!("com.example.{}", p.0.replace('_', "-"))))
        .unwrap_or_else(|| "com.example.app".into());
    // Ein überschriebener Schlüssel heißt: keine ausgelieferte App bekommt je wieder ein Update.
    if out.exists() && !has_flag(args, "--force") {
        return Err(format!(
            "{} existiert schon. Ein neuer Schlüssel macht Updates für alle bereits ausgelieferten Versionen \
             unmöglich (sie vertrauen dem alten Public Key). Wirklich ersetzen: `velt keygen --force`",
            out.display()
        ));
    }
    if let Some(p) = out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let sk = SigningKey::generate().map_err(|e| e.to_string())?;
    let pk = sk.public_key();
    fs::write(&out, sk.to_key_file(&app_id)).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o600));
    }
    println!("✓ Ed25519-Schlüssel gespeichert: {} (geheim halten, nie einchecken – sicher sichern!)", out.display());
    println!("  Public Key (in die App einbetten): {}", pk.to_base64());
    Ok(())
}

fn cmd_release(args: &[String]) -> Result<(), String> {
    let app = PathBuf::from(flag_val(args, "--app").ok_or("Fehlt: --app <Pfad/zur/App.app>")?);
    let version = flag_val(args, "--version").ok_or("Fehlt: --version <z.B. 0.2.0>")?;
    let key_path = PathBuf::from(flag_val(args, "--key").ok_or("Fehlt: --key <velt-signing.key>")?);
    let out = PathBuf::from(flag_val(args, "--out").unwrap_or_else(|| format!("dist/release-{version}")));
    let prev = flag_val(args, "--prev").map(PathBuf::from);
    let notes = flag_val(args, "--notes").unwrap_or_default();

    let plist_xml = fs::read_to_string(app.join("Contents/Info.plist")).unwrap_or_default();
    let app_id = flag_val(args, "--id")
        .or_else(|| plist_string(&plist_xml, "CFBundleIdentifier"))
        .ok_or("Keine App-Kennung: `--id <bundle.id>` angeben oder eine App mit CFBundleIdentifier wählen")?;
    let bundle_name = app.file_name().and_then(|n| n.to_str()).unwrap_or("App.app").to_string();

    let prev_version = prev
        .as_ref()
        .and_then(|p| fs::read_to_string(p.join("Contents/Info.plist")).ok())
        .and_then(|xml| plist_string(&xml, "CFBundleShortVersionString"))
        .unwrap_or_else(|| "0.0.0".into());

    let sk_str = fs::read_to_string(&key_path).map_err(|e| format!("Key lesen: {e}"))?;
    let sk = SigningKey::from_key_file(&sk_str).map_err(|e| e.to_string())?;

    let files_dir = out.join("files");
    let patches_dir = out.join("patches");
    fs::create_dir_all(&files_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&patches_dir).map_err(|e| e.to_string())?;

    let scanned = scan_bundle(&app).map_err(|e| e.to_string())?;
    let prev_map: HashMap<String, Vec<u8>> = if let Some(prev_app) = &prev {
        let mut m = HashMap::new();
        for e in scan_bundle(prev_app).map_err(|e| e.to_string())? {
            if e.kind == EntryKind::File
                && let Ok(bytes) = fs::read(prev_app.join(&e.path))
            {
                m.insert(e.path, bytes);
            }
        }
        m
    } else {
        HashMap::new()
    };

    let mut entries: Vec<FileEntry> = Vec::new();
    let mut total_full = 0u64;
    let mut total_delta = 0u64;

    for mut e in scanned {
        if e.kind == EntryKind::File {
            let new_bytes = fs::read(app.join(&e.path)).map_err(|err| err.to_string())?;
            let hash = if e.sha256.is_empty() { sha256_hex(&new_bytes) } else { e.sha256.clone() };
            e.sha256 = hash.clone();
            e.url = Some(format!("files/{hash}"));
            fs::write(files_dir.join(&hash), &new_bytes).map_err(|err| err.to_string())?;
            total_full += new_bytes.len() as u64;

            if let Some(old_bytes) = prev_map.get(&e.path) {
                let old_hash = sha256_hex(old_bytes);
                if old_hash == hash {
                    // Unverändert → 0 Bytes Transfer!
                } else if let Ok(patch_bytes) = diff_patch_bytes(old_bytes, &new_bytes)
                    && (patch_bytes.len() as u64) * 4 < (new_bytes.len() as u64) * 3
                {
                    let p_hash = sha256_hex(&patch_bytes);
                    let p_name = format!("{}-to-{}.bsdiff", &old_hash[..12], &hash[..12]);
                    fs::write(patches_dir.join(&p_name), &patch_bytes).map_err(|err| err.to_string())?;
                    total_delta += patch_bytes.len() as u64;
                    e.patches.push(PatchEntry {
                        from_version: prev_version.clone(),
                        from_sha256: old_hash,
                        url: format!("patches/{p_name}"),
                        sha256: p_hash,
                        size: patch_bytes.len() as u64,
                    });
                } else {
                    total_delta += new_bytes.len() as u64;
                }
            } else {
                total_delta += new_bytes.len() as u64;
            }
        }
        entries.push(e);
    }

    let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let manifest = Manifest {
        format: FORMAT,
        app_id,
        version: version.clone(),
        pub_date: rfc3339(now_secs),
        notes,
        bundle: bundle_name,
        files: entries,
    };
    let json = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    let sig = sk.sign_to_file_contents(&json);
    fs::write(out.join("manifest.json"), &json).map_err(|e| e.to_string())?;
    fs::write(out.join("manifest.json.sig"), sig).map_err(|e| e.to_string())?;

    println!("✓ Release v{version} erstellt in {}", out.display());
    println!("  Vollgröße:  {}", format_bytes(total_full));
    if prev.is_some() {
        let saved = if total_full > 0 { 100.0 * (1.0 - total_delta as f64 / total_full as f64) } else { 0.0 };
        println!("  Delta-Size: {} ({:.1} % gespart)", format_bytes(total_delta), saved);
    }
    println!("  Signatur:   Ed25519 (manifest.json.sig)");
    Ok(())
}

// ====================================================================== doctor

fn cmd_doctor() -> Result<(), String> {
    println!("velt doctor – Systemprüfung\n");
    // (Werkzeug, Argumente, wofür es gebraucht wird, Pflicht?)
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut checks: Vec<(&str, &[&str], &str, bool)> =
        vec![("rustc", &["--version"], "alles", true), ("cargo", &["--version"], "alles", true)];
    #[cfg(target_os = "macos")]
    checks.extend([
        ("sw_vers", &["-productVersion"][..], "Systeminfo", false),
        // codesign/iconutil kennen kein `--version`: hier zählt nur, dass sie starten.
        ("codesign", &[][..], "velt bundle / velt install", false),
        ("iconutil", &[][..], "App-Icon in velt bundle", false),
        ("hdiutil", &["info"][..], "velt bundle --dmg", false),
        ("xcrun", &["--find", "notarytool"][..], "velt bundle --notarize", false),
    ]);
    let mut missing_required = Vec::new();
    let mut missing_optional = Vec::new();
    for (name, args, used_for, required) in checks {
        if !check_tool(name, args) {
            if required {
                missing_required.push(name);
            } else {
                missing_optional.push((name, used_for));
            }
        }
    }
    println!();
    if !missing_required.is_empty() {
        return Err(format!(
            "Nicht bereit: {} {}. Rust installieren: https://rustup.rs",
            missing_required.join(" und "),
            if missing_required.len() == 1 { "fehlt" } else { "fehlen" }
        ));
    }
    if missing_optional.is_empty() {
        println!("Alles bereit für `velt new`, `velt dev`, `velt bundle --dmg`, `velt install` und `velt release`.");
    } else {
        println!("Bereit für `velt new`, `velt dev` und `velt release` – aber eingeschränkt:");
        for (name, used_for) in &missing_optional {
            println!("  ✗ {name} fehlt → {used_for} geht nicht");
        }
        #[cfg(target_os = "macos")]
        println!("  Tipp: `xcode-select --install` installiert die Apple-Werkzeuge.");
    }
    Ok(())
}

/// `true`, wenn das Werkzeug startet und – falls Argumente angegeben sind – erfolgreich endet.
fn check_tool(name: &str, args: &[&str]) -> bool {
    match Command::new(name).args(args).output() {
        Ok(out) if args.is_empty() || out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let line = stdout.lines().next().unwrap_or("").trim().to_string();
            let detail = if line.is_empty() || line.len() > 60 { "verfügbar".to_string() } else { line };
            println!("  ✓ {name:<10} {detail}");
            true
        }
        Ok(out) => {
            println!("  ✗ {name:<10} startet, meldet aber einen Fehler (Code {:?})", out.status.code());
            false
        }
        Err(_) => {
            println!("  ✗ {name:<10} nicht gefunden");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn strs(v: &[OsString]) -> Vec<&str> {
        v.iter().map(|s| s.to_str().unwrap()).collect()
    }

    const ID: &str = "Developer ID Application: Velt GmbH (ABCDE12345)";

    #[test]
    fn adhoc_is_default() {
        let plan = SignPlan::resolve(&args(&["--bin", "demo", "--dmg"]), |_| None).unwrap();
        assert_eq!(plan, SignPlan { identity: None, entitlements: None, notary_profile: None });
        assert_eq!(
            strs(&plan.codesign_app_args(Path::new("dist/Demo.app"))),
            ["--force", "--deep", "--sign", "-", "dist/Demo.app"]
        );
        assert!(plan.codesign_dmg_args(Path::new("x.dmg")).is_none());
        assert!(plan.notarize_args(Path::new("x.dmg")).is_none());
    }

    #[test]
    fn developer_id_signing_args() {
        let plan = SignPlan::resolve(&args(&["--sign", ID, "--notarize", "velt-notary"]), |_| None).unwrap();
        assert_eq!(
            strs(&plan.codesign_app_args(Path::new("dist/Demo.app"))),
            ["--force", "--options", "runtime", "--timestamp", "--sign", ID, "dist/Demo.app"]
        );
        assert_eq!(
            strs(&plan.codesign_dmg_args(Path::new("dist/Demo-1.0.dmg")).unwrap()),
            ["--force", "--timestamp", "--sign", ID, "dist/Demo-1.0.dmg"]
        );
        assert_eq!(
            strs(&plan.notarize_args(Path::new("dist/Demo-1.0.dmg")).unwrap()),
            ["notarytool", "submit", "dist/Demo-1.0.dmg", "--keychain-profile", "velt-notary", "--wait"]
        );
        assert_eq!(strs(&staple_args(Path::new("dist/Demo.app"))), ["stapler", "staple", "dist/Demo.app"]);
        assert_eq!(
            strs(&ditto_zip_args(Path::new("dist/Demo.app"), Path::new("dist/Demo.notarize.zip"))),
            ["-c", "-k", "--keepParent", "dist/Demo.app", "dist/Demo.notarize.zip"]
        );
    }

    #[test]
    fn entitlements_are_passed() {
        let ent = std::env::temp_dir().join(format!("velt-ent-{}.plist", std::process::id()));
        fs::write(&ent, "<plist/>").unwrap();
        let plan =
            SignPlan::resolve(&args(&["--sign", ID, "--entitlements", ent.to_str().unwrap()]), |_| None).unwrap();
        let a = plan.codesign_app_args(Path::new("A.app"));
        let s = strs(&a);
        let i = s.iter().position(|x| *x == "--entitlements").unwrap();
        assert_eq!(s[i + 1], ent.to_str().unwrap());
        assert_eq!(*s.last().unwrap(), "A.app");
        let _ = fs::remove_file(&ent);
        assert!(SignPlan::resolve(&args(&["--sign", ID, "--entitlements", "/gibt/es/nicht.plist"]), |_| None).is_err());
    }

    #[test]
    fn env_vars_and_precedence() {
        let env = |k: &str| match k {
            SIGN_ENV => Some(ID.to_string()),
            NOTARY_ENV => Some("aus-env".to_string()),
            _ => None,
        };
        let plan = SignPlan::resolve(&args(&[]), env).unwrap();
        assert_eq!(plan.identity.as_deref(), Some(ID));
        assert_eq!(plan.notary_profile.as_deref(), Some("aus-env"));
        let plan = SignPlan::resolve(&args(&["--notarize", "cli"]), env).unwrap();
        assert_eq!(plan.notary_profile.as_deref(), Some("cli"), "Kommandozeile vor Umgebung");
        // Leere Variablen zählen nicht.
        let plan = SignPlan::resolve(&args(&[]), |_| Some("  ".into())).unwrap();
        assert_eq!(plan.identity, None);
    }

    #[test]
    fn invalid_combinations() {
        assert!(SignPlan::resolve(&args(&["--notarize", "p"]), |_| None).is_err(), "Notarisieren ohne Identität");
        assert!(SignPlan::resolve(&args(&["--sign"]), |_| None).is_err());
        assert!(SignPlan::resolve(&args(&["--sign", "--dmg"]), |_| None).is_err());
        assert!(SignPlan::resolve(&args(&["--sign", "-"]), |_| None).is_err());
        assert!(SignPlan::resolve(&args(&["--entitlements", "x.plist"]), |_| None).is_err());
    }

    #[test]
    fn bundle_flags_are_checked() {
        assert!(check_bundle_flags(&args(&["--bin", "demo", "--dmg", "--sign", ID, "--notarize", "p"])).is_ok());
        assert!(check_bundle_flags(&args(&["--sing", ID])).is_err(), "Tippfehler darf nicht still unsigniert bauen");
        assert!(check_bundle_flags(&args(&["demo"])).is_err());
    }
}
