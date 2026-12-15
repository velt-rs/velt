//! `velt` – Ein-Werkzeug-CLI für Velt Desktop-Apps (Übersicht: `velt --help`):
//!
//! - Projekt: `new` (Templates + Projekt-Extras), `add`/`list`/`search` (UI-Pakete, Kit, Plugins)
//! - Entwickeln & Testen: `dev` (dev.rs: Hot-Patch/Neubau), `docs` (docs.rs: Guide offline),
//!   `devtools` (devtools_cli.rs: laufende App steuern), `mcp` (mcp.rs: MCP-Server für KI-Agents),
//!   `doctor` (doctor.rs: Systemprüfung)
//! - Ausliefern: `bundle`/`install` (bundle/: macOS .app/.dmg mit Signatur und Notarisierung,
//!   Windows .zip + Inno-Setup-Installer, Linux .tar.gz/.deb/AppImage), `keygen` (hier in main.rs),
//!   `release` (release.rs: signierte Updates – macOS-Deltas, Windows-Installer), `publish`
//!   (publish.rs + github.rs: bauen und auf GitHub Releases bzw. den eigenen Host bringen) und
//!   `updates init` (updates.rs: Schlüssel, `[package.metadata.velt]` aus appmeta.rs, Workflow)
//! - CLI: `self-update` (selfupdate.rs)

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use velt_update::SigningKey;

mod appmeta;
mod bundle;
mod dev;
mod devtools_cli;
mod docs;
mod doctor;
mod doctor_vulkan;
mod extras;
#[cfg(test)]
mod extras_walk;
mod github;
mod limit;
mod mcp;
mod new;
mod plugin;
mod publish;
mod registry;
mod release;
mod selfupdate;
mod updates;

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
                eprintln!("velt error: Unknown command '{other}'. Help: `velt --help`.");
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
        "release" => release::cmd_release(&args[1..]),
        "publish" => publish::cmd_publish(&args[1..]),
        "updates" => updates::cmd_updates(&args[1..]),
        "sign" => cmd_sign(&args[1..]),
        "doctor" => doctor::cmd_doctor(&args[1..]),
        "self-update" => selfupdate::cmd_self_update(&args[1..]),
        "devtools" => return devtools_cli::run(&args[1..]),
        "mcp" => return mcp::run(&args[1..]),
        other => Err(format!("Unknown command '{other}'. Help: `velt --help`.")),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("velt error: {e}");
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
    "updates",
    "publish",
    "self-update",
];

const HELP: &str = r#"velt – GPU-native desktop apps in Rust

USAGE:
  velt <command> [options]              Details: velt <command> --help  (or: velt help <command>)

PROJECT:
  velt new <name> [--template minimal|dashboard|ai-chat|plugin] [--velt-path <dir> | --velt-git <url>]
                                        New project that runs right away with `cargo run`; includes
                                        AGENTS.md, CLAUDE.md, .mcp.json, CI and a dev container
                                        (plugin = your own UI package `velt-<name>` to publish)
  velt add <package…> [--force]         Install/update ready-made UI packages (your own edits are
                                        kept; --force backs them up as .bak and overwrites)
  velt add kit                          Enable the optional component kit (package velt-kit)
  velt add <name>                       Install the plugin `velt-<name>` from crates.io (like npm install)
  velt add --crate <crate…>             Add any Cargo crate (cargo add)
  velt list                             All installable Velt packages & templates
  velt search <term…>                   Search crates.io for Velt plugins

DEVELOP & TEST:
  velt dev [--bin <package>]            Run & apply file changes live (hot patch or rebuild);
                                        the app runs with devtools
  velt docs [chapter | --search <terms> | --llms | --quick [topic]]
                                        Velt guide offline: chapters, search, everything for AI agents,
                                        short cheat sheets
  velt devtools <command>               See & drive the running app: tree, screenshot, click, type,
                                        logs … (details: `velt devtools --help`)
  velt mcp [--project <dir>] [--headless]
                                        MCP server (stdio) for AI agents: build, run, see, click
  velt doctor [--json]                  Checks Rust, C toolchain, libraries, GPU & environment
                                        (exit code 1 if something blocks building/running)

SHIP:
  velt bundle [--bin <name>] [--name <title>] [--version <0.1.0>] [--id <app.id>] [--icon <png|icns|ico>]
              [--update-url <url> --update-key <base64>] [--url-scheme <scheme>]
              [--dmg] [--sign <identity>] [--entitlements <file>] [--notarize <profile>]
                                        Build a release and package it for this OS: macOS .app (+ .dmg,
                                        signing, notarization), Windows .zip + installer, Linux .tar.gz,
                                        .deb, AppImage (details: `velt bundle --help`)
  velt install [options like bundle]    Build, package and install on this machine
  velt keygen [--out <file>] [--id <app.id>] [--force]
                                        Create an Ed25519 key for signed updates
                                        (replaces an existing key only with --force)
  velt release --app <New.app> --version <v> --key <file> [--prev <Old.app>] [--out <dir>]
               [--notes <text>] [--id <app.id>] [--windows-installer <setup.exe>]
                                        Build a signed release: macOS deltas (bsdiff), Windows installer
  velt release --add-to <release-dir> --windows-installer <setup.exe> --key <file>
                                        Add a Windows installer to a release (built on the Mac)
  velt sign --key <file> <file>…
                                        Sign release files (<file>.sig and <file>.sig.ssh)
  velt updates init [--github owner/repo | --url <manifest-url>] [--id <app.id>] [--ui] [--no-auto]
                                        Set up updates: key, [package.metadata.velt] in Cargo.toml,
                                        feature `updater`, GitHub workflow for tags v*
  velt publish [--notes <text>] [--draft] [--dry-run] [options like bundle]
                                        Build, create a signed update and publish it: GitHub Releases
                                        (previous version for deltas comes from there) or your own host

CLI:
  velt self-update [--check] [--version <v>] [--force] [--dry-run]
                                        Update velt the same way it was installed
  velt --version                        Show the version"#;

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
        "release" => release::print_help(),
        "publish" => publish::print_help(),
        "updates" => updates::print_help(),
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
        r#"velt keygen – create an Ed25519 key for signed updates (once per app)

USAGE:
  velt keygen [--out <file>] [--id <app.id>] [--force]

  --out <file>     key file (default: keys/velt-signing.key)
  --id <app.id>    app ID in the file header (default: com.example.<package> from ./Cargo.toml)
  --force          replace an existing file – shipped versions trust only the old key and
                   will not accept any further updates

Prints the public key (Base64): it goes into the app (`App::updater(..)`). Back up the secret
key and never commit it (`velt new` ignores keys/ and *.key). Next step: `velt release`."#
    );
}

fn print_sign_help() {
    println!(
        r#"velt sign – sign release files with Ed25519

USAGE:
  velt sign --key <signing.key> <file>…

Writes two signatures per file:
  <file>.sig      Base64 Ed25519 (same format as manifest.json.sig; `velt self-update` checks install.sh with it)
  <file>.sig.ssh  OpenSSH SSHSIG (namespace `velt`; `install.sh` checks SHA256SUMS with ssh-keygen)

The public key is pinned in install.sh and `velt self-update`."#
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
            "{} already exists. A new key makes updates impossible for every version already shipped \
             (they trust the old public key). To replace it anyway: `velt keygen --force`",
            out.display()
        ));
    }
    if let Ok(meta) = out.symlink_metadata() {
        if meta.file_type().is_symlink() {
            return Err(format!("{} is a symlink – refusing to write the key file there", out.display()));
        }
        if !meta.is_file() {
            return Err(format!("{} is not a regular file", out.display()));
        }
    }
    if let Some(p) = out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let sk = SigningKey::generate().map_err(|e| e.to_string())?;
    let pk = sk.public_key();
    if out.exists() {
        // `--force`: remove first, then create freshly with 0600 (never a readable intermediate).
        fs::remove_file(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    updates::write_secret_file(&out, &sk.to_key_file(&app_id)).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("✓ Ed25519 key saved: {} (keep it secret, never commit it – back it up safely!)", out.display());
    println!("  Public key (embed it in the app): {}", pk.to_base64());
    Ok(())
}

fn cmd_sign(args: &[String]) -> Result<(), String> {
    let key_path = PathBuf::from(flag_val(args, "--key").ok_or("Missing: --key <signing.key>")?);
    let mut files: Vec<PathBuf> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--key" => {
                let _ = it.next();
            }
            other if other.starts_with('-') => return Err(format!("Unknown option '{other}'")),
            _ => files.push(PathBuf::from(a)),
        }
    }
    if files.is_empty() {
        return Err("No files given: `velt sign --key <signing.key> <file>…`".into());
    }
    let key_text = fs::read_to_string(&key_path).map_err(|e| format!("reading key {}: {e}", key_path.display()))?;
    let sk = SigningKey::from_key_file(&key_text).map_err(|e| e.to_string())?;
    for file in &files {
        let data = fs::read(file).map_err(|e| format!("reading {}: {e}", file.display()))?;
        let sig = format!("{}.sig", file.display());
        let ssh = format!("{}.sig.ssh", file.display());
        fs::write(&sig, sk.sign_to_file_contents(&data)).map_err(|e| format!("{sig}: {e}"))?;
        fs::write(&ssh, sk.sign_ssh(&data, "velt")).map_err(|e| format!("{ssh}: {e}"))?;
        println!("✓ signed {} ({sig}, {ssh})", file.display());
    }
    println!("  Public key: {}", sk.public_key().to_base64());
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
        updates::write_secret_file(&out, "secret").unwrap();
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
            "--bin <package>",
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
            "--out <file>",
            "--id <app.id>",
            "--prev",
            "--out <dir>",
            "--notes",
            "--windows-installer",
            "--add-to",
            "--github",
            "--no-auto",
            "--draft",
            "--check",
            "--dry-run",
        ] {
            assert!(HELP.contains(opt), "`velt --help` nennt {opt} nicht");
        }
    }
}
