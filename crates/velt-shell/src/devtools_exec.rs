//! Gemeinsamer Befehls-Ausführer für Headless-Scripts (`--script`) und den Live-Devtools-Endpunkt
//! (`velt devtools`, `velt mcp`).
//!
//! Befehle kommen als Script-Zeile (`click-id save`) oder als JSON (`{"cmd":"click","id":"save"}`)
//! und laufen über einen [`Host`] – offscreen oder im echten Fenster. Jeder Befehl ist eine kleine
//! Zustandsmaschine ([`Exec::poll`]): Klicks und Tasten sind sofort fertig, `wait` & Co. melden
//! `Pending` und werden später erneut abgefragt – so blockiert das Fenster nie.

use std::time::{Duration, Instant};

use velt_core::{Point, Rect, Size, clock};
use velt_ui::devtools::{self, Found, Json, Level, NotFound, Selector};
use velt_ui::{Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, ThemeMode, Ui, WindowHandle};

/// Abstand zwischen zwei Abfragen wartender Befehle.
const TICK: Duration = Duration::from_millis(8);
/// Höchstens so lange nach einer Aktion auf Ruhe warten (Animationen, Momentum-Scroll).
const SETTLE_MAX: Duration = Duration::from_millis(2500);
/// … bzw. so viele Frames offscreen (feste Zeitschritte).
const SETTLE_FRAMES: u32 = 600;

/// Wo ein Befehl ausgeführt wird: offscreen (Headless) oder im Fenster.
///
/// Hat die App mehrere Fenster, gelten `ui`, `frame`, `capture`, `resize` und `title` dem
/// gewählten ([`Host::select_window`]) – ohne Wahl dem zuletzt fokussierten, sonst dem Hauptfenster.
pub trait Host {
    fn ui(&mut self) -> &mut Ui;
    /// Einen Frame bauen, layouten und zeichnen (im Fenster auch anzeigen).
    fn frame(&mut self);
    /// Zwischen zwei Abfragen: offscreen einen Frame weiterrechnen; im Fenster erledigt das die Event-Loop.
    fn tick(&mut self);
    /// Der aktuelle Frame als RGBA8 in physischen Pixeln.
    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String>;
    /// Fenstergröße in pt ändern.
    fn resize(&mut self, w: f32, h: f32);
    fn title(&self) -> String;
    fn quit(&mut self);
    fn headless(&self) -> bool;

    /// Alle offenen Fenster, das Hauptfenster zuerst (Vorgabe: nur das eine).
    fn windows(&mut self) -> Vec<WindowInfo> {
        let title = self.title();
        let v = self.ui().viewport();
        vec![WindowInfo {
            handle: 0,
            id: None,
            title,
            focused: true,
            visible: true,
            selected: true,
            size: (v.w, v.h),
            always_on_top: WindowHandle::MAIN.is_always_on_top(),
        }]
    }

    /// Fenster für die folgenden Befehle wählen ([`pick_window`]); `None` = Vorgabe (zuletzt
    /// fokussiertes Fenster, sonst das Hauptfenster).
    fn select_window(&mut self, sel: Option<&str>) -> Result<(), CmdError> {
        match sel {
            Some(sel) => pick_window(&self.windows(), sel).map(|_| ()),
            None => Ok(()),
        }
    }
}

/// Fenster wählen und dessen Rechtecke mitschreiben lassen (Grundlage für `tree`/`click`).
pub(crate) fn select(host: &mut dyn Host, sel: Option<&str>) -> Result<(), CmdError> {
    host.select_window(sel)?;
    // Ein Screenreader-Wechsel setzt das nicht zurück – `set_a11y_active` verodert es mit den Devtools.
    let ui = host.ui();
    let a = ui.a11y_active();
    ui.set_a11y_active(a);
    Ok(())
}

// ====================================================================== Fenster

/// Ein offenes Fenster der App (`info`, `velt devtools list`, Fenster-Selektor).
#[derive(Clone, Debug, PartialEq)]
pub struct WindowInfo {
    /// Fensternummer: `0` = Hauptfenster, weitere in der Reihenfolge des Öffnens (nie wiederverwendet).
    pub handle: u32,
    /// Feste Kennung aus `Window::id(..)`.
    pub id: Option<String>,
    pub title: String,
    pub focused: bool,
    pub visible: bool,
    /// Ziel der Befehle (ohne `window`: das zuletzt fokussierte Fenster).
    pub selected: bool,
    /// Größe in pt.
    pub size: (f32, f32),
    /// Immer oben (`Window::always_on_top`, `WindowHandle::set_always_on_top`).
    pub always_on_top: bool,
}

impl WindowInfo {
    pub fn to_json(&self) -> Json {
        let mut o = Json::obj().with("handle", self.handle).with("title", self.title.as_str());
        if let Some(id) = &self.id {
            o.set("id", id.as_str());
        }
        o.with("main", self.handle == 0)
            .with("focused", self.focused)
            .with("visible", self.visible)
            .with("selected", self.selected)
            .with("size", Json::Arr(vec![r1(self.size.0).into(), r1(self.size.1).into()]))
            .with("always_on_top", self.always_on_top)
    }

    /// Kurzform für Meldungen: `#1 settings „Einstellungen“`.
    pub fn describe(&self) -> String {
        let id = self.id.as_deref().map(|i| format!(" {i}")).unwrap_or_default();
        let main = if self.handle == 0 { " (main)" } else { "" };
        format!("#{}{id} „{}“{main}", self.handle, self.title)
    }
}

/// Fenster-Selektor auflösen: `main`, Nummer (`1` oder `#1`), Kennung (`Window::id`) oder Titel
/// (genau, sonst ein eindeutiger Teil; Groß-/Kleinschreibung egal). Liefert die Fensternummer.
pub fn pick_window(infos: &[WindowInfo], sel: &str) -> Result<u32, CmdError> {
    let s = sel.trim();
    let lower = s.to_lowercase();
    let by = |f: &dyn Fn(&WindowInfo) -> bool| infos.iter().filter(|w| f(w)).map(|w| w.handle).collect::<Vec<_>>();
    if s.is_empty() || lower == "main" {
        return Ok(0);
    }
    if let Ok(n) = s.trim_start_matches('#').parse::<u32>()
        && infos.iter().any(|w| w.handle == n)
    {
        return Ok(n);
    }
    let tries: [Vec<u32>; 4] = [
        by(&|w| w.id.as_deref() == Some(s)),
        by(&|w| w.id.as_deref().is_some_and(|i| i.to_lowercase() == lower)),
        by(&|w| w.title.to_lowercase() == lower),
        by(&|w| w.title.to_lowercase().contains(&lower)),
    ];
    for hits in tries {
        match hits.as_slice() {
            [] => {}
            [one] => return Ok(*one),
            many => {
                let names: Vec<String> =
                    infos.iter().filter(|w| many.contains(&w.handle)).map(WindowInfo::describe).collect();
                return Err(bad(format!("Fenster '{sel}' ist mehrdeutig: {}", names.join(", ")))
                    .hint("Mit Nummer (#1) oder Kennung (Window::id) wählen"));
            }
        }
    }
    let mut e = CmdError::new("not_found", format!("kein offenes Fenster '{sel}'"))
        .hint("main, Nummer (#1), Kennung (Window::id) oder Titel – `info` listet die offenen Fenster");
    e.suggestions = infos.iter().map(WindowInfo::describe).collect();
    Err(e)
}

// ====================================================================== Fehler

/// Fehler eines Befehls – mit maschinenlesbarem Code und einem Hinweis für den nächsten Versuch.
#[derive(Clone, Debug, PartialEq)]
pub struct CmdError {
    /// `bad_request`, `not_found`, `occluded`, `timeout`, `failed`, `unauthorized`
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
    pub suggestions: Vec<String>,
}

impl CmdError {
    pub fn new(code: &'static str, message: impl Into<String>) -> CmdError {
        CmdError { code, message: message.into(), hint: None, suggestions: Vec::new() }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> CmdError {
        self.hint = Some(hint.into());
        self
    }

    fn not_found(nf: NotFound) -> CmdError {
        CmdError { code: "not_found", message: nf.message, hint: Some(nf.hint), suggestions: nf.suggestions }
    }

    /// Felder für die Antwortzeile (`error`, `code`, `hint`, `suggestions`).
    pub fn fields(&self) -> Vec<(String, Json)> {
        let mut f = vec![("error".to_string(), Json::from(self.message.as_str())), ("code".into(), self.code.into())];
        if let Some(h) = &self.hint {
            f.push(("hint".into(), Json::from(h.as_str())));
        }
        if !self.suggestions.is_empty() {
            f.push(("suggestions".into(), Json::Arr(self.suggestions.iter().map(Json::from).collect())));
        }
        f
    }
}

fn bad(msg: impl Into<String>) -> CmdError {
    CmdError::new("bad_request", msg)
}

// ====================================================================== Befehle

/// Alle Befehle des Endpunkts mit Kurzbeschreibung (für `info`, Fehlermeldungen, Vorschläge).
pub(crate) const COMMANDS: &[(&str, &str)] = &[
    ("info", "App, Fenster, Version, Befehle"),
    ("ping", "lebt die App?"),
    ("tree", "semantischer UI-Baum: Rollen, Namen, #test_id, node, Rechtecke (format text|json)"),
    ("screenshot", "PNG: path oder base64, max_width/max_height, Ausschnitt per Selektor"),
    ("click", "klicken: id | text | role | node | x+y; button, count"),
    ("double_click", "Doppelklick (wie click)"),
    ("right_click", "Rechtsklick/Kontextmenü (wie click)"),
    ("hover", "Maus über ein Element bewegen"),
    ("type", "Text tippen: text, optional target/id, clear, submit"),
    ("press", "Taste/Kürzel: key (enter, escape, cmd+s …), mods, repeat"),
    ("scroll", "scrollen: dy (positiv = nach unten), dx, an id/text/x+y"),
    ("drag", "ziehen: from/to (Selektoren) oder x1,y1,x2,y2"),
    ("focus", "Fokus auf ein Element"),
    ("wait", "warten: ms | frames | auf Element (id/text…, gone, timeout_ms)"),
    ("assert", "prüfen, dass ein Element sichtbar ist (gone: verschwunden)"),
    ("resize", "Fenstergröße in pt: w, h"),
    ("theme", "light | dark | system"),
    ("locale", "Sprache, z. B. de-DE"),
    ("logs", "Log-Einträge: since, limit, level"),
    ("perf", "Frame-Zeiten und Zähler; reset, ms (messen)"),
    ("inspect", "Details zu einem Element: Layout, Stil, Handler, Pfad"),
    ("state", "Zustand: benannte Signals, Hooks mit Aufrufstelle"),
    ("reload", "Hot-Patch neu laden und neu bauen"),
    ("quit", "App beenden"),
    ("script", "Headless-Script im laufenden Fenster ausführen"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Ping,
    Info,
    Tree {
        json: bool,
        max_nodes: usize,
    },
    Screenshot {
        path: Option<String>,
        max_width: Option<u32>,
        max_height: Option<u32>,
        target: Option<Selector>,
        pad: f32,
    },
    /// Nur Maus bewegen (Script `move x y`).
    Move(Point),
    Click {
        target: Selector,
        button: MouseButton,
        count: u32,
    },
    Hover {
        target: Selector,
    },
    Type {
        text: String,
        target: Option<Selector>,
        clear: bool,
        submit: bool,
    },
    Press {
        key: String,
        mods: String,
        repeat: u32,
    },
    Scroll {
        target: Option<Selector>,
        dx: f32,
        dy: f32,
        precise: bool,
    },
    Drag {
        from: Selector,
        to: Selector,
        steps: u32,
    },
    Focus {
        target: Selector,
    },
    WaitMs(u32),
    WaitFrames(u32),
    WaitFor {
        target: Selector,
        gone: bool,
        timeout_ms: u32,
    },
    Assert {
        target: Selector,
        gone: bool,
    },
    Resize {
        w: f32,
        h: f32,
    },
    Theme(ThemeMode),
    Locale(String),
    Logs {
        since: u64,
        limit: usize,
        level: Level,
    },
    Perf {
        reset: bool,
        ms: Option<u32>,
    },
    Inspect {
        target: Selector,
    },
    State {
        limit: usize,
    },
    Reload,
    Quit,
    Script {
        src: String,
    },
    /// Script `window <selektor>`: folgende Schritte gelten diesem Fenster.
    Window(String),
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Command::Ping => "ping",
            Command::Info => "info",
            Command::Tree { .. } => "tree",
            Command::Screenshot { .. } => "screenshot",
            Command::Move(_) => "move",
            Command::Click { count: 2, .. } => "double_click",
            Command::Click { button: MouseButton::Right, .. } => "right_click",
            Command::Click { .. } => "click",
            Command::Hover { .. } => "hover",
            Command::Type { .. } => "type",
            Command::Press { .. } => "press",
            Command::Scroll { .. } => "scroll",
            Command::Drag { .. } => "drag",
            Command::Focus { .. } => "focus",
            Command::WaitMs(_) | Command::WaitFrames(_) | Command::WaitFor { .. } => "wait",
            Command::Assert { .. } => "assert",
            Command::Resize { .. } => "resize",
            Command::Theme(_) => "theme",
            Command::Locale(_) => "locale",
            Command::Logs { .. } => "logs",
            Command::Perf { .. } => "perf",
            Command::Inspect { .. } => "inspect",
            Command::State { .. } => "state",
            Command::Reload => "reload",
            Command::Quit => "quit",
            Command::Script { .. } => "script",
            Command::Window(_) => "window",
        }
    }

    /// Aus einer JSON-Anfrage (`{"cmd":"click","id":"save"}`).
    pub fn from_json(v: &Json) -> Result<Command, CmdError> {
        let Some(raw) = v.get("cmd").and_then(Json::as_str) else {
            return Err(bad("`cmd` fehlt").hint("z. B. {\"cmd\":\"tree\"} – `info` listet alle Befehle"));
        };
        let cmd = raw.trim().to_ascii_lowercase().replace('-', "_");
        let string = |k: &str| v.get(k).and_then(Json::as_str).map(str::to_string);
        let num = |k: &str| -> Result<Option<f32>, CmdError> {
            match v.get(k) {
                None | Some(Json::Null) => Ok(None),
                Some(Json::Num(n)) if n.is_finite() => Ok(Some(*n as f32)),
                Some(Json::Str(s)) => s
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .map(Some)
                    .ok_or_else(|| bad(format!("`{k}` ist keine Zahl"))),
                Some(_) => Err(bad(format!("`{k}` ist keine Zahl"))),
            }
        };
        let uint = |k: &str| -> Result<Option<u64>, CmdError> {
            match v.get(k) {
                None | Some(Json::Null) => Ok(None),
                Some(x) => x.as_u64().map(Some).ok_or_else(|| bad(format!("`{k}` muss eine ganze Zahl ≥ 0 sein"))),
            }
        };
        let flag = |k: &str| v.get(k).and_then(Json::as_bool).unwrap_or(false);
        let sel = || Selector::from_json(v).map_err(bad);
        let target = |what: &str| -> Result<Selector, CmdError> {
            sel()?.ok_or_else(|| {
                bad(format!("`{what}` braucht ein Ziel"))
                    .hint("id (test_id), text, role, node oder x+y – `tree` zeigt, was es gibt")
            })
        };
        let nested = |k: &str| -> Result<Option<Selector>, CmdError> {
            match v.get(k) {
                None | Some(Json::Null) => Ok(None),
                Some(Json::Str(s)) => Ok(Some(Selector::text(s.clone()))),
                Some(o) => Selector::from_json(o).map_err(bad),
            }
        };
        Ok(match cmd.as_str() {
            "ping" => Command::Ping,
            "info" => Command::Info,
            "tree" => Command::Tree {
                json: matches!(string("format").as_deref(), Some("json")) || flag("json"),
                max_nodes: uint("max_nodes")?.unwrap_or(400).clamp(1, 100_000) as usize,
            },
            "screenshot" => Command::Screenshot {
                path: string("path"),
                max_width: uint("max_width")?.map(|v| v.clamp(16, 8192) as u32),
                max_height: uint("max_height")?.map(|v| v.clamp(16, 8192) as u32),
                target: sel()?,
                pad: num("pad")?.unwrap_or(8.0).clamp(0.0, 400.0),
            },
            "click" | "double_click" | "right_click" => {
                let default = if cmd == "right_click" { "right" } else { "left" };
                let button = match string("button").as_deref().unwrap_or(default) {
                    "left" => MouseButton::Left,
                    "right" => MouseButton::Right,
                    "middle" => MouseButton::Middle,
                    other => return Err(bad(format!("`button` '{other}' unbekannt – left, right oder middle"))),
                };
                let count = if cmd == "double_click" { 2 } else { uint("count")?.unwrap_or(1).clamp(1, 3) as u32 };
                Command::Click { target: target(&cmd)?, button, count }
            }
            "hover" => Command::Hover { target: target("hover")? },
            "type" => {
                let Some(text) = string("text") else {
                    return Err(
                        bad("`type` braucht `text`").hint("{\"cmd\":\"type\",\"text\":\"Hallo\",\"id\":\"name\"}")
                    );
                };
                let target = match nested("target")? {
                    Some(t) => Some(t),
                    None => {
                        let s = Selector { id: string("id"), node: uint("node")?, ..Default::default() };
                        (!s.is_empty()).then_some(s)
                    }
                };
                Command::Type { text, target, clear: flag("clear"), submit: flag("submit") }
            }
            "press" | "key" => {
                let Some(key) = string("key") else {
                    return Err(
                        bad("`press` braucht `key`").hint("z. B. enter, escape, tab, down, cmd+s, ctrl+shift+z")
                    );
                };
                let mods = string("mods").or_else(|| string("modifiers")).unwrap_or_default();
                let (key, mods) = parse_key_spec(&key, &mods).map_err(bad)?;
                Command::Press { key, mods, repeat: uint("repeat")?.unwrap_or(1).clamp(1, 200) as u32 }
            }
            "scroll" | "wheel" => {
                let dx = num("dx")?.unwrap_or(0.0);
                let dy = num("dy")?.unwrap_or(0.0);
                if dx == 0.0 && dy == 0.0 {
                    return Err(bad("`scroll` braucht dy (positiv = nach unten) oder dx")
                        .hint("{\"cmd\":\"scroll\",\"dy\":400}"));
                }
                Command::Scroll { target: sel()?, dx, dy, precise: cmd == "scroll" && !flag("wheel") }
            }
            "drag" => {
                let point = |x: &str, y: &str| -> Result<Option<Selector>, CmdError> {
                    Ok(match (num(x)?, num(y)?) {
                        (Some(x), Some(y)) => Some(Selector::at(x, y)),
                        _ => None,
                    })
                };
                let from = nested("from")?.or(point("x1", "y1")?);
                let to = nested("to")?.or(point("x2", "y2")?);
                let (Some(from), Some(to)) = (from, to) else {
                    return Err(bad("`drag` braucht `from` und `to`").hint(
                        "{\"cmd\":\"drag\",\"from\":{\"id\":\"karte\"},\"to\":{\"x\":400,\"y\":300}} oder x1,y1,x2,y2",
                    ));
                };
                Command::Drag { from, to, steps: uint("steps")?.unwrap_or(10).clamp(1, 200) as u32 }
            }
            "focus" => Command::Focus { target: target("focus")? },
            "wait" => {
                if let Some(ms) = uint("ms")? {
                    Command::WaitMs(ms.min(600_000) as u32)
                } else if let Some(f) = uint("frames")? {
                    Command::WaitFrames(f.min(100_000) as u32)
                } else if let Some(target) = sel()? {
                    Command::WaitFor {
                        target,
                        gone: flag("gone"),
                        timeout_ms: uint("timeout_ms")?.unwrap_or(5000).clamp(1, 120_000) as u32,
                    }
                } else {
                    return Err(bad("`wait` braucht ms, frames oder ein Ziel")
                        .hint("{\"cmd\":\"wait\",\"text\":\"Gespeichert\"} oder {\"cmd\":\"wait\",\"ms\":500}"));
                }
            }
            "assert" => Command::Assert { target: target("assert")?, gone: flag("gone") },
            "resize" => {
                let (Some(w), Some(h)) = (num("w")?.or(num("width")?), num("h")?.or(num("height")?)) else {
                    return Err(bad("`resize` braucht w und h (pt)"));
                };
                if !(1.0..=8192.0).contains(&w) || !(1.0..=8192.0).contains(&h) {
                    return Err(bad("Größe muss zwischen 1 und 8192 pt liegen"));
                }
                Command::Resize { w, h }
            }
            "theme" => {
                match string("mode").or_else(|| string("theme")).as_deref().map(str::to_ascii_lowercase).as_deref() {
                    Some("light" | "hell") => Command::Theme(ThemeMode::Light),
                    Some("dark" | "dunkel") => Command::Theme(ThemeMode::Dark),
                    Some("system" | "auto") => Command::Theme(ThemeMode::System),
                    _ => return Err(bad("`theme` braucht mode: light, dark oder system")),
                }
            }
            "locale" => match string("locale").or_else(|| string("tag")) {
                Some(t) if !t.trim().is_empty() => Command::Locale(t.trim().to_string()),
                _ => return Err(bad("`locale` braucht locale, z. B. \"de-DE\" oder \"en\"")),
            },
            "logs" => Command::Logs {
                since: uint("since")?.unwrap_or(0),
                limit: uint("limit")?.unwrap_or(100).clamp(1, 500) as usize,
                level: match string("level") {
                    None => Level::Debug,
                    Some(l) => Level::parse(&l)
                        .ok_or_else(|| bad(format!("`level` '{l}' unbekannt – debug, info, warn, error")))?,
                },
            },
            "perf" => Command::Perf { reset: flag("reset"), ms: uint("ms")?.map(|m| m.min(60_000) as u32) },
            "inspect" => Command::Inspect { target: target("inspect")? },
            "state" => Command::State { limit: uint("limit")?.unwrap_or(100).clamp(1, 2000) as usize },
            "reload" => Command::Reload,
            "quit" | "exit" => Command::Quit,
            "script" => match string("script").or_else(|| string("src")) {
                Some(s) => Command::Script { src: s },
                None => {
                    return Err(bad("`script` braucht den Script-Text in `script`")
                        .hint("{\"cmd\":\"script\",\"script\":\"click-id save; wait-text Gespeichert\"}"));
                }
            },
            other => {
                let hint = devtools::closest(other, COMMANDS.iter().map(|(n, _)| *n))
                    .map(|c| format!("meintest du `{c}`? "))
                    .unwrap_or_default();
                let all: Vec<&str> = COMMANDS.iter().map(|(n, _)| *n).collect();
                return Err(
                    bad(format!("unbekannter Befehl '{raw}'")).hint(format!("{hint}Bekannt: {}", all.join(", ")))
                );
            }
        })
    }
}

// ====================================================================== Tasten

/// Benannte Tasten (daneben geht jedes einzelne Zeichen, z. B. `key s cmd`).
pub(crate) const KEY_NAMES: &[&str] = &[
    "enter",
    "escape",
    "esc",
    "backspace",
    "delete",
    "tab",
    "left",
    "right",
    "up",
    "down",
    "home",
    "end",
    "pageup",
    "pagedown",
    "space",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
];

/// `primary`/`mod`/`cmdorctrl` = ⌘ auf macOS, sonst Strg.
pub(crate) const MODIFIER_NAMES: &[&str] = &["shift", "ctrl", "alt", "cmd", "primary", "mod", "cmdorctrl"];

/// `cmd+shift+s` bzw. Taste + Modifier → (Taste, Modifier) in Normalform.
fn parse_key_spec(key: &str, mods: &str) -> Result<(String, String), String> {
    let key = key.trim();
    let (name, mut all) = match key.rsplit_once('+') {
        Some((m, "")) if !m.is_empty() => ("+".to_string(), m.trim_end_matches('+').to_string()),
        Some((m, k)) if !m.is_empty() => (k.to_string(), m.to_string()),
        _ => (key.to_string(), String::new()),
    };
    if !mods.trim().is_empty() {
        if !all.is_empty() {
            all.push('+');
        }
        all.push_str(mods.trim());
    }
    let lower = name.to_ascii_lowercase();
    let name = match lower.as_str() {
        "return" => "enter".to_string(),
        "del" => "delete".to_string(),
        "arrowleft" => "left".to_string(),
        "arrowright" => "right".to_string(),
        "arrowup" => "up".to_string(),
        "arrowdown" => "down".to_string(),
        "pgup" => "pageup".to_string(),
        "pgdn" | "pgdown" => "pagedown".to_string(),
        "spacebar" | " " => "space".to_string(),
        l if KEY_NAMES.contains(&l) => l.to_string(),
        _ if name.chars().count() == 1 => name,
        _ => {
            let hint = devtools::closest(&lower, KEY_NAMES.iter().copied())
                .map(|k| format!(" – meintest du `{k}`?"))
                .unwrap_or_default();
            return Err(format!(
                "unbekannte Taste '{name}'{hint} (benannt: {} oder ein einzelnes Zeichen)",
                KEY_NAMES.join(", ")
            ));
        }
    };
    let mut out: Vec<&str> = Vec::new();
    for m in all.split(['+', ',', ' ']).map(str::trim).filter(|m| !m.is_empty()) {
        let m = match m.to_ascii_lowercase().as_str() {
            "shift" => "shift",
            "ctrl" | "control" => "ctrl",
            "alt" | "option" | "opt" => "alt",
            "cmd" | "command" | "meta" | "super" | "win" => "cmd",
            // `CmdOrCtrl` wie in Electron/Tauri-Menüs.
            "primary" | "mod" | "cmdorctrl" | "commandorcontrol" | "cmdorcontrol" | "commandorctrl" => "primary",
            other => return Err(format!("unbekannter Modifier '{other}' (erlaubt: {})", MODIFIER_NAMES.join(", "))),
        };
        if !out.contains(&m) {
            out.push(m);
        }
    }
    Ok((name, out.join("+")))
}

/// Tastendruck wie von der Shell (Taste in Normalform, Modifier mit `+` verbunden).
pub(crate) fn key_event(name: &str, mods: &str) -> KeyEvent {
    let primary = mods.split(['+', ',', '-']).any(|m| matches!(m, "primary" | "mod" | "cmdorctrl"));
    let has = |m: &str| mods.split(['+', ',', '-']).any(|x| x == m);
    let modifiers = Modifiers {
        shift: has("shift"),
        ctrl: has("ctrl") || (primary && !cfg!(target_os = "macos")),
        alt: has("alt"),
        cmd: has("cmd") || (primary && cfg!(target_os = "macos")),
    };
    let key = match name {
        "enter" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "backspace" => Key::Backspace,
        "tab" => Key::Tab,
        "left" => Key::Left,
        "right" => Key::Right,
        "up" => Key::Up,
        "down" => Key::Down,
        "space" => Key::Space,
        "delete" => Key::Delete,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        c => match c.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
            Some(n) => Key::F(n),
            None => Key::Char(c.to_string()),
        },
    };
    let text = match &key {
        Key::Char(c) if !modifiers.cmd && !modifiers.ctrl => Some(c.clone()),
        Key::Space => Some(" ".into()),
        _ => None,
    };
    KeyEvent { key, text, modifiers, repeat: false }
}

fn char_event(c: char) -> KeyEvent {
    match c {
        '\n' => key_event("enter", ""),
        '\t' => key_event("tab", ""),
        c => {
            let s = c.to_string();
            KeyEvent { key: Key::Char(s.clone()), text: Some(s), modifiers: Modifiers::default(), repeat: false }
        }
    }
}

// ====================================================================== Ausführung

pub enum Poll {
    /// Spätestens dann erneut abfragen.
    Pending(Instant),
    Ready(Result<Json, CmdError>),
}

enum Phase {
    Start,
    Until(Instant),
    Frames(u32, u32),
    WaitFor { deadline: Instant, started: Instant },
    Resize { deadline: Instant, want: Size },
    Settle { result: Json, deadline: Instant, frames: u32 },
    Script(Box<ScriptRun>),
    Window(Instant),
    Done,
}

/// Ein laufender Befehl.
pub struct Exec {
    cmd: Command,
    /// Live-Modus: vor dem Lesen einen ausstehenden Frame zeichnen, nach Aktionen auf Ruhe warten
    /// und neue Fehler mitmelden. Scripts laufen ohne (wie bisher: genau ein Frame je Schritt).
    live: bool,
    settle: bool,
    phase: Phase,
    log_mark: u64,
    /// Offene Fenster beim Start – öffnet oder schließt die Aktion eins, steht das in der Antwort.
    windows_mark: Vec<u32>,
}

fn r1(v: f32) -> f64 {
    (f64::from(v) * 10.0).round() / 10.0
}

fn pt(p: Point) -> Json {
    Json::Arr(vec![r1(p.x).into(), r1(p.y).into()])
}

fn size_json(s: Size) -> Json {
    Json::Arr(vec![r1(s.w).into(), r1(s.h).into()])
}

/// Höchste bisher vergebene Log-Nummer.
fn last_log_seq() -> u64 {
    devtools::log::entries_since(u64::MAX, 1, Level::Error).1
}

/// Fehler-Einträge seit `mark` (abgefangene Panics, `report_error`) für die Antwort.
fn new_errors(mark: u64) -> Vec<Json> {
    let (entries, _, _) = devtools::log::entries_since(mark, 10, Level::Error);
    entries
        .into_iter()
        .map(|e| {
            let mut o = Json::obj().with("msg", e.msg.as_str());
            for (k, v) in &e.fields {
                if matches!(k.as_str(), "element" | "hint" | "location") {
                    o.set(k, v.clone());
                }
            }
            o
        })
        .collect()
}

fn point_only(sel: &Selector) -> bool {
    sel.point.is_some() && sel.id.is_none() && sel.text.is_none() && sel.role.is_none() && sel.node.is_none()
}

fn click_at(host: &mut dyn Host, p: Point, button: MouseButton) {
    host.ui().pointer_move(p);
    host.frame();
    host.ui().pointer_down(button);
    host.frame();
    host.ui().pointer_up(button);
}

impl Exec {
    /// `live`: Anfrage über den Endpunkt (mit Ruhe-Warten); `false` für Script-Schritte.
    pub fn new(cmd: Command, live: bool) -> Exec {
        Exec { cmd, live, settle: live, phase: Phase::Start, log_mark: 0, windows_mark: Vec::new() }
    }

    /// Ohne Warten auf Ruhe nach Aktionen (`"settle": false`).
    pub fn without_settle(mut self) -> Exec {
        self.settle = false;
        self
    }

    pub fn poll(&mut self, host: &mut dyn Host) -> Poll {
        let now = clock::now();
        match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Start => {
                self.log_mark = last_log_seq();
                if self.live {
                    self.windows_mark = host.windows().iter().map(|w| w.handle).collect();
                }
                self.start(host).unwrap_or_else(|e| Poll::Ready(Err(e)))
            }
            Phase::Until(t) => {
                host.tick();
                if clock::now() >= t {
                    if matches!(self.cmd, Command::Perf { .. }) {
                        Poll::Ready(Ok(host.ui().devtools_perf()))
                    } else {
                        let ms = match self.cmd {
                            Command::WaitMs(ms) => ms,
                            _ => 0,
                        };
                        self.finish(host, Json::obj().with("waited_ms", ms))
                    }
                } else {
                    self.phase = Phase::Until(t);
                    Poll::Pending(t.min(now + TICK))
                }
            }
            Phase::Frames(left, total) => {
                host.frame();
                if left <= 1 {
                    self.finish(host, Json::obj().with("frames", total))
                } else {
                    self.phase = Phase::Frames(left - 1, total);
                    Poll::Pending(now)
                }
            }
            Phase::WaitFor { deadline, started } => self.check_wait(host, deadline, started),
            Phase::Resize { deadline, want } => {
                host.tick();
                let vp = host.ui().viewport();
                let reached = (vp.w - want.w).abs() < 1.0 && (vp.h - want.h).abs() < 1.0;
                if reached || clock::now() >= deadline {
                    let mut r = Json::obj().with("viewport", size_json(vp));
                    if !reached {
                        r.set("note", "Das Fenster hat eine andere Größe angenommen (Mindestgröße oder Bildschirm).");
                    }
                    self.finish(host, r)
                } else {
                    self.phase = Phase::Resize { deadline, want };
                    Poll::Pending(now + TICK)
                }
            }
            Phase::Settle { result, deadline, frames } => self.settle_step(host, result, deadline, frames),
            Phase::Window(deadline) => self.pick(host, deadline),
            Phase::Script(mut run) => match run.poll(host) {
                Some(t) => {
                    self.phase = Phase::Script(run);
                    Poll::Pending(t)
                }
                None => Poll::Ready(Ok(run.to_json())),
            },
            Phase::Done => Poll::Ready(Err(CmdError::new("failed", "Befehl ist bereits abgeschlossen"))),
        }
    }

    /// Ergebnis einer Aktion: im Live-Modus erst auf Ruhe warten.
    fn finish(&mut self, host: &mut dyn Host, result: Json) -> Poll {
        if self.settle { self.settle_step(host, result, clock::now() + SETTLE_MAX, 0) } else { Poll::Ready(Ok(result)) }
    }

    fn settle_step(&mut self, host: &mut dyn Host, result: Json, deadline: Instant, frames: u32) -> Poll {
        let busy = host.ui().needs_frame();
        if frames > 0 && !busy {
            return Poll::Ready(Ok(self.decorate(host, result, true)));
        }
        if clock::now() >= deadline || frames >= SETTLE_FRAMES {
            return Poll::Ready(Ok(self.decorate(host, result, false)));
        }
        host.tick();
        self.phase = Phase::Settle { result, deadline, frames: frames + 1 };
        Poll::Pending(if host.headless() { clock::now() } else { clock::now() + TICK })
    }

    fn decorate(&self, host: &mut dyn Host, mut result: Json, settled: bool) -> Json {
        if !settled {
            result.set("settled", false);
            result
                .set("note", "Die UI animiert noch (Spinner/Endlos-Animation?) – der Zustand kann sich weiter ändern.");
        }
        let errors = new_errors(self.log_mark);
        if !errors.is_empty() {
            result.set("errors", Json::Arr(errors));
        }
        // Fenster auf- oder zugegangen: alle offenen melden (welches jetzt Ziel ist, steht dabei).
        if self.live {
            let now = host.windows();
            if now.iter().map(|w| w.handle).ne(self.windows_mark.iter().copied()) {
                result.set("windows", Json::Arr(now.iter().map(WindowInfo::to_json).collect()));
            }
        }
        result
    }

    /// `window <selektor>`: wählen – ein gerade erst geöffnetes Fenster bis 5 s abwarten.
    fn pick(&mut self, host: &mut dyn Host, deadline: Instant) -> Poll {
        let Command::Window(sel) = self.cmd.clone() else {
            return Poll::Ready(Err(CmdError::new("failed", "interner Fehler: kein window")));
        };
        match select(host, Some(&sel)) {
            Ok(()) => {
                let w = host.windows().into_iter().find(|w| w.selected);
                Poll::Ready(Ok(Json::obj().with("window", w.map_or(Json::Null, |w| w.to_json()))))
            }
            Err(e) if e.code == "not_found" && clock::now() < deadline => {
                host.tick();
                self.phase = Phase::Window(deadline);
                Poll::Pending(if host.headless() { clock::now() } else { clock::now() + TICK })
            }
            Err(e) => Poll::Ready(Err(e)),
        }
    }

    /// Ausstehenden Frame zeichnen, bevor gelesen wird (nur live – Scripts behalten ihren Takt).
    fn fresh(&self, host: &mut dyn Host) {
        if self.live && host.ui().needs_frame() {
            host.frame();
        }
    }

    fn find_for_action(&self, host: &mut dyn Host, sel: &Selector) -> Result<Found, CmdError> {
        self.fresh(host);
        let ui = host.ui();
        let found = ui.devtools_find(sel, true).map_err(CmdError::not_found)?;
        if !point_only(sel)
            && let Some(node) = found.node
            && let Some(by) = ui.devtools_occluded(node, found.point)
        {
            return Err(CmdError::new("occluded", format!("{} ist verdeckt von {by}", sel.describe())).hint(
                "Erst das Overlay schließen (press escape), wegscrollen oder warten; `screenshot` zeigt die Lage.",
            ));
        }
        Ok(found)
    }

    fn start(&mut self, host: &mut dyn Host) -> Result<Poll, CmdError> {
        let now = clock::now();
        Ok(match self.cmd.clone() {
            Command::Ping => Poll::Ready(Ok(Json::obj().with("pong", true))),
            Command::Info => {
                self.fresh(host);
                Poll::Ready(Ok(info_json(host)))
            }
            Command::Tree { json, max_nodes } => {
                self.fresh(host);
                let title = host.title();
                let t = host.ui().devtools_tree(&title);
                let count = t.count();
                let mut r = if json { t.to_json() } else { Json::obj().with("text", t.to_text(max_nodes)) };
                r.set("count", count);
                Poll::Ready(Ok(r))
            }
            Command::Screenshot { path, max_width, max_height, target, pad } => {
                self.fresh(host);
                Poll::Ready(screenshot(host, path.as_deref(), max_width, max_height, target.as_ref(), pad))
            }
            Command::Move(p) => {
                host.ui().pointer_move(p);
                Poll::Ready(Ok(Json::obj().with("at", pt(p))))
            }
            Command::Click { target, button, count } => {
                let found = self.find_for_action(host, &target)?;
                for i in 0..count {
                    if i > 0 {
                        host.frame();
                    }
                    click_at(host, found.point, button);
                }
                self.finish(host, Json::obj().with("target", found.to_json()))
            }
            Command::Hover { target } => {
                let found = self.find_for_action(host, &target)?;
                host.ui().pointer_move(found.point);
                host.frame();
                self.finish(host, Json::obj().with("target", found.to_json()))
            }
            Command::Type { text, target, clear, submit } => {
                let mut r = Json::obj();
                if let Some(sel) = &target {
                    let found = self.find_for_action(host, sel)?;
                    let focused = found.node.is_some_and(|n| host.ui().devtools_focus(n));
                    if !focused {
                        click_at(host, found.point, MouseButton::Left);
                    }
                    host.frame();
                    r.set("target", found.to_json());
                }
                let field = host.ui().has_focus();
                if clear {
                    host.ui().key(key_event("a", "primary"));
                    host.ui().key(key_event("backspace", ""));
                }
                for c in text.chars() {
                    host.ui().key(char_event(c));
                }
                if submit {
                    host.ui().key(key_event("enter", ""));
                }
                // Getippter Text wird nie zurückgemeldet (Passwörter!) – nur die Länge.
                r.set("typed", text.chars().count());
                if !field {
                    r.set(
                        "warning",
                        "Kein Textfeld fokussiert – die Tasten gingen an Tastenkürzel. Erst `click`/`focus` auf ein \
                         Eingabefeld oder `target` angeben.",
                    );
                }
                if self.live {
                    host.frame();
                    let title = host.title();
                    let tree = host.ui().devtools_tree(&title);
                    if let Some(n) = tree.flatten().into_iter().find(|n| n.focused) {
                        r.set("field", n.name.as_str());
                        if n.secure {
                            r.set("filled", n.filled.unwrap_or(false));
                        } else if let Some(v) = &n.value {
                            r.set("value", v.as_str());
                        }
                    }
                }
                self.finish(host, r)
            }
            Command::Press { key, mods, repeat } => {
                let mut handled = false;
                for _ in 0..repeat {
                    handled |= host.ui().key(key_event(&key, &mods));
                }
                let spec = if mods.is_empty() { key.clone() } else { format!("{mods}+{key}") };
                self.finish(host, Json::obj().with("key", spec).with("handled", handled))
            }
            Command::Scroll { target, dx, dy, precise } => {
                let p = match &target {
                    Some(sel) => {
                        self.fresh(host);
                        host.ui().devtools_find_visible(sel).map_err(CmdError::not_found)?.point
                    }
                    None => {
                        let v = host.ui().viewport();
                        Point::new(v.w / 2.0, v.h / 2.0)
                    }
                };
                let ui = host.ui();
                ui.pointer_move(p);
                if precise {
                    ui.scroll(Point::new(-dx, -dy), true, ScrollPhase::Moved);
                    ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
                } else {
                    ui.scroll(Point::new(-dx, -dy), false, ScrollPhase::None);
                }
                self.finish(host, Json::obj().with("at", pt(p)).with("dx", dx).with("dy", dy))
            }
            Command::Drag { from, to, steps } => {
                let a = if point_only(&from) {
                    from.point.unwrap_or(Point::ZERO)
                } else {
                    self.find_for_action(host, &from)?.point
                };
                let b = if point_only(&to) {
                    to.point.unwrap_or(Point::ZERO)
                } else {
                    host.ui().devtools_find_visible(&to).map_err(CmdError::not_found)?.point
                };
                host.ui().pointer_move(a);
                host.frame();
                host.ui().pointer_down(MouseButton::Left);
                for i in 1..=steps {
                    let k = i as f32 / steps as f32;
                    host.ui().pointer_move(Point::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k));
                    host.frame();
                }
                host.ui().pointer_up(MouseButton::Left);
                self.finish(host, Json::obj().with("from", pt(a)).with("to", pt(b)))
            }
            Command::Focus { target } => {
                let found = self.find_for_action(host, &target)?;
                if !found.node.is_some_and(|n| host.ui().devtools_focus(n)) {
                    return Err(CmdError::new("failed", format!("{} ist nicht fokussierbar", target.describe()))
                        .hint("Fokussierbar sind Eingabefelder und Bedienelemente – sonst `click`."));
                }
                self.finish(host, Json::obj().with("target", found.to_json()))
            }
            Command::WaitMs(ms) => {
                self.phase = Phase::Until(now + Duration::from_millis(ms as u64));
                self.poll(host)
            }
            Command::WaitFrames(0) => Poll::Ready(Ok(Json::obj().with("frames", 0))),
            Command::WaitFrames(n) => {
                self.phase = Phase::Frames(n, n);
                self.poll(host)
            }
            Command::WaitFor { .. } => self.check_wait(host, now, now),
            Command::Assert { target, gone } => {
                self.fresh(host);
                let r = host.ui().devtools_find_visible(&target);
                Poll::Ready(match (r, gone) {
                    (Ok(f), false) => Ok(Json::obj().with("found", f.to_json())),
                    (Err(_), true) => Ok(Json::obj().with("gone", true)),
                    (Ok(f), true) => Err(CmdError::new("failed", format!("{} ist noch sichtbar", target.describe()))
                        .hint(format!("gefunden: {}", f.to_json()))),
                    (Err(nf), false) => Err(CmdError::not_found(nf)),
                })
            }
            Command::Resize { w, h } => {
                host.resize(w, h);
                if host.headless() {
                    let vp = host.ui().viewport();
                    self.finish(host, Json::obj().with("viewport", size_json(vp)))
                } else {
                    self.phase = Phase::Resize { deadline: now + Duration::from_millis(1500), want: Size::new(w, h) };
                    Poll::Pending(now + TICK)
                }
            }
            Command::Theme(mode) => {
                velt_ui::set_theme_mode(mode);
                let name = match mode {
                    ThemeMode::Light => "light",
                    ThemeMode::Dark => "dark",
                    ThemeMode::System => "system",
                };
                self.finish(host, Json::obj().with("theme", name))
            }
            Command::Locale(tag) => {
                velt_ui::i18n::set_locale(&tag);
                velt_core::mark_dirty();
                self.finish(host, Json::obj().with("locale", velt_ui::i18n::locale()))
            }
            Command::Logs { since, limit, level } => Poll::Ready(Ok(logs_json(since, limit, level))),
            Command::Perf { reset, ms } => {
                if reset {
                    devtools::reset_counters();
                }
                match ms {
                    Some(ms) if ms > 0 => {
                        self.phase = Phase::Until(now + Duration::from_millis(ms as u64));
                        self.poll(host)
                    }
                    _ => Poll::Ready(Ok(host.ui().devtools_perf())),
                }
            }
            Command::Inspect { target } => {
                self.fresh(host);
                Poll::Ready(host.ui().devtools_inspect(&target).map_err(CmdError::not_found))
            }
            Command::State { limit } => Poll::Ready(Ok(host.ui().devtools_state(limit))),
            Command::Reload => {
                let patched = std::env::var_os("VELT_HOT_PATCH")
                    .map(std::path::PathBuf::from)
                    .is_some_and(|p| velt_core::hot::load_patch_file(&p));
                velt_core::mark_dirty();
                self.finish(
                    host,
                    Json::obj().with("hot_patch", patched).with(
                        "note",
                        "View neu gebaut; Live-Werte neu geladen. Geänderter Rust-Code braucht einen Neustart \
                         (velt dev macht das von selbst, MCP: velt_run mit restart).",
                    ),
                )
            }
            Command::Quit => {
                host.quit();
                Poll::Ready(Ok(Json::obj().with("quit", true)))
            }
            Command::Window(_) => self.pick(host, now + Duration::from_millis(5000)),
            Command::Script { src } => {
                let steps = parse_script(&src).map_err(|errs| {
                    bad(format!("Script ungültig ({} Fehler), nichts ausgeführt", errs.len()))
                        .hint(errs.iter().map(ToString::to_string).collect::<Vec<_>>().join(" | "))
                })?;
                self.phase = Phase::Script(Box::new(ScriptRun::new(steps)));
                self.poll(host)
            }
        })
    }

    fn check_wait(&mut self, host: &mut dyn Host, deadline: Instant, started: Instant) -> Poll {
        let Command::WaitFor { target, gone, timeout_ms } = self.cmd.clone() else {
            return Poll::Ready(Err(CmdError::new("failed", "interner Fehler: kein wait")));
        };
        // Beim ersten Aufruf gilt `deadline == started`: Frist erst jetzt setzen.
        let deadline = if deadline == started { started + Duration::from_millis(timeout_ms as u64) } else { deadline };
        self.fresh(host);
        let found = host.ui().devtools_find_visible(&target);
        let waited = clock::now().duration_since(started).as_millis() as u64;
        match (found, gone) {
            (Ok(f), false) => return Poll::Ready(Ok(Json::obj().with("found", f.to_json()).with("waited_ms", waited))),
            (Err(_), true) => return Poll::Ready(Ok(Json::obj().with("gone", true).with("waited_ms", waited))),
            (res, _) if clock::now() >= deadline => {
                let mut e = if gone {
                    CmdError::new("timeout", format!("{} ist nach {timeout_ms} ms noch sichtbar", target.describe()))
                } else {
                    CmdError::new("timeout", format!("{} ist nach {timeout_ms} ms nicht erschienen", target.describe()))
                };
                if let Err(nf) = res {
                    e.hint = Some(nf.hint);
                    e.suggestions = nf.suggestions;
                }
                return Poll::Ready(Err(e));
            }
            _ => {}
        }
        host.tick();
        self.phase = Phase::WaitFor { deadline, started };
        Poll::Pending(clock::now() + TICK)
    }
}

fn info_json(host: &mut dyn Host) -> Json {
    let windows = host.windows();
    // Die App heißt wie ihr Hauptfenster; viewport, scale und frame gelten dem gewählten Fenster.
    let title = windows.iter().find(|w| w.handle == 0).map_or_else(|| host.title(), |w| w.title.clone());
    let selected = windows.iter().find(|w| w.selected).map_or(0, |w| w.handle);
    let headless = host.headless();
    let ui = host.ui();
    Json::obj()
        .with("app", title)
        .with("window", selected)
        .with("windows", Json::Arr(windows.iter().map(WindowInfo::to_json).collect()))
        .with("pid", std::process::id())
        .with("velt", env!("CARGO_PKG_VERSION"))
        .with("protocol", velt_core::devtools::PROTOCOL)
        .with("headless", headless)
        .with("viewport", size_json(ui.viewport()))
        .with("scale", ui.scale())
        .with("dark", velt_ui::is_dark())
        .with("locale", velt_ui::i18n::locale())
        .with("frame", ui.stats().frame)
        .with("commands", Json::Arr(COMMANDS.iter().map(|(n, _)| Json::from(*n)).collect()))
}

/// Antwort auf `logs` (läuft auch ohne UI-Thread).
pub(crate) fn logs_json(since: u64, limit: usize, level: Level) -> Json {
    let (entries, last, dropped) = devtools::log::entries_since(since, limit, level);
    Json::obj()
        .with("entries", Json::Arr(entries.iter().map(|e| e.to_json()).collect()))
        .with("last", last)
        .with("dropped", dropped)
}

// ====================================================================== Screenshot

fn screenshot(
    host: &mut dyn Host,
    path: Option<&str>,
    max_w: Option<u32>,
    max_h: Option<u32>,
    target: Option<&Selector>,
    pad: f32,
) -> Result<Json, CmdError> {
    let scale = host.ui().scale();
    let crop_pt = match target {
        Some(sel) => Some(host.ui().devtools_find_visible(sel).map_err(CmdError::not_found)?.rect),
        None => None,
    };
    let (mut w, mut h, mut px) =
        host.capture().map_err(|e| CmdError::new("failed", format!("Screenshot fehlgeschlagen: {e}")))?;
    let mut origin = Point::ZERO;
    if let Some(r) = crop_pt {
        let r = Rect::new(r.x - pad, r.y - pad, r.w + 2.0 * pad, r.h + 2.0 * pad);
        let x0 = (r.x * scale).floor().clamp(0.0, w as f32) as u32;
        let y0 = (r.y * scale).floor().clamp(0.0, h as f32) as u32;
        let x1 = ((r.x + r.w) * scale).ceil().clamp(0.0, w as f32) as u32;
        let y1 = ((r.y + r.h) * scale).ceil().clamp(0.0, h as f32) as u32;
        if x1 > x0 && y1 > y0 {
            px = crop(&px, w, x0, y0, x1, y1);
            (w, h) = (x1 - x0, y1 - y0);
            origin = Point::new(x0 as f32 / scale, y0 as f32 / scale);
        }
    }
    let (nw, nh) = fit(w, h, max_w, max_h);
    if (nw, nh) != (w, h) {
        px = downscale(&px, w, h, nw, nh);
    }
    let px_per_pt = scale * nw as f32 / w as f32;
    let png = encode_png(&px, nw, nh).map_err(|e| CmdError::new("failed", format!("PNG-Kodierung: {e}")))?;
    let mut r = Json::obj()
        .with("width", nw)
        .with("height", nh)
        .with("px_per_pt", ((px_per_pt as f64) * 1000.0).round() / 1000.0)
        .with("bytes", png.len());
    if crop_pt.is_some() {
        r.set("origin", pt(origin));
    }
    match path {
        Some(p) => {
            std::fs::write(p, &png)
                .map_err(|e| CmdError::new("failed", format!("{p} schreiben fehlgeschlagen: {e}")))?;
            r.set("path", p);
        }
        None => r.set("png_base64", base64(&png)),
    }
    Ok(r)
}

/// Größe, die in `max_w` × `max_h` passt (Seitenverhältnis bleibt).
pub(crate) fn fit(w: u32, h: u32, max_w: Option<u32>, max_h: Option<u32>) -> (u32, u32) {
    let kw = max_w.map_or(1.0, |m| (m as f64 / w.max(1) as f64).min(1.0));
    let kh = max_h.map_or(1.0, |m| (m as f64 / h.max(1) as f64).min(1.0));
    let k = kw.min(kh);
    if k >= 1.0 {
        return (w, h);
    }
    (((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1))
}

pub(crate) fn crop(px: &[u8], w: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
    for y in y0..y1 {
        let s = ((y * w + x0) * 4) as usize;
        let e = ((y * w + x1) * 4) as usize;
        out.extend_from_slice(&px[s..e]);
    }
    out
}

/// Verkleinern mit Flächenmittel (scharf genug für Text, keine Treppen).
pub(crate) fn downscale(px: &[u8], w: u32, h: u32, nw: u32, nh: u32) -> Vec<u8> {
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    let (sx, sy) = (w as f64 / nw as f64, h as f64 / nh as f64);
    for y in 0..nh {
        let y0 = (y as f64 * sy) as u32;
        let y1 = (((y + 1) as f64 * sy) as u32).clamp(y0 + 1, h);
        for x in 0..nw {
            let x0 = (x as f64 * sx) as u32;
            let x1 = (((x + 1) as f64 * sx) as u32).clamp(x0 + 1, w);
            let mut acc = [0u32; 4];
            for yy in y0..y1 {
                let row = (yy * w) as usize * 4;
                for xx in x0..x1 {
                    let i = row + xx as usize * 4;
                    for (a, v) in acc.iter_mut().zip(&px[i..i + 4]) {
                        *a += *v as u32;
                    }
                }
            }
            let n = (x1 - x0) * (y1 - y0);
            let o = ((y * nw + x) * 4) as usize;
            for (d, a) in out[o..o + 4].iter_mut().zip(acc) {
                *d = ((a + n / 2) / n) as u8;
            }
        }
    }
    out
}

pub(crate) fn encode_png(px: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(px).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

pub(crate) fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

// ====================================================================== Scripts

/// Alle Script-Schritte mit Kurzhilfe (für Fehlermeldungen und Vorschläge).
pub(crate) const STEPS: &[(&str, &str)] = &[
    ("move", "move <x> <y>"),
    ("click", "click <x> <y>"),
    ("click-id", "click-id <test-id>"),
    ("click-text", "click-text <text>"),
    ("double-click", "double-click <x> <y>"),
    ("double-click-id", "double-click-id <test-id>"),
    ("double-click-text", "double-click-text <text>"),
    ("right-click", "right-click <x> <y>"),
    ("right-click-id", "right-click-id <test-id>"),
    ("right-click-text", "right-click-text <text>"),
    ("hover", "hover <x> <y>"),
    ("hover-id", "hover-id <test-id>"),
    ("hover-text", "hover-text <text>"),
    ("focus-id", "focus-id <test-id>"),
    ("assert-id", "assert-id <test-id>"),
    ("assert-text", "assert-text <text>"),
    ("wait-id", "wait-id <test-id>   (höchstens 5 s)"),
    ("wait-text", "wait-text <text>   (höchstens 5 s)"),
    ("wait-gone-id", "wait-gone-id <test-id>"),
    ("wait-gone-text", "wait-gone-text <text>"),
    ("resize", "resize <breite> <höhe>"),
    ("theme", "theme light|dark|system"),
    ("locale", "locale <tag>, z. B. locale en-US"),
    ("drag", "drag <x1> <y1> <x2> <y2>"),
    ("scroll", "scroll <x> <y> <dy>"),
    ("wheel", "wheel <x> <y> <dy>"),
    ("key", "key <taste> [shift+ctrl+alt+cmd|primary]"),
    ("type", "type <text>"),
    ("wait", "wait <frames> | wait <n>ms | wait <n>s"),
    ("screenshot", "screenshot <datei.png>"),
    ("window", "window main|<nummer>|<kennung>|<titel>   (wartet bis 5 s, bis es offen ist)"),
];

/// Ein geprüfter Schritt mit Herkunft (für Meldungen).
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub cmd: Command,
    /// 1-basiert: Zeile im Script.
    pub line: usize,
    /// 1-basiert: laufende Nummer des Schritts.
    pub index: usize,
    pub src: String,
    /// Meldung, falls das Ziel fehlt (Wortlaut wie seit v0.1: `click-id 'x' nicht gefunden`).
    pub not_found: Option<String>,
    /// Zählt als bestandene Prüfung (Ziel gefunden).
    pub check: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScriptError {
    pub line: usize,
    pub index: usize,
    pub src: String,
    pub msg: String,
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Zeile {}, Schritt {} (`{}`): {}", self.line, self.index, self.src, self.msg)
    }
}

/// Prüft das ganze Script, bevor irgendetwas ausgeführt wird. Schritte sind durch `;` oder
/// Zeilenumbrüche getrennt; Zeilen, die mit `#` beginnen, sind Kommentare.
/// Liefert *alle* Fehler auf einmal, damit man sie in einem Durchgang beheben kann.
pub fn parse_script(src: &str) -> Result<Vec<Step>, Vec<ScriptError>> {
    let mut steps = Vec::new();
    let mut errors = Vec::new();
    let mut index = 0;
    for (li, line) in src.lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        for raw in line.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            index += 1;
            match parse_step(raw) {
                Ok((cmd, not_found, check)) => {
                    steps.push(Step { cmd, line: li + 1, index, src: raw.to_string(), not_found, check })
                }
                Err(msg) => errors.push(ScriptError { line: li + 1, index, src: raw.to_string(), msg }),
            }
        }
    }
    if errors.is_empty() { Ok(steps) } else { Err(errors) }
}

fn usage(cmd: &str) -> &'static str {
    STEPS.iter().find(|(n, _)| *n == cmd).map(|(_, u)| *u).unwrap_or("")
}

type Parsed = (Command, Option<String>, bool);

fn parse_step(raw: &str) -> Result<Parsed, String> {
    let (cmd, rest) = match raw.split_once(char::is_whitespace) {
        Some((c, r)) => (c, r.trim_start()),
        None => (raw, ""),
    };
    let args: Vec<&str> = rest.split_whitespace().collect();
    let nums = |n: usize| -> Result<Vec<f32>, String> {
        if args.len() != n {
            return Err(format!(
                "erwartet {n} Zahl{}, bekommen {} – Aufbau: {}",
                if n == 1 { "" } else { "en" },
                args.len(),
                usage(cmd)
            ));
        }
        args.iter()
            .map(|a| {
                a.parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| format!("'{a}' ist keine Zahl – Aufbau: {}", usage(cmd)))
            })
            .collect()
    };
    let text = || -> Result<String, String> {
        if rest.trim().is_empty() {
            Err(format!("Argument fehlt – Aufbau: {}", usage(cmd)))
        } else {
            Ok(rest.trim().to_string())
        }
    };
    let at = || -> Result<Selector, String> {
        let v = nums(2)?;
        Ok(Selector::at(v[0], v[1]))
    };
    // Ziel-Schritte: (Befehl, Meldung bei fehlendem Ziel, zählt als Prüfung).
    let by_id = |make: &dyn Fn(Selector) -> Command, what: &str| -> Result<Parsed, String> {
        let t = text()?;
        Ok((make(Selector::id(t.clone())), Some(format!("{cmd} '{t}' {what}")), true))
    };
    let by_text = |make: &dyn Fn(Selector) -> Command, what: &str| -> Result<Parsed, String> {
        let t = text()?;
        Ok((make(Selector::text(t.clone())), Some(format!("{cmd} '{t}' {what}")), true))
    };
    let click = |button: MouseButton, count: u32| move |target: Selector| Command::Click { target, button, count };
    let hover = |target: Selector| Command::Hover { target };
    let wait = |gone: bool| move |target: Selector| Command::WaitFor { target, gone, timeout_ms: 5000 };
    let plain = |c: Command| -> Result<Parsed, String> { Ok((c, None, false)) };
    match cmd {
        "move" => {
            let v = nums(2)?;
            plain(Command::Move(Point::new(v[0], v[1])))
        }
        "click" => plain(click(MouseButton::Left, 1)(at()?)),
        "click-id" => by_id(&click(MouseButton::Left, 1), "nicht gefunden"),
        "click-text" => by_text(&click(MouseButton::Left, 1), "nicht gefunden"),
        "double-click" => plain(click(MouseButton::Left, 2)(at()?)),
        "double-click-id" => by_id(&click(MouseButton::Left, 2), "nicht gefunden"),
        "double-click-text" => by_text(&click(MouseButton::Left, 2), "nicht gefunden"),
        "right-click" => plain(click(MouseButton::Right, 1)(at()?)),
        "right-click-id" => by_id(&click(MouseButton::Right, 1), "nicht gefunden"),
        "right-click-text" => by_text(&click(MouseButton::Right, 1), "nicht gefunden"),
        "hover" => plain(hover(at()?)),
        "hover-id" => by_id(&hover, "nicht gefunden"),
        "hover-text" => by_text(&hover, "nicht gefunden"),
        "focus-id" => by_id(&|target| Command::Focus { target }, "nicht gefunden"),
        "assert-id" => by_id(&|target| Command::Assert { target, gone: false }, "fehlt im UI-Baum"),
        "assert-text" => by_text(&|target| Command::Assert { target, gone: false }, "nicht sichtbar"),
        "wait-id" => by_id(&wait(false), "nicht erschienen"),
        "wait-text" => by_text(&wait(false), "nicht erschienen"),
        "wait-gone-id" => by_id(&wait(true), "nicht verschwunden"),
        "wait-gone-text" => by_text(&wait(true), "nicht verschwunden"),
        "resize" => {
            let v = nums(2)?;
            if v[0] <= 0.0 || v[1] <= 0.0 {
                return Err(format!("Größe muss positiv sein – Aufbau: {}", usage(cmd)));
            }
            plain(Command::Resize { w: v[0], h: v[1] })
        }
        "theme" => match args.as_slice() {
            ["light" | "hell"] => plain(Command::Theme(ThemeMode::Light)),
            ["dark" | "dunkel"] => plain(Command::Theme(ThemeMode::Dark)),
            ["system" | "auto"] => plain(Command::Theme(ThemeMode::System)),
            _ => Err(format!("erwartet light, dark oder system – Aufbau: {}", usage(cmd))),
        },
        "locale" => match args.as_slice() {
            [tag] => plain(Command::Locale(tag.to_string())),
            _ => Err(format!("erwartet genau ein Sprach-Tag – Aufbau: {}", usage(cmd))),
        },
        "drag" => {
            let v = nums(4)?;
            plain(Command::Drag { from: Selector::at(v[0], v[1]), to: Selector::at(v[2], v[3]), steps: 10 })
        }
        "scroll" | "wheel" => {
            let v = nums(3)?;
            plain(Command::Scroll {
                target: Some(Selector::at(v[0], v[1])),
                dx: 0.0,
                dy: v[2],
                precise: cmd == "scroll",
            })
        }
        "key" => {
            let (name, mods) = match args.as_slice() {
                [name] => (*name, ""),
                [name, mods] => (*name, *mods),
                _ => return Err(format!("erwartet Taste und optional Modifier – Aufbau: {}", usage(cmd))),
            };
            if !KEY_NAMES.contains(&name) && name.chars().count() != 1 {
                let hint = devtools::closest(name, KEY_NAMES.iter().copied())
                    .map(|k| format!(" – meintest du `{k}`?"))
                    .unwrap_or_default();
                return Err(format!(
                    "unbekannte Taste '{name}'{hint} (benannt: {} oder ein einzelnes Zeichen)",
                    KEY_NAMES.join(", ")
                ));
            }
            for m in mods.split(['+', ',', '-']).filter(|m| !m.is_empty()) {
                if !MODIFIER_NAMES.contains(&m) {
                    return Err(format!(
                        "unbekannter Modifier '{m}' (erlaubt: {}, verbunden mit +)",
                        MODIFIER_NAMES.join(", ")
                    ));
                }
            }
            plain(Command::Press { key: name.to_string(), mods: mods.to_string(), repeat: 1 })
        }
        "type" => {
            if rest.is_empty() {
                return Err(format!("Text fehlt – Aufbau: {}", usage(cmd)));
            }
            plain(Command::Type { text: rest.to_string(), target: None, clear: false, submit: false })
        }
        "wait" => match args.as_slice() {
            [n] if n.ends_with("ms") || n.ends_with('s') => {
                let (num, scale) = match n.strip_suffix("ms") {
                    Some(v) => (v, 1.0),
                    None => (&n[..n.len() - 1], 1000.0),
                };
                let v: f64 = num
                    .parse()
                    .ok()
                    .filter(|v: &f64| v.is_finite() && *v >= 0.0 && v * scale <= 600_000.0)
                    .ok_or_else(|| {
                        format!(
                            "'{n}' ist keine Dauer (z. B. 400ms oder 1.5s, höchstens 10 min) – Aufbau: {}",
                            usage(cmd)
                        )
                    })?;
                plain(Command::WaitMs((v * scale).round() as u32))
            }
            [n] => plain(Command::WaitFrames(
                n.parse::<u32>().map_err(|_| format!("'{n}' ist keine ganze Zahl ≥ 0 – Aufbau: {}", usage(cmd)))?,
            )),
            _ => Err(format!("erwartet genau eine Frame-Anzahl – Aufbau: {}", usage(cmd))),
        },
        "window" => {
            let t = text()?;
            Ok((Command::Window(t.clone()), Some(format!("{cmd} '{t}' nicht offen")), true))
        }
        "screenshot" => plain(Command::Screenshot {
            path: Some(text()?),
            max_width: None,
            max_height: None,
            target: None,
            pad: 0.0,
        }),
        other => {
            let hint = devtools::closest(other, STEPS.iter().map(|(n, _)| *n))
                .map(|n| format!(" – meintest du `{n}`?"))
                .unwrap_or_default();
            let all: Vec<&str> = STEPS.iter().map(|(n, _)| *n).collect();
            Err(format!("unbekannter Schritt '{other}'{hint} (bekannt: {})", all.join(", ")))
        }
    }
}

/// Ergebnis eines Script-Laufs (für die Schlusszeile).
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub total: usize,
    pub done: usize,
    pub checks: usize,
    pub failure: Option<(Step, String)>,
}

impl Outcome {
    pub fn summary(&self) -> String {
        match &self.failure {
            None => format!(
                "velt headless: OK – {} von {} Schritten ausgeführt, {} Prüfung{} bestanden",
                self.done,
                self.total,
                self.checks,
                if self.checks == 1 { "" } else { "en" }
            ),
            Some((step, msg)) => format!(
                "velt headless: FEHLGESCHLAGEN – Schritt {}/{} (Zeile {}, `{}`): {msg} · {} Prüfung{} davor bestanden",
                step.index,
                self.total,
                step.line,
                step.src,
                self.checks,
                if self.checks == 1 { "" } else { "en" }
            ),
        }
    }
}

/// Führt Script-Schritte nacheinander aus – mit genau einem Frame nach jedem Schritt (wie seit v0.1).
pub struct ScriptRun {
    steps: Vec<Step>,
    i: usize,
    current: Option<Exec>,
    outcome: Outcome,
    /// Hinweis/Vorschläge zum Fehlschlag (für die JSON-Antwort).
    failure_detail: Option<CmdError>,
}

impl ScriptRun {
    pub fn new(steps: Vec<Step>) -> ScriptRun {
        let total = steps.len();
        ScriptRun {
            steps,
            i: 0,
            current: None,
            outcome: Outcome { total, done: 0, checks: 0, failure: None },
            failure_detail: None,
        }
    }

    pub fn outcome(&self) -> &Outcome {
        &self.outcome
    }

    /// Weiterführen; `Some(t)` = spätestens dann erneut, `None` = fertig (bestanden oder Fehlschlag).
    pub fn poll(&mut self, host: &mut dyn Host) -> Option<Instant> {
        loop {
            if self.outcome.failure.is_some() || self.i >= self.steps.len() {
                return None;
            }
            let step = &self.steps[self.i];
            let exec = self.current.get_or_insert_with(|| Exec::new(step.cmd.clone(), false));
            match exec.poll(host) {
                Poll::Pending(t) => return Some(t),
                Poll::Ready(Ok(_)) => {
                    if step.check {
                        self.outcome.checks += 1;
                    }
                    self.outcome.done += 1;
                    self.current = None;
                    self.i += 1;
                    host.frame();
                }
                Poll::Ready(Err(e)) => {
                    let msg = match (&step.not_found, e.code) {
                        (Some(m), "not_found" | "timeout") => m.clone(),
                        _ => e.message.clone(),
                    };
                    self.outcome.failure = Some((step.clone(), msg));
                    self.failure_detail = Some(e);
                    self.current = None;
                    return None;
                }
            }
        }
    }

    /// Ergebnis für den `script`-Befehl des Endpunkts.
    pub fn to_json(&self) -> Json {
        let o = &self.outcome;
        let mut r = Json::obj()
            .with("ok", o.failure.is_none())
            .with("done", o.done)
            .with("total", o.total)
            .with("checks", o.checks)
            .with("summary", o.summary().trim_start_matches("velt headless: ").to_string());
        if let Some((step, msg)) = &o.failure {
            let mut f = Json::obj()
                .with("step", step.index)
                .with("line", step.line)
                .with("src", step.src.as_str())
                .with("error", msg.as_str());
            if let Some(e) = &self.failure_detail {
                f.set("code", e.code);
                if let Some(h) = &e.hint {
                    f.set("hint", h.as_str());
                }
                if !e.suggestions.is_empty() {
                    f.set("suggestions", Json::Arr(e.suggestions.iter().map(Json::from).collect()));
                }
            }
            r.set("failure", f);
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(src: &str) -> Vec<Command> {
        parse_script(src).unwrap_or_else(|e| panic!("{e:?}")).into_iter().map(|s| s.cmd).collect()
    }

    fn errors(src: &str) -> Vec<ScriptError> {
        parse_script(src).expect_err("Fehler erwartet")
    }

    fn click(sel: Selector, button: MouseButton) -> Command {
        Command::Click { target: sel, button, count: 1 }
    }

    #[test]
    fn right_click_and_real_time_waits() {
        let got =
            steps("right-click 10 20; right-click-id menu; right-click-text Datei; wait 400ms; wait 1.5s; wait 3");
        assert_eq!(got[0], click(Selector::at(10.0, 20.0), MouseButton::Right));
        assert_eq!(got[1], click(Selector::id("menu"), MouseButton::Right));
        assert_eq!(got[2], click(Selector::text("Datei"), MouseButton::Right));
        assert_eq!(got[3], Command::WaitMs(400));
        assert_eq!(got[4], Command::WaitMs(1500));
        assert_eq!(got[5], Command::WaitFrames(3));
        assert_eq!(errors("wait 5xs").len(), 1);
        assert_eq!(errors("wait -3ms").len(), 1);
        assert_eq!(errors("wait 20min").len(), 1);
    }

    #[test]
    fn known_steps_still_parse() {
        let got = steps(
            "assert-id new-chat; click-id update-modal; wait 10; assert-text Ed25519 v2; resize 900 600; theme light; \
             move 10 20; click 1231 100; click-text Neuer Chat; drag 1 2 3 4; scroll 5 6 -120; wheel 1 1 40; \
             key enter; key s cmd+shift; key f5; type Hallo Welt; theme hell; theme dark",
        );
        assert_eq!(got[0], Command::Assert { target: Selector::id("new-chat"), gone: false });
        assert_eq!(got[2], Command::WaitFrames(10));
        assert_eq!(got[3], Command::Assert { target: Selector::text("Ed25519 v2"), gone: false });
        assert_eq!(got[5], Command::Theme(ThemeMode::Light));
        assert_eq!(got[8], click(Selector::text("Neuer Chat"), MouseButton::Left));
        assert_eq!(got[9], Command::Drag { from: Selector::at(1.0, 2.0), to: Selector::at(3.0, 4.0), steps: 10 });
        assert_eq!(
            got[10],
            Command::Scroll { target: Some(Selector::at(5.0, 6.0)), dx: 0.0, dy: -120.0, precise: true }
        );
        assert_eq!(got[13], Command::Press { key: "s".into(), mods: "cmd+shift".into(), repeat: 1 });
        assert_eq!(got[15], Command::Type { text: "Hallo Welt".into(), target: None, clear: false, submit: false });
        assert_eq!(got.len(), 18);
    }

    #[test]
    fn script_messages_keep_their_wording() {
        let s =
            parse_script("click-id save; assert-text Gespeichert; right-click-id m; assert-id x; move 1 2").unwrap();
        assert_eq!(s[0].not_found.as_deref(), Some("click-id 'save' nicht gefunden"));
        assert_eq!(s[1].not_found.as_deref(), Some("assert-text 'Gespeichert' nicht sichtbar"));
        assert_eq!(s[2].not_found.as_deref(), Some("right-click-id 'm' nicht gefunden"));
        assert_eq!(s[3].not_found.as_deref(), Some("assert-id 'x' fehlt im UI-Baum"));
        assert!(s[0].check && s[3].check && !s[4].check);
    }

    #[test]
    fn new_steps_parse() {
        let got = steps(
            "double-click-id row; hover-text Hilfe; focus-id name; wait-text Fertig; wait-gone-id spinner; \
             locale en-US; screenshot /tmp/x.png; key s primary",
        );
        assert_eq!(got[0], Command::Click { target: Selector::id("row"), button: MouseButton::Left, count: 2 });
        assert_eq!(got[1], Command::Hover { target: Selector::text("Hilfe") });
        assert_eq!(got[3], Command::WaitFor { target: Selector::text("Fertig"), gone: false, timeout_ms: 5000 });
        assert_eq!(got[4], Command::WaitFor { target: Selector::id("spinner"), gone: true, timeout_ms: 5000 });
        assert_eq!(got[5], Command::Locale("en-US".into()));
        assert!(matches!(&got[6], Command::Screenshot { path: Some(p), .. } if p == "/tmp/x.png"));
        assert_eq!(got[7], Command::Press { key: "s".into(), mods: "primary".into(), repeat: 1 });
    }

    #[test]
    fn window_step_and_selector() {
        assert_eq!(
            steps("window settings; window #1"),
            vec![Command::Window("settings".into()), Command::Window("#1".into())]
        );
        assert!(errors("window")[0].msg.contains("Argument fehlt"));

        let w = |handle, id: Option<&str>, title: &str| WindowInfo {
            handle,
            id: id.map(str::to_string),
            title: title.into(),
            focused: false,
            visible: true,
            selected: false,
            size: (100.0, 80.0),
            always_on_top: false,
        };
        let all = [
            w(0, None, "Notizen"),
            w(1, Some("settings"), "Einstellungen"),
            w(2, None, "Neue Notiz"),
            w(3, None, "Neue Notiz 2"),
        ];
        let pick = |s: &str| pick_window(&all, s);
        assert_eq!(pick("main"), Ok(0));
        assert_eq!(pick("#1"), Ok(1));
        assert_eq!(pick("2"), Ok(2));
        assert_eq!(pick("settings"), Ok(1));
        assert_eq!(pick("Settings"), Ok(1));
        assert_eq!(pick("einstellungen"), Ok(1));
        // Genauer Titel geht vor einem Teil davon.
        assert_eq!(pick("neue notiz"), Ok(2));
        assert_eq!(pick("notiz 2"), Ok(3));
        let e = pick("Notiz").unwrap_err();
        assert_eq!(e.code, "bad_request", "{e:?}");
        let e = pick("#9").unwrap_err();
        assert_eq!(e.code, "not_found");
        assert_eq!(e.suggestions.len(), 4, "{e:?}");
        assert!(e.suggestions[1].contains("settings"), "{e:?}");
    }

    #[test]
    fn unknown_step_is_an_error_with_suggestion() {
        let e = errors("assert-id ok; assret-id foo; wait 3");
        assert_eq!(e.len(), 1);
        assert_eq!((e[0].line, e[0].index), (1, 2));
        assert!(e[0].msg.contains("unbekannter Schritt 'assret-id'"), "{}", e[0].msg);
        assert!(e[0].msg.contains("meintest du `assert-id`"), "{}", e[0].msg);
        assert!(errors("clik 1 2")[0].msg.contains("`click`"));
        assert!(errors("frobnicate")[0].msg.contains("bekannt:"));
    }

    #[test]
    fn malformed_args_are_errors() {
        for bad in [
            "click 10",
            "click 10 abc",
            "click 1 2 3",
            "wait",
            "wait zehn",
            "wait -1",
            "resize 0 600",
            "theme",
            "theme lila",
            "drag 1 2 3",
            "scroll 1 2",
            "assert-id",
            "click-id   ",
            "key",
            "key enterr",
            "key s hyper",
            "type",
            "move NaN 1",
            "locale",
            "screenshot",
        ] {
            assert!(parse_script(bad).is_err(), "{bad:?} hätte abgelehnt werden müssen");
        }
    }

    #[test]
    fn reports_all_errors_with_lines() {
        let e = errors("# Kommentar\nwait 2; klick 1 2\n\nassert-id x; theme lila");
        assert_eq!(e.len(), 2);
        assert_eq!((e[0].line, e[0].index), (2, 2));
        assert_eq!((e[1].line, e[1].index), (4, 4));
        assert!(e[1].to_string().starts_with("Zeile 4, Schritt 4 (`theme lila`)"));
    }

    #[test]
    fn empty_script_is_fine() {
        assert!(steps("").is_empty());
        assert!(steps(" ; ;\n# nur Kommentar").is_empty());
    }

    #[test]
    fn summary_lines() {
        let step = Step {
            cmd: Command::Assert { target: Selector::id("x"), gone: false },
            line: 1,
            index: 2,
            src: "assert-id x".into(),
            not_found: None,
            check: true,
        };
        let ok = Outcome { total: 3, done: 3, checks: 1, failure: None };
        assert_eq!(ok.summary(), "velt headless: OK – 3 von 3 Schritten ausgeführt, 1 Prüfung bestanden");
        let bad =
            Outcome { total: 3, done: 1, checks: 0, failure: Some((step, "assert-id 'x' fehlt im UI-Baum".into())) };
        assert!(bad.summary().starts_with("velt headless: FEHLGESCHLAGEN – Schritt 2/3 (Zeile 1, `assert-id x`)"));
    }

    #[test]
    fn closest_name() {
        assert_eq!(devtools::edit_distance("assret-id", "assert-id"), 1);
        assert_eq!(devtools::closest("Click-ID", STEPS.iter().map(|(n, _)| *n)), Some("click-id"));
        assert_eq!(devtools::closest("zzzzzz", STEPS.iter().map(|(n, _)| *n)), None);
    }

    fn cmd(json: &str) -> Result<Command, CmdError> {
        Command::from_json(&Json::parse(json).unwrap())
    }

    #[test]
    fn json_commands() {
        assert_eq!(
            cmd(r#"{"cmd":"click","id":"save"}"#).unwrap(),
            Command::Click { target: Selector::id("save"), button: MouseButton::Left, count: 1 }
        );
        assert_eq!(
            cmd(r#"{"cmd":"double-click","text":"Zeile 3"}"#).unwrap(),
            Command::Click { target: Selector::text("Zeile 3"), button: MouseButton::Left, count: 2 }
        );
        // `text` ist bei `type` der Inhalt, nicht das Ziel.
        assert_eq!(
            cmd(r#"{"cmd":"type","text":"Ada","id":"name","submit":true}"#).unwrap(),
            Command::Type { text: "Ada".into(), target: Some(Selector::id("name")), clear: false, submit: true }
        );
        assert_eq!(
            cmd(r#"{"cmd":"press","key":"cmd+shift+z"}"#).unwrap(),
            Command::Press { key: "z".into(), mods: "cmd+shift".into(), repeat: 1 }
        );
        assert_eq!(
            cmd(r#"{"cmd":"press","key":"Return","mods":"ctrl"}"#).unwrap(),
            Command::Press { key: "enter".into(), mods: "ctrl".into(), repeat: 1 }
        );
        assert_eq!(cmd(r#"{"cmd":"wait","ms":250}"#).unwrap(), Command::WaitMs(250));
        assert_eq!(
            cmd(r#"{"cmd":"wait","text":"Fertig","timeout_ms":900}"#).unwrap(),
            Command::WaitFor { target: Selector::text("Fertig"), gone: false, timeout_ms: 900 }
        );
        assert!(matches!(
            cmd(r#"{"cmd":"drag","from":{"id":"a"},"to":{"x":5,"y":6}}"#).unwrap(),
            Command::Drag { steps: 10, .. }
        ));
        assert_eq!(
            cmd(r#"{"cmd":"logs","level":"warn"}"#).unwrap(),
            Command::Logs { since: 0, limit: 100, level: Level::Warn }
        );
        // Eine Zahl als `id` ist eine Anfrage-Nummer (JSON-RPC-Gewohnheit), kein Ziel.
        assert_eq!(cmd(r#"{"cmd":"tree","id":7}"#).unwrap(), Command::Tree { json: false, max_nodes: 400 });

        let e = cmd(r#"{"cmd":"clik","id":"x"}"#).unwrap_err();
        assert_eq!(e.code, "bad_request");
        assert!(e.hint.as_deref().unwrap_or("").contains("`click`"), "{e:?}");
        assert!(cmd(r#"{"cmd":"click"}"#).unwrap_err().message.contains("braucht ein Ziel"));
        assert!(cmd(r#"{"cmd":"press","key":"enterr"}"#).unwrap_err().message.contains("meintest du `enter`"));
        assert!(cmd(r#"{"cmd":"scroll"}"#).is_err());
        assert!(cmd(r#"{"id":1}"#).is_err());
    }

    #[test]
    fn primary_modifier_maps_per_platform() {
        let ev = key_event("s", "primary");
        assert_eq!(ev.modifiers.cmd, cfg!(target_os = "macos"));
        assert_eq!(ev.modifiers.ctrl, !cfg!(target_os = "macos"));
        assert!(ev.text.is_none(), "Kürzel tippen keinen Text");
        assert_eq!(key_event("space", "").text.as_deref(), Some(" "));
        // `CmdOrCtrl` wie in Electron/Tauri – in JSON/Tests in jeder Schreibweise, im Script klein.
        assert_eq!(
            cmd(r#"{"cmd":"press","key":"CmdOrCtrl+Shift+Z"}"#).unwrap(),
            Command::Press { key: "Z".into(), mods: "primary+shift".into(), repeat: 1 }
        );
        assert_eq!(key_event("z", "cmdorctrl").modifiers, key_event("z", "primary").modifiers);
        assert!(parse_script("key z cmdorctrl+shift").is_ok());
    }

    #[test]
    fn image_helpers() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(fit(2560, 1640, Some(1280), None), (1280, 820));
        assert_eq!(fit(800, 600, Some(1280), Some(1000)), (800, 600));
        assert_eq!(fit(1000, 4000, None, Some(1000)), (250, 1000));
        // 2×2 → 1×1: Mittelwert.
        let px = [0, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255, 255, 255, 255, 255];
        assert_eq!(downscale(&px, 2, 2, 1, 1), vec![128, 128, 128, 255]);
        let c = crop(&px, 2, 1, 0, 2, 2);
        assert_eq!(c, vec![255, 255, 255, 255, 255, 255, 255, 255]);
        let png = encode_png(&px, 2, 2).unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }

    /// Ohne GPU: Baum, Layout und Ereignisse laufen echt, nur Bildschirmfotos fehlen.
    struct TestHost {
        ui: Ui,
        view: crate::View,
        scene: velt_render::Scene,
        atlas: velt_render::GlyphAtlas,
    }

    impl Host for TestHost {
        fn ui(&mut self) -> &mut Ui {
            &mut self.ui
        }

        fn frame(&mut self) {
            self.ui.frame(&mut *self.view, &mut self.scene, &mut self.atlas);
        }

        fn tick(&mut self) {
            self.frame();
        }

        fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
            Err("keine GPU im Test".into())
        }

        fn resize(&mut self, w: f32, h: f32) {
            self.ui.set_viewport(Size::new(w, h), 1.0);
        }

        fn title(&self) -> String {
            "Test".into()
        }

        fn quit(&mut self) {}

        fn headless(&self) -> bool {
            true
        }
    }

    /// Live-Befehl bis zum Ergebnis treiben (offscreen: Frames ohne echte Wartezeit).
    fn drive(host: &mut TestHost, cmd: Command) -> Result<Json, CmdError> {
        let mut exec = Exec::new(cmd, true);
        loop {
            if let Poll::Ready(r) = exec.poll(host) {
                return r;
            }
        }
    }

    #[test]
    fn live_click_reports_handler_panic_with_element_path() {
        use velt_core::Signal;
        use velt_ui::widgets::button_primary;
        use velt_ui::{Cx, col};

        devtools::set_capture(true);
        let mut ui = Ui::new(velt_text::TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(640.0, 480.0), 1.0);
        let n = Signal::new(0i32);
        let view = move |_cx: &mut Cx| {
            col().child(button_primary("Zählen").test_id("inc").on_click(n.inc())).child(
                button_primary("Kaputt").test_id("boom").on_click(|_| {
                    let v: Vec<i32> = Vec::new();
                    let _ = v[3];
                }),
            )
        };
        let (scene, atlas) = (velt_render::Scene::new(), velt_render::GlyphAtlas::new());
        let mut host = TestHost { ui, view: Box::new(view), scene, atlas };
        host.frame();
        // Andere Tests loggen parallel in denselben Ringpuffer – nur eigene Einträge zählen.
        let names = |r: &Json, id: &str| {
            r.get("errors")
                .and_then(Json::as_array)
                .and_then(|es| {
                    es.iter().find(|e| e.get("element").and_then(Json::as_str).is_some_and(|p| p.contains(id)))
                })
                .cloned()
        };

        let r = drive(&mut host, click(Selector::id("inc"), MouseButton::Left)).unwrap();
        assert_eq!(n.get(), 1, "{r}");
        assert!(names(&r, "#inc").is_none(), "{r}");

        let r = drive(&mut host, click(Selector::id("boom"), MouseButton::Left)).unwrap();
        let e = names(&r, "#boom").unwrap_or_else(|| panic!("Fehler mit Element-Pfad erwartet: {r}"));
        assert!(e.get("msg").and_then(Json::as_str).is_some_and(|m| m.contains("index out of bounds")), "{e}");
        assert!(e.get("hint").and_then(Json::as_str).is_some_and(|h| h.contains(".get(i)")), "{e}");

        // Die App läuft weiter; Scripts laufen über denselben Ausführer.
        let r = drive(&mut host, Command::Script { src: "click-id inc; assert-text Gibt es nicht".into() }).unwrap();
        assert_eq!(n.get(), 2, "{r}");
        assert_eq!(r.get("ok").and_then(Json::as_bool), Some(false), "{r}");
        assert_eq!(r.get("done").and_then(Json::as_u64), Some(1), "{r}");
        let f = r.get("failure").unwrap_or_else(|| panic!("failure erwartet: {r}"));
        assert_eq!(f.get("code").and_then(Json::as_str), Some("not_found"), "{r}");
        assert_eq!(f.get("step").and_then(Json::as_u64), Some(2), "{r}");

        // Ein Fenster: `info` listet es, `window main` wählt es.
        let r = drive(&mut host, Command::Info).unwrap();
        let ws = r.get("windows").and_then(Json::as_array).unwrap_or_default();
        assert_eq!(ws.len(), 1, "{r}");
        assert_eq!(ws[0].get("selected"), Some(&Json::Bool(true)), "{r}");
        let r = drive(&mut host, Command::Window("main".into())).unwrap();
        assert_eq!(r.get("window").and_then(|w| w.get("handle")).and_then(Json::as_u64), Some(0), "{r}");
    }
}
