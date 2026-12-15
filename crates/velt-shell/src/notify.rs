//! Native Benachrichtigungen (`os::notify`, `os::Notification`, Feature `notifications`).
//!
//! - macOS: Mitteilungszentrale über `UNUserNotificationCenter`. Das braucht ein `.app`-Bundle
//!   mit Bundle-ID; beim ersten Mal fragt macOS den Nutzer um Erlaubnis. Ohne Bundle
//!   (`cargo run`, `velt dev`) zeigt Velt die Mitteilung über `osascript` an und sagt das einmal
//!   im Log – Klicks und Aktionen kommen dann nicht zurück.
//! - Windows: Toast (WinRT `ToastNotificationManager`). Absender ist die App-ID; Name dazu steht
//!   unter `HKCU\Software\Classes\AppUserModelId\<app-id>`.
//! - Linux: `org.freedesktop.Notifications` über D-Bus (GNOME, KDE, XFCE, mako, dunst …).
//!
//! Klick und Aktionsknopf kommen zurück, solange die App läuft; das Fenster kommt dann nach vorn.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Loggt ohne Panik, auch wenn stderr geschlossen ist – wichtig in fremden Callback-Blöcken
/// (Objective-C/AppKit), wo ein Panik nicht entkommen darf.
pub(crate) fn log_line(msg: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let _ = std::io::stderr().write_fmt(msg);
    let _ = std::io::stderr().write_all(b"\n");
}

/// Eine Mitteilung mit Titel, Text und optional einem Aktionsknopf.
///
/// ```ignore
/// os::Notification::new("Export fertig")
///     .body("notes.pdf liegt im Download-Ordner")
///     .action("Anzeigen", || open_downloads())
///     .show()?;
/// ```
pub struct Notification {
    title: String,
    body: String,
    action: Option<(String, Rc<dyn Fn()>)>,
    on_click: Option<Rc<dyn Fn()>>,
}

/// Was der Nutzer angeklickt hat (kommt von einem System-Thread).
#[derive(Debug)]
pub(crate) struct Activation {
    pub(crate) id: u64,
    /// `true` = Aktionsknopf, `false` = die Mitteilung selbst.
    pub(crate) action: bool,
}

/// Was an das System geht.
#[derive(Clone)]
pub(crate) struct Spec {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) action: Option<String>,
}

struct Handlers {
    id: u64,
    on_click: Option<Rc<dyn Fn()>>,
    action: Option<Rc<dyn Fn()>>,
}

/// So viele Mitteilungen behalten ihre Handler (ältere sind ohnehin aus der Mitteilungszentrale).
const KEEP: usize = 64;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static HANDLERS: RefCell<VecDeque<Handlers>> = const { RefCell::new(VecDeque::new()) };
}

impl Notification {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), body: String::new(), action: None, on_click: None }
    }

    pub fn body(mut self, text: impl Into<String>) -> Self {
        self.body = text.into();
        self
    }

    /// Ein Knopf in der Mitteilung (Windows, macOS und die meisten Linux-Desktops).
    pub fn action(mut self, label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    /// Klick auf die Mitteilung selbst (das Fenster kommt auch ohne Handler nach vorn).
    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Zeigt die Mitteilung. Mit Handlern nur auf dem UI-Thread; im Headless-Lauf passiert nichts.
    pub fn show(self) -> Result<(), String> {
        let has_handlers = self.on_click.is_some() || self.action.is_some();
        if has_handlers && !crate::desktop::on_ui_thread() {
            return Err("Mitteilungen mit Handlern nur auf dem UI-Thread zeigen (ohne: `os::notify`)".into());
        }
        if crate::desktop::is_headless() {
            log_line(format_args!("velt (headless): Mitteilung „{}“ nicht gezeigt", self.title));
            return Ok(());
        }
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let spec =
            Spec { id, title: self.title, body: self.body, action: self.action.as_ref().map(|(l, _)| l.clone()) };
        imp::show(&spec)?;
        if has_handlers {
            HANDLERS.with(|h| {
                let mut h = h.borrow_mut();
                if h.len() >= KEEP {
                    h.pop_front();
                }
                h.push_back(Handlers { id, on_click: self.on_click, action: self.action.map(|(_, f)| f) });
            });
        }
        Ok(())
    }
}

/// Einfache Mitteilung mit Titel und Text – aus jedem Thread.
pub fn notify(title: &str, body: &str) -> Result<(), String> {
    Notification::new(title).body(body).show()
}

/// Main-Thread, Ereignisschleife gebaut: Delegate setzen (macOS), damit auch Klicks ankommen,
/// die die App gestartet haben.
pub(crate) fn init() {
    imp::init();
}

/// UI-Thread: Fenster nach vorn, dann der passende Handler.
pub(crate) fn dispatch(a: Activation) {
    crate::desktop::show_window();
    let f = HANDLERS.with(|h| {
        h.borrow()
            .iter()
            .find(|x| x.id == a.id)
            .and_then(|x| if a.action { x.action.clone() } else { x.on_click.clone() })
    });
    if let Some(f) = f {
        crate::desktop::call("Mitteilungs-Handler", || f());
    }
}

/// Text für XML (Windows-Toast) maskieren.
#[cfg_attr(not(windows), allow(dead_code))]
fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && c != '\n' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

/// Toast-XML: Titel, Text, optional ein Knopf; `launch`/`arguments` tragen die ID.
#[cfg_attr(not(windows), allow(dead_code))]
fn toast_xml(spec: &Spec) -> String {
    let actions = match &spec.action {
        Some(label) => format!(
            "<actions><action content=\"{}\" arguments=\"velt-action:{}\" activationType=\"foreground\"/></actions>",
            xml_escape(label),
            spec.id
        ),
        None => String::new(),
    };
    format!(
        "<toast launch=\"velt:{}\" activationType=\"foreground\"><visual><binding template=\"ToastGeneric\">\
         <text>{}</text><text>{}</text></binding></visual>{actions}</toast>",
        spec.id,
        xml_escape(&spec.title),
        xml_escape(&spec.body)
    )
}

/// `velt:7` → Klick auf Mitteilung 7, `velt-action:7` → Aktionsknopf.
#[cfg_attr(not(windows), allow(dead_code))]
fn parse_toast_args(args: &str) -> Option<Activation> {
    if let Some(id) = args.strip_prefix("velt-action:") {
        return Some(Activation { id: id.parse().ok()?, action: true });
    }
    Some(Activation { id: args.strip_prefix("velt:")?.parse().ok()?, action: false })
}

/// AppleScript-Zeichenkette (für den `osascript`-Rückfall ohne Bundle).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn applescript_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ====================================================================== macOS

#[cfg(target_os = "macos")]
mod imp {
    use super::{Activation, Spec, applescript_string, log_line};
    use crate::desktop::{Event, macos_bundle_id, post};
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
    use objc2::{ClassType, DeclaredClass, declare_class, msg_send_id, mutability};
    use objc2_foundation::{NSArray, NSError, NSSet, NSString};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationAction,
        UNNotificationActionOptions, UNNotificationCategory, UNNotificationCategoryOptions,
        UNNotificationDefaultActionIdentifier, UNNotificationPresentationOptions, UNNotificationRequest,
        UNNotificationResponse, UNNotificationSound, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock};

    const ACTION_ID: &str = "velt.action";

    declare_class!(
        struct Delegate;

        // SAFETY: NSObject hat keine Anforderungen an Unterklassen; kein Drop, keine Ivars.
        unsafe impl ClassType for Delegate {
            type Super = NSObject;
            type Mutability = mutability::InteriorMutable;
            const NAME: &'static str = "VeltNotificationDelegate";
        }

        impl DeclaredClass for Delegate {}

        unsafe impl NSObjectProtocol for Delegate {}

        unsafe impl UNUserNotificationCenterDelegate for Delegate {
            /// Auch zeigen, wenn die App vorn ist (sonst schluckt macOS die Mitteilung).
            #[method(userNotificationCenter:willPresentNotification:withCompletionHandler:)]
            fn will_present(
                &self,
                _center: &UNUserNotificationCenter,
                _notification: &UNNotification,
                completion: &block2::Block<dyn Fn(UNNotificationPresentationOptions)>,
            ) {
                completion.call((UNNotificationPresentationOptions::UNNotificationPresentationOptionBanner
                    | UNNotificationPresentationOptions::UNNotificationPresentationOptionList
                    | UNNotificationPresentationOptions::UNNotificationPresentationOptionSound,));
            }

            #[method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:)]
            fn did_receive(
                &self,
                _center: &UNUserNotificationCenter,
                response: &UNNotificationResponse,
                completion: &block2::Block<dyn Fn()>,
            ) {
                // SAFETY: Getter ohne Vorbedingungen auf gültigen Objekten von UserNotifications.
                let (ident, action) = unsafe {
                    (response.notification().request().identifier().to_string(), response.actionIdentifier())
                };
                let id = ident.strip_prefix("velt.").and_then(|n| n.parse().ok());
                // SAFETY: Konstante aus dem Framework.
                let default = unsafe { UNNotificationDefaultActionIdentifier };
                let action = if *action == *default {
                    Some(false)
                } else if action.to_string() == ACTION_ID {
                    Some(true)
                } else {
                    None // weggewischt
                };
                if let (Some(id), Some(action)) = (id, action) {
                    post(Event::Notification(Activation { id, action }));
                }
                completion.call(());
            }
        }
    );

    static BUNDLED: OnceLock<bool> = OnceLock::new();
    static WARNED: AtomicBool = AtomicBool::new(false);
    /// Bekannte Kategorien (eine je Knopf-Beschriftung); `setNotificationCategories` ersetzt immer alle.
    static CATEGORIES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

    fn bundled() -> bool {
        *BUNDLED.get_or_init(|| macos_bundle_id().is_some())
    }

    pub(super) fn init() {
        if !bundled() {
            return;
        }
        // SAFETY: Main-Thread; das Notification Center hält den Delegate nur schwach, deshalb wird
        // er absichtlich nie freigegeben.
        unsafe {
            let center = UNUserNotificationCenter::currentNotificationCenter();
            let delegate: Retained<Delegate> = msg_send_id![super(Delegate::alloc().set_ivars(())), init];
            center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            std::mem::forget(delegate);
        }
    }

    pub(super) fn show(spec: &Spec) -> Result<(), String> {
        if !bundled() {
            return show_with_osascript(spec);
        }
        // SAFETY: UserNotifications ist threadsicher; alle Objekte leben bis zum Ende der Blöcke.
        unsafe {
            let center = UNUserNotificationCenter::currentNotificationCenter();
            let content = UNMutableNotificationContent::new();
            content.setTitle(&NSString::from_str(&spec.title));
            content.setBody(&NSString::from_str(&spec.body));
            content.setSound(Some(&UNNotificationSound::defaultSound()));
            if let Some(label) = &spec.action {
                content.setCategoryIdentifier(&NSString::from_str(&category_for(&center, label)));
            }
            let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
                &NSString::from_str(&format!("velt.{}", spec.id)),
                &content,
                None,
            );
            // Erst die Erlaubnis (fragt nur beim ersten Mal), dann zustellen.
            let add_to = center.clone();
            let handler = RcBlock::new(move |granted: Bool, _error: *mut NSError| {
                if !granted.as_bool() {
                    if !WARNED.swap(true, Ordering::Relaxed) {
                        log_line(format_args!(
                            "velt: Mitteilungen sind für diese App abgeschaltet (Systemeinstellungen → Mitteilungen)"
                        ));
                    }
                    return;
                }
                let done = RcBlock::new(|error: *mut NSError| {
                    if let Some(e) = error.as_ref() {
                        log_line(format_args!("velt: Mitteilung nicht zugestellt: {}", e.localizedDescription()));
                    }
                });
                add_to.addNotificationRequest_withCompletionHandler(&request, Some(&done));
            });
            center.requestAuthorizationWithOptions_completionHandler(
                UNAuthorizationOptions::UNAuthorizationOptionAlert | UNAuthorizationOptions::UNAuthorizationOptionSound,
                &handler,
            );
        }
        Ok(())
    }

    /// Kategorie mit genau einem Knopf; neue Beschriftungen werden nachregistriert.
    ///
    /// SAFETY: wie `show`.
    unsafe fn category_for(center: &UNUserNotificationCenter, label: &str) -> String {
        let Ok(mut cats) = CATEGORIES.lock() else { return String::new() };
        if let Some(id) = cats.get(label) {
            return id.clone();
        }
        let id = format!("velt.category.{}", cats.len());
        cats.insert(label.to_string(), id.clone());
        let all: Vec<Retained<UNNotificationCategory>> = cats
            .iter()
            .map(|(label, id)| unsafe {
                let action = UNNotificationAction::actionWithIdentifier_title_options(
                    &NSString::from_str(ACTION_ID),
                    &NSString::from_str(label),
                    UNNotificationActionOptions::UNNotificationActionOptionForeground,
                );
                UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
                    &NSString::from_str(id),
                    &NSArray::from_vec(vec![action]),
                    &NSArray::from_vec(Vec::<Retained<NSString>>::new()),
                    UNNotificationCategoryOptions::empty(),
                )
            })
            .collect();
        // SAFETY: siehe oben; `setWithArray:` kopiert die Kategorien in ein neues NSSet.
        unsafe {
            let set: Retained<NSSet<UNNotificationCategory>> =
                msg_send_id![objc2::class!(NSSet), setWithArray: &*NSArray::from_vec(all)];
            center.setNotificationCategories(&set);
        }
        id
    }

    /// Ohne Bundle: `display notification` über osascript – sichtbar, aber ohne Rückmeldung.
    fn show_with_osascript(spec: &Spec) -> Result<(), String> {
        if !WARNED.swap(true, Ordering::Relaxed) {
            log_line(format_args!(
                "velt: Mitteilungen brauchen auf macOS ein .app-Bundle (velt bundle) – ohne Bundle \
                 (cargo run, velt dev) zeige ich sie über osascript, Klicks und Aktionen kommen nicht an"
            ));
        }
        let script = format!(
            "display notification {} with title {}",
            applescript_string(&spec.body),
            applescript_string(&spec.title)
        );
        let mut child = std::process::Command::new("osascript")
            .args(["-e", &script])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("osascript: {e}"))?;
        std::thread::spawn(move || child.wait());
        Ok(())
    }
}

// ====================================================================== Windows

#[cfg(windows)]
mod imp {
    use super::{Spec, log_line, parse_toast_args, toast_xml};
    use crate::desktop::{Event, app_id, app_title, post, reg};
    use std::sync::{Mutex, Once};
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::{ToastActivatedEventArgs, ToastNotification, ToastNotificationManager};
    use windows::core::{HSTRING, IInspectable, Interface};

    /// Toasts müssen leben, solange ihr `Activated` noch kommen kann.
    static ALIVE: Mutex<Vec<ToastNotification>> = Mutex::new(Vec::new());

    pub(super) fn init() {}

    /// Ohne Eintrag zeigt Windows die rohe App-ID als Absender.
    fn register_sender(aumid: &str) {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            let key = format!("Software\\Classes\\AppUserModelId\\{aumid}");
            if let Err(e) = reg::set_string(&key, Some("DisplayName"), &app_title()) {
                log_line(format_args!("velt: Absendername für Mitteilungen nicht eingetragen: {e}"));
            }
        });
    }

    pub(super) fn show(spec: &Spec) -> Result<(), String> {
        let aumid = app_id();
        register_sender(&aumid);
        let err = |e: windows::core::Error| format!("Toast: {}", e.message());
        let doc = XmlDocument::new().map_err(err)?;
        doc.LoadXml(&HSTRING::from(toast_xml(spec))).map_err(err)?;
        let toast = ToastNotification::CreateToastNotification(&doc).map_err(err)?;
        toast
            .Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(|_, args| {
                if let Some(args) = args.as_ref()
                    && let Ok(args) = args.cast::<ToastActivatedEventArgs>()
                    && let Ok(arguments) = args.Arguments()
                    && let Some(a) = parse_toast_args(&arguments.to_string_lossy())
                {
                    post(Event::Notification(a));
                }
                Ok(())
            }))
            .map_err(err)?;
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid)).map_err(err)?;
        notifier.Show(&toast).map_err(err)?;
        if let Ok(mut alive) = ALIVE.lock() {
            if alive.len() >= super::KEEP {
                alive.remove(0);
            }
            alive.push(toast);
        }
        Ok(())
    }
}

// ====================================================================== Linux und andere Unixe

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::{Activation, Spec, log_line};
    use crate::desktop::{Event, app_id, app_title, post};
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock, mpsc};
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::Value;

    const DEST: &str = "org.freedesktop.Notifications";
    const PATH: &str = "/org/freedesktop/Notifications";

    /// Server-ID → unsere ID (für `ActionInvoked`).
    static IDS: Mutex<Vec<(u32, u64)>> = Mutex::new(Vec::new());
    static PROXY: OnceLock<Result<Proxy<'static>, String>> = OnceLock::new();
    /// `Notify` wartet auf die Antwort des Mitteilungsdienstes – das macht ein eigener Thread, damit
    /// ein hängender Dienst nie die UI anhält. Die Reihenfolge bleibt erhalten.
    static OUTBOX: OnceLock<Result<mpsc::Sender<Spec>, String>> = OnceLock::new();

    pub(super) fn init() {}

    fn proxy() -> Result<&'static Proxy<'static>, String> {
        PROXY
            .get_or_init(|| {
                let conn = Connection::session().map_err(|e| format!("D-Bus-Sitzung: {e}"))?;
                let proxy = Proxy::new(&conn, DEST, PATH, DEST).map_err(|e| format!("D-Bus: {e}"))?;
                listen(&proxy);
                Ok(proxy)
            })
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Klicks kommen als Signal `ActionInvoked(id, key)` – eigener Thread, blockierend.
    fn listen(proxy: &Proxy<'static>) {
        let Ok(signals) = proxy.receive_signal("ActionInvoked") else { return };
        let _ = std::thread::Builder::new().name("velt-notify".into()).spawn(move || {
            for msg in signals {
                let Ok((server_id, key)) = msg.body().deserialize::<(u32, String)>() else { continue };
                let id = IDS.lock().ok().and_then(|ids| ids.iter().find(|(s, _)| *s == server_id).map(|(_, id)| *id));
                if let Some(id) = id {
                    post(Event::Notification(Activation { id, action: key == "velt-action" }));
                }
            }
        });
    }

    /// Verbindung zur Sitzung sofort (ohne D-Bus kommt der Fehler zurück), gesendet wird im Hintergrund.
    pub(super) fn show(spec: &Spec) -> Result<(), String> {
        let outbox = OUTBOX.get_or_init(|| {
            let proxy = proxy()?;
            let (tx, rx) = mpsc::channel::<Spec>();
            std::thread::Builder::new()
                .name("velt-notify-send".into())
                .spawn(move || {
                    for spec in rx {
                        if let Err(e) = send(proxy, &spec) {
                            log_line(format_args!("velt: Mitteilung „{}“ nicht gezeigt: {e}", spec.title));
                        }
                    }
                })
                .map_err(|e| format!("Thread: {e}"))?;
            Ok(tx)
        });
        let outbox = outbox.as_ref().map_err(Clone::clone)?;
        outbox.send(spec.clone()).map_err(|_| "Mitteilungs-Thread beendet".to_string())
    }

    fn send(proxy: &Proxy<'static>, spec: &Spec) -> Result<(), String> {
        // „default“ = Klick auf die Mitteilung selbst (die Beschriftung zeigen Server nicht an).
        let mut actions = vec!["default", ""];
        if let Some(label) = &spec.action {
            actions.extend(["velt-action", label.as_str()]);
        }
        let mut hints: HashMap<&str, Value<'_>> = HashMap::new();
        hints.insert("desktop-entry", Value::from(app_id()));
        hints.insert("urgency", Value::U8(1));
        let title = app_title();
        let server_id: u32 = proxy
            .call("Notify", &(title.as_str(), 0u32, "", spec.title.as_str(), spec.body.as_str(), actions, hints, -1i32))
            .map_err(|e| format!("Mitteilung: {e}"))?;
        if let Ok(mut ids) = IDS.lock() {
            if ids.len() >= super::KEEP {
                ids.remove(0);
            }
            ids.push((server_id, spec.id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_xml_is_escaped_and_carries_ids() {
        let spec = Spec { id: 7, title: "A & B".into(), body: "<b>\"x\"</b>".into(), action: Some("Öffnen".into()) };
        let xml = toast_xml(&spec);
        assert!(xml.contains("<text>A &amp; B</text><text>&lt;b&gt;&quot;x&quot;&lt;/b&gt;</text>"));
        assert!(xml.contains("launch=\"velt:7\"") && xml.contains("arguments=\"velt-action:7\""));
        assert!(xml.contains("content=\"Öffnen\""));
        let plain = toast_xml(&Spec { action: None, ..spec });
        assert!(!plain.contains("<actions>"));
    }

    #[test]
    fn toast_arguments_map_back() {
        assert!(matches!(parse_toast_args("velt:3"), Some(Activation { id: 3, action: false })));
        assert!(matches!(parse_toast_args("velt-action:3"), Some(Activation { id: 3, action: true })));
        assert!(parse_toast_args("fremd:3").is_none());
        assert!(parse_toast_args("velt:x").is_none());
    }

    #[test]
    fn applescript_strings_are_quoted() {
        assert_eq!(applescript_string("Er sagte \"hi\" \\o/"), "\"Er sagte \\\"hi\\\" \\\\o/\"");
        assert_eq!(applescript_string("a\nb"), "\"a b\"");
    }
}
