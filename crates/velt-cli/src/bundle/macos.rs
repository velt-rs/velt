//! macOS: `.app`-Bundle mit Info.plist (inkl. `VeltUpdateURL`/`VeltUpdatePublicKey` und
//! `CFBundleURLTypes`), Icon (`.icns`), Signatur (ad-hoc oder Developer ID), Notarisierung,
//! gestyltes `.dmg` und `velt install` nach /Applications.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use velt_update::format_bytes;

use super::{Ctx, Meta, dir_size, icon, write};

/// Umgebungsvariablen als Alternative zu `--sign`, `--notarize`, `--entitlements` (z. B. in CI).
pub const SIGN_ENV: &str = "VELT_SIGN_IDENTITY";
pub const NOTARY_ENV: &str = "VELT_NOTARY_PROFILE";
pub const ENT_ENV: &str = "VELT_ENTITLEMENTS";

fn flag_val(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Wie `velt bundle` signiert: ad-hoc (Vorgabe) oder mit echter Identität, optional notarisiert.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignPlan {
    /// `None` = ad-hoc (`codesign --sign -`).
    pub identity: Option<String>,
    pub entitlements: Option<PathBuf>,
    /// Schlüsselbund-Profil für `xcrun notarytool --keychain-profile`.
    pub notary_profile: Option<String>,
}

impl SignPlan {
    /// Aus Kommandozeile (hat Vorrang) und Umgebung. Leere Werte zählen als „nicht gesetzt“.
    pub fn resolve(args: &[String], env: impl Fn(&str) -> Option<String>) -> Result<SignPlan, String> {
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
    pub fn codesign_app_args(&self, app: &Path) -> Vec<OsString> {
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
    pub fn codesign_dmg_args(&self, dmg: &Path) -> Option<Vec<OsString>> {
        let id = self.identity.as_ref()?;
        Some(vec!["--force".into(), "--timestamp".into(), "--sign".into(), id.into(), dmg.into()])
    }

    /// Argumente für `xcrun notarytool submit … --wait`.
    pub fn notarize_args(&self, file: &Path) -> Option<Vec<OsString>> {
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

pub fn ditto_zip_args(app: &Path, zip: &Path) -> Vec<OsString> {
    vec!["-c".into(), "-k".into(), "--keepParent".into(), app.into(), zip.into()]
}

pub fn staple_args(file: &Path) -> Vec<OsString> {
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

// ====================================================================== Info.plist

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Info.plist des Bundles. `icon`: ob `Contents/Resources/AppIcon.icns` existiert.
pub fn info_plist(meta: &Meta, icon: bool) -> String {
    let s = |k: &str, v: &str| format!("    <key>{k}</key>\n    <string>{}</string>\n", xml_escape(v));
    let mut body = String::new();
    body += &s("CFBundleName", &meta.name);
    body += &s("CFBundleDisplayName", &meta.name);
    body += &s("CFBundleIdentifier", &meta.id);
    body += &s("CFBundleVersion", &meta.version);
    body += &s("CFBundleShortVersionString", &meta.version);
    body += &s("CFBundleExecutable", &meta.bin);
    body += &s("CFBundlePackageType", "APPL");
    if icon {
        body += &s("CFBundleIconFile", "AppIcon");
    }
    body += &s("LSMinimumSystemVersion", "13.0");
    body += "    <key>NSHighResolutionCapable</key>\n    <true/>\n";
    body += "    <key>NSSupportsAutomaticGraphicsSwitching</key>\n    <true/>\n";
    if let Some(scheme) = &meta.url_scheme {
        body += &format!(
            "    <key>CFBundleURLTypes</key>\n    <array>\n        <dict>\n            <key>CFBundleURLName</key>\n            \
             <string>{}</string>\n            <key>CFBundleURLSchemes</key>\n            <array>\n                \
             <string>{}</string>\n            </array>\n        </dict>\n    </array>\n",
            xml_escape(&meta.id),
            xml_escape(scheme)
        );
    }
    if let Some(u) = &meta.update {
        body += &s("VeltUpdateURL", &u.url);
        body += &s("VeltUpdatePublicKey", u.key.trim());
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n{body}</dict>\n</plist>\n"
    )
}

// ====================================================================== Bundle

/// `.app` bauen, signieren, optional notarisieren und `.dmg`; mit `ctx.install` nach /Applications.
pub fn bundle(ctx: &Ctx, sign: &SignPlan, make_dmg: bool) -> Result<Vec<PathBuf>, String> {
    let meta = ctx.meta;
    // Dateinamen nie aus dem rohen Anzeigenamen bauen: `--name` könnte `/`, `..` oder
    // Anführungszeichen enthalten und aus `dist/` ausbrechen bzw. AppleScript spritzen.
    let safe_name = meta.file_name();
    let app_dir = ctx.dist.join(format!("{safe_name}.app"));
    if app_dir.exists() {
        fs::remove_dir_all(&app_dir).map_err(|e| e.to_string())?;
    }
    let macos_dir = app_dir.join("Contents/MacOS");
    let res_dir = app_dir.join("Contents/Resources");
    fs::create_dir_all(&macos_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&res_dir).map_err(|e| e.to_string())?;

    println!("2/3 macOS-Bundle erzeugen ({}) …", app_dir.display());
    fs::copy(ctx.exe, macos_dir.join(&meta.bin)).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(macos_dir.join(&meta.bin), fs::Permissions::from_mode(0o755));
    }
    let icns = res_dir.join("AppIcon.icns");
    let has_icon = match write_icns(ctx.icon, &icns) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("  Hinweis: kein App-Icon ({e})");
            false
        }
    };
    write(&app_dir.join("Contents/Info.plist"), info_plist(meta, has_icon))?;

    match &sign.identity {
        None => {
            println!("3/3 Ad-hoc Signatur (codesign) …");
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
            println!("3/3 Signieren mit „{id}“ (Hardened Runtime, Zeitstempel) …");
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
                notarize_and_staple(sign, &app_dir)?;
            } else {
                eprintln!("  ⚠ Signiert, aber nicht notarisiert – Gatekeeper lässt die App auf anderen Macs erst");
                eprintln!("    nach `--notarize <profil>` (oder {NOTARY_ENV}) ohne Warnung starten.");
            }
        }
    }
    println!("✓ Bundle fertig: {} ({})", app_dir.display(), format_bytes(dir_size(&app_dir)));
    let mut outputs = vec![app_dir.clone()];

    if make_dmg {
        outputs.push(build_dmg(ctx, &app_dir, sign)?);
    }
    if ctx.install {
        install(&app_dir, &safe_name)?;
    }
    Ok(outputs)
}

/// `.icns` schreiben: vorhandene `.icns` unverändert, sonst Iconset rechnen und `iconutil`.
fn write_icns(icon: &icon::AppIcon, dst: &Path) -> Result<(), String> {
    if let Some(raw) = &icon.icns {
        return fs::write(dst, raw).map_err(|e| e.to_string());
    }
    let tmp = env::temp_dir().join(format!("velt-icon-{}.iconset", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let res = (|| {
        for (name, size) in icon::ICONSET {
            fs::write(tmp.join(name), icon.image.resized(size).png()?).map_err(|e| e.to_string())?;
        }
        let ok = Command::new("iconutil")
            .args(["-c", "icns", "-o"])
            .arg(dst)
            .arg(&tmp)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok { Ok(()) } else { Err("iconutil fehlgeschlagen".to_string()) }
    })();
    let _ = fs::remove_dir_all(&tmp);
    res
}

/// Launch Services' Werkzeug zum An- und Abmelden von Apps.
const LSREGISTER: &str =
    "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";

/// Einhängepunkt aus der Ausgabe von `hdiutil attach` (`/dev/disk4s1 <Tab> Apple_HFS <Tab> /Volumes/Notes`;
/// der Name darf Leerzeichen enthalten).
pub fn mount_point(attach_stdout: &str) -> Option<&str> {
    attach_stdout.lines().find_map(|l| l.find("/Volumes/").map(|i| l[i..].trim_end()))
}

/// AppleScript-Stringinhalt escapen (Anführungszeichen, Backslash, Steuerzeichen).
fn applescript_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn build_dmg(ctx: &Ctx, app_dir: &Path, sign: &SignPlan) -> Result<PathBuf, String> {
    let (dist, version) = (ctx.dist, &ctx.meta.version);
    let app_name = ctx.meta.file_name();
    let app_name = applescript_escape(&app_name);
    println!("+ Gestylten macOS DMG-Installer bauen …");
    let dmg_stage = dist.join("_dmg_stage");
    let _ = fs::remove_dir_all(&dmg_stage);
    fs::create_dir_all(dmg_stage.join(".background")).map_err(|e| e.to_string())?;
    let bg_png = dmg_stage.join(".background/bg.png");
    write_dmg_background_png(&bg_png, 640, 400)?;

    let cp = Command::new("cp").args(["-R"]).arg(app_dir).arg(&dmg_stage).status().map_err(|e| e.to_string())?;
    if !cp.success() {
        return Err("Kopieren ins DMG-Staging fehlgeschlagen".into());
    }
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink("/Applications", dmg_stage.join("Applications"));

    let rw_dmg = dist.join(format!("_{app_name}-rw.dmg"));
    let dmg_path = dist.join(format!("{}-{version}.dmg", ctx.meta.file_name()));
    let _ = fs::remove_file(&rw_dmg);
    let _ = fs::remove_file(&dmg_path);

    // 1) Beschreibbares UDRW-Image anlegen, mounten & Finder-Layout setzen.
    let hdi_rw = Command::new("hdiutil")
        .args(["create", "-volname", app_name.as_str(), "-srcfolder"])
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
        let app_bundle_file = applescript_escape(&format!("{app_name}.app"));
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
        // Der Finder meldet die App auf dem Volume bei Launch Services an, samt URL-Schema – nach dem
        // Aushängen bliebe ein toter Eintrag /Volumes/<Name>/<Name>.app zurück, der das Schema beansprucht.
        if let Some(mount) = mount_point(&stdout) {
            let _ = Command::new(LSREGISTER).arg("-u").arg(Path::new(mount).join(&app_bundle_file)).status();
        }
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
        notarize_and_staple(sign, &dmg_path)?;
    }
    let dmg_size = fs::metadata(&dmg_path).map(|m| m.len()).unwrap_or(0);
    println!("✓ Gestyltes DMG fertig: {} ({})", dmg_path.display(), format_bytes(dmg_size));
    Ok(dmg_path)
}

fn install(app_dir: &Path, app_name: &str) -> Result<(), String> {
    println!("+ Installiere {app_name}.app …");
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
    let cp = Command::new("cp").args(["-R"]).arg(app_dir).arg(&target).status().map_err(|e| e.to_string())?;
    if !cp.success() {
        return Err(format!("Installation nach {} fehlgeschlagen", target.display()));
    }
    println!("✓ Installiert: {} (direkt per Spotlight oder `open {:?}` startbar)", target.display(), target);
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

    let img = icon::Image { w, h, rgba: px };
    fs::write(path, img.png()?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::UpdateConfig;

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

    fn meta() -> Meta {
        Meta {
            name: "Notes & Co".into(),
            bin: "notes".into(),
            version: "1.2.0".into(),
            id: "com.example.notes".into(),
            description: String::new(),
            authors: vec![],
            license: None,
            homepage: None,
            url_scheme: Some("notes".into()),
            update: Some(UpdateConfig { url: "https://u.example/m.json?a=1&b=2".into(), key: "KEY=".into() }),
            docs: vec![],
            arch: "aarch64".into(),
        }
    }

    #[test]
    fn mount_point_from_hdiutil_attach() {
        let out = "/dev/disk4          \tGUID_partition_scheme          \t\n\
                   /dev/disk4s1        \tApple_HFS                      \t/Volumes/My Notes  \n";
        assert_eq!(mount_point(out), Some("/Volumes/My Notes"));
        assert_eq!(mount_point("/dev/disk4\tGUID_partition_scheme\n"), None);
    }

    #[test]
    fn apple_script_names_are_escaped() {
        assert_eq!(applescript_escape(r#"x" & (do shell script "id") & ""#), r#"x\" & (do shell script \"id\") & \""#);
        assert_eq!(applescript_escape("a\nb"), "a b");
        let meta = crate::bundle::Meta {
            name: r#"x" & (do shell script "touch /tmp/pwned") & ""#.into(),
            bin: "app".into(),
            version: "1.0.0".into(),
            id: "com.example.app".into(),
            description: String::new(),
            authors: vec![],
            license: None,
            homepage: None,
            url_scheme: None,
            update: None,
            docs: vec![],
            arch: "aarch64".into(),
        };
        let safe = meta.file_name();
        assert!(!safe.contains(['/', '\\', '"', '\n']), "unsicherer Dateiname: {safe}");
        assert!(!safe.contains(".."), "Pfadausbruch im Dateinamen: {safe}");
        assert!(applescript_escape(&safe).len() <= safe.len() + 16);
    }

    #[test]
    fn plist_has_update_keys_url_types_and_escapes() {
        let xml = info_plist(&meta(), true);
        assert_eq!(velt_update::plist_string(&xml, "CFBundleName").as_deref(), Some("Notes & Co"));
        assert!(xml.contains("<string>Notes &amp; Co</string>"));
        assert_eq!(
            velt_update::plist_string(&xml, "VeltUpdateURL").as_deref(),
            Some("https://u.example/m.json?a=1&b=2")
        );
        assert_eq!(velt_update::plist_string(&xml, "VeltUpdatePublicKey").as_deref(), Some("KEY="));
        assert_eq!(velt_update::plist_string(&xml, "CFBundleIconFile").as_deref(), Some("AppIcon"));
        assert!(
            xml.contains("<key>CFBundleURLSchemes</key>\n            <array>\n                <string>notes</string>")
        );
        assert_eq!(velt_update::plist_string(&xml, "CFBundleURLName").as_deref(), Some("com.example.notes"));
        let plain = info_plist(&Meta { url_scheme: None, update: None, ..meta() }, false);
        for key in ["CFBundleURLTypes", "VeltUpdateURL", "CFBundleIconFile"] {
            assert!(!plain.contains(key), "{key} ohne Option");
        }
        // Wohlgeformt laut plutil (nur wo es das gibt).
        if Path::new("/usr/bin/plutil").exists() {
            let f = std::env::temp_dir().join(format!("velt-plist-{}.plist", std::process::id()));
            fs::write(&f, &xml).unwrap();
            let ok = Command::new("/usr/bin/plutil").arg("-lint").arg(&f).status().unwrap().success();
            let _ = fs::remove_file(&f);
            assert!(ok, "plutil -lint lehnt die Info.plist ab:\n{xml}");
        }
    }
}
