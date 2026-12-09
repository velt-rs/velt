//! Beim Anmelden starten (`os::set_autostart(true)`, Feature `autostart`).
//!
//! - macOS: LaunchAgent `~/Library/LaunchAgents/<label>.plist` mit `RunAtLoad` – geht mit und
//!   ohne `.app`-Bundle; macOS 13+ listet ihn unter „Anmeldeobjekte“.
//! - Windows: Wert in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; ein im
//!   Task-Manager abgeschalteter Eintrag (`StartupApproved`) zählt als aus.
//! - Linux: `~/.config/autostart/<app-id>.desktop` (XDG Autostart). In Flatpak/Snap gehört das
//!   in das Manifest bzw. das Background-Portal – dort kommt ein Fehler.
//!
//! Der Eintrag startet die App mit dem Argument `--autostart`; [`autostarted`] fragt es ab (etwa
//! um eine Tray-App ohne Fenster zu starten). Der Eintrag zeigt auf den aktuellen Pfad der App –
//! `set_autostart(true)` bei jedem Start hält ihn nach Updates oder Verschieben aktuell.

/// Argument, mit dem der Autostart die App aufruft.
pub(crate) const AUTOSTART_ARG: &str = "--autostart";

/// Schaltet den Start beim Anmelden ein oder aus.
pub fn set_autostart(on: bool) -> Result<(), String> {
    if on { imp::enable() } else { imp::disable() }
}

/// Startet die App beim Anmelden?
pub fn autostart_enabled() -> bool {
    imp::enabled()
}

/// Wurde diese Instanz vom Autostart gestartet (Argument `--autostart`)?
pub fn autostarted() -> bool {
    std::env::args_os().skip(1).any(|a| a == AUTOSTART_ARG)
}

// ====================================================================== macOS

#[cfg(target_os = "macos")]
mod imp {
    use crate::desktop::{app_id, home, launch_path, write_atomic};
    use std::path::PathBuf;

    /// launchd-Label: die App-ID, ohne Punkt mit Präfix (z. B. `velt.notes`).
    fn label() -> String {
        let id = app_id();
        if id.contains('.') { id } else { format!("velt.{id}") }
    }

    fn plist_path() -> Result<PathBuf, String> {
        Ok(home().ok_or("kein Home-Verzeichnis")?.join("Library/LaunchAgents").join(format!("{}.plist", label())))
    }

    pub(super) fn enable() -> Result<(), String> {
        let exe = launch_path()?;
        let exe = exe.to_str().ok_or("Pfad der App ist kein UTF-8")?;
        write_atomic(&plist_path()?, super::launch_agent(&label(), exe).as_bytes())
    }

    pub(super) fn disable() -> Result<(), String> {
        let path = plist_path()?;
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
            _ => Ok(()),
        }
    }

    pub(super) fn enabled() -> bool {
        plist_path().is_ok_and(|p| p.is_file())
    }
}

/// LaunchAgent: beim Anmelden einmal starten, nur in der grafischen Sitzung.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn launch_agent(label: &str, exe: &str) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{}</string>
		<string>{AUTOSTART_ARG}</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>LimitLoadToSessionType</key>
	<string>Aqua</string>
	<key>ProcessType</key>
	<string>Interactive</string>
</dict>
</plist>
"#,
        esc(label),
        esc(exe)
    )
}

// ====================================================================== Windows

#[cfg(windows)]
mod imp {
    use crate::desktop::{app_id, launch_path, reg};

    const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";

    pub(super) fn enable() -> Result<(), String> {
        let exe = launch_path()?.to_string_lossy().into_owned();
        reg::set_string(RUN, Some(&app_id()), &format!("\"{exe}\" {}", super::AUTOSTART_ARG))?;
        // Im Task-Manager abgeschaltet? Ausdrücklich einschalten heißt: wieder an (02 = an).
        let mut on = [0u8; 12];
        on[0] = 2;
        reg::set_binary(APPROVED, &app_id(), &on)
    }

    pub(super) fn disable() -> Result<(), String> {
        reg::delete_value(RUN, &app_id())?;
        reg::delete_value(APPROVED, &app_id())
    }

    pub(super) fn enabled() -> bool {
        let id = app_id();
        // Ungerades erstes Byte (03, 07) = im Task-Manager deaktiviert.
        reg::get_string(RUN, Some(&id)).is_some()
            && reg::get_binary(APPROVED, &id).is_none_or(|b| b.first().is_none_or(|x| x & 1 == 0))
    }
}

// ====================================================================== Linux und andere Unixe

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use crate::desktop::{app_id, app_title, home, launch_path, write_atomic};
    use std::path::{Path, PathBuf};

    fn file() -> Result<PathBuf, String> {
        let base = match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
            Some(p) if p.is_absolute() => p,
            _ => home().ok_or("kein Home-Verzeichnis")?.join(".config"),
        };
        Ok(base.join("autostart").join(format!("{}.desktop", app_id())))
    }

    fn sandboxed() -> Result<(), String> {
        if std::env::var_os("FLATPAK_ID").is_some() || Path::new("/.flatpak-info").exists() {
            return Err("Flatpak: Autostart läuft über das Background-Portal bzw. das Manifest".into());
        }
        if std::env::var_os("SNAP").is_some() {
            return Err("Snap: Autostart gehört ins snapcraft.yaml (`autostart:`)".into());
        }
        Ok(())
    }

    pub(super) fn enable() -> Result<(), String> {
        sandboxed()?;
        let exe = launch_path()?;
        let exe = exe.to_str().ok_or("Pfad der App ist kein UTF-8")?;
        write_atomic(&file()?, super::autostart_entry(&app_title(), exe)?.as_bytes())
    }

    pub(super) fn disable() -> Result<(), String> {
        let path = file()?;
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
            _ => Ok(()),
        }
    }

    pub(super) fn enabled() -> bool {
        file().ok().and_then(|p| std::fs::read_to_string(p).ok()).is_some_and(|t| super::entry_active(&t))
    }
}

/// XDG-Autostart-Eintrag.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn autostart_entry(name: &str, exe: &str) -> Result<String, String> {
    if exe.contains(['\n', '\r']) {
        return Err("Pfad der App enthält einen Zeilenumbruch".into());
    }
    let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec={} {AUTOSTART_ARG}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        crate::desktop::exec_quote(exe)
    ))
}

/// Abgeschaltet über `Hidden=true` oder `X-GNOME-Autostart-enabled=false` (so schalten
/// Desktops den Eintrag in ihren Einstellungen aus).
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn entry_active(text: &str) -> bool {
    !text.lines().map(str::trim).any(|l| l == "Hidden=true" || l == "X-GNOME-Autostart-enabled=false")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_agent_runs_the_app_at_login() {
        let plist = launch_agent("com.example.notes", "/Applications/Notes & Co.app/Contents/MacOS/notes");
        assert!(plist.contains("<string>com.example.notes</string>"));
        assert!(plist.contains("<string>/Applications/Notes &amp; Co.app/Contents/MacOS/notes</string>"));
        assert!(plist.contains("<string>--autostart</string>") && plist.contains("<key>RunAtLoad</key>\n\t<true/>"));
    }

    #[test]
    fn xdg_entry_and_its_switches() {
        let e = autostart_entry("Notes", "/opt/notes/notes").unwrap();
        assert!(e.contains("Exec=/opt/notes/notes --autostart\n"));
        assert!(entry_active(&e));
        assert!(!entry_active(&format!("{e}Hidden=true\n")));
        assert!(!entry_active(&e.replace("enabled=true", "enabled=false")));
        assert!(autostart_entry("Notes", "/a\nb").is_err());
    }
}
