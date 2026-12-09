//! `velt` – Ein-Werkzeug-CLI für Velt Desktop-Apps:
//!
//! - `velt new <name>`            Neues Velt + shadcn/ui Projekt anlegen
//! - `velt dev [--bin <name>]`    Live-Watch & Auto-Rebuild beim Speichern
//! - `velt bundle [Optionen]`     Release bauen, macOS `.app`-Bundle + Icon + Signatur (+ `--dmg`)
//! - `velt install [Optionen]`    Bauen & direkt in `/Applications` (bzw. `~/Applications`) installieren
//! - `velt keygen [--out <pfad>]` Ed25519-Signierschlüssel für Delta-Updates erzeugen
//! - `velt release [Optionen]`    Signiertes Update-Verzeichnis (`manifest.json`, `.sig`, `bsdiff`-Patches) bauen
//! - `velt doctor`                Prüft Rust, macOS-Signing-Tools & Umgebung

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use velt_core::hot::{DiffResult, PatchEntry as HotPatchEntry, diff_file, encode_patches};

use velt_update::{
    EntryKind, FORMAT, FileEntry, Manifest, PatchEntry, SigningKey, diff_patch_bytes, format_bytes, plist_string,
    rfc3339, scan_bundle, sha256_hex,
};

mod registry;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    let res = match args[0].as_str() {
        "new" => cmd_new(&args[1..]),
        "add" => registry::cmd_add(&args[1..]),
        "list" => registry::cmd_list(),
        "docs" => registry::cmd_docs(&args[1..]),
        "dev" => cmd_dev(&args[1..]),
        "bundle" => cmd_bundle(&args[1..], false),
        "install" => cmd_bundle(&args[1..], true),
        "keygen" => cmd_keygen(&args[1..]),
        "release" => cmd_release(&args[1..]),
        "doctor" => cmd_doctor(),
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
  velt new <name> [--template minimal|dashboard|ai-chat]
                                        Neues Velt-Projekt + AGENTS.md anlegen
  velt add <paket…> [--crate <crate>]   Fertige UI-Pakete oder Crates installieren
  velt list                             Alle installierbaren Velt-Pakete & Templates
  velt docs [thema]                     Kompakte API-Referenz (auch für KI-Agents)
  velt dev [--bin <name>]               Starten & bei Dateiänderungen automatisch neu bauen
  velt bundle [--bin <name>] [--name <Titel>] [--version <0.1.0>] [--id <bundle.id>] [--dmg]
                                        Release-Binary als macOS .app-Bundle (+ optional .dmg) bauen
  velt install [--bin <name>] [--name <Titel>]
                                        Als macOS .app-Bundle bauen & direkt installieren
  velt keygen [--out <pfad>]            Ed25519-Schlüsselpaar für signierte Updates erzeugen
  velt release --app <Neu.app> --version <v> --key <key> --out <dir> [--prev <Alt.app>]
                                        Signiertes Delta-Release (bsdiff + Ed25519) bauen
  velt doctor                           Prüft Rust, codesign, iconutil, hdiutil & Umgebung"#
    );
}

fn flag_val(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

// ====================================================================== new

fn cmd_new(args: &[String]) -> Result<(), String> {
    let name = args.first().filter(|a| !a.starts_with("--")).ok_or("Bitte Projektnamen angeben: `velt new meine-app`")?;
    let template = flag_val(args, "--template").unwrap_or_else(|| "minimal".to_string());
    let dir = PathBuf::from(name);
    if dir.exists() {
        return Err(format!("Ordner '{}' existiert bereits", dir.display()));
    }
    let proj_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or(name.as_str());
    let velt_path = find_velt_crate_dir();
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
panic = "abort"
"#
    );
    let main_rs = registry::template_main_rs(proj_name, &template);
    let agents = registry::agents_md(proj_name, &template);
    fs::write(dir.join("Cargo.toml"), cargo).map_err(|e| e.to_string())?;
    fs::write(dir.join("src/main.rs"), main_rs).map_err(|e| e.to_string())?;
    fs::write(dir.join("AGENTS.md"), agents).map_err(|e| e.to_string())?;
    println!("✓ Projekt '{proj_name}' (Template: {template}) erstellt in {}", dir.display());
    println!("  ✓ AGENTS.md für KI-Agents erzeugt");
    println!("  cd {name} && cargo run");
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

        let all_rs = changed_files
            .iter()
            .all(|p| p.extension().and_then(|s| s.to_str()) == Some("rs") && p.exists());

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
                if changed_files.iter().any(|abs| {
                    abs.strip_prefix(&watch_root).map(|r| !baseline.contains_key(r)).unwrap_or(true)
                }) {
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
        let candidate = watch_root.join("target/debug").join(if cfg!(windows) { format!("{name}.exe") } else { name.clone() });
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

fn cmd_bundle(args: &[String], install: bool) -> Result<(), String> {
    let bin = flag_val(args, "--bin").unwrap_or_else(|| "good-harness".to_string());
    let app_name = flag_val(args, "--name").unwrap_or_else(|| title_case(&bin));
    let version = flag_val(args, "--version").unwrap_or_else(|| "0.1.0".to_string());
    let bundle_id = flag_val(args, "--id").unwrap_or_else(|| format!("dev.velt.{}", bin.replace('_', "-")));
    let make_dmg = has_flag(args, "--dmg");

    println!("1/4 Release bauen (`{bin}`) …");
    let status = Command::new("cargo")
        .args(["build", "--release", "-p", &bin])
        .status()
        .map_err(|e| format!("cargo build: {e}"))?;
    if !status.success() {
        return Err("Release-Build fehlgeschlagen".into());
    }

    let bin_path = PathBuf::from("target/release").join(&bin);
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
    let icon_entry = if has_icon {
        "    <key>CFBundleIconFile</key>\n    <string>AppIcon</string>\n"
    } else {
        ""
    };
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

    println!("3/4 Ad-hoc Signatur (codesign) …");
    let sign_ok = Command::new("codesign")
        .args(["--force", "--deep", "--sign", "-"])
        .arg(&app_dir)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !sign_ok {
        eprintln!("  Hinweis: codesign nicht verfügbar oder übersprungen");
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

        let cp = Command::new("cp")
            .args(["-R"])
            .arg(&app_dir)
            .arg(&dmg_stage)
            .status()
            .map_err(|e| e.to_string())?;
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
        let cp = Command::new("cp")
            .args(["-R"])
            .arg(&app_dir)
            .arg(&target)
            .status()
            .map_err(|e| e.to_string())?;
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
    enc.write_header()
        .and_then(|mut w| w.write_image_data(&px))
        .map_err(|e| e.to_string())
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
    enc.write_header()
        .and_then(|mut wr| wr.write_image_data(&px))
        .map_err(|e| e.to_string())
}

// ====================================================================== keygen & release

fn cmd_keygen(args: &[String]) -> Result<(), String> {
    let out = PathBuf::from(flag_val(args, "--out").unwrap_or_else(|| "keys/velt-signing.key".into()));
    let app_id = flag_val(args, "--id").unwrap_or_else(|| "dev.velt.app".into());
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
    println!("✓ Ed25519-Schlüssel gespeichert: {} (geheim halten!)", out.display());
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
        .unwrap_or_else(|| "dev.velt.app".into());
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
    check_tool("rustc", &["--version"]);
    check_tool("cargo", &["--version"]);
    #[cfg(target_os = "macos")]
    {
        check_tool("sw_vers", &["-productVersion"]);
        check_tool("codesign", &["--version"]);
        check_tool("iconutil", &["--help"]);
        check_tool("hdiutil", &["info"]);
    }
    println!("\nAlles bereit für `velt new`, `velt bundle --dmg`, `velt install` und `velt release`.");
    Ok(())
}

fn check_tool(name: &str, args: &[&str]) {
    match Command::new(name).args(args).output() {
        Ok(out) => {
            let line = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("ok")
                .trim()
                .to_string();
            let detail = if line.is_empty() { "verfügbar".to_string() } else { line };
            println!("  ✓ {name:<10} {detail}");
        }
        Err(_) => println!("  ✗ {name:<10} nicht gefunden"),
    }
}
