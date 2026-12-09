//! `velt` – Ein-Werkzeug-CLI für Velt Desktop-Apps (Übersicht: `velt --help`):
//!
//! - Projekt: `new` (Templates + Projekt-Extras), `add`/`list`/`search` (UI-Pakete, Kit, Plugins)
//! - Entwickeln & Testen: `dev` (dev.rs: Hot-Patch/Neubau), `docs` (docs.rs: Guide offline),
//!   `devtools` (devtools_cli.rs: laufende App steuern), `mcp` (mcp.rs: MCP-Server für KI-Agents),
//!   `doctor` (doctor.rs: Systemprüfung)
//! - Ausliefern: `bundle`/`install` (bundle/: macOS .app/.dmg mit Signatur und Notarisierung,
//!   Windows .zip + Inno-Setup-Installer, Linux .tar.gz/.deb/AppImage), `keygen` und `release`
//!   (signierte Delta-Updates, hier in main.rs)
//! - CLI: `self-update` (selfupdate.rs)

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use velt_update::{
    EntryKind, FORMAT, FileEntry, Manifest, PatchEntry, SigningKey, diff_patch_bytes, format_bytes, plist_string,
    rfc3339, scan_bundle, sha256_hex,
};

mod bundle;
mod dev;
mod devtools_cli;
mod docs;
mod doctor;
mod extras;
#[cfg(test)]
mod extras_walk;
mod mcp;
mod new;
mod plugin;
mod registry;
mod selfupdate;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if matches!(args[0].as_str(), "-V" | "--version" | "version") {
        println!("velt {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    // `velt help [befehl]`
    if args[0] == "help" {
        match args.get(1).map(String::as_str) {
            None => println!("{HELP}"),
            Some(cmd) if COMMANDS.contains(&cmd) => print_command_help(cmd),
            Some(other) => {
                eprintln!("velt fehler: Unbekannter Befehl '{other}'. Hilfe mit `velt --help`.");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    // `velt <befehl> --help` zeigt nur Hilfe – und startet nie einen Build o. Ä.
    if COMMANDS.contains(&args[0].as_str()) && args[1..].iter().any(|a| a == "-h" || a == "--help") {
        print_command_help(&args[0]);
        return ExitCode::SUCCESS;
    }
    let res = match args[0].as_str() {
        "new" => new::cmd_new(&args[1..]),
        "add" => registry::cmd_add(&args[1..]),
        "list" => registry::cmd_list(),
        "search" => registry::cmd_search(&args[1..]),
        "docs" => docs::cmd_docs(&args[1..]),
        "dev" => dev::cmd_dev(&args[1..]),
        "bundle" => bundle::cmd_bundle(&args[1..], false),
        "install" => bundle::cmd_bundle(&args[1..], true),
        "keygen" => cmd_keygen(&args[1..]),
        "release" => cmd_release(&args[1..]),
        "doctor" => doctor::cmd_doctor(&args[1..]),
        "self-update" => selfupdate::cmd_self_update(&args[1..]),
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

/// Alle Befehle: `velt help <befehl>`, `velt <befehl> --help` und der Test der Hilfe prüfen dagegen.
const COMMANDS: &[&str] = &[
    "new",
    "add",
    "list",
    "search",
    "dev",
    "docs",
    "devtools",
    "mcp",
    "doctor",
    "bundle",
    "install",
    "keygen",
    "release",
    "self-update",
];

const HELP: &str = r#"velt – GPU-native Desktop-Apps in Rust (shadcn/ui, 120 FPS, signierte Delta-Updates)

AUFRUF:
  velt <befehl> [optionen]              Details: velt <befehl> --help  (oder: velt help <befehl>)

PROJEKT:
  velt new <name> [--template minimal|dashboard|ai-chat|plugin] [--velt-path <ordner> | --velt-git <url>]
                                        Neues Projekt, startet sofort mit `cargo run`; mit AGENTS.md,
                                        CLAUDE.md, .mcp.json, CI und Devcontainer
                                        (plugin = eigenes UI-Paket `velt-<name>` zum Veröffentlichen)
  velt add <paket…> [--force]           Fertige UI-Pakete installieren/aktualisieren (eigene Änderungen
                                        bleiben erhalten; --force sichert sie als .bak und überschreibt)
  velt add kit                          Komponenten-Kit (Paket velt-kit) aktivieren
  velt add <name>                       Plugin `velt-<name>` von crates.io installieren (wie npm install)
  velt add --crate <crate…>             Beliebige Cargo-Crates hinzufügen (cargo add)
  velt list                             Alle installierbaren Velt-Pakete & Templates
  velt search <begriff…>                Velt-Plugins auf crates.io suchen

ENTWICKELN & TESTEN:
  velt dev [--bin <paket>]              Starten & bei Dateiänderungen live nachziehen (Hot-Patch oder
                                        Neubau); die App läuft mit Devtools
  velt docs [kapitel | --search <begriffe> | --llms | --quick [thema]]
                                        Velt-Guide offline (Englisch): Kapitel, Suche, alles für KI-Agents,
                                        deutsche Spickzettel
  velt devtools <befehl>                Laufende App sehen & steuern: tree, screenshot, click, type,
                                        logs … (Details: `velt devtools --help`)
  velt mcp [--project <ordner>] [--headless]
                                        MCP-Server (stdio) für KI-Agents: bauen, starten, sehen, klicken
  velt doctor [--json]                  Prüft Rust, C-Toolchain, Bibliotheken, GPU & Umgebung
                                        (Exit-Code 1, wenn etwas das Bauen/Starten blockiert)

AUSLIEFERN:
  velt bundle [--bin <name>] [--name <Titel>] [--version <0.1.0>] [--id <app.id>] [--icon <png|icns|ico>]
              [--update-url <url> --update-key <base64>] [--url-scheme <schema>]
              [--dmg] [--sign <Identität>] [--entitlements <datei>] [--notarize <profil>]
                                        Release bauen und für dieses System verpacken: macOS .app (+ .dmg,
                                        Signatur, Notarisierung), Windows .zip + Installer, Linux .tar.gz,
                                        .deb, AppImage (Details: `velt bundle --help`)
  velt install [optionen wie bundle]    Bauen, verpacken und auf diesem Rechner installieren
  velt keygen [--out <datei>] [--id <app.id>] [--force]
                                        Ed25519-Schlüssel für signierte Updates erzeugen
                                        (überschreibt einen vorhandenen nur mit --force)
  velt release --app <Neu.app> --version <v> --key <datei> [--prev <Alt.app>] [--out <ordner>]
               [--notes <text>] [--id <app.id>]
                                        Signiertes Delta-Release (bsdiff + Ed25519) bauen

CLI:
  velt self-update [--check] [--version <v>] [--force] [--dry-run]
                                        velt auf demselben Weg aktualisieren, auf dem es kam
  velt --version                        Version anzeigen"#;

fn print_command_help(cmd: &str) {
    match cmd {
        "bundle" | "install" => bundle::print_help(cmd),
        "add" | "list" | "search" => registry::print_help(cmd),
        "new" => new::print_help(),
        "dev" => dev::print_help(),
        "docs" => docs::print_help(),
        "devtools" => devtools_cli::print_help(),
        "mcp" => mcp::print_help(),
        "doctor" => doctor::print_help(),
        "keygen" => print_keygen_help(),
        "release" => print_release_help(),
        "self-update" => selfupdate::print_help(),
        _ => println!("{HELP}"),
    }
}

fn flag_val(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

// ====================================================================== Projekt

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

// ====================================================================== keygen & release

fn print_keygen_help() {
    println!(
        r#"velt keygen – Ed25519-Schlüssel für signierte Updates erzeugen (einmal je App)

AUFRUF:
  velt keygen [--out <datei>] [--id <app.id>] [--force]

  --out <datei>    Schlüsseldatei (Vorgabe: keys/velt-signing.key)
  --id <app.id>    App-Kennung im Kopf der Datei (Vorgabe: com.example.<paket> aus ./Cargo.toml)
  --force          vorhandene Datei ersetzen – ausgelieferte Versionen vertrauen nur dem alten
                   Schlüssel und nehmen danach keine Updates mehr an

Gibt den Public Key (Base64) aus: er gehört in die App (`App::updater(..)`). Den geheimen
Schlüssel sichern und nie einchecken (`velt new` ignoriert keys/ und *.key). Weiter mit
`velt release`."#
    );
}

fn print_release_help() {
    println!(
        r#"velt release – signiertes Update-Verzeichnis für den Delta-Updater bauen

AUFRUF:
  velt release --app <Neu.app> --version <v> --key <datei> [optionen]

  --app <Neu.app>      die neue App (z. B. aus `velt bundle`)
  --version <v>        Version dieses Releases, z. B. 1.1.0
  --key <datei>        geheimer Schlüssel aus `velt keygen`
  --prev <Alt.app>     die zuletzt ausgelieferte App: geänderte Dateien kommen als bsdiff-Patch,
                       unveränderte gar nicht (ohne: nur volle Dateien)
  --out <ordner>       Ziel (Vorgabe: dist/release-<v>)
  --notes <text>       Release-Notes, die die App im Update-Dialog zeigt
  --id <app.id>        App-Kennung (Vorgabe: CFBundleIdentifier aus der Info.plist der App)

Ergebnis: manifest.json + manifest.json.sig (Ed25519), files/ und patches/ – alles relativ,
also auf jeden statischen Host hochladen, sodass manifest.json unter der Feed-URL liegt.

BEISPIEL:
  velt release --app dist/Notes.app --prev releases/1.0.0/Notes.app \
    --version 1.1.0 --key keys/velt-signing.key --notes "Schnellere Suche""#
    );
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_names_every_command_and_option() {
        for cmd in COMMANDS {
            assert!(HELP.contains(&format!("\n  velt {cmd}")), "`velt --help` nennt `velt {cmd}` nicht");
        }
        // Optionen, die die Befehle kennen – die Übersicht darf keine verschweigen.
        for opt in [
            "--template",
            "--velt-path",
            "--force",
            "--crate",
            "--bin <paket>",
            "--quick",
            "--search",
            "--llms",
            "--project",
            "--headless",
            "--json",
            "--dmg",
            "--icon <png|icns|ico>",
            "--update-url",
            "--update-key",
            "--url-scheme",
            "--out <datei>",
            "--id <app.id>",
            "--prev",
            "--out <ordner>",
            "--notes",
            "--check",
            "--dry-run",
        ] {
            assert!(HELP.contains(opt), "`velt --help` nennt {opt} nicht");
        }
    }
}
