//! Systemweite Tastenkürzel (`App::global_shortcut("CmdOrCtrl+Shift+K", || …)`, Feature
//! `global-shortcut`): Sie lösen auch aus, wenn die App im Hintergrund oder das Fenster versteckt ist.
//!
//! - macOS: Carbon `RegisterEventHotKey` – keine Freigabe unter „Bedienungshilfen“ nötig.
//! - Windows: `RegisterHotKey`.
//! - Linux: X11 `XGrabKey`. Wayland erlaubt Apps keine globalen Kürzel am Compositor vorbei (das
//!   XDG-Portal „GlobalShortcuts“ ist noch nicht eingebaut) – dort kommt ein Fehler.
//!
//! Schreibweise wie bei Tauri und Electron: Modifikatoren `CmdOrCtrl`, `Cmd`/`Super`, `Ctrl`,
//! `Alt`/`Option`, `Shift`, dann genau eine Taste (`A`–`Z`, `0`–`9`, `F1`–`F24`, `Space`, `Enter`,
//! `Up` …), verbunden mit `+`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use global_hotkey::hotkey::{HotKey, HotKeyParseError};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::desktop::{Event, post};

type Handler = Rc<dyn Fn()>;

thread_local! {
    static MANAGER: RefCell<Option<GlobalHotKeyManager>> = const { RefCell::new(None) };
    static HANDLERS: RefCell<HashMap<u32, (HotKey, Handler)>> = RefCell::new(HashMap::new());
    static STARTUP: RefCell<Vec<(String, Handler)>> = const { RefCell::new(Vec::new()) };
}

impl crate::App {
    /// Systemweites Tastenkürzel, z. B. `"CmdOrCtrl+Shift+K"`: `f` läuft auf dem UI-Thread, auch
    /// wenn die App nicht vorn ist. Ist das Kürzel schon vergeben (andere App) oder geht es auf
    /// diesem System nicht (Wayland), steht ein Hinweis im Log; zur Laufzeit mit Fehlerwert:
    /// [`os::global_shortcut`](crate::os::global_shortcut).
    pub fn global_shortcut(mut self, accelerator: &str, f: impl Fn() + 'static) -> Self {
        self.desktop.shortcuts.push((accelerator.to_string(), Rc::new(f)));
        self
    }
}

/// Beim Start: Kürzel aus dem Builder vormerken (registriert wird nach dem Bau der Ereignisschleife).
pub(crate) fn queue_startup(list: Vec<(String, Handler)>) {
    STARTUP.with(|s| *s.borrow_mut() = list);
}

/// Main-Thread, Ereignisschleife gebaut: Kürzel aus dem Builder registrieren.
pub(crate) fn init() {
    for (accelerator, f) in STARTUP.with(|s| std::mem::take(&mut *s.borrow_mut())) {
        if let Err(e) = register(&accelerator, f) {
            eprintln!("velt: globales Tastenkürzel „{accelerator}“ nicht registriert: {e}");
        }
    }
}

/// Registriert ein systemweites Tastenkürzel zur Laufzeit (nur auf dem UI-Thread). Dasselbe
/// Kürzel noch einmal ersetzt den Handler. Fehler: unbekannte Schreibweise, schon von einer
/// anderen App belegt, Wayland.
pub fn global_shortcut(accelerator: &str, f: impl Fn() + 'static) -> Result<(), String> {
    register(accelerator, Rc::new(f))
}

/// Gibt ein Kürzel aus [`global_shortcut`] wieder frei.
pub fn remove_global_shortcut(accelerator: &str) -> Result<(), String> {
    if !crate::desktop::on_ui_thread() {
        return Err("globale Tastenkürzel nur auf dem UI-Thread ändern".into());
    }
    let hotkey = parse(accelerator)?;
    if HANDLERS.with(|h| h.borrow_mut().remove(&hotkey.id())).is_none() {
        return Ok(());
    }
    MANAGER.with(|m| match m.borrow().as_ref() {
        Some(manager) => manager.unregister(hotkey).map_err(|e| e.to_string()),
        None => Ok(()),
    })
}

fn register(accelerator: &str, f: Handler) -> Result<(), String> {
    if !crate::desktop::on_ui_thread() {
        return Err("globale Tastenkürzel nur auf dem UI-Thread registrieren".into());
    }
    let hotkey = parse(accelerator)?;
    unsupported()?;
    let replaced = HANDLERS.with(|h| {
        let mut h = h.borrow_mut();
        match h.get_mut(&hotkey.id()) {
            Some(entry) => {
                entry.1 = f.clone();
                true
            }
            None => false,
        }
    });
    if replaced {
        return Ok(());
    }
    MANAGER.with(|m| -> Result<(), String> {
        let mut m = m.borrow_mut();
        if m.is_none() {
            let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
            GlobalHotKeyEvent::set_event_handler(Some(|e: GlobalHotKeyEvent| {
                if e.state == HotKeyState::Pressed {
                    post(Event::Shortcut(e.id));
                }
            }));
            *m = Some(manager);
        }
        let manager = m.as_ref().expect("gerade angelegt");
        manager.register(hotkey).map_err(|e| match e {
            global_hotkey::Error::AlreadyRegistered(_) => "schon von einer anderen App belegt".to_string(),
            e => e.to_string(),
        })
    })?;
    HANDLERS.with(|h| h.borrow_mut().insert(hotkey.id(), (hotkey, f)));
    Ok(())
}

/// `"CmdOrCtrl+Shift+K"` → Tastenkürzel; Leerzeichen um `+` sind erlaubt.
fn parse(accelerator: &str) -> Result<HotKey, String> {
    let normalized: String = accelerator.split('+').map(str::trim).collect::<Vec<_>>().join("+");
    normalized.parse::<HotKey>().map_err(|e| {
        let why = match e {
            HotKeyParseError::UnsupportedKey(key) => format!("unbekannte Taste „{key}“"),
            HotKeyParseError::EmptyToken(_) => "leerer Teil zwischen zwei `+`".to_string(),
            HotKeyParseError::InvalidFormat(_) => "erst Modifikatoren, dann genau eine Taste".to_string(),
        };
        format!("„{accelerator}“ ist kein gültiges Tastenkürzel: {why} (Beispiel: \"CmdOrCtrl+Shift+K\")")
    })
}

/// Wayland: Apps dürfen keine Tasten am Compositor vorbei abgreifen. Entscheidend ist die
/// Sitzung, nicht winits Backend: global-hotkey spricht selbst X11 und bekäme unter XWayland nur
/// Tasten, solange ein X11-Fenster den Fokus hat.
fn unsupported() -> Result<(), String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let set = |v: &str| std::env::var_os(v).is_some_and(|s| !s.is_empty());
        let wayland = match std::env::var("XDG_SESSION_TYPE").as_deref() {
            Ok("wayland") => true,
            Ok("x11") => false,
            _ => set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET"),
        };
        if wayland {
            return Err("Wayland erlaubt keine globalen Tastenkürzel für Apps (nur unter X11)".into());
        }
    }
    Ok(())
}

/// UI-Thread: Handler zum gedrückten Kürzel aufrufen.
pub(crate) fn dispatch(id: u32) {
    if let Some(f) = HANDLERS.with(|h| h.borrow().get(&id).map(|(_, f)| f.clone())) {
        crate::desktop::call("Tastenkürzel-Handler", || f());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accelerators_parse_like_tauri() {
        let a = parse("CmdOrCtrl+Shift+K").unwrap();
        assert_eq!(a, parse(" CmdOrCtrl + Shift + K ").unwrap());
        assert_ne!(a.id(), parse("CmdOrCtrl+Shift+J").unwrap().id());
        assert!(parse("Alt+F4").is_ok() && parse("Ctrl+Space").is_ok());
        assert!(parse("Shift+").is_err());
        assert!(parse("Ctrl+K+J").is_err());
        assert!(parse("Banana+K").is_err());
    }
}
