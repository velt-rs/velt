//! Good Harness in Velt – ein schlichter Nachbau der Good-Harness-Oberfläche (Tauri + React)
//! als native Velt-App: Chats links, Bühne mit Verlauf und Eingabe, drei Agenten über ihre
//! Kommandozeilen (Claude Code, ChatGPT über Codex, Antigravity). Jeder Chat hat seinen festen
//! Agenten und seine eigene Sitzung, die beim nächsten Auftrag fortgesetzt wird.
//!
//! Starten: `cargo run --release -p harness` (im Ordner, in dem die Agenten arbeiten sollen).
//! Ohne Agenten ansehen: `harness --demo` (Beispiel-Chats, nichts wird gestartet).
// Beispiel im Aufbau: Icons und Freigabe-Arten für die nächsten Schritte sind schon angelegt.
#![allow(dead_code)]

mod agents;
mod icons;
mod models;
mod panel;

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use agents::{Agent, Ask, Event, Job, Kind};
use icons::*;
use models::Catalog;
use panel::Panel;
use velt::prelude::*;

/// Das Velt-Zeichen aus `brand/` – oben rechts, damit man sieht, womit die App gebaut ist.
const VELT_MARK: &str = include_str!("../../../brand/mark.svg");

/// Das Zeichen von Good Harness: zwei Kettenglieder in Textfarbe.
const APP_MARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="200 300 624 424"><path fill="currentColor" d="M612,306l206,206l-206,206l-206,-206l43.77,-43.77l121.92,121.92l0.07062,-0.07062l40.23938,40.23938l118.31876,-118.31876l-118.31876,-118.31876l-37.77438,37.77438l-43.84062,-43.84062zM412,306l206,206l-43.77,43.77l-121.92,-121.92l-0.07062,0.07062l-40.23938,-40.23938l-118.31876,118.31876l118.31876,118.31876l37.77438,-37.77438l43.84062,43.84062l-81.615,81.615l-206,-206z"/></svg>"#;

fn brand(agent: Agent) -> Icon {
    match agent {
        Agent::Claude => ICON_ANTHROPIC,
        Agent::ChatGpt => ICON_OPENAI,
        Agent::Antigravity => ICON_ANTIGRAVITY,
    }
}

// ====================================================================== Zustand

/// Ein Auftrag: deine Nachricht und was der Agent daraus gemacht hat.
#[derive(Clone)]
struct Turn {
    user: String,
    text: String,
    steps: Vec<String>,
    started: Instant,
    /// Dauer, sobald fertig.
    secs: Option<f32>,
    error: Option<String>,
    /// Schritte aufgeklappt.
    open: bool,
    /// Freigabe-Anfragen dieses Auftrags und deine Antwort (`None` = offen).
    asks: Vec<(Ask, Option<bool>)>,
}

#[derive(Clone)]
struct Chat {
    id: u64,
    title: String,
    agent: Agent,
    /// Sitzung des Agenten – setzt den Chat beim nächsten Auftrag fort.
    session: Option<String>,
    cwd: PathBuf,
    turns: Vec<Turn>,
    running: bool,
    unread: bool,
}

#[derive(Clone, Copy)]
struct S {
    chats: Signal<Vec<Chat>>,
    /// Offener Chat; `None` = Startseite („Was bauen wir?“).
    active: Signal<Option<u64>>,
    draft: Signal<String>,
    /// Agent für den nächsten neuen Chat.
    agent: Signal<Agent>,
    next_id: Signal<u64>,
    /// Ordner, in dem neue Chats arbeiten.
    cwd: Signal<PathBuf>,
    /// Zählt im Sekundentakt, solange ein Agent arbeitet (Zeitanzeige).
    tick: Signal<u64>,
    ticking: Signal<bool>,
    scroll: ScrollHandle,
    /// Modelllisten der drei Agenten (aus dem Cache, dann frisch von den CLIs).
    models: Signal<Catalog>,
    panel: Panel,
}

thread_local! {
    static TX: RefCell<Option<Sender<Event>>> = const { RefCell::new(None) };
}

/// Welche CLIs liegen auf diesem Rechner (einmal beim Start geprüft).
fn installed(agent: Agent) -> bool {
    static FOUND: OnceLock<[bool; 3]> = OnceLock::new();
    let found = FOUND.get_or_init(|| Agent::ALL.map(Agent::installed));
    found[Agent::ALL.iter().position(|a| *a == agent).unwrap_or(0)]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (tx, rx) = mpsc::channel::<Event>();
    TX.with(|t| *t.borrow_mut() = Some(tx));

    let s = S {
        chats: Signal::new(Vec::new()),
        active: Signal::new(None),
        draft: Signal::new(String::new()),
        agent: Signal::new(Agent::Claude),
        next_id: Signal::new(1),
        cwd: Signal::new(start_dir()),
        tick: Signal::new(0),
        ticking: Signal::new(false),
        scroll: ScrollHandle::new(),
        models: Signal::new(models::cached().0),
        panel: Panel::new(),
    };
    if args.iter().any(|a| a == "--demo") {
        seed_demo(s);
    } else if let Some(tx) = TX.with(|t| t.borrow().clone()) {
        models::refresh(tx);
    }

    App::new(move |cx| {
        pump(s, &rx);
        view(s, cx)
    })
    .title("Good Harness · Velt")
    .size(1280.0, 820.0)
    .min_size(760.0, 520.0)
    .theme_recipe(gh_theme)
    .run();
}

/// Aus dem Finder gestartet ist das Arbeitsverzeichnis „/“ – dann lieber der Home-Ordner.
fn start_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    match std::env::current_dir() {
        Ok(d) if d.parent().is_some() => d,
        _ => home,
    }
}

// ====================================================================== Aufträge

/// Meldungen der Hintergrund-Threads übernehmen (läuft bei jedem Neuaufbau).
fn pump(s: S, rx: &Receiver<Event>) {
    let active = s.active.get();
    let mut follow = false;
    while let Ok(ev) = rx.try_recv() {
        follow |= active == Some(ev.chat);
        apply(s, active, ev);
    }
    // Mitscrollen, solange du unten bist – wer hochgescrollt hat, wird nicht weggerissen.
    if follow && s.scroll.offset() + s.scroll.viewport_height() >= s.scroll.content_height() - 120.0 {
        s.scroll.scroll_to_bottom();
    }
}

fn apply(s: S, active: Option<u64>, ev: Event) {
    if let Kind::Catalog(a, list) = ev.kind {
        if !list.is_empty() {
            s.models.update(|c| c[models::slot(a)] = list);
        }
        return;
    }
    s.chats.update(|chats| {
        let Some(c) = chats.iter_mut().find(|c| c.id == ev.chat) else { return };
        if let Kind::Session(id) = ev.kind {
            c.session = Some(id);
            return;
        }
        let Some(turn) = c.turns.last_mut() else { return };
        match ev.kind {
            Kind::Session(_) | Kind::Catalog(..) => {}
            Kind::Ask(a) => turn.asks.push((a, None)),
            Kind::Delta(t) => turn.text.push_str(&t),
            Kind::Paragraph(t) => {
                if !turn.text.is_empty() {
                    turn.text.push_str("\n\n");
                }
                turn.text.push_str(&t);
            }
            Kind::Step(t) => turn.steps.push(t),
            Kind::Done { error } => {
                turn.secs = Some(turn.started.elapsed().as_secs_f32());
                turn.error = error;
                c.running = false;
                c.unread = active != Some(c.id);
            }
        }
    });
}

fn send(s: S) {
    let text = s.draft.get().trim().to_string();
    if text.is_empty() {
        return;
    }
    let id = match s.active.get() {
        Some(id) => {
            if s.chats.with(|c| c.iter().any(|c| c.id == id && c.running)) {
                return;
            }
            id
        }
        None => {
            let id = s.next_id.get();
            s.next_id.set(id + 1);
            let chat = Chat {
                id,
                title: title_of(&text),
                agent: s.agent.get(),
                session: None,
                cwd: s.cwd.get(),
                turns: Vec::new(),
                running: false,
                unread: false,
            };
            s.chats.update(|c| c.insert(0, chat));
            s.active.set(Some(id));
            id
        }
    };
    let Some(chat) = s.chats.with(|c| c.iter().find(|c| c.id == id).cloned()) else { return };
    s.chats.update(|chats| {
        if let Some(c) = chats.iter_mut().find(|c| c.id == id) {
            c.running = true;
            c.turns.push(Turn {
                user: text.clone(),
                text: String::new(),
                steps: Vec::new(),
                started: Instant::now(),
                secs: None,
                error: None,
                open: false,
                asks: Vec::new(),
            });
        }
    });
    s.draft.set(String::new());
    if let Some(tx) = TX.with(|t| t.borrow().clone()) {
        let job =
            Job { agent: chat.agent, chat: id, prompt: text, session: chat.session, cwd: chat.cwd, ..Job::default() };
        agents::start(job, tx);
    }
    start_ticker(s);
    s.scroll.scroll_to_bottom();
}

fn title_of(text: &str) -> String {
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("Neuer Chat").trim();
    if line.chars().count() > 44 {
        format!("{} …", line.chars().take(44).collect::<String>().trim_end())
    } else {
        line.into()
    }
}

/// Sekundentakt für die Zeitanzeige – nur solange etwas läuft (sonst 0 % CPU im Leerlauf).
fn start_ticker(s: S) {
    fn again(s: S) {
        set_timeout(Duration::from_secs(1), move || {
            if s.chats.with(|c| c.iter().any(|c| c.running)) {
                s.tick.update(|t| *t += 1);
                again(s);
            } else {
                s.ticking.set(false);
            }
        });
    }
    if !s.ticking.get() {
        s.ticking.set(true);
        again(s);
    }
}

fn new_chat(s: S) {
    s.active.set(None);
    s.draft.set(String::new());
    focus("composer");
}

fn open_chat(s: S, id: u64) {
    s.active.set(Some(id));
    s.chats.update(|c| {
        if let Some(c) = c.iter_mut().find(|c| c.id == id) {
            c.unread = false;
        }
    });
    s.scroll.scroll_to_bottom();
    focus("composer");
}

// ====================================================================== Theme

/// Die Farben von Good Harness (`foundation/src/index.css`): Tinte auf Fast-Schwarz, Füllungen als
/// Weiß mit wenig Deckkraft, Farbe nur für Zustand.
fn gh_theme(dark: bool) -> Theme {
    let mut t = Theme::zinc(dark);
    let (bg, card, popover, fg, muted_fg) = if dark {
        (Color::hex(0x000000), Color::hex(0x0e0e0e), Color::hex(0x0b0b0b), Color::hex(0xf1f3f7), Color::hex(0xa3a3a3))
    } else {
        (Color::hex(0xfcfcfc), Color::hex(0xffffff), Color::hex(0xffffff), Color::hex(0x18181b), Color::hex(0x71717a))
    };
    let (muted, accent, selected, border, input) = if dark {
        (
            Color::hexa(0xffffff0b),
            Color::hexa(0xffffff14),
            Color::hexa(0xffffff1c),
            Color::hexa(0xffffff17),
            Color::hexa(0xffffff2e),
        )
    } else {
        (
            Color::hexa(0x0000000a),
            Color::hexa(0x0000000f),
            Color::hexa(0x00000014),
            Color::hex(0xe4e4e7),
            Color::hex(0xd4d4d8),
        )
    };
    t.background = bg;
    t.foreground = fg;
    t.card = card;
    t.card_foreground = fg;
    t.popover = popover;
    t.popover_foreground = fg;
    t.primary = fg;
    t.primary_foreground = bg;
    t.secondary = selected;
    t.secondary_foreground = fg;
    t.muted = muted;
    t.muted_foreground = muted_fg;
    t.accent = accent;
    t.accent_foreground = fg;
    t.border = border;
    t.input = input;
    t.ring = fg.fade(0.5);
    t.sidebar = bg;
    t.sidebar_foreground = fg;
    t.sidebar_accent = accent;
    t.sidebar_accent_foreground = fg;
    t.sidebar_border = border;
    t
}

/// Zeiten, Platzhalter, leise Angaben.
fn faint() -> Color {
    if theme().dark { Color::hex(0x8f8f8f) } else { Color::hex(0x8f8f97) }
}

/// Nutzerblase.
fn card_2() -> Color {
    if theme().dark { Color::hex(0x222221) } else { Color::hex(0xf4f4f3) }
}

// ====================================================================== Ansicht

fn view(s: S, cx: &mut Cx) -> Element {
    let t = theme();
    row()
        .full()
        .bg(t.background)
        .color(t.foreground)
        .on_key(move |k| {
            // ⌘N / Strg+N: neuer Chat.
            if k.modifiers.primary() && k.key == Key::Char("n".into()) {
                new_chat(s);
                return true;
            }
            if k.modifiers.primary() && k.key == Key::Char("j".into()) {
                s.panel.open.update(|o| *o = !*o);
                return true;
            }
            false
        })
        .child(sidebar(s, cx))
        .child(col().grow(1.0).h_full().pt(8.0).pr(8.0).pb(8.0).child(stage(s)))
        .child_if(s.panel.open.get(), || panel::view(s.panel, &current_cwd(s)))
}

// ---------------------------------------------------------------------- Seitenleiste

fn sidebar(s: S, cx: &Cx) -> Element {
    let t = theme();
    let chats = s.chats.get();
    let active = s.active.get();
    let top = cx.window().titlebar_height.max(36.0);

    col()
        .w(264.0)
        .h_full()
        .px(10.0)
        .child(div().h(top).w_full().drag_window())
        .child(
            row()
                .h(34.0)
                .px(8.0)
                .gap(10.0)
                .items_center()
                .drag_window()
                .child(svg(APP_MARK).w(22.0).color(t.foreground))
                .child(text("Good Harness").font_size(14.0).semibold().tracking(-0.01).nowrap()),
        )
        .child(
            row()
                .mt(10.0)
                .h(32.0)
                .w_full()
                .px(10.0)
                .gap(9.0)
                .items_center()
                .squircle(8.0)
                .hairline(t.input)
                .cursor(Cursor::Pointer)
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(t.accent))
                .active(|v| v.scale(0.97))
                .test_id("new-chat")
                .tooltip("Neuer Chat (⌘N)")
                .on_click(move |_| new_chat(s))
                .child(icon(NOTE_PENCIL).icon_size(15.0))
                .child(text("Neuer Chat").font_size(13.0).semibold())
                .child(spacer())
                .child(text("⌘N").font_size(11.5).color(faint())),
        )
        .child(text("CHATS").font_size(11.0).semibold().tracking(0.08).color(faint()).pl(10.0).pt(18.0).pb(6.0))
        .child(
            scroll().grow(1.0).w_full().child(
                col()
                    .w_full()
                    .gap(2.0)
                    .pb(8.0)
                    .child_if(chats.is_empty(), || {
                        text("Noch keine Chats").font_size(12.5).color(faint()).pl(10.0).pt(4.0)
                    })
                    .children(chats.iter().map(|c| chat_row(s, c, active == Some(c.id)))),
            ),
        )
        .child(agents_footer())
}

fn chat_row(s: S, c: &Chat, is_active: bool) -> Element {
    let t = theme();
    let id = c.id;
    let fg = if is_active { t.background } else { t.foreground };
    let hover = t.accent;
    row()
        .key(id)
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(9.0)
        .items_center()
        .squircle(8.0)
        .bg(if is_active { t.foreground } else { Color::TRANSPARENT })
        .color(fg)
        .transition(Spring::SNAPPY)
        .hover(move |v| if is_active { v } else { v.bg(hover) })
        .active(|v| v.scale(0.985))
        .cursor(Cursor::Pointer)
        .on_click(move |_| open_chat(s, id))
        .child(icon(brand(c.agent)).icon_size(13.0).opacity(if is_active { 1.0 } else { 0.55 }))
        .child(text(c.title.clone()).font_size(13.0).medium().truncate().grow(1.0))
        .child_if(c.running, || icon(CIRCLE_NOTCH).icon_size(13.0).spin())
        .child_if(!c.running && c.unread, || div().size(6.0, 6.0).rounded_full().bg(fg))
}

/// Unten in der Leiste: welche Agenten auf diesem Rechner gefunden wurden.
fn agents_footer() -> Element {
    let t = theme();
    row().h(40.0).px(10.0).gap(14.0).items_center().border_t(1.0, t.border).children(Agent::ALL.map(|a| {
        let ok = installed(a);
        stack()
            .child(icon(brand(a)).icon_size(14.0).opacity(if ok { 0.7 } else { 0.3 }))
            .child_if(!ok, || div().absolute().right(-3.0).top(-3.0).size(6.0, 6.0).rounded_full().bg(t.destructive))
            .tooltip(if ok {
                format!("{} – bereit ({})", a.name(), a.detail())
            } else {
                format!("{} – nicht gefunden ({})", a.name(), a.detail())
            })
    }))
}

// ---------------------------------------------------------------------- Bühne

fn stage(s: S) -> Element {
    let t = theme();
    let chat = s.active.get().and_then(|id| s.chats.with(|c| c.iter().find(|c| c.id == id).cloned()));
    col()
        .full()
        .bg(t.card)
        .hairline(t.border)
        .squircle(14.0)
        .clip()
        .child(header(s, chat.as_ref()))
        .child(div().h(1.0).w_full().bg(t.border))
        .child(match chat {
            None => start_screen(s),
            Some(c) => chat_view(s, c),
        })
}

fn header(s: S, chat: Option<&Chat>) -> Element {
    let t = theme();
    let (title, cwd) = match chat {
        Some(c) => (c.title.clone(), c.cwd.clone()),
        None => ("Neuer Chat".to_string(), s.cwd.get()),
    };
    row()
        .h(44.0)
        .w_full()
        .px(16.0)
        .gap(10.0)
        .items_center()
        .drag_window()
        .child_opt(chat.map(|c| icon(brand(c.agent)).icon_size(14.0)))
        .child(text(title).font_size(13.0).medium().truncate())
        .child(text(folder_name(&cwd)).font_size(12.0).color(faint()).nowrap())
        .child(spacer())
        .child(panel_toggle(s))
        .child(velt_badge(t))
}

/// Ordner des offenen Chats, sonst der für neue Chats.
fn current_cwd(s: S) -> PathBuf {
    s.active
        .get()
        .and_then(|id| s.chats.with(|c| c.iter().find(|c| c.id == id).map(|c| c.cwd.clone())))
        .unwrap_or_else(|| s.cwd.get())
}

/// Rechte Leiste (Diff, Terminal) ein- und ausblenden.
fn panel_toggle(s: S) -> Element {
    let t = theme();
    let open = s.panel.open.get();
    row()
        .size(28.0, 28.0)
        .center()
        .squircle(8.0)
        .color(if open { t.foreground } else { t.muted_foreground })
        .bg(if open { t.accent } else { Color::TRANSPARENT })
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(t.accent).color(t.foreground))
        .cursor(Cursor::Pointer)
        .test_id("panel-toggle")
        .tooltip("Diff und Terminal (⌘J)")
        .on_click(move |_| s.panel.open.update(|o| *o = !*o))
        .child(icon(SIDEBAR_RIGHT).icon_size(16.0))
}

/// „Velt“ oben rechts: das Zeichen aus `brand/` und der Name.
fn velt_badge(t: Theme) -> Element {
    row()
        .h(26.0)
        .px(10.0)
        .gap(7.0)
        .items_center()
        .rounded_full()
        .bg(t.muted)
        .hairline(t.border)
        .tooltip("Gebaut mit Velt – GPU-nativ in Rust, ohne WebView")
        .test_id("velt-badge")
        .child(svg(VELT_MARK).w(17.0))
        .child(text("Velt").font_size(12.5).semibold().tracking(-0.01))
}

fn folder_name(p: &std::path::Path) -> String {
    p.file_name().and_then(|n| n.to_str()).map(str::to_string).unwrap_or_else(|| p.display().to_string())
}

// ---------------------------------------------------------------------- Startseite

fn start_screen(s: S) -> Element {
    let t = theme();
    let agent = s.agent.get();
    col()
        .grow(1.0)
        .w_full()
        .center()
        .px(32.0)
        .pb(40.0)
        .gap(20.0)
        .child(svg(APP_MARK).w(46.0).color(t.foreground))
        .child(text("Was bauen wir?").font_size(32.0).semibold().tracking(-0.025))
        .child(div().w_full().max_w(680.0).mt(6.0).child(composer(s, None)))
        .child(row().gap(8.0).children(Agent::ALL.map(|a| agent_chip(s, a, a == agent))))
        .child(folder_chip(s))
}

fn agent_chip(s: S, a: Agent, selected: bool) -> Element {
    let t = theme();
    let ok = installed(a);
    let hover = t.accent;
    row()
        .h(32.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .squircle(8.0)
        .bg(if selected { t.foreground } else { Color::TRANSPARENT })
        .color(if selected { t.background } else { t.foreground })
        .hairline(if selected { t.foreground } else { t.input })
        .transition(Spring::SNAPPY)
        .hover(move |v| if selected { v } else { v.bg(hover) })
        .active(|v| v.scale(0.96))
        .cursor(Cursor::Pointer)
        .test_id(match a {
            Agent::Claude => "agent-claude",
            Agent::ChatGpt => "agent-chatgpt",
            Agent::Antigravity => "agent-antigravity",
        })
        .tooltip(if ok { a.detail().to_string() } else { format!("{} – nicht gefunden", a.detail()) })
        .on_click(move |_| {
            s.agent.set(a);
            focus("composer");
        })
        .child(icon(brand(a)).icon_size(14.0))
        .child(text(a.name()).font_size(13.0).semibold())
        .child_if(!ok, || div().size(6.0, 6.0).rounded_full().bg(t.destructive))
}

fn folder_chip(s: S) -> Element {
    let t = theme();
    let cwd = s.cwd.get();
    let hover = t.accent;
    row()
        .h(28.0)
        .px(10.0)
        .gap(7.0)
        .items_center()
        .squircle(8.0)
        .color(t.muted_foreground)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(t.foreground))
        .cursor(Cursor::Pointer)
        .tooltip(format!("Arbeitsordner: {} – klicken zum Wechseln", cwd.display()))
        .on_click(move |_| {
            if let Some(dir) = os::pick_folder("Arbeitsordner für neue Chats") {
                s.cwd.set(dir);
            }
        })
        .child(icon(FOLDER).icon_size(14.0))
        .child(text(folder_name(&cwd)).font_size(12.5).medium())
}

// ---------------------------------------------------------------------- Chat

fn chat_view(s: S, c: Chat) -> Element {
    let _ = s.tick.get(); // Zeitanzeige läuft mit
    let n = c.turns.len();
    let id = c.id;
    col()
        .grow(1.0)
        .w_full()
        .child(scroll().key(id).grow(1.0).w_full().scroll_handle(s.scroll).child(
            col().w_full().max_w(816.0).mx_auto().px(28.0).pt(28.0).pb(20.0).gap(28.0).children(
                c.turns.iter().enumerate().map(|(i, turn)| turn_view(s, &c, i, turn, c.running && i + 1 == n)),
            ),
        ))
        .child(div().w_full().max_w(816.0).mx_auto().px(28.0).pb(18.0).child(composer(s, Some(&c))))
}

fn turn_view(s: S, c: &Chat, index: usize, turn: &Turn, live: bool) -> Element {
    let t = theme();
    let text_now = &turn.text;
    col()
        .key(index as u64)
        .w_full()
        .gap(14.0)
        .child(
            row().w_full().justify_end().child(
                col()
                    .max_w(560.0)
                    .px(14.0)
                    .py(10.0)
                    .bg(card_2())
                    .hairline(t.border)
                    .squircle(12.0)
                    .child(text(turn.user.clone()).font_size(14.0).line_height(1.55)),
            ),
        )
        .child(work_line(s, c, index, turn, live))
        .children(turn.asks.iter().map(|(ask, answer)| ask_card(s, c.id, index, ask, *answer, live)))
        .child_if(!turn.text.is_empty(), || {
            if live { markdown(&turn.text) } else { memo((c.id, index, &turn.text), || markdown(&turn.text)) }
        })
        .child_opt(turn.error.as_ref().map(|e| {
            row()
                .gap(8.0)
                .items_start()
                .color(t.destructive)
                .child(icon(WARNING_CIRCLE).icon_size(14.0).mt(2.0))
                .child(text(e.clone()).font_size(13.0).line_height(1.5).grow(1.0))
        }))
        .child_if(!live && !text_now.is_empty(), || {
            let text_now = text_now.clone();
            let hover = t.foreground;
            row().gap(4.0).child(
                row()
                    .h(24.0)
                    .px(7.0)
                    .gap(5.0)
                    .items_center()
                    .squircle(7.0)
                    .color(faint())
                    .transition(Spring::SNAPPY)
                    .hover(move |v| v.color(hover).bg(theme().accent))
                    .cursor(Cursor::Pointer)
                    .tooltip("Antwort kopieren")
                    .on_click(move |_| clipboard::set(&text_now))
                    .child(icon(COPY).icon_size(12.5))
                    .child(text("Kopieren").font_size(11.5).medium()),
            )
        })
}

/// Freigabe: „Darf ich …?“ mit Erlauben/Ablehnen; beantwortet nur noch eine leise Zeile.
fn ask_card(s: S, chat: u64, index: usize, ask: &Ask, answer: Option<bool>, live: bool) -> Element {
    let t = theme();
    let id = ask.id.clone();
    if let Some(allowed) = answer.or((!live).then_some(false)) {
        return row()
            .key(format!("ask-{id}"))
            .gap(7.0)
            .items_center()
            .color(faint())
            .child(icon(if allowed { CHECK } else { X }).icon_size(12.0))
            .child(text(format!("{} · {}", if allowed { "Erlaubt" } else { "Abgelehnt" }, ask.title)).font_size(12.5))
            .child(
                text(ask.detail.lines().next().unwrap_or("").to_string()).font_size(12.0).mono().truncate().grow(1.0),
            );
    }
    let reply = move |allow: bool| {
        let id = id.clone();
        move |_: &_| {
            agents::answer(chat, &id, allow);
            s.chats.update(|chats| {
                if let Some(a) = chats
                    .iter_mut()
                    .find(|c| c.id == chat)
                    .and_then(|c| c.turns.get_mut(index))
                    .and_then(|t| t.asks.iter_mut().find(|(a, _)| a.id == id))
                {
                    a.1 = Some(allow);
                }
            });
        }
    };
    let button = |label: &'static str, primary: bool| {
        row()
            .h(28.0)
            .px(12.0)
            .items_center()
            .squircle(8.0)
            .bg(if primary { t.foreground } else { Color::TRANSPARENT })
            .color(if primary { t.background } else { t.foreground })
            .hairline(if primary { t.foreground } else { t.input })
            .transition(Spring::SNAPPY)
            .hover(move |v| if primary { v.opacity(0.88) } else { v.bg(t.accent) })
            .active(|v| v.scale(0.96))
            .cursor(Cursor::Pointer)
            .child(text(label).font_size(12.5).semibold())
    };
    col()
        .key(format!("ask-{}", ask.id))
        .w_full()
        .p(14.0)
        .gap(10.0)
        .bg(t.card)
        .hairline(t.input)
        .squircle(12.0)
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(icon(SHIELD_CHECK).icon_size(15.0))
                .child(text(ask.title.clone()).font_size(13.0).semibold())
                .child(spacer())
                .child(text("Freigabe nötig").font_size(11.5).color(faint())),
        )
        .child_if(!ask.detail.is_empty(), || {
            col()
                .w_full()
                .px(10.0)
                .py(8.0)
                .bg(card_2())
                .squircle(8.0)
                .child(text(ask.detail.clone()).font_size(12.0).mono().line_height(1.5))
        })
        .child(
            row()
                .gap(8.0)
                .justify_end()
                .child(button("Ablehnen", false).test_id("ask-deny").on_click(reply(false)))
                .child(button("Erlauben", true).test_id("ask-allow").on_click(reply(true))),
        )
}

/// „Arbeitet · 12 s“ live, danach „Claude · Gearbeitet 23 s · 4 Schritte“ (aufklappbar).
fn work_line(s: S, c: &Chat, index: usize, turn: &Turn, live: bool) -> Element {
    let t = theme();
    let id = c.id;
    let secs = turn.secs.unwrap_or_else(|| turn.started.elapsed().as_secs_f32());
    let n = turn.steps.len();
    let summary = if live {
        "Arbeitet".to_string()
    } else if n > 0 {
        format!("Gearbeitet {} · {n} {}", fmt_secs(secs), if n == 1 { "Schritt" } else { "Schritte" })
    } else {
        format!("Fertig in {}", fmt_secs(secs))
    };
    let open = turn.open || live;
    // Live nur die letzten Schritte, fertig alle (aufgeklappt).
    let shown: Vec<String> =
        if live { turn.steps.iter().rev().take(4).rev().cloned().collect() } else { turn.steps.clone() };

    col()
        .gap(4.0)
        .child(
            row()
                .gap(7.0)
                .items_center()
                .color(faint())
                .cursor(if n > 0 && !live { Cursor::Pointer } else { Cursor::Default })
                .on_click(move |_| {
                    s.chats.update(|chats| {
                        if let Some(turn) = chats.iter_mut().find(|c| c.id == id).and_then(|c| c.turns.get_mut(index)) {
                            turn.open = !turn.open;
                        }
                    })
                })
                .child(icon(brand(c.agent)).icon_size(12.0).opacity(0.8))
                .child(text(c.agent.name()).font_size(12.5).medium().color(t.muted_foreground))
                .child(text("·").font_size(12.5))
                .child_if(live, || icon(CIRCLE_NOTCH).icon_size(12.0).spin())
                .child(text(summary).font_size(12.5))
                .child_if(live, || text(fmt_secs(secs)).font_size(12.5).tabular())
                .child_if(n > 0 && !live, || icon(if open { CARET_DOWN } else { CARET_RIGHT }).icon_size(12.0)),
        )
        .child_if(open && !shown.is_empty(), || {
            col().pl(19.0).gap(2.0).children(shown.iter().map(|st| {
                row()
                    .h(22.0)
                    .gap(7.0)
                    .items_center()
                    .color(faint())
                    .child(icon(CARET_RIGHT).icon_size(11.0))
                    .child(text(st.clone()).font_size(12.0).truncate().grow(1.0))
            }))
        })
}

fn fmt_secs(s: f32) -> String {
    let s = s.round() as u64;
    if s < 60 { format!("{s} s") } else { format!("{} min {} s", s / 60, s % 60) }
}

// ---------------------------------------------------------------------- Eingabe

fn composer(s: S, chat: Option<&Chat>) -> Element {
    let t = theme();
    let agent = chat.map(|c| c.agent).unwrap_or_else(|| s.agent.get());
    let running = chat.is_some_and(|c| c.running);
    let chat_id = chat.map(|c| c.id);
    let ready = !s.draft.with(|d| d.trim().is_empty()) && !running;
    let rows = if chat.is_none() { 2 } else { 1 };
    let placeholder = if chat.is_none() {
        format!("Was soll {} tun?", agent.name())
    } else {
        format!("Antwort an {} …", agent.name())
    };
    let composer_bg = if t.dark { Color::hex(0x0e0e0e) } else { Color::hex(0xffffff) };

    let send_btn = row()
        .size(30.0, 30.0)
        .center()
        .squircle(8.0)
        .bg(if running || ready { t.foreground } else { t.muted })
        .color(if running || ready { t.background } else { faint() })
        .transition(Spring::SNAPPY)
        .active(|v| v.scale(0.9))
        .cursor(if running || ready { Cursor::Pointer } else { Cursor::Default })
        .test_id("send")
        .tooltip(if running { "Stoppen" } else { "Senden (Enter)" })
        .on_click(move |_| {
            if running {
                if let Some(id) = chat_id {
                    agents::stop(id);
                }
            } else {
                send(s);
            }
        })
        .child(if running {
            div().size(10.0, 10.0).squircle(2.5).bg(t.background)
        } else {
            icon(ARROW_UP).icon_size(16.0)
        });

    col()
        .w_full()
        .px(12.0)
        .pt(10.0)
        .pb(10.0)
        .gap(8.0)
        .bg(composer_bg)
        .hairline(t.input)
        .squircle(20.0)
        .child(
            raw_input(s.draft, placeholder)
                .multiline(rows)
                .submit_on_enter()
                .on_submit(move |_| send(s))
                .w_full()
                .px(4.0)
                .py(2.0)
                .font_size(14.0)
                .line_height(1.57)
                .test_id("composer")
                .autofocus(),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                // Im Chat steht der feste Agent hier; auf der Startseite wählen ihn die Knöpfe darunter.
                .child_if(chat.is_some(), || {
                    row()
                        .h(28.0)
                        .px(10.0)
                        .gap(7.0)
                        .items_center()
                        .squircle(8.0)
                        .hairline(t.input)
                        .tooltip("Der Agent ist je Chat fest – für einen anderen: Neuer Chat")
                        .child(icon(brand(agent)).icon_size(13.0))
                        .child(text(agent.name()).font_size(12.5).medium())
                })
                .child(spacer())
                .child(text("⇧↵ neue Zeile").font_size(11.5).color(faint()))
                .child(send_btn),
        )
}

// ====================================================================== Demo

/// `--demo`: Beispiel-Chats für Screenshots, ohne einen Agenten zu starten.
fn seed_demo(s: S) {
    let cwd = s.cwd.get();
    let ago = |secs: u64| Instant::now().checked_sub(Duration::from_secs(secs)).unwrap_or_else(Instant::now);
    let turn = |user: &str, text: &str, steps: &[&str], secs: Option<f32>| Turn {
        user: user.into(),
        text: text.into(),
        steps: steps.iter().map(|s| s.to_string()).collect(),
        started: ago(secs.map(|s| s as u64).unwrap_or(12)),
        secs,
        error: None,
        open: false,
        asks: Vec::new(),
    };
    let chats = vec![
        Chat {
            id: 1,
            title: "Velt-Renderer: Schatten schneller machen".into(),
            agent: Agent::Claude,
            session: None,
            cwd: cwd.clone(),
            turns: vec![
                turn(
                    "Wo kostet der Schatten-Shader am meisten Zeit? Kurz bitte.",
                    "Der teuerste Teil ist die **Gauß-Näherung pro Fragment** in `shaders/ui.wgsl`:\n\n- `erf()` wird für jede Ecke zweimal ausgewertet\n- große Blur-Radien vergrößern die Fläche quadratisch\n\nVorschlag: die Fläche auf `3σ` begrenzen und `erf` über eine Tabelle nähern.",
                    &["Grep  shadow", "Read  ui.wgsl", "Read  renderer.rs"],
                    Some(23.0),
                ),
                turn("Mach das bitte.", "", &["Edit  ui.wgsl", "Bash  cargo test -p velt-render"], None),
            ],
            running: true,
            unread: false,
        },
        Chat {
            id: 2,
            title: "Release-Notizen 0.2 zusammenfassen".into(),
            agent: Agent::ChatGpt,
            session: None,
            cwd: cwd.clone(),
            turns: vec![turn(
                "Fass die CHANGELOG-Einträge für 0.2 in drei Sätzen zusammen.",
                "Velt 0.2 ist die erste öffentliche Version: ein Befehl installiert die CLI, `velt new` legt fertige Projekte an und `velt bundle` baut Installer für macOS, Windows und Linux.\n\nDazu kommen mehrere Fenster, Tray, Benachrichtigungen und ein signierter Delta-Updater.\n\nKI-Agenten können Apps über `velt mcp` sehen und bedienen.",
                &["Befehl  sed -n 1,80p CHANGELOG.md"],
                Some(9.0),
            )],
            running: false,
            unread: true,
        },
        Chat {
            id: 3,
            title: "Landingpage-Texte prüfen".into(),
            agent: Agent::Antigravity,
            session: None,
            cwd,
            turns: vec![turn(
                "Sind die Texte auf der Startseite verständlich?",
                "Ja, bis auf zwei Stellen: „Squircles“ sagt den meisten nichts – besser „weiche Apple-Ecken“. Und die Zahl „0,48 ms“ braucht einen Bezug („pro Bild, 120 Hz-Budget 8,3 ms“).",
                &[],
                Some(6.0),
            )],
            running: false,
            unread: false,
        },
    ];
    s.chats.set(chats);
    s.next_id.set(4);
    if std::env::args().any(|a| a == "--start") {
        s.active.set(None);
    } else {
        s.active.set(Some(1));
        start_ticker(s);
    }
}
