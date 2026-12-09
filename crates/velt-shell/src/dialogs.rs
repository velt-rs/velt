//! Native Dialoge auf allen drei Systemen (Feature `dialogs`, Standard): Datei öffnen (auch
//! mehrere), speichern, Ordner wählen, Meldung, Bestätigung, Ja/Nein-Frage.
//!
//! | System  | Dateien                                   | Meldungen               |
//! |---------|-------------------------------------------|-------------------------|
//! | macOS   | `NSOpenPanel`/`NSSavePanel` (AppKit)      | `NSAlert`               |
//! | Windows | Common Item Dialog (`rfd`)                | `MessageBoxW` (`rfd`)   |
//! | Linux   | XDG-Desktop-Portal (`rfd`, Rückfall zenity) | zenity oder kdialog   |
//!
//! Alle Dialoge sind modal und blockieren, bis der Nutzer antwortet – aus einem Klick-Handler
//! aufrufen. Im Headless-Modus (`--screenshot`, `--script`) öffnet sich nichts: Rückgabe wie
//! „abgebrochen“.

use std::path::{Path, PathBuf};

/// Datei- oder Ordnerdialog mit Titel, Filtern, Startordner und Dateinamen.
///
/// ```ignore
/// let images = os::FileDialog::new().title("Bilder wählen").filter("Bilder", &["png", "jpg"]).pick_files();
/// let target = os::FileDialog::new().file_name("bericht.csv").save_file();
/// ```
#[derive(Clone, Debug, Default)]
pub struct FileDialog {
    title: Option<String>,
    filters: Vec<(String, Vec<String>)>,
    directory: Option<PathBuf>,
    file_name: Option<String>,
}

impl FileDialog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Titel bzw. Hinweistext des Dialogs.
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_string()).filter(|t| !t.is_empty());
        self
    }

    /// Dateityp-Filter, z. B. `.filter("Bilder", &["png", "jpg"])` (mit oder ohne Punkt).
    /// Mehrere Aufrufe ergeben mehrere Filter; der erste ist voreingestellt.
    pub fn filter(mut self, name: &str, extensions: &[&str]) -> Self {
        let exts: Vec<String> = extensions
            .iter()
            .map(|e| e.trim().trim_start_matches('*').trim_start_matches('.').to_string())
            .filter(|e| !e.is_empty())
            .collect();
        if !exts.is_empty() {
            self.filters.push((name.to_string(), exts));
        }
        self
    }

    /// Ordner, in dem der Dialog startet.
    pub fn directory(mut self, dir: impl AsRef<Path>) -> Self {
        self.directory = Some(dir.as_ref().to_path_buf());
        self
    }

    /// Vorgeschlagener Dateiname (Speichern).
    pub fn file_name(mut self, name: &str) -> Self {
        self.file_name = Some(name.to_string()).filter(|n| !n.is_empty());
        self
    }

    /// Eine Datei wählen; `None` bei Abbruch.
    pub fn pick_file(self) -> Option<PathBuf> {
        if skipped("Datei öffnen", &self.title) {
            return None;
        }
        imp::pick(&self, false, false).into_iter().next()
    }

    /// Mehrere Dateien wählen; leer bei Abbruch.
    pub fn pick_files(self) -> Vec<PathBuf> {
        if skipped("Dateien öffnen", &self.title) {
            return Vec::new();
        }
        imp::pick(&self, false, true)
    }

    /// Einen Ordner wählen; `None` bei Abbruch.
    pub fn pick_folder(self) -> Option<PathBuf> {
        if skipped("Ordner wählen", &self.title) {
            return None;
        }
        imp::pick(&self, true, false).into_iter().next()
    }

    /// Speicherort wählen (fragt selbst nach, wenn die Datei schon existiert); `None` bei Abbruch.
    pub fn save_file(self) -> Option<PathBuf> {
        if skipped("Speichern", &self.title) {
            return None;
        }
        imp::save(&self)
    }
}

/// Art einer Meldung: bestimmt Symbol und Ton.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageKind {
    #[default]
    Info,
    Warning,
    Error,
}

/// Meldungsdialog mit Art: `.show()` (OK), `.confirm()` (OK/Abbrechen), `.ask()` (Ja/Nein).
///
/// ```ignore
/// if os::MessageDialog::new("Löschen?", "Das kann nicht rückgängig gemacht werden.")
///     .kind(os::MessageKind::Warning)
///     .confirm()
/// { delete() }
/// ```
#[derive(Clone, Debug)]
pub struct MessageDialog {
    title: String,
    text: String,
    kind: MessageKind,
}

/// Welche Knöpfe ein Meldungsdialog hat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Buttons {
    Ok,
    OkCancel,
    YesNo,
}

impl MessageDialog {
    pub fn new(title: &str, text: &str) -> Self {
        Self { title: title.to_string(), text: text.to_string(), kind: MessageKind::Info }
    }

    pub fn kind(mut self, kind: MessageKind) -> Self {
        self.kind = kind;
        self
    }

    /// Meldung mit „OK“.
    pub fn show(self) {
        if !skipped("Meldung", &Some(self.title.clone())) {
            imp::message(&self, Buttons::Ok);
        }
    }

    /// „OK“ / „Abbrechen“ – `true` bei OK.
    pub fn confirm(self) -> bool {
        !skipped("Bestätigung", &Some(self.title.clone())) && imp::message(&self, Buttons::OkCancel)
    }

    /// „Ja“ / „Nein“ – `true` bei Ja.
    pub fn ask(self) -> bool {
        !skipped("Frage", &Some(self.title.clone())) && imp::message(&self, Buttons::YesNo)
    }
}

/// Meldung mit „OK“.
pub fn message(title: &str, text: &str) {
    MessageDialog::new(title, text).show()
}

/// „OK“ / „Abbrechen“ – `true` bei OK.
pub fn confirm(title: &str, text: &str) -> bool {
    MessageDialog::new(title, text).confirm()
}

/// „Ja“ / „Nein“ – `true` bei Ja.
pub fn ask(title: &str, text: &str) -> bool {
    MessageDialog::new(title, text).ask()
}

/// Headless öffnet sich kein Dialog (ein Testlauf darf nicht hängen) – Ergebnis wie „abgebrochen“.
fn skipped(what: &str, title: &Option<String>) -> bool {
    if !crate::desktop::is_headless() {
        return false;
    }
    eprintln!(
        "velt headless: Dialog „{what}“ ({}) übersprungen – Ergebnis: abgebrochen",
        title.as_deref().unwrap_or("")
    );
    true
}

/// Knopftexte in der UI-Sprache (überschreibbar mit `i18n::add_translations`).
#[cfg_attr(not(any(target_os = "macos", all(unix, not(target_os = "macos")))), allow(dead_code))]
fn label(key: &str) -> String {
    thread_local! {
        static LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !LOADED.with(|l| l.replace(true)) {
        let _ = velt_ui::i18n::load_default_translations(
            "en",
            "os.dialog.ok = OK\nos.dialog.cancel = Cancel\nos.dialog.yes = Yes\nos.dialog.no = No",
        );
        let _ = velt_ui::i18n::load_default_translations(
            "de",
            "os.dialog.ok = OK\nos.dialog.cancel = Abbrechen\nos.dialog.yes = Ja\nos.dialog.no = Nein",
        );
    }
    velt_ui::i18n::tr(key)
}

// ====================================================================== macOS (AppKit, ohne rfd)

#[cfg(target_os = "macos")]
mod imp {
    use super::{Buttons, FileDialog, MessageDialog, MessageKind, label};
    use objc2::rc::Retained;
    use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSOpenPanel, NSSavePanel};
    use objc2_foundation::{MainThreadMarker, NSArray, NSString, NSURL};
    use std::path::PathBuf;

    fn main_thread() -> Option<MainThreadMarker> {
        let mtm = MainThreadMarker::new();
        if mtm.is_none() {
            eprintln!("velt: Dialoge gehen unter macOS nur auf dem UI-Thread (aus einem Handler aufrufen)");
        }
        mtm
    }

    /// Gemeinsame Einstellungen für Öffnen- und Speichern-Dialoge.
    #[allow(deprecated)] // setAllowedFileTypes: der Nachfolger braucht UTType – Endungen reichen hier.
    unsafe fn configure(panel: &NSSavePanel, d: &FileDialog) {
        unsafe {
            panel.setCanCreateDirectories(true);
            if let Some(t) = &d.title {
                let t = NSString::from_str(t);
                panel.setTitle(Some(&t));
                panel.setMessage(Some(&t));
            }
            if let Some(dir) = &d.directory {
                let url = NSURL::fileURLWithPath(&NSString::from_str(&dir.to_string_lossy()));
                panel.setDirectoryURL(Some(&url));
            }
            if !d.filters.is_empty() {
                let exts: Vec<Retained<NSString>> =
                    d.filters.iter().flat_map(|(_, e)| e.iter()).map(|e| NSString::from_str(e)).collect();
                panel.setAllowedFileTypes(Some(&NSArray::from_vec(exts)));
            }
        }
    }

    pub(super) fn pick(d: &FileDialog, folders: bool, multiple: bool) -> Vec<PathBuf> {
        let Some(mtm) = main_thread() else { return Vec::new() };
        // SAFETY: Main-Thread (MainThreadMarker); das Panel lebt bis zum Ende der Funktion.
        unsafe {
            let panel = NSOpenPanel::openPanel(mtm);
            panel.setCanChooseFiles(!folders);
            panel.setCanChooseDirectories(folders);
            panel.setAllowsMultipleSelection(multiple);
            configure(&panel, &if folders { FileDialog { filters: Vec::new(), ..d.clone() } } else { d.clone() });
            if panel.runModal() != 1 {
                return Vec::new(); // NSModalResponseOK = 1
            }
            panel.URLs().iter().filter_map(|u| u.path()).map(|p| PathBuf::from(p.to_string())).collect()
        }
    }

    pub(super) fn save(d: &FileDialog) -> Option<PathBuf> {
        let mtm = main_thread()?;
        // SAFETY: wie oben.
        unsafe {
            let panel = NSSavePanel::savePanel(mtm);
            configure(&panel, d);
            if let Some(name) = &d.file_name {
                panel.setNameFieldStringValue(&NSString::from_str(name));
            }
            if panel.runModal() != 1 {
                return None;
            }
            let path = panel.URL()?.path()?;
            Some(PathBuf::from(path.to_string()))
        }
    }

    pub(super) fn message(m: &MessageDialog, buttons: Buttons) -> bool {
        let Some(mtm) = main_thread() else { return false };
        // SAFETY: Main-Thread; der Alert lebt bis zum Ende der Funktion.
        unsafe {
            let alert = NSAlert::new(mtm);
            alert.setMessageText(&NSString::from_str(&m.title));
            alert.setInformativeText(&NSString::from_str(&m.text));
            alert.setAlertStyle(match m.kind {
                MessageKind::Info => NSAlertStyle::Informational,
                MessageKind::Warning => NSAlertStyle::Warning,
                MessageKind::Error => NSAlertStyle::Critical,
            });
            let (first, second) = match buttons {
                Buttons::Ok => ("os.dialog.ok", None),
                Buttons::OkCancel => ("os.dialog.ok", Some("os.dialog.cancel")),
                Buttons::YesNo => ("os.dialog.yes", Some("os.dialog.no")),
            };
            alert.addButtonWithTitle(&NSString::from_str(&label(first)));
            if let Some(second) = second {
                let b = alert.addButtonWithTitle(&NSString::from_str(&label(second)));
                // Escape = zweiter Knopf (Abbrechen/Nein).
                b.setKeyEquivalent(&NSString::from_str("\u{1b}"));
            }
            alert.runModal() == NSAlertFirstButtonReturn
        }
    }
}

// ====================================================================== Windows und Linux (rfd)

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::{Buttons, FileDialog, MessageDialog};
    use std::path::PathBuf;

    fn dialog(d: &FileDialog) -> rfd::FileDialog {
        let mut f = rfd::FileDialog::new().set_can_create_directories(true);
        if let Some(t) = &d.title {
            f = f.set_title(t);
        }
        for (name, exts) in &d.filters {
            f = f.add_filter(name, exts);
        }
        if let Some(dir) = &d.directory {
            f = f.set_directory(dir);
        }
        if let Some(name) = &d.file_name {
            f = f.set_file_name(name);
        }
        // Modal zum App-Fenster (nur auf dem UI-Thread bekannt).
        crate::desktop::with_current_window(|w| f.clone().set_parent(w)).unwrap_or(f)
    }

    pub(super) fn pick(d: &FileDialog, folders: bool, multiple: bool) -> Vec<PathBuf> {
        let f = dialog(d);
        match (folders, multiple) {
            (true, _) => f.pick_folder().into_iter().collect(),
            (false, true) => f.pick_files().unwrap_or_default(),
            (false, false) => f.pick_file().into_iter().collect(),
        }
    }

    pub(super) fn save(d: &FileDialog) -> Option<PathBuf> {
        dialog(d).save_file()
    }

    #[cfg(windows)]
    pub(super) fn message(m: &MessageDialog, buttons: Buttons) -> bool {
        use rfd::{MessageButtons, MessageDialogResult, MessageLevel};
        let d = rfd::MessageDialog::new()
            .set_title(&m.title)
            .set_description(&m.text)
            .set_level(match m.kind {
                super::MessageKind::Info => MessageLevel::Info,
                super::MessageKind::Warning => MessageLevel::Warning,
                super::MessageKind::Error => MessageLevel::Error,
            })
            .set_buttons(match buttons {
                Buttons::Ok => MessageButtons::Ok,
                Buttons::OkCancel => MessageButtons::OkCancel,
                Buttons::YesNo => MessageButtons::YesNo,
            });
        let d = crate::desktop::with_current_window(|w| d.clone().set_parent(w)).unwrap_or(d);
        matches!(d.show(), MessageDialogResult::Ok | MessageDialogResult::Yes)
    }

    /// Linux hat kein Portal für Meldungen: zenity (GNOME, die meisten Distributionen) oder
    /// kdialog (KDE). Fehlt beides, sagt Velt das laut statt still nichts zu tun.
    #[cfg(not(windows))]
    pub(super) fn message(m: &MessageDialog, buttons: Buttons) -> bool {
        use super::{MessageKind, label};
        use std::process::Command;
        let zenity = || {
            let mut c = Command::new("zenity");
            c.arg(match (buttons, m.kind) {
                (Buttons::Ok, MessageKind::Info) => "--info",
                (Buttons::Ok, MessageKind::Warning) => "--warning",
                (Buttons::Ok, MessageKind::Error) => "--error",
                _ => "--question",
            });
            c.arg("--no-markup").arg(format!("--title={}", m.title)).arg(format!("--text={}", m.text));
            match buttons {
                Buttons::OkCancel => {
                    c.arg(format!("--ok-label={}", label("os.dialog.ok")));
                    c.arg(format!("--cancel-label={}", label("os.dialog.cancel")));
                }
                Buttons::YesNo => {
                    c.arg(format!("--ok-label={}", label("os.dialog.yes")));
                    c.arg(format!("--cancel-label={}", label("os.dialog.no")));
                }
                Buttons::Ok => {}
            }
            c.status()
        };
        let kdialog = || {
            let mut c = Command::new("kdialog");
            c.arg("--title").arg(&m.title);
            match buttons {
                Buttons::Ok => {
                    let flag = match m.kind {
                        MessageKind::Info => "--msgbox",
                        MessageKind::Warning => "--sorry",
                        MessageKind::Error => "--error",
                    };
                    c.arg(flag).arg(&m.text);
                }
                Buttons::OkCancel | Buttons::YesNo => {
                    let (yes, no) = if buttons == Buttons::OkCancel {
                        ("os.dialog.ok", "os.dialog.cancel")
                    } else {
                        ("os.dialog.yes", "os.dialog.no")
                    };
                    c.arg("--yesno").arg(&m.text);
                    c.arg("--yes-label").arg(label(yes)).arg("--no-label").arg(label(no));
                }
            }
            c.status()
        };
        match zenity().or_else(|_| kdialog()) {
            Ok(status) => status.success(),
            Err(_) => {
                eprintln!(
                    "velt: Meldungsdialog „{}“ nicht möglich – unter Linux braucht Velt dafür `zenity` oder `kdialog` \
                     (z. B. `sudo apt install zenity`)",
                    m.title
                );
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_accept_dots_and_globs() {
        let d = FileDialog::new().filter("Bilder", &["png", ".jpg", "*.gif", " "]).filter("Leer", &[]);
        assert_eq!(d.filters, vec![("Bilder".to_string(), vec!["png".into(), "jpg".into(), "gif".into()])]);
    }

    #[test]
    fn headless_dialogs_answer_like_cancel() {
        crate::desktop::set_headless();
        assert_eq!(FileDialog::new().title("Test").pick_file(), None);
        assert!(FileDialog::new().pick_files().is_empty());
        assert!(!confirm("Löschen?", "Wirklich?"));
        assert!(!ask("Frage", "Ja oder nein?"));
        message("Hinweis", "Nur ein Test");
    }
}
