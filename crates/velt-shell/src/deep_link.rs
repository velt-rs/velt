//! Deep Links (`App::on_open_url(|url| …)`, Feature `deep-link`): `myapp://…` startet die App
//! oder landet in der laufenden Instanz.
//!
//! - macOS: Launch Services schickt das Apple Event `kAEGetURL` an die App (startet sie vorher,
//!   falls nötig). Das Schema steht im `Info.plist` unter `CFBundleURLTypes` – ohne `.app`-Bundle
//!   gibt es keine Deep Links. Der Handler hängt am `NSAppleEventManager`.
//! - Windows: `HKCU\Software\Classes\<schema>` startet die App mit der URL als Argument.
//! - Linux: eine `.desktop`-Datei mit `MimeType=x-scheme-handler/<schema>` und `%u` im `Exec`.
//!
//! Unter Windows und Linux startet also ein neuer Prozess; er reicht die URL über
//! Single-Instance an die laufende App weiter (`single_instance.rs`) und endet.

use std::cell::RefCell;
use std::rc::Rc;

type UrlHandler = Rc<dyn Fn(String)>;

thread_local! {
    static HANDLER: RefCell<Option<UrlHandler>> = const { RefCell::new(None) };
}

impl crate::App {
    /// Deep Links `myapp://…`: `f` bekommt jede URL, mit der die App gestartet oder (laufend)
    /// aufgerufen wird – auf dem UI-Thread, das Fenster ist dann schon vorn. Unter Windows und
    /// Linux schaltet das Single-Instance ein (ein zweiter Prozess reicht die URL weiter).
    ///
    /// Das Schema selbst registriert das Bundle (macOS `Info.plist`, siehe Guide-Kapitel 16) oder
    /// zur Laufzeit [`os::register_url_scheme`](crate::os::register_url_scheme) (Windows/Linux).
    pub fn on_open_url(mut self, f: impl Fn(String) + 'static) -> Self {
        self.desktop.on_open_url = Some(Rc::new(f));
        self
    }
}

/// Beim Start: Handler merken, URLs aus den eigenen Argumenten (Start per Link) einreihen.
pub(crate) fn start(f: UrlHandler) {
    HANDLER.with(|h| *h.borrow_mut() = Some(f));
    for url in urls_in(&crate::single_instance::own_args()) {
        crate::desktop::post(crate::desktop::Event::OpenUrl(url));
    }
}

/// Welche Argumente sind Deep Links? Alles der Form `schema:…` mit einem Schema aus mindestens
/// zwei Zeichen – Dateipfade (auch `C:\…`) und Optionen (`--x`) nicht.
pub(crate) fn urls_in(args: &[String]) -> Vec<String> {
    args.iter().filter(|a| looks_like_url(a)).cloned().collect()
}

fn looks_like_url(arg: &str) -> bool {
    match arg.split_once(':') {
        Some((scheme, rest)) => valid_scheme(scheme) && !rest.is_empty() && !arg.contains(['\n', '\r']),
        None => false,
    }
}

/// RFC 3986: Buchstabe, dann Buchstaben, Ziffern, `+ - .`; hier mindestens zwei Zeichen.
fn valid_scheme(s: &str) -> bool {
    let mut chars = s.chars();
    s.len() >= 2
        && s.len() <= 64
        && chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Schema für die Registrierung prüfen und klein schreiben.
fn checked_scheme(scheme: &str) -> Result<String, String> {
    let s = scheme.trim().trim_end_matches("://").trim_end_matches(':').to_ascii_lowercase();
    if !valid_scheme(&s) {
        return Err(format!(
            "„{scheme}“ ist kein gültiges URL-Schema (Buchstabe, dann a-z 0-9 + - ., mind. 2 Zeichen)"
        ));
    }
    if matches!(s.as_str(), "http" | "https" | "file") {
        return Err(format!("„{s}“ gehört dem Browser bzw. dem Dateimanager und ist kein Deep-Link-Schema"));
    }
    Ok(s)
}

/// UI-Thread: Fenster nach vorn, dann der Handler der App.
pub(crate) fn dispatch(url: String) {
    let Some(f) = HANDLER.with(|h| h.borrow().clone()) else { return };
    crate::desktop::show_window();
    crate::desktop::call("Deep-Link-Handler", || f(url));
}

/// Meldet die App beim System als Ziel für `schema://…` an.
///
/// - Windows: `HKCU\Software\Classes\<schema>` (ohne Administratorrechte), zeigt auf die
///   laufende `.exe`.
/// - Linux: `~/.local/share/applications/<app-id>-url-<schema>.desktop` plus Standard-Eintrag in
///   `mimeapps.list`. In Flatpak/Snap gehört das Schema ins Manifest – dort kommt ein Fehler.
/// - macOS: geht nur über das `Info.plist` des Bundles (`CFBundleURLTypes`). Steht das Schema
///   dort, meldet die Funktion das Bundle bei Launch Services an und gibt `Ok` zurück; sonst
///   (auch bei `cargo run` ohne Bundle) einen Fehler mit Hinweis.
///
/// Am besten bei jedem Start aufrufen – dann zeigt die Registrierung auch nach einem Update oder
/// Verschieben der App auf den richtigen Pfad.
pub fn register_url_scheme(scheme: &str) -> Result<(), String> {
    imp::register(&checked_scheme(scheme)?)
}

/// Nimmt die Anmeldung aus [`register_url_scheme`] zurück (nur, wenn sie zu dieser App gehört).
/// macOS: nicht möglich – das Schema steht im `Info.plist`.
pub fn unregister_url_scheme(scheme: &str) -> Result<(), String> {
    imp::unregister(&checked_scheme(scheme)?)
}

// ====================================================================== macOS

#[cfg(target_os = "macos")]
pub(crate) use imp::install_url_handler;

#[cfg(target_os = "macos")]
mod imp {
    use crate::desktop::{Event, post};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject};
    use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability, sel};
    use objc2_foundation::{NSString, NSURL};
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Vier-Zeichen-Codes des Apple Events „URL öffnen“.
    const K_INTERNET_EVENT_CLASS: u32 = u32::from_be_bytes(*b"GURL");
    const K_AE_GET_URL: u32 = u32::from_be_bytes(*b"GURL");
    const KEY_DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

    declare_class!(
        struct UrlEventHandler;

        // SAFETY: NSObject hat keine Anforderungen an Unterklassen; kein Drop, keine Ivars.
        unsafe impl ClassType for UrlEventHandler {
            type Super = NSObject;
            type Mutability = mutability::InteriorMutable;
            const NAME: &'static str = "VeltUrlEventHandler";
        }

        impl DeclaredClass for UrlEventHandler {}

        unsafe impl UrlEventHandler {
            #[method(handleGetURLEvent:withReplyEvent:)]
            fn handle_get_url(&self, event: *mut AnyObject, _reply: *mut AnyObject) {
                // SAFETY: AppKit übergibt einen gültigen NSAppleEventDescriptor (oder nil).
                if let Some(url) = unsafe { url_of(event) } {
                    post(Event::OpenUrl(url));
                }
            }

            /// AppKit setzt beim Start eigene Apple-Event-Handler – danach noch einmal unseren.
            #[method(applicationWillFinishLaunching:)]
            fn will_finish_launching(&self, _note: *mut AnyObject) {
                // SAFETY: Main-Thread (Benachrichtigung aus `finishLaunching`).
                unsafe { set_event_handler(self) };
            }
        }
    );

    /// SAFETY: `event` ist nil oder ein NSAppleEventDescriptor.
    unsafe fn url_of(event: *mut AnyObject) -> Option<String> {
        if event.is_null() {
            return None;
        }
        // SAFETY: siehe oben; beide Rückgaben dürfen nil sein und werden geprüft.
        unsafe {
            let desc: *mut AnyObject = msg_send![event, paramDescriptorForKeyword: KEY_DIRECT_OBJECT];
            if desc.is_null() {
                return None;
            }
            let s: *mut NSString = msg_send![desc, stringValue];
            if s.is_null() {
                return None;
            }
            // `Display for NSString` baut die Slice aus `UTF8String`; kann die Umwandlung nicht
            // gelingen, ist der Zeiger nil. Deshalb über UTF-16-Einheiten fallibel dekodieren.
            let len: usize = msg_send![s, length];
            let mut units = Vec::with_capacity(len);
            for i in 0..len {
                let unit: u16 = msg_send![s, characterAtIndex: i];
                units.push(unit);
            }
            String::from_utf16(&units).ok()
        }
    }

    /// SAFETY: nur auf dem Main-Thread aufrufen; `handler` lebt bis zum Prozessende.
    unsafe fn set_event_handler(handler: &UrlEventHandler) {
        let Some(cls) = AnyClass::get("NSAppleEventManager") else { return };
        // SAFETY: dokumentierte API; der Manager hält den Handler nicht, deshalb wird er nie freigegeben.
        unsafe {
            let manager: *mut AnyObject = msg_send![cls, sharedAppleEventManager];
            if manager.is_null() {
                return;
            }
            let _: () = msg_send![
                manager,
                setEventHandler: handler,
                andSelector: sel!(handleGetURLEvent:withReplyEvent:),
                forEventClass: K_INTERNET_EVENT_CLASS,
                andEventID: K_AE_GET_URL
            ];
        }
    }

    static INSTALLED: AtomicBool = AtomicBool::new(false);

    /// Direkt nach dem Bau der Ereignisschleife (vor `finishLaunching`): Handler setzen und für
    /// `applicationWillFinishLaunching` noch einmal vormerken – so kommt auch die URL an, mit der
    /// Launch Services die App gestartet hat.
    pub(crate) fn install_url_handler() {
        if super::HANDLER.with(|h| h.borrow().is_none()) || INSTALLED.swap(true, Ordering::AcqRel) {
            return;
        }
        // SAFETY: Main-Thread (Shell-Haken nach `EventLoop::build`). Das Objekt wird absichtlich nie
        // freigegeben: Apple-Event-Manager und Notification Center halten es nicht selbst.
        unsafe {
            let this = UrlEventHandler::alloc().set_ivars(());
            let handler: Retained<UrlEventHandler> = msg_send_id![super(this), init];
            set_event_handler(&handler);
            if let Some(center_cls) = AnyClass::get("NSNotificationCenter") {
                let center: *mut AnyObject = msg_send![center_cls, defaultCenter];
                let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
                if !center.is_null() {
                    let _: () = msg_send![
                        center,
                        addObserver: &*handler,
                        selector: sel!(applicationWillFinishLaunching:),
                        name: &*name,
                        object: std::ptr::null::<AnyObject>()
                    ];
                }
            }
            std::mem::forget(handler);
        }
        if crate::desktop::macos_bundle_id().is_none() || declared_schemes().is_empty() {
            eprintln!(
                "velt: Deep Links brauchen auf macOS ein .app-Bundle mit CFBundleURLTypes im Info.plist \
                 (siehe Guide-Kapitel 16) – ohne kommen nur URLs aus den Startargumenten an"
            );
        }
    }

    /// Die Schemata aus `CFBundleURLTypes` des laufenden Bundles.
    fn declared_schemes() -> Vec<String> {
        let mut out = Vec::new();
        let Some(cls) = AnyClass::get("NSBundle") else { return out };
        // SAFETY: nur lesende Zugriffe; jedes Objekt wird vor der Benutzung auf nil und Typ geprüft.
        unsafe {
            let bundle: *mut AnyObject = msg_send![cls, mainBundle];
            if bundle.is_null() {
                return out;
            }
            let key = NSString::from_str("CFBundleURLTypes");
            let types: *mut AnyObject = msg_send![bundle, objectForInfoDictionaryKey: &*key];
            let Some(types) = as_array(types) else { return out };
            let schemes_key = NSString::from_str("CFBundleURLSchemes");
            for t in types {
                if !is_kind(t, "NSDictionary") {
                    continue;
                }
                let schemes: *mut AnyObject = msg_send![t, objectForKey: &*schemes_key];
                for s in as_array(schemes).unwrap_or_default() {
                    if is_kind(s, "NSString") {
                        out.push((*(s as *mut NSString)).to_string().to_ascii_lowercase());
                    }
                }
            }
        }
        out
    }

    /// SAFETY: `obj` ist nil oder ein gültiges Objekt.
    unsafe fn is_kind(obj: *mut AnyObject, class: &str) -> bool {
        let Some(cls) = AnyClass::get(class) else { return false };
        if obj.is_null() {
            return false;
        }
        // SAFETY: siehe oben.
        let kind: Bool = unsafe { msg_send![obj, isKindOfClass: cls] };
        kind.as_bool()
    }

    /// SAFETY: `obj` ist nil oder ein gültiges Objekt.
    unsafe fn as_array(obj: *mut AnyObject) -> Option<Vec<*mut AnyObject>> {
        // SAFETY: Typ vorher geprüft; Indizes innerhalb von `count`.
        unsafe {
            if !is_kind(obj, "NSArray") {
                return None;
            }
            let n: usize = msg_send![obj, count];
            Some((0..n).map(|i| msg_send![obj, objectAtIndex: i]).collect())
        }
    }

    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        /// Launch Services: Bundle (neu) anmelden. `CFURLRef` ist gebührenfrei eine `NSURL`.
        fn LSRegisterURL(url: *const NSURL, update: u8) -> i32;
    }

    pub(super) fn register(scheme: &str) -> Result<(), String> {
        let Some(id) = crate::desktop::macos_bundle_id() else {
            return Err(
                "macOS: Deep Links brauchen ein .app-Bundle mit dem Schema in CFBundleURLTypes (Info.plist) – \
                 ohne Bundle (cargo run, velt dev) geht es nicht"
                    .into(),
            );
        };
        if !declared_schemes().iter().any(|s| s == scheme) {
            return Err(format!(
                "macOS: „{scheme}“ fehlt im Info.plist von {id} (CFBundleURLTypes → CFBundleURLSchemes)"
            ));
        }
        let Some(cls) = AnyClass::get("NSBundle") else { return Ok(()) };
        // SAFETY: Pfad des eigenen Bundles; LSRegisterURL liest die URL nur.
        unsafe {
            let bundle: *mut AnyObject = msg_send![cls, mainBundle];
            let path: *mut NSString = msg_send![bundle, bundlePath];
            if !path.is_null() {
                let url = NSURL::fileURLWithPath(&*path);
                let status = LSRegisterURL(&*url, 1);
                if status != 0 {
                    return Err(format!("Launch Services: LSRegisterURL fehlgeschlagen ({status})"));
                }
            }
        }
        Ok(())
    }

    pub(super) fn unregister(scheme: &str) -> Result<(), String> {
        Err(format!("macOS: „{scheme}“ steht im Info.plist des Bundles und lässt sich zur Laufzeit nicht abmelden"))
    }
}

// ====================================================================== Windows

#[cfg(windows)]
mod imp {
    use crate::desktop::{app_title, launch_path, reg};

    fn key(scheme: &str) -> String {
        format!("Software\\Classes\\{scheme}")
    }

    pub(super) fn register(scheme: &str) -> Result<(), String> {
        let exe = launch_path()?.to_string_lossy().into_owned();
        let base = key(scheme);
        let title = app_title().replace(['\r', '\n'], " ");
        reg::set_string(&base, None, &format!("URL:{title}"))?;
        reg::set_string(&base, Some("URL Protocol"), "")?;
        reg::set_string(&format!("{base}\\DefaultIcon"), None, &format!("\"{exe}\",0"))?;
        reg::set_string(&format!("{base}\\shell\\open\\command"), None, &format!("\"{exe}\" \"%1\""))
    }

    pub(super) fn unregister(scheme: &str) -> Result<(), String> {
        let base = key(scheme);
        let Some(command) = reg::get_string(&format!("{base}\\shell\\open\\command"), None) else {
            return Ok(()); // nicht (mehr) registriert
        };
        let exe = launch_path()?.to_string_lossy().to_lowercase();
        if !command.to_lowercase().contains(&exe) {
            return Err(format!("„{scheme}“ gehört einer anderen App ({command}) – bleibt stehen"));
        }
        reg::delete_tree(&base)
    }
}

// ====================================================================== Linux und andere Unixe

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use crate::desktop::{app_id, app_title, home, launch_path};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    fn sandboxed() -> Option<&'static str> {
        if std::env::var_os("FLATPAK_ID").is_some() || Path::new("/.flatpak-info").exists() {
            Some("Flatpak")
        } else if std::env::var_os("SNAP").is_some() {
            Some("Snap")
        } else {
            None
        }
    }

    fn data_home() -> Option<PathBuf> {
        match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            Some(p) if p.is_absolute() => Some(p),
            _ => Some(home()?.join(".local/share")),
        }
    }

    fn config_home() -> Option<PathBuf> {
        match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
            Some(p) if p.is_absolute() => Some(p),
            _ => Some(home()?.join(".config")),
        }
    }

    /// Desktop-Datei-ID, z. B. `com.example.notes-url-myapp.desktop`.
    fn desktop_id(scheme: &str) -> String {
        format!("{}-url-{}.desktop", app_id(), scheme.replace('+', "_"))
    }

    pub(super) fn register(scheme: &str) -> Result<(), String> {
        if let Some(kind) = sandboxed() {
            return Err(format!(
                "{kind}: URL-Schemata gehören ins Manifest (.desktop mit MimeType=x-scheme-handler/{scheme})"
            ));
        }
        let exe = launch_path()?;
        let exe = exe.to_str().ok_or("Pfad der App ist kein UTF-8")?;
        let apps = data_home().ok_or("kein Home-Verzeichnis")?.join("applications");
        std::fs::create_dir_all(&apps).map_err(|e| format!("{}: {e}", apps.display()))?;
        let id = desktop_id(scheme);
        let file = apps.join(&id);
        let entry = super::desktop_entry(&app_title(), exe, scheme)?;
        let mime = format!("x-scheme-handler/{scheme}");
        let list = config_home().ok_or("kein Home-Verzeichnis")?.join("mimeapps.list");
        // Der übliche Fall bei jedem Start: alles steht schon so da – dann ohne Hilfsprogramme
        // (xdg-mime ist ein Shell-Skript und kostet spürbar Startzeit).
        let same_entry = std::fs::read_to_string(&file).is_ok_and(|t| t == entry);
        let is_default = std::fs::read_to_string(&list)
            .is_ok_and(|t| super::mimeapps_default(&t, &mime).as_deref() == Some(id.as_str()));
        if same_entry && is_default {
            return Ok(());
        }
        crate::desktop::write_atomic(&file, entry.as_bytes())?;
        // Standard-Programm für das Schema: xdg-mime kennt die Eigenheiten der Desktops; ohne
        // xdg-utils schreiben wir mimeapps.list selbst (XDG-Spezifikation).
        let by_tool = run("xdg-mime", &["default", &id, &mime]);
        if !by_tool {
            let text = std::fs::read_to_string(&list).unwrap_or_default();
            crate::desktop::write_atomic(&list, super::mimeapps_set(&text, &mime, &id).as_bytes())?;
        }
        let _ = run("update-desktop-database", &["-q", &apps.to_string_lossy()]);
        Ok(())
    }

    pub(super) fn unregister(scheme: &str) -> Result<(), String> {
        if let Some(kind) = sandboxed() {
            return Err(format!("{kind}: URL-Schemata gehören ins Manifest"));
        }
        let id = desktop_id(scheme);
        let apps = data_home().ok_or("kein Home-Verzeichnis")?.join("applications");
        let file = apps.join(&id);
        if file.exists() {
            std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        let list = config_home().ok_or("kein Home-Verzeichnis")?.join("mimeapps.list");
        if let Ok(text) = std::fs::read_to_string(&list) {
            let mime = format!("x-scheme-handler/{scheme}");
            let new = super::mimeapps_remove(&text, &mime, &id);
            if new != text {
                crate::desktop::write_atomic(&list, new.as_bytes())?;
            }
        }
        let _ = run("update-desktop-database", &["-q", &apps.to_string_lossy()]);
        Ok(())
    }

    /// Hilfsprogramm starten; `false`, wenn es fehlt oder scheitert.
    fn run(program: &str, args: &[&str]) -> bool {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
}

/// `.desktop`-Eintrag für ein URL-Schema (Linux): `Exec` mit `%u`, versteckt im Startmenü.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn desktop_entry(name: &str, exe: &str, scheme: &str) -> Result<String, String> {
    if exe.contains(['\n', '\r']) {
        return Err("Pfad der App enthält einen Zeilenumbruch".into());
    }
    let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec={} %u\nTerminal=false\nNoDisplay=true\nMimeType=x-scheme-handler/{scheme};\n",
        crate::desktop::exec_quote(exe)
    ))
}

/// `mimeapps.list`: `key=value;` in `[Default Applications]` setzen (Abschnitt notfalls anlegen).
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn mimeapps_set(text: &str, key: &str, value: &str) -> String {
    let mut out = Vec::new();
    let (mut in_section, mut found_section, mut done) = (false, false, false);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_section && !done {
                out.push(format!("{key}={value};"));
                done = true;
            }
            in_section = trimmed == "[Default Applications]";
            found_section |= in_section;
        } else if in_section && trimmed.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            if !done {
                out.push(format!("{key}={value};"));
                done = true;
            }
            continue;
        }
        out.push(line.to_string());
    }
    if !done {
        if !found_section {
            if out.last().is_some_and(|l| !l.trim().is_empty()) {
                out.push(String::new());
            }
            out.push("[Default Applications]".into());
        }
        out.push(format!("{key}={value};"));
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// `mimeapps.list`: erstes Programm für `key` in `[Default Applications]`.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn mimeapps_default(text: &str, key: &str) -> Option<String> {
    let mut in_section = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_section = trimmed == "[Default Applications]";
        } else if in_section
            && let Some((k, v)) = trimmed.split_once('=')
            && k.trim() == key
        {
            return v.split(';').map(str::trim).find(|x| !x.is_empty()).map(str::to_string);
        }
    }
    None
}

/// `mimeapps.list`: Standard-Eintrag entfernen, wenn er auf `value` zeigt.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
fn mimeapps_remove(text: &str, key: &str, value: &str) -> String {
    let mut in_section = false;
    let mut out: Vec<&str> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_section = trimmed == "[Default Applications]";
        } else if in_section
            && let Some((k, v)) = trimmed.split_once('=')
            && k.trim() == key
            && v.split(';').any(|x| x.trim() == value)
        {
            continue;
        }
        out.push(line);
    }
    let mut s = out.join("\n");
    if text.ends_with('\n') || !s.is_empty() {
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_url_like_args_are_deep_links() {
        let args: Vec<String> =
            ["myapp://open?id=1", "--verbose", "C:\\Users\\a.txt", "/tmp/x", "x:", "my-app.v2:item/7", "a b"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        assert_eq!(urls_in(&args), vec!["myapp://open?id=1".to_string(), "my-app.v2:item/7".to_string()]);
    }

    #[test]
    fn schemes_are_checked_and_lowercased() {
        assert_eq!(checked_scheme("MyApp").unwrap(), "myapp");
        assert_eq!(checked_scheme("myapp://").unwrap(), "myapp");
        assert!(checked_scheme("https").is_err());
        assert!(checked_scheme("c").is_err());
        assert!(checked_scheme("1app").is_err());
        assert!(checked_scheme("my app").is_err());
    }

    #[test]
    fn desktop_entry_quotes_exec() {
        let e = desktop_entry("Notes", "/opt/notes", "notes").unwrap();
        assert!(e.contains("Exec=/opt/notes %u\n") && e.contains("MimeType=x-scheme-handler/notes;\n"));
        assert!(desktop_entry("Notes", "/a\nb", "notes").is_err());
    }

    #[test]
    fn mimeapps_list_is_edited_in_place() {
        let key = "x-scheme-handler/notes";
        assert_eq!(mimeapps_set("", key, "n.desktop"), "[Default Applications]\nx-scheme-handler/notes=n.desktop;\n");
        let before = "[Added Associations]\ntext/plain=a.desktop;\n\n[Default Applications]\nx-scheme-handler/notes=old.desktop;\ntext/html=b.desktop;\n";
        let after = mimeapps_set(before, key, "n.desktop");
        assert_eq!(
            after,
            "[Added Associations]\ntext/plain=a.desktop;\n\n[Default Applications]\nx-scheme-handler/notes=n.desktop;\ntext/html=b.desktop;\n"
        );
        let other = "[Default Applications]\ntext/html=b.desktop;\n[Removed Associations]\n";
        assert_eq!(
            mimeapps_set(other, key, "n.desktop"),
            "[Default Applications]\ntext/html=b.desktop;\nx-scheme-handler/notes=n.desktop;\n[Removed Associations]\n"
        );
        assert_eq!(
            mimeapps_remove(&after, key, "n.desktop"),
            before.replace("x-scheme-handler/notes=old.desktop;\n", "")
        );
        // Fremde Einträge bleiben stehen.
        assert_eq!(mimeapps_remove(before, key, "n.desktop"), before);
        // Wer ist Standard? Nur `[Default Applications]` zählt, dort der erste Eintrag.
        assert_eq!(mimeapps_default(&after, key).as_deref(), Some("n.desktop"));
        assert_eq!(mimeapps_default(before, key).as_deref(), Some("old.desktop"));
        assert_eq!(mimeapps_default("[Added Associations]\nx-scheme-handler/notes=n.desktop;\n", key), None);
        assert_eq!(
            mimeapps_default("[Default Applications]\nx-scheme-handler/notes=a.desktop;b.desktop;\n", key).as_deref(),
            Some("a.desktop")
        );
    }
}
