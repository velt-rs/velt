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
mod limit;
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
        "sign" => cmd_sign(&args[1..]),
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
    "sign",
    "self-update",
];

const HELP: &str = r#"velt – GPU-native Desktop-Apps in Rust

AUFRUF:
  velt <befehl> [optionen]              Details: velt <befehl> --help  (oder: velt help <befehl>)

PROJEKT:
  velt new <name> [--template minimal|dashboard|ai-chat|plugin] [--velt-path <ordner> | --velt-git <url>]
                                        Neues Projekt, startet sofort mit `cargo run`; mit AGENTS.md,
                                        CLAUDE.md, .mcp.json, CI und Devcontainer
                                        (plugin = eigenes UI-Paket `velt-<name>` zum Veröffentlichen)
  velt add <paket…> [--force]           Fertige UI-Pakete installieren/aktualisieren (eigene Änderungen
                                        bleiben erhalten; --force sichert sie als .bak und überschreibt)
  velt add kit                          Optionales Komponenten-Kit (Paket velt-kit) aktivieren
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
  velt sign --key <datei> <datei>…
                                        Release-Dateien signieren (<datei>.sig und <datei>.sig.ssh)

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
        "sign" => print_sign_help(),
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

/// Schreibt den geheimen Schlüssel atomar mit privaten Rechten (0600 auf Unix). Die Datei
/// entsteht zuerst als neue Temp-Datei (`create_new`, kein Symlink-Folgen) und wird dann über
/// den Zielnamen umbenannt; ein Symlink am Ziel wird nie verfolgt.
fn write_secret_key(out: &std::path::Path, body: &str) -> Result<(), String> {
    use std::io::Write;
    let dir = out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| std::path::Path::new("."));
    let name = out.file_name().and_then(|n| n.to_str()).unwrap_or("key");
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    for attempt in 0..16u32 {
        let tmp = dir.join(format!(".{name}.tmp-{}-{stamp}-{attempt}", std::process::id()));
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = match opts.open(&tmp) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Schlüsseldatei {}: {e}", tmp.display())),
        };
        let result = (|| -> Result<(), String> {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                f.set_permissions(fs::Permissions::from_mode(0o600))
                    .map_err(|e| format!("Rechte für {}: {e}", tmp.display()))?;
            }
            f.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
            f.sync_all().map_err(|e| e.to_string())?;
            drop(f);
            fs::rename(&tmp, out).map_err(|e| e.to_string())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        return result;
    }
    Err(format!("{}: kein freier Temp-Dateiname", out.display()))
}

fn print_sign_help() {
    println!(
        r#"velt sign – Release-Dateien mit Ed25519 signieren

AUFRUF:
  velt sign --key <signing.key> <datei>…

Schreibt je Datei zwei Signaturen:
  <datei>.sig      Base64-Ed25519 (wie manifest.json.sig; `velt self-update` prüft damit install.sh)
  <datei>.sig.ssh  OpenSSH-SSHSIG (Namespace „velt“; `install.sh` prüft SHA256SUMS mit ssh-keygen)

Der öffentliche Schlüssel ist in install.sh und `velt self-update` fest verankert."#
    );
}

fn cmd_keygen(args: &[String]) -> Result<(), String> {
    let out = PathBuf::from(flag_val(args, "--out").unwrap_or_else(|| "keys/velt-signing.key".into()));
    let app_id = flag_val(args, "--id")
        .or_else(|| project_package().map(|p| format!("com.example.{}", p.0.replace('_', "-"))))
        .unwrap_or_else(|| "com.example.app".into());
    // Ein überschriebener Schlüssel heißt: keine ausgelieferte App bekommt je wieder ein Update.
    let force = has_flag(args, "--force");
    if out.symlink_metadata().is_ok() && !force {
        return Err(format!(
            "{} existiert schon. Ein neuer Schlüssel macht Updates für alle bereits ausgelieferten Versionen \
             unmöglich (sie vertrauen dem alten Public Key). Wirklich ersetzen: `velt keygen --force`",
            out.display()
        ));
    }
    if let Ok(meta) = out.symlink_metadata() {
        if meta.file_type().is_symlink() {
            return Err(format!("{} ist ein Symlink – Schlüsseldatei wird dort nicht geschrieben", out.display()));
        }
        if !meta.is_file() {
            return Err(format!("{} ist keine reguläre Datei", out.display()));
        }
    }
    if let Some(p) = out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let sk = SigningKey::generate().map_err(|e| e.to_string())?;
    let pk = sk.public_key();
    write_secret_key(&out, &sk.to_key_file(&app_id))?;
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

fn cmd_sign(args: &[String]) -> Result<(), String> {
    let key_path = PathBuf::from(flag_val(args, "--key").ok_or("Fehlt: --key <signing.key>")?);
    let mut files: Vec<PathBuf> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--key" => {
                let _ = it.next();
            }
            other if other.starts_with('-') => return Err(format!("Unbekannte Option '{other}'")),
            _ => files.push(PathBuf::from(a)),
        }
    }
    if files.is_empty() {
        return Err("Keine Dateien angegeben: `velt sign --key <signing.key> <datei>…`".into());
    }
    let key_text = fs::read_to_string(&key_path).map_err(|e| format!("Schlüssel {} lesen: {e}", key_path.display()))?;
    let sk = SigningKey::from_key_file(&key_text).map_err(|e| e.to_string())?;
    for file in &files {
        let data = fs::read(file).map_err(|e| format!("{} lesen: {e}", file.display()))?;
        let sig = format!("{}.sig", file.display());
        let ssh = format!("{}.sig.ssh", file.display());
        fs::write(&sig, sk.sign_to_file_contents(&data)).map_err(|e| format!("{sig}: {e}"))?;
        fs::write(&ssh, sk.sign_ssh(&data, "velt")).map_err(|e| format!("{ssh}: {e}"))?;
        println!("✓ {} signiert ({sig}, {ssh})", file.display());
    }
    println!("  Public Key: {}", sk.public_key().to_base64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn keygen_writes_private_key_without_following_symlinks() {
        use std::os::unix::fs::PermissionsExt;
        let dir = env::temp_dir().join(format!("velt-keygen-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let out = dir.join("update.key");
        write_secret_key(&out, "secret").unwrap();
        let meta = fs::symlink_metadata(&out).unwrap();
        assert!(meta.is_file());
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::read_to_string(&out).unwrap(), "secret");
        // Ein Symlink am Ziel wird abgelehnt und das Ziel bleibt unangetastet.
        let victim = dir.join("victim");
        fs::write(&victim, "unverändert").unwrap();
        let link = dir.join("link.key");
        std::os::unix::fs::symlink(&victim, &link).unwrap();
        assert!(cmd_keygen(&["--out".into(), link.to_string_lossy().into_owned()]).is_err());
        assert_eq!(fs::read_to_string(&victim).unwrap(), "unverändert");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sign_writes_raw_and_openssh_signatures() {
        let dir = env::temp_dir().join(format!("velt-sign-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let key = SigningKey::from_seed([3u8; 32]);
        let keyfile = dir.join("key.txt");
        fs::write(&keyfile, key.to_key_file("rs.velt.release")).unwrap();
        let file = dir.join("SHA256SUMS");
        fs::write(&file, "abc  archive.tar.gz\n").unwrap();
        cmd_sign(&["--key".into(), keyfile.to_string_lossy().into_owned(), file.to_string_lossy().into_owned()])
            .unwrap();
        let data = fs::read(&file).unwrap();
        let raw = fs::read(format!("{}.sig", file.display())).unwrap();
        key.public_key().verify(&data, &raw).unwrap();
        let ssh = fs::read_to_string(format!("{}.sig.ssh", file.display())).unwrap();
        assert!(ssh.starts_with("-----BEGIN SSH SIGNATURE-----"));
        let _ = fs::remove_dir_all(&dir);
    }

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
