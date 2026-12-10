//! Symbol im Infobereich bzw. in der Menüleiste (`App::tray(os::Tray::new()…)`, Feature `tray`).
//!
//! - macOS: `NSStatusItem` in der Menüleiste (über `tray-icon`). Ohne `on_click` öffnet ein
//!   Klick das Menü (macOS-Art), mit `on_click` öffnet es der Rechtsklick.
//! - Windows: Symbol im Infobereich (`Shell_NotifyIcon`); Linksklick = `on_click` (Vorgabe:
//!   Fenster zeigen), Rechtsklick = Menü.
//! - Linux: StatusNotifierItem über D-Bus (`ksni`, reines Rust, ohne GTK) – KDE, XFCE, Cinnamon,
//!   Budgie, LXQt; GNOME nur mit der AppIndicator-Erweiterung (bei Ubuntu dabei). Fehlt ein
//!   Host (noch), steht einmal ein Hinweis im Log; das Symbol erscheint, sobald einer läuft.
//!
//! Die Rückrufe bleiben auf dem UI-Thread; das Betriebssystem sieht nur eine Beschreibung
//! ([`Node`]) mit Nummern, Klicks kommen als [`TrayEvent`] über `desktop::post` zurück.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// Ein Tray-Symbol: Bild (PNG), Tooltip, Titel, Menü und Klick-Handler.
///
/// ```ignore
/// Tray::new()
///     .icon(include_bytes!("tray.png"))
///     .tooltip("Notes")
///     .menu(TrayMenu::new().item("Öffnen", os::show_window).separator().item("Beenden", os::quit))
/// ```
#[derive(Default)]
pub struct Tray {
    icon: Option<Vec<u8>>,
    template: bool,
    tooltip: Option<String>,
    title: Option<String>,
    menu: TrayMenu,
    on_click: Option<Rc<dyn Fn()>>,
}

impl Tray {
    pub fn new() -> Self {
        Self::default()
    }

    /// Symbol als PNG (oder JPEG), z. B. `include_bytes!("tray.png")`; ideal 32×32 bis 64×64
    /// Pixel. Ohne Symbol zeigt Velt einen neutralen Punkt.
    pub fn icon(mut self, png: &[u8]) -> Self {
        self.icon = Some(png.to_vec());
        self
    }

    /// macOS: Symbol als „Template“ – nur der Alphakanal zählt, das System färbt passend zur
    /// hellen oder dunklen Menüleiste. Andere Systeme ignorieren das.
    pub fn template(mut self, on: bool) -> Self {
        self.template = on;
        self
    }

    /// Text beim Überfahren mit der Maus.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// macOS: Text neben dem Symbol in der Menüleiste (z. B. ein Zähler). Linux: Name des
    /// Eintrags. Windows: nicht vorhanden.
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    pub fn menu(mut self, menu: TrayMenu) -> Self {
        self.menu = menu;
        self
    }

    /// Linksklick auf das Symbol (macOS: dann öffnet der Rechtsklick das Menü). Ohne Handler
    /// holt ein Linksklick unter Windows und Linux das Fenster nach vorn.
    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

/// Menü des Tray-Symbols.
#[derive(Default)]
pub struct TrayMenu {
    entries: Vec<Entry>,
}

enum Entry {
    Item { label: String, f: Option<Rc<dyn Fn()>> },
    Check { label: String, checked: bool, f: Rc<dyn Fn(bool)> },
    Separator,
    Submenu { label: String, menu: TrayMenu },
}

impl TrayMenu {
    pub fn new() -> Self {
        Self::default()
    }

    /// Eintrag mit Handler, z. B. `.item("Beenden", os::quit)`.
    pub fn item(mut self, label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        self.entries.push(Entry::Item { label: label.into(), f: Some(Rc::new(f)) });
        self
    }

    /// Ausgegrauter Eintrag ohne Aktion (Statuszeile, Überschrift).
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Item { label: text.into(), f: None });
        self
    }

    /// Eintrag mit Häkchen; `f` bekommt den neuen Zustand.
    pub fn check(mut self, label: impl Into<String>, checked: bool, f: impl Fn(bool) + 'static) -> Self {
        self.entries.push(Entry::Check { label: label.into(), checked, f: Rc::new(f) });
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    pub fn submenu(mut self, label: impl Into<String>, menu: TrayMenu) -> Self {
        self.entries.push(Entry::Submenu { label: label.into(), menu });
        self
    }
}

impl crate::App {
    /// Tray-Symbol mit Menü, sobald die App läuft. Für Apps, die im Hintergrund weiterlaufen,
    /// dazu [`App::hide_on_close(true)`](crate::App::hide_on_close).
    pub fn tray(mut self, tray: Tray) -> Self {
        self.desktop.tray = Some(tray);
        self
    }
}

// ====================================================================== Beschreibung (Send)

/// Was das System zeigt – ohne Rückrufe, damit es an D-Bus-/Tray-Threads gehen kann.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Item { id: usize, label: String, enabled: bool },
    Check { id: usize, label: String, checked: bool },
    Separator,
    Submenu { label: String, children: Vec<Node> },
}

#[derive(Clone)]
pub(crate) struct Spec {
    /// Zählt bei jedem `set_tray` hoch; Klicks auf veraltete Menüs werden verworfen.
    generation: u64,
    /// RGBA8, Breite, Höhe.
    icon: (Vec<u8>, u32, u32),
    /// Nur macOS (Template-Bild); Linux kennt das nicht.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    template: bool,
    tooltip: Option<String>,
    title: Option<String>,
    menu: Vec<Node>,
    /// macOS: entscheidet, ob der Linksklick das Menü öffnet.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    has_click: bool,
}

/// Klick aus dem System, wird auf dem UI-Thread ausgeliefert.
#[derive(Debug)]
pub(crate) enum TrayEvent {
    Click,
    Menu { generation: u64, id: usize },
}

enum Callback {
    Action(Rc<dyn Fn()>),
    Check(Rc<dyn Fn(bool)>),
}

thread_local! {
    static PENDING: RefCell<Option<Tray>> = const { RefCell::new(None) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
    static GENERATION: Cell<u64> = const { Cell::new(0) };
    static CURRENT: RefCell<Option<Spec>> = const { RefCell::new(None) };
    static CALLBACKS: RefCell<Vec<Option<Callback>>> = const { RefCell::new(Vec::new()) };
    static ON_CLICK: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Änderungen, die von beliebigen Threads kommen dürfen (Symbol, Tooltip, Titel, Entfernen).
#[derive(Default)]
struct Updates {
    icon: Option<(Vec<u8>, u32, u32)>,
    tooltip: Option<String>,
    title: Option<String>,
    remove: bool,
}

static UPDATES: Mutex<Option<Updates>> = Mutex::new(None);
static UPDATES_PENDING: AtomicBool = AtomicBool::new(false);

fn flatten(menu: TrayMenu, callbacks: &mut Vec<Option<Callback>>) -> Vec<Node> {
    menu.entries
        .into_iter()
        .map(|e| match e {
            Entry::Item { label, f } => {
                let id = callbacks.len();
                let enabled = f.is_some();
                callbacks.push(f.map(Callback::Action));
                Node::Item { id, label, enabled }
            }
            Entry::Check { label, checked, f } => {
                let id = callbacks.len();
                callbacks.push(Some(Callback::Check(f)));
                Node::Check { id, label, checked }
            }
            Entry::Separator => Node::Separator,
            Entry::Submenu { label, menu } => Node::Submenu { label, children: flatten(menu, callbacks) },
        })
        .collect()
}

fn decode_icon(png: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let img = velt_ui::decode_image(png).map_err(|e| format!("Tray-Symbol: {e}"))?;
    Ok((img.rgba.to_vec(), img.width, img.height))
}

/// Neutraler Punkt (32×32), wenn die App kein Symbol mitgibt.
fn fallback_icon() -> (Vec<u8>, u32, u32) {
    let n = 32u32;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - 16.0, y as f32 + 0.5 - 16.0);
            let a = ((11.0 - (dx * dx + dy * dy).sqrt()) * 255.0).clamp(0.0, 255.0) as u8;
            rgba.extend_from_slice(&[96, 96, 96, a]);
        }
    }
    (rgba, n, n)
}

// ====================================================================== Haken aus `desktop.rs`

/// Vor dem Start: Tray aus dem Builder vormerken.
pub(crate) fn queue_startup(tray: Tray) {
    PENDING.with(|p| *p.borrow_mut() = Some(tray));
}

/// Die Ereignisschleife läuft (macOS: erst ab hier sind Status-Items erlaubt).
pub(crate) fn start() {
    STARTED.with(|s| s.set(true));
    if let Some(tray) = PENDING.with(|p| p.borrow_mut().take())
        && let Err(e) = apply_tray(tray)
    {
        eprintln!("velt: Tray-Symbol nicht angelegt: {e}");
    }
}

/// In jedem `pump`: Änderungen aus anderen Threads übernehmen (zwei atomare Abfragen, wenn nichts ansteht).
pub(crate) fn sync() {
    if !UPDATES_PENDING.swap(false, Ordering::AcqRel) || !STARTED.with(|s| s.get()) {
        return;
    }
    let Some(u) = UPDATES.lock().ok().and_then(|mut u| u.take()) else { return };
    if u.remove {
        remove_now();
    }
    let changed = CURRENT.with(|c| {
        let mut c = c.borrow_mut();
        let spec = c.as_mut()?;
        if let Some(icon) = u.icon {
            spec.icon = icon;
        }
        if let Some(t) = u.tooltip {
            spec.tooltip = Some(t).filter(|t| !t.is_empty());
        }
        if let Some(t) = u.title {
            spec.title = Some(t).filter(|t| !t.is_empty());
        }
        Some(spec.clone())
    });
    if let Some(spec) = changed
        && let Err(e) = imp::apply(&spec)
    {
        eprintln!("velt: Tray-Symbol nicht aktualisiert: {e}");
    }
}

pub(crate) fn dispatch(event: TrayEvent) {
    match event {
        TrayEvent::Click => match ON_CLICK.with(|c| c.borrow().clone()) {
            Some(f) => crate::desktop::call("Tray-Klick", || f()),
            // macOS öffnet bei Linksklick das Menü; anderswo holt der Klick das Fenster.
            None if !cfg!(target_os = "macos") => crate::desktop::show_window(),
            None => {}
        },
        TrayEvent::Menu { generation, id } => {
            if generation != GENERATION.with(|g| g.get()) {
                return;
            }
            let cb = CALLBACKS.with(|c| {
                c.borrow().get(id).and_then(|cb| match cb {
                    Some(Callback::Action(f)) => Some(Callback::Action(f.clone())),
                    Some(Callback::Check(f)) => Some(Callback::Check(f.clone())),
                    None => None,
                })
            });
            match cb {
                Some(Callback::Action(f)) => crate::desktop::call("Tray-Menü", || f()),
                Some(Callback::Check(f)) => {
                    let checked = toggle_check(id);
                    crate::desktop::call("Tray-Menü", || f(checked));
                }
                None => {}
            }
        }
    }
}

/// Häkchen umschalten (unser Stand ist maßgeblich) und dem System mitteilen.
fn toggle_check(id: usize) -> bool {
    fn walk(nodes: &mut [Node], id: usize) -> Option<bool> {
        nodes.iter_mut().find_map(|n| match n {
            Node::Check { id: i, checked, .. } if *i == id => {
                *checked = !*checked;
                Some(*checked)
            }
            Node::Submenu { children, .. } => walk(children, id),
            _ => None,
        })
    }
    let (checked, spec) = CURRENT.with(|c| {
        let mut c = c.borrow_mut();
        let Some(spec) = c.as_mut() else { return (false, None) };
        (walk(&mut spec.menu, id).unwrap_or(false), Some(spec.clone()))
    });
    if let Some(spec) = spec {
        imp::set_checked(&spec, id, checked);
    }
    checked
}

/// Beim Beenden: Symbol sofort entfernen (Windows ließe sonst ein Geister-Symbol stehen).
pub(crate) fn shutdown() {
    remove_now();
}

fn remove_now() {
    CURRENT.with(|c| c.borrow_mut().take());
    CALLBACKS.with(|c| c.borrow_mut().clear());
    ON_CLICK.with(|c| c.borrow_mut().take());
    imp::remove();
}

fn apply_tray(tray: Tray) -> Result<(), String> {
    let icon = match tray.icon.as_deref().map(decode_icon) {
        Some(Ok(icon)) => icon,
        Some(Err(e)) => return Err(e),
        None => fallback_icon(),
    };
    let generation = GENERATION.with(|g| {
        g.set(g.get() + 1);
        g.get()
    });
    let mut callbacks = Vec::new();
    let menu = flatten(tray.menu, &mut callbacks);
    let spec = Spec {
        generation,
        template: tray.template || tray.icon.is_none(),
        icon,
        tooltip: tray.tooltip,
        title: tray.title,
        menu,
        has_click: tray.on_click.is_some(),
    };
    imp::apply(&spec)?;
    CALLBACKS.with(|c| *c.borrow_mut() = callbacks);
    ON_CLICK.with(|c| *c.borrow_mut() = tray.on_click);
    CURRENT.with(|c| *c.borrow_mut() = Some(spec));
    Ok(())
}

// ====================================================================== Öffentliche API (`velt::os`)

/// Zeigt (oder ersetzt) das Tray-Symbol zur Laufzeit – etwa mit geändertem Menü. Nur auf dem
/// UI-Thread; vor dem Start wird es vorgemerkt.
pub fn set_tray(tray: Tray) -> Result<(), String> {
    if !crate::desktop::on_ui_thread() {
        return Err("das Tray-Symbol nur auf dem UI-Thread setzen".into());
    }
    if !STARTED.with(|s| s.get()) {
        queue_startup(tray);
        return Ok(());
    }
    apply_tray(tray)
}

fn update(f: impl FnOnce(&mut Updates)) {
    if let Ok(mut u) = UPDATES.lock() {
        f(u.get_or_insert_with(Updates::default));
    }
    UPDATES_PENDING.store(true, Ordering::Release);
    crate::wake_ui();
}

/// Entfernt das Tray-Symbol. Aus jedem Thread.
pub fn remove_tray() {
    PENDING.with(|p| p.borrow_mut().take());
    update(|u| *u = Updates { remove: true, ..Updates::default() });
}

/// Neues Symbol (PNG/JPEG), z. B. für einen Status. Aus jedem Thread.
pub fn set_tray_icon(png: &[u8]) -> Result<(), String> {
    let icon = decode_icon(png)?;
    update(|u| u.icon = Some(icon));
    Ok(())
}

/// Neuer Tooltip; leer entfernt ihn. Aus jedem Thread.
pub fn set_tray_tooltip(text: &str) {
    let text = text.to_string();
    update(|u| u.tooltip = Some(text));
}

/// Neuer Titel neben dem Symbol (macOS) bzw. Name (Linux); leer entfernt ihn. Aus jedem Thread.
pub fn set_tray_title(text: &str) {
    let text = text.to_string();
    update(|u| u.title = Some(text));
}

/// Menü-ID für das System: Generation und Nummer.
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
fn menu_id(generation: u64, id: usize) -> String {
    format!("velt-tray:{generation}:{id}")
}

#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
fn parse_menu_id(s: &str) -> Option<(u64, usize)> {
    let mut parts = s.strip_prefix("velt-tray:")?.split(':');
    let generation = parts.next()?.parse().ok()?;
    let id = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((generation, id))
}

// ====================================================================== macOS und Windows: tray-icon

#[cfg(any(target_os = "macos", windows))]
mod imp {
    use super::{Node, Spec, TrayEvent, menu_id, parse_menu_id};
    use crate::desktop::{Event, post};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::Once;
    use tray_icon::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    thread_local! {
        static ICON: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
        static CHECKS: RefCell<HashMap<usize, CheckMenuItem>> = RefCell::new(HashMap::new());
    }

    fn install_handlers() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                    post(Event::Tray(TrayEvent::Click));
                }
            }));
            MenuEvent::set_event_handler(Some(|e: MenuEvent| {
                if let Some((generation, id)) = parse_menu_id(&e.id.0) {
                    post(Event::Tray(TrayEvent::Menu { generation, id }));
                }
            }));
        });
    }

    /// `&` ist bei muda das Zeichen für Zugriffstasten – wörtlich gemeint verdoppeln.
    fn text(label: &str) -> String {
        label.replace('&', "&&")
    }

    fn build_items(
        nodes: &[Node],
        generation: u64,
        checks: &mut HashMap<usize, CheckMenuItem>,
    ) -> Vec<Box<dyn IsMenuItem>> {
        nodes
            .iter()
            .map(|n| -> Box<dyn IsMenuItem> {
                match n {
                    Node::Item { id, label, enabled } => {
                        Box::new(MenuItem::with_id(menu_id(generation, *id), text(label), *enabled, None))
                    }
                    Node::Check { id, label, checked } => {
                        let item = CheckMenuItem::with_id(menu_id(generation, *id), text(label), true, *checked, None);
                        checks.insert(*id, item.clone());
                        Box::new(item)
                    }
                    Node::Separator => Box::new(PredefinedMenuItem::separator()),
                    Node::Submenu { label, children } => {
                        let sub = Submenu::new(text(label), true);
                        for child in build_items(children, generation, checks) {
                            let _ = sub.append(child.as_ref());
                        }
                        Box::new(sub)
                    }
                }
            })
            .collect()
    }

    fn build_menu(spec: &Spec) -> Result<(Menu, HashMap<usize, CheckMenuItem>), String> {
        let menu = Menu::new();
        let mut checks = HashMap::new();
        for item in build_items(&spec.menu, spec.generation, &mut checks) {
            menu.append(item.as_ref()).map_err(|e| e.to_string())?;
        }
        Ok((menu, checks))
    }

    fn icon(spec: &Spec) -> Result<Icon, String> {
        let (rgba, w, h) = spec.icon.clone();
        Icon::from_rgba(rgba, w, h).map_err(|e| e.to_string())
    }

    pub(super) fn apply(spec: &Spec) -> Result<(), String> {
        install_handlers();
        let (menu, checks) = build_menu(spec)?;
        // macOS-Art: ohne eigenen Klick-Handler öffnet der Linksklick das Menü.
        let menu_on_left = cfg!(target_os = "macos") && !spec.has_click;
        let existing = ICON.with(|i| i.borrow().is_some());
        if existing {
            ICON.with(|i| -> Result<(), String> {
                let i = i.borrow();
                let tray = i.as_ref().expect("geprüft");
                // `set_icon_with_as_template` gibt es nur unter macOS (anderswo verwirft es das Bild).
                #[cfg(target_os = "macos")]
                tray.set_icon_with_as_template(Some(icon(spec)?), spec.template).map_err(|e| e.to_string())?;
                #[cfg(not(target_os = "macos"))]
                tray.set_icon(Some(icon(spec)?)).map_err(|e| e.to_string())?;
                tray.set_tooltip(spec.tooltip.as_deref()).map_err(|e| e.to_string())?;
                tray.set_title(spec.title.as_deref());
                tray.set_menu(Some(Box::new(menu)));
                tray.set_show_menu_on_left_click(menu_on_left);
                Ok(())
            })?;
        } else {
            let mut builder = TrayIconBuilder::new()
                .with_id(crate::desktop::app_id())
                .with_icon(icon(spec)?)
                .with_icon_as_template(spec.template)
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(menu_on_left);
            if let Some(t) = &spec.tooltip {
                builder = builder.with_tooltip(t);
            }
            if let Some(t) = &spec.title {
                builder = builder.with_title(t);
            }
            let tray = builder.build().map_err(|e| e.to_string())?;
            if std::env::var_os("VELT_TRACE").is_some() {
                eprintln!("velt trace: Tray-Symbol angelegt");
            }
            ICON.with(|i| *i.borrow_mut() = Some(tray));
        }
        CHECKS.with(|c| *c.borrow_mut() = checks);
        Ok(())
    }

    pub(super) fn set_checked(_spec: &Spec, id: usize, checked: bool) {
        CHECKS.with(|c| {
            if let Some(item) = c.borrow().get(&id) {
                item.set_checked(checked);
            }
        });
    }

    pub(super) fn remove() {
        CHECKS.with(|c| c.borrow_mut().clear());
        // Drop entfernt das Symbol (Windows: NIM_DELETE, macOS: removeStatusItem).
        ICON.with(|i| i.borrow_mut().take());
    }
}

// ====================================================================== Linux: StatusNotifierItem

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::{Node, Spec, TrayEvent};
    use crate::desktop::{Event, post};
    use ksni::blocking::{Handle, TrayMethods};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct Sni {
        id: String,
        spec: Spec,
    }

    impl ksni::Tray for Sni {
        fn id(&self) -> String {
            self.id.clone()
        }

        fn title(&self) -> String {
            self.spec.title.clone().unwrap_or_else(crate::desktop::app_title)
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            let (rgba, w, h) = &self.spec.icon;
            // SNI erwartet ARGB32 in Netzwerk-Bytereihenfolge.
            let data = rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[3], p[0], p[1], p[2]]).collect();
            vec![ksni::Icon { width: *w as i32, height: *h as i32, data }]
        }

        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip { title: self.spec.tooltip.clone().unwrap_or_default(), ..Default::default() }
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            post(Event::Tray(TrayEvent::Click));
        }

        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            convert(&self.spec.menu, self.spec.generation)
        }

        /// Kein StatusNotifier-Host (noch nicht gestartet, GNOME ohne Erweiterung, Shell-Neustart):
        /// einmal sagen und weiter warten – ksni meldet das Symbol an, sobald einer da ist.
        fn watcher_offline(&self, reason: ksni::OfflineReason) -> bool {
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Ordering::Relaxed) {
                let why = match reason {
                    ksni::OfflineReason::Error(e) => format!(" ({e})"),
                    _ => String::new(),
                };
                eprintln!(
                    "velt: Tray-Symbol wartet auf einen StatusNotifier-Host{why} – KDE, XFCE oder GNOME \
                     mit AppIndicator-Erweiterung; es erscheint, sobald einer läuft"
                );
            }
            true
        }
    }

    /// `_` ist bei dbusmenu das Zeichen für Zugriffstasten – wörtlich gemeint verdoppeln.
    fn text(label: &str) -> String {
        label.replace('_', "__")
    }

    fn convert(nodes: &[Node], generation: u64) -> Vec<ksni::MenuItem<Sni>> {
        use ksni::menu::{CheckmarkItem, StandardItem, SubMenu};
        nodes
            .iter()
            .map(|n| match n {
                Node::Item { id, label, enabled } => {
                    let id = *id;
                    StandardItem {
                        label: text(label),
                        enabled: *enabled,
                        activate: Box::new(move |_: &mut Sni| post(Event::Tray(TrayEvent::Menu { generation, id }))),
                        ..Default::default()
                    }
                    .into()
                }
                Node::Check { id, label, checked } => {
                    let id = *id;
                    CheckmarkItem {
                        label: text(label),
                        checked: *checked,
                        activate: Box::new(move |_: &mut Sni| post(Event::Tray(TrayEvent::Menu { generation, id }))),
                        ..Default::default()
                    }
                    .into()
                }
                Node::Separator => ksni::MenuItem::Separator,
                Node::Submenu { label, children } => {
                    SubMenu { label: text(label), submenu: convert(children, generation), ..Default::default() }.into()
                }
            })
            .collect()
    }

    /// Der D-Bus-Dienst läuft auf eigenem Thread; Anmelden kann dauern, deshalb im Hintergrund.
    struct Shared {
        handle: Option<Handle<Sni>>,
        spec: Option<Spec>,
        spawning: bool,
        /// Ohne D-Bus-Sitzung gibt es kein Tray – einmal melden, nicht bei jeder Änderung neu versuchen.
        failed: bool,
    }

    static SHARED: Mutex<Shared> = Mutex::new(Shared { handle: None, spec: None, spawning: false, failed: false });

    pub(super) fn apply(spec: &Spec) -> Result<(), String> {
        let mut s = SHARED.lock().map_err(|_| "Tray-Zustand vergiftet")?;
        s.spec = Some(spec.clone());
        if let Some(h) = &s.handle {
            let spec = spec.clone();
            h.update(move |t| t.spec = spec);
            return Ok(());
        }
        if s.spawning || s.failed {
            return Ok(()); // der startende Thread übernimmt den neuesten Stand
        }
        s.spawning = true;
        let sni = Sni { id: crate::desktop::app_id(), spec: spec.clone() };
        let sandboxed = std::env::var_os("FLATPAK_ID").is_some();
        std::thread::Builder::new()
            .name("velt-tray".into())
            .spawn(move || {
                // Fehlt der Host nur (noch), wartet ksni auf ihn (`watcher_offline`); Fehler hier
                // heißt: keine D-Bus-Sitzung.
                let result = sni.disable_dbus_name(sandboxed).assume_sni_available(true).spawn();
                let Ok(mut s) = SHARED.lock() else { return };
                s.spawning = false;
                match result {
                    Ok(h) => match s.spec.clone() {
                        Some(latest) => {
                            h.update(move |t| t.spec = latest);
                            s.handle = Some(h);
                        }
                        None => {
                            h.shutdown();
                        }
                    },
                    Err(e) => {
                        s.failed = true;
                        eprintln!("velt: Tray-Symbol nicht verfügbar ({e}) – die App läuft ohne weiter");
                    }
                }
            })
            .map_err(|e| format!("Thread: {e}"))?;
        Ok(())
    }

    pub(super) fn set_checked(spec: &Spec, _id: usize, _checked: bool) {
        // Der Stand steht schon in `spec` – einfach übernehmen.
        let _ = apply(spec);
    }

    pub(super) fn remove() {
        if let Ok(mut s) = SHARED.lock() {
            s.spec = None;
            if let Some(h) = s.handle.take() {
                h.shutdown().wait();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_is_flattened_with_stable_ids() {
        let menu = TrayMenu::new()
            .label("Synchronisiert")
            .item("Öffnen", || {})
            .separator()
            .submenu("Mehr", TrayMenu::new().check("Autostart", true, |_| {}))
            .item("Beenden", || {});
        let mut callbacks = Vec::new();
        let nodes = flatten(menu, &mut callbacks);
        assert_eq!(callbacks.len(), 4);
        assert!(callbacks[0].is_none(), "Label ohne Aktion");
        assert_eq!(
            nodes,
            vec![
                Node::Item { id: 0, label: "Synchronisiert".into(), enabled: false },
                Node::Item { id: 1, label: "Öffnen".into(), enabled: true },
                Node::Separator,
                Node::Submenu {
                    label: "Mehr".into(),
                    children: vec![Node::Check { id: 2, label: "Autostart".into(), checked: true }],
                },
                Node::Item { id: 3, label: "Beenden".into(), enabled: true },
            ]
        );
    }

    #[test]
    fn menu_ids_roundtrip() {
        assert_eq!(parse_menu_id(&menu_id(7, 12)), Some((7, 12)));
        assert_eq!(parse_menu_id("velt-tray:1"), None);
        assert_eq!(parse_menu_id("fremd:1:2"), None);
        assert_eq!(parse_menu_id("velt-tray:1:2:3"), None);
    }

    #[test]
    fn fallback_icon_is_a_soft_dot() {
        let (rgba, w, h) = fallback_icon();
        assert_eq!((w, h, rgba.len()), (32, 32, 32 * 32 * 4));
        assert_eq!(rgba[3], 0, "Ecke durchsichtig");
        assert_eq!(rgba[((16 * 32 + 16) * 4 + 3) as usize], 255, "Mitte deckend");
    }
}
