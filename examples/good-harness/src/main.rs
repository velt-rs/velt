//! The Good Harness – eine vollwertige, native 120-FPS Desktop-App in Velt.
//!
//! Demonstriert:
//! - Echte macOS-Integration (Traffic-Lights-Erkennung, Window-Corner-Radius, SafeArea, Vollbild, NSMenu)
//! - Clean shadcn/ui Standard-Design + Tailwind `.tw("…")`
//! - Responsives 3-Spalten-Layout (Sidebar mit ⌘B / Auto-Collapse, Chat-Stream mit Tool-Karten, Diff/Terminal/Updates-Pane)
//! - Interaktiver Composer, ⌘K Command-Palette, Modell-Popover & `velt-update` Update-Center
//!
//! Starten: `cargo run --release -p good-harness`
//! Installieren als Mac-App: `cargo run --release -p velt-cli -- install --bin good-harness --name "Good Harness"`

use std::time::Duration;
use velt::prelude::*;

#[derive(Clone)]
struct ToolStep {
    tool: String,
    summary: String,
    duration: String,
    ok: bool,
}

#[derive(Clone)]
struct Message {
    from_user: bool,
    body: String,
    tools: Vec<ToolStep>,
    meta: String,
}

#[derive(Clone)]
struct Thread {
    id: u64,
    title: String,
    workspace: String,
    time: String,
    running: bool,
    messages: Vec<Message>,
}

#[derive(Clone, PartialEq)]
enum LocalUpdatePreview {
    Idle,
    Checking,
    Available,
    Downloading(u8),
    Ready,
}

#[derive(Clone, Copy)]
struct AppState {
    threads: Signal<Vec<Thread>>,
    active_thread: Signal<usize>,
    next_id: Signal<u64>,
    draft: Signal<String>,
    model_idx: Signal<usize>,
    model_menu: Signal<bool>,
    sidebar_open: Signal<bool>,
    right_open: Signal<bool>,
    /// Schmale Fenster: Diff/Ops als Overlay-Panel von rechts.
    right_overlay: Signal<bool>,
    right_w: Signal<f32>,
    right_tab: Signal<usize>, // 0 = Diff, 1 = Terminal, 2 = Updates
    workspace_dir: Signal<String>,
    git_files: Signal<Vec<(String, String)>>,
    cmd_open: Signal<bool>,
    cmd_query: Signal<String>,
    update_modal: Signal<bool>,
    auto_update: Signal<bool>,
    preview_update: Signal<LocalUpdatePreview>,
    toasts: Signal<Vec<(u64, String)>>,
    toast_seq: Signal<u64>,
}

const MODELS: [(&str, &str); 3] = [
    ("Gemini 4 Neon", "High · 1M Context"),
    ("Claude 4.7 Opus", "Extended Thinking"),
    ("GPT-5.4 Codex", "Fast Agentic"),
];

fn initial_threads() -> Vec<Thread> {
    vec![
        Thread {
            id: 1,
            title: "Velt macOS SafeArea & GPU Blur".into(),
            workspace: "rust-framework".into(),
            time: "gerade".into(),
            running: false,
            messages: vec![
                Message {
                    from_user: true,
                    body: "Erkennung für macOS Traffic-Lights, Fenster-Eckenradius und SafeArea einbauen – plus schnelleren Kaltstart und Good Harness als Beispiel-App.".into(),
                    tools: vec![],
                    meta: "21:54".into(),
                },
                Message {
                    from_user: false,
                    body: "## macOS-Integration & Performance aktiv\n\nAlle nativen AppKit-Hooks und Power-Widgets laufen direkt auf Metal:\n\n- **Traffic-Lights & SafeArea** live über `NSWindow::standardWindowButton` vermessen\n- **Fenster-Eckenradius** direkt erkannt (`.concentric_corners(8.0)`)\n- **Paralleler Start**: Metal-Shader + Kernschriften laden während AppKit startet\n\n```rust\nApp::new(view)\n    .title(\"Good Harness\")\n    .updater(\"dev.velt.gh\", \"0.1.0\", URL, PUB_KEY)\n    .run();\n```".into(),
                    tools: vec![
                        ToolStep { tool: "write_file".into(), summary: "crates/velt-shell/src/macos.rs (+285)".into(), duration: "12 ms".into(), ok: true },
                        ToolStep { tool: "edit_file".into(), summary: "crates/velt-shell/src/lib.rs (+162 -21)".into(), duration: "8 ms".into(), ok: true },
                        ToolStep { tool: "cargo test".into(), summary: "40 passed · 0 failed · 0 warnings".into(), duration: "0.4 s".into(), ok: true },
                    ],
                    meta: "Gemini 4 Neon · 0,87 ms/Frame".into(),
                },
                Message {
                    from_user: true,
                    body: "Kann Velt jetzt auch glatte GPU-Kurven, Cloud-Requests und Paket-Installation für KI-Agents?".into(),
                    tools: vec![],
                    meta: "22:42".into(),
                },
                Message {
                    from_user: false,
                    body: "### Charts, Cloud & AI-Workflows eingebaut\n\nNeue Pakete und Diagramme lassen sich als 1-Zeiler einbinden:\n\n- **GPU-Kurven & Donuts**: `area_chart(...)`, `line_chart(...)` und `donut_chart(...)` direkt über `KIND_LINE`/`KIND_AREA`/`KIND_ARC`\n- **Pakete & KI-Templates**: `velt add analytics kanban` oder `velt new app --template dashboard`\n- **Cloud & Persistenz**: `cloud::spawn_bg(...)` mit `http_post_json` & lokalem `prefs.json`\n- **Headless Automation**: `--dump-tree tree.json` und `--script \"click-id …; assert-text …\"`".into(),
                    tools: vec![
                        ToolStep { tool: "velt bench".into(), summary: "202 FPS (Cards ×10) · 0,75 ms (1M List)".into(), duration: "4 ms".into(), ok: true },
                    ],
                    meta: "Orchestrator · 0,48 ms/Frame".into(),
                },
            ],
        },
        Thread {
            id: 2,
            title: "Delta-Updater mit Ed25519 & Rollback".into(),
            workspace: "rust-framework".into(),
            time: "vor 18m".into(),
            running: false,
            messages: vec![
                Message {
                    from_user: true,
                    body: "Wie klein wird ein App-Update mit bsdiff gegenüber einem vollen 6,4-MB-Download?".into(),
                    tools: vec![],
                    meta: "21:36".into(),
                },
                Message {
                    from_user: false,
                    body: "Mit `velt-update` (qbsdiff + Ed25519-Signatur) schrumpft ein typisches Release-Update von **6,4 MB** auf ca. **280–450 KB**. Falls die neue Version beim ersten Start abstürzt, rollt der Startup-Guard automatisch auf das vorherige `.app`-Bundle zurück.".into(),
                    tools: vec![
                        ToolStep { tool: "velt release".into(), summary: "bsdiff patch: 342 KB (94,6 % gespart)".into(), duration: "190 ms".into(), ok: true },
                    ],
                    meta: "Gemini 4 Neon".into(),
                },
            ],
        },
        Thread {
            id: 3,
            title: "Lager-App – Bestandsabgleich".into(),
            workspace: "lager-app".into(),
            time: "gestern".into(),
            running: false,
            messages: vec![
                Message {
                    from_user: true,
                    body: "Prüfe offene Bestellungen und Fehlbestände im Lager.".into(),
                    tools: vec![],
                    meta: "Gestern".into(),
                },
                Message {
                    from_user: false,
                    body: "Alle 142 offenen Positionen geprüft – 3 Artikel unter Mindestbestand markiert und Nachbestellliste vorbereitet.".into(),
                    tools: vec![
                        ToolStep { tool: "inventory_shortages".into(), summary: "142 Positionen geprüft · 3 Warnungen".into(), duration: "84 ms".into(), ok: true },
                    ],
                    meta: "Claude 4.7 Opus".into(),
                },
            ],
        },
    ]
}

fn push_toast(s: AppState, msg: impl Into<String>) {
    let id = s.toast_seq.get() + 1;
    s.toast_seq.set(id);
    s.toasts.update(|v| v.push((id, msg.into())));
    set_timeout(Duration::from_millis(2600), move || s.toasts.update(|v| v.retain(|(i, _)| *i != id)));
}

fn send_message(s: AppState, raw: String) {
    let text_msg = raw.trim().to_string();
    if text_msg.is_empty() {
        return;
    }
    let idx = s.active_thread.get();
    s.draft.set(String::new());
    s.threads.update(|list| {
        if let Some(th) = list.get_mut(idx) {
            th.messages.push(Message {
                from_user: true,
                body: text_msg.clone(),
                tools: vec![],
                meta: "jetzt".into(),
            });
            th.running = true;
            th.time = "gerade".into();
        }
    });
    let model = MODELS[s.model_idx.get()].0;
    let prompt_copy = text_msg.clone();
    set_timeout(Duration::from_millis(520), move || {
        let reply = if prompt_copy.to_lowercase().contains("update") {
            "Update-Check über `velt-update` abgeschlossen: v0.1.0 ist aktuell, Ed25519-Signaturprüfung aktiv und Rollback-Guard bereit."
        } else if prompt_copy.to_lowercase().contains("bundle") || prompt_copy.to_lowercase().contains("install") {
            "Mit `velt install` wird automatisch ein fertiges macOS `.app`-Bundle inkl. `Info.plist`, App-Icon und Ad-hoc-Signatur nach `/Applications` installiert."
        } else {
            "Erledigt! Direkt nativ auf der GPU gerendert – ohne WebView, mit 0 % CPU im Leerlauf und unter 1 ms Frame-Zeit."
        };
        s.threads.update(|list| {
            if let Some(th) = list.get_mut(idx) {
                th.running = false;
                th.messages.push(Message {
                    from_user: false,
                    body: reply.into(),
                    tools: vec![ToolStep {
                        tool: "velt_runtime".into(),
                        summary: format!("Ausgeführt für „{}“", prompt_copy.chars().take(38).collect::<String>()),
                        duration: "14 ms".into(),
                        ok: true,
                    }],
                    meta: format!("{model} · lokal"),
                });
            }
        });
    });
}

fn new_thread(s: AppState) {
    let id = s.next_id.get() + 1;
    s.next_id.set(id);
    s.threads.update(|list| {
        list.insert(
            0,
            Thread {
                id,
                title: format!("Neuer Chat #{id}"),
                workspace: "rust-framework".into(),
                time: "gerade".into(),
                running: false,
                messages: vec![Message {
                    from_user: false,
                    body: "Bereit. Frag mich nach Code, UI, Builds, Bundles oder Delta-Updates – alles läuft nativ mit Velt.".into(),
                    tools: vec![],
                    meta: MODELS[s.model_idx.get()].0.into(),
                }],
            },
        );
    });
    s.active_thread.set(0);
    push_toast(s, "Neuer Chat angelegt");
}

fn read_git_status(dir: &str) -> Vec<(String, String)> {
    let Ok(out) = std::process::Command::new("git").args(["status", "--short"]).current_dir(dir).output() else {
        return vec![("—".into(), "Kein Git-Repo".into())];
    };
    let mut rows: Vec<(String, String)> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .take(12)
        .filter_map(|line| {
            if line.len() < 4 {
                return None;
            }
            Some((line[..2].trim().to_string(), line[3..].trim().to_string()))
        })
        .collect();
    if rows.is_empty() {
        rows.push(("✓".into(), "Arbeitsverzeichnis sauber".into()));
    }
    rows
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let light = args.iter().any(|a| a == "--light");
    let open_modal = args.iter().any(|a| a == "--modal");
    let right_tab_arg = args
        .iter()
        .position(|a| a == "--tab")
        .and_then(|i| args.get(i + 1))
        .map(|v| match v.as_str() {
            "terminal" | "telemetry" | "charts" => 1,
            "updates" => 2,
            _ => 0,
        })
        .unwrap_or(0);

    let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_else(|_| ".".into());
    let initial_git = read_git_status(&cwd);
    let s = AppState {
        threads: Signal::new(initial_threads()),
        active_thread: Signal::new(0),
        next_id: Signal::new(3),
        draft: Signal::new(String::new()),
        model_idx: Signal::new(0),
        model_menu: Signal::new(false),
        sidebar_open: Signal::new(true),
        right_open: Signal::new(true),
        right_overlay: Signal::new(false),
        right_w: Signal::new(360.0),
        right_tab: Signal::new(right_tab_arg),
        workspace_dir: Signal::new(cwd),
        git_files: Signal::new(initial_git),
        cmd_open: Signal::new(args.iter().any(|a| a == "--cmd")),
        cmd_query: Signal::new(String::new()),
        update_modal: Signal::new(open_modal),
        auto_update: Signal::new(true),
        preview_update: Signal::new(if open_modal {
            LocalUpdatePreview::Available
        } else {
            LocalUpdatePreview::Idle
        }),
        toasts: Signal::new(Vec::new()),
        toast_seq: Signal::new(0),
    };

    let mut app = App::new(move |cx| view(s, cx))
        .title("Good Harness")
        .size(1360.0, 860.0)
        .min_size(720.0, 520.0);
    // Der öffentliche Schlüssel ist der Vertrauensanker: im Release fest einkompiliert
    // (`VELT_UPDATE_PUBKEY=… cargo build --release`); nur Debug-Builds lesen ihn zur Laufzeit.
    let pubkey = option_env!("VELT_UPDATE_PUBKEY")
        .map(String::from)
        .or_else(|| if cfg!(debug_assertions) { std::env::var("VELT_UPDATE_PUBKEY").ok() } else { None });
    if let (Ok(url), Some(pk)) = (std::env::var("VELT_UPDATE_URL"), pubkey) {
        app = app
            .updater("dev.velt.good-harness", "0.1.0", url, pk)
            .auto_download_updates(false);
    }
    if light || args.iter().any(|a| a == "--screenshot") {
        app = app.theme(Theme::zinc(!light));
    }
    app.run();
}

// ====================================================================== Root

fn view(s: AppState, cx: &mut Cx) -> Element {
    let win = cx.window();
    // Finder Drag & Drop entgegennehmen
    for dropped in os::take_dropped_files() {
        let name = dropped.file_name().and_then(|n| n.to_str()).unwrap_or("Datei").to_string();
        if dropped.is_dir() {
            let p = dropped.display().to_string();
            s.git_files.set(read_git_status(&p));
            s.workspace_dir.set(p);
            push_toast(s, format!("Workspace gewechselt: {name}"));
        } else {
            s.draft.update(|d| {
                if !d.is_empty() {
                    d.push(' ');
                }
                d.push_str(&dropped.display().to_string());
            });
            push_toast(s, format!("Angehängt: {name}"));
        }
        os::haptic();
    }
    set_auto_download(s.auto_update.get());

    // Responsiv: unter 880 pt klappt die Sidebar automatisch ein, damit genug Platz für Chat bleibt.
    let compact = cx.viewport().w < 880.0;
    let show_sidebar = s.sidebar_open.get() && !compact;
    let wide = cx.viewport().w >= 1060.0;
    let show_right = s.right_open.get() && wide;
    let overlay_right = s.right_overlay.get() && !wide;
    let t = theme();

    stack()
        .full()
        .bg(t.background)
        .on_key(move |k| {
            if k.key == Key::Escape {
                if s.right_overlay.get() {
                    s.right_overlay.set(false);
                    return true;
                }
                if s.update_modal.get() {
                    s.update_modal.set(false);
                    return true;
                }
                if s.cmd_open.get() {
                    s.cmd_open.set(false);
                    return true;
                }
                if s.model_menu.get() {
                    s.model_menu.set(false);
                    return true;
                }
            }
            if k.modifiers.primary() && k.modifiers.shift && k.is_char("l") {
                set_theme_mode(if is_dark() { ThemeMode::Light } else { ThemeMode::Dark });
                os::haptic();
                return true;
            }
            if k.modifiers.primary() && k.is_char("k") {
                s.cmd_open.toggle();
                s.cmd_query.set(String::new());
                return true;
            }
            if k.modifiers.primary() && k.is_char("b") {
                s.sidebar_open.toggle();
                return true;
            }
            if k.modifiers.primary() && k.is_char("n") {
                new_thread(s);
                return true;
            }
            false
        })
        .child(
            row()
                .full()
                .items_stretch()
                .child_if(show_sidebar, || sidebar(s, win))
                .child_if(show_sidebar, || div().w(0.5).h_full().bg(t.sidebar_border))
                .child(if show_right {
                    split_h(s.right_w, 280.0, 520.0, main_pane(s, cx, show_sidebar, show_right), right_pane(s, win))
                        .grow(1.0)
                        .h_full()
                } else {
                    main_pane(s, cx, show_sidebar, show_right)
                }),
        )
        .child_if(overlay_right, || {
            // Gleicher Inhalt wie die rechte Spalte, als modales Panel über dem Chat.
            viewport_portal(
                row()
                    .full()
                    .glass(t.overlay)
                    .opaque()
                    .on_click(move |_| s.right_overlay.set(false))
                    .enter(Enter::FADE)
                    .child(spacer())
                    .child(
                        right_pane(s, win)
                            .w((cx.viewport().w * 0.86).min(420.0))
                            .h_full()
                            .opaque()
                            .on_click(|_| {})
                            .shadows(t.shadow_2xl())
                            .enter(Enter { opacity: 0.0, scale: 1.0, offset: Point::new(40.0, 0.0) }),
                    ),
            )
        })
        .child(command_palette(s))
        .child(update_modal_view(s))
        .child(toast_layer(s))
}

// ====================================================================== Sidebar

fn sidebar(s: AppState, win: WindowMetrics) -> Element {
    let t = theme();
    let threads = s.threads.get();
    let active = s.active_thread.get();
    let dim = if win.focused { 1.0 } else { 0.72 };

    col()
        .w(258.0)
        .h_full()
        .bg(t.sidebar)
        .color(t.sidebar_foreground)
        // Exakte Höhe der macOS Traffic-Lights – schrumpft im Vollbild automatisch auf 0!
        .child(titlebar_spacer())
        .child(
            col()
                .px(12.0)
                .pb(12.0)
                .gap(10.0)
                .opacity(dim)
                .child(
                    row()
                        .px(4.0)
                        .gap(9.0)
                        .items_center()
                        .child(
                            stack()
                                .size(26.0, 26.0)
                                .squircle(6.5)
                                .bg(t.primary)
                                .center()
                                .child(icon(Icon::Zap).icon_size(14.0).color(t.primary_foreground)),
                        )
                        .child(
                            col()
                                .child(text("Good Harness").font_size(13.5).semibold().tracking(-0.015))
                                .child(text("Velt Native · 120 FPS").font_size(10.5).color(t.muted_foreground)),
                        )
                        .child(spacer())
                        .child(badge_outline("v0.1")),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(
                            button_icon(Icon::Plus, "Neuer Chat")
                                .grow(1.0)
                                .test_id("new-chat")
                                .on_click(move |_| {
                                    os::haptic();
                                    new_thread(s);
                                }),
                        )
                        .child(
                            icon_button_outline(Icon::Layers)
                                .tooltip("Projekt-Ordner öffnen (NSOpenPanel)")
                                .on_click(move |_| {
                                    if let Some(dir) = os::pick_folder("Workspace-Ordner wählen") {
                                        let p = dir.display().to_string();
                                        s.git_files.set(read_git_status(&p));
                                        s.workspace_dir.set(p);
                                        os::haptic();
                                        push_toast(s, "Workspace geladen");
                                    }
                                }),
                        ),
                ),
        )
        .child(
            col()
                .px(12.0)
                .pb(6.0)
                .gap(4.0)
                .child(label("CHATS").pl(6.0)),
        )
        .child(
            scroll()
                .grow(1.0)
                .w_full()
                .child(col().px(10.0).gap(3.0).w_full().children(threads.iter().enumerate().map(|(i, th)| {
                    let is_act = i == active;
                    let hover = t.sidebar_accent.fade(0.65);
                    col()
                        .key(th.id)
                        .w_full()
                        .px(10.0)
                        .py(8.0)
                        .gap(3.0)
                        .squircle(t.radius_md().max(6.0))
                        .bg(if is_act { t.sidebar_accent } else { Color::TRANSPARENT })
                        .transition(Spring::SNAPPY)
                        .hover(move |v| if is_act { v } else { v.bg(hover) })
                        .cursor(Cursor::Pointer)
                        .on_click(move |_| s.active_thread.set(i))
                        .child(
                            row()
                                .gap(6.0)
                                .items_center()
                                .child_if(th.running, || div().size(7.0, 7.0).rounded_full().bg(t.success).pulse())
                                .child(
                                    text(th.title.clone())
                                        .font_size(12.5)
                                        .medium()
                                        .truncate()
                                        .grow(1.0)
                                        .color(if is_act { t.sidebar_foreground } else { t.muted_foreground }),
                                ),
                        )
                        .child(
                            row()
                                .justify_between()
                                .child(text(th.workspace.clone()).mono().font_size(10.5).color(t.muted_foreground))
                                .child(text(th.time.clone()).font_size(10.5).color(t.muted_foreground)),
                        )
                }))),
        )
        .child(separator())
        .child(
            col()
                .p(12.0)
                .gap(9.0)
                .child(update_sidebar_strip(s))
                .child(theme_switcher_width(76.0).test_id("theme-switcher"))
                .child(
                    row()
                        .justify_between()
                        .items_center()
                        .child(
                            row()
                                .gap(4.0)
                                .children([BaseColor::Zinc, BaseColor::Neutral, BaseColor::Slate].into_iter().map(|b| {
                                    let active_b = base_color() == b;
                                    row()
                                        .h(22.0)
                                        .px(7.0)
                                        .center()
                                        .squircle(5.0)
                                        .bg(if active_b { t.sidebar_accent } else { Color::TRANSPARENT })
                                        .color(if active_b { t.sidebar_foreground } else { t.muted_foreground })
                                        .cursor(Cursor::Pointer)
                                        .on_click(move |_| set_base_color(b))
                                        .child(text(b.name()).font_size(10.5).medium().nowrap())
                                })),
                        )
                        .child(caption("⌘⇧L")),
                ),
        )
}

// ====================================================================== Main Chat Pane

fn main_pane(s: AppState, cx: &Cx, show_sidebar: bool, show_right: bool) -> Element {
    let wide = cx.viewport().w >= 1060.0;
    let t = theme();
    let win = cx.window();
    let threads = s.threads.get();
    let active = s.active_thread.get().min(threads.len().saturating_sub(1));
    let thread = threads.get(active).cloned();
    let title_str = thread.as_ref().map(|x| x.title.clone()).unwrap_or_else(|| "Good Harness".into());
    let ws_str = thread.as_ref().map(|x| x.workspace.clone()).unwrap_or_else(|| "workspace".into());

    // Wenn die Sidebar zu ist, rückt der Header exakt um die macOS-Ampeln ein (0 im Vollbild)!
    let left_pad = if show_sidebar { 18.0 } else { win.controls_clearance_left().max(18.0) };
    let header_h = win.titlebar_height.max(52.0);

    let model_idx = s.model_idx.get();
    let model_picker = popover(
        s.model_menu,
        button_outline(&format!("{} ▾", MODELS[model_idx].0))
            .h(30.0)
            .px(10.0)
            .on_click(move |_| s.model_menu.toggle()),
        Placement::BottomEnd,
        col().w(220.0).children(MODELS.iter().enumerate().map(|(i, (name, sub))| {
            let sel = i == model_idx;
            let hover = t.accent;
            row()
                .w_full()
                .px(8.0)
                .py(7.0)
                .gap(8.0)
                .items_center()
                .squircle(t.radius_sm().max(5.0))
                .bg(if sel { t.accent } else { Color::TRANSPARENT })
                .hover(move |v| v.bg(hover))
                .cursor(Cursor::Pointer)
                .on_click(move |_| {
                    s.model_idx.set(i);
                    s.model_menu.set(false);
                    push_toast(s, format!("Modell: {name}"));
                })
                .child(col().grow(1.0).child(text(*name).font_size(12.5).medium()).child(caption(*sub)))
                .child_if(sel, || icon(Icon::Check).icon_size(13.5).color(t.foreground))
        })),
    );

    let header = row()
        .h(header_h)
        .w_full()
        .pl(left_pad)
        .pr(16.0)
        .gap(10.0)
        .items_center()
        .drag_window()
        .child(
            icon_button_vec(Icon::List)
                .tooltip("Sidebar ein-/ausblenden (⌘B)")
                .on_click(move |_| s.sidebar_open.toggle()),
        )
        .child(
            col()
                .grow(1.0)
                .child(text(title_str).font_size(13.5).semibold().truncate())
                .child(row().gap(6.0).child(text(ws_str).mono().font_size(11.0).color(t.muted_foreground)).child(caption("· main"))),
        )
        .child(model_picker)
        .child(
            icon_button_outline(Icon::Search)
                .tooltip("Command Palette (⌘K)")
                .on_click(move |_| {
                    s.cmd_query.set(String::new());
                    s.cmd_open.set(true);
                }),
        )
        .child(
            button_outline(if show_right { "Pane aus" } else { "Diff / Ops" })
                .h(30.0)
                .px(10.0)
                .test_id("toggle-right")
                .on_click(move |_| {
                    // Breit: Spalte ein/aus. Schmal: Spalte passt nicht → als Overlay öffnen.
                    if wide { s.right_open.toggle() } else { s.right_overlay.toggle() }
                }),
        )
        .child(
            icon_button_outline(Icon::Terminal)
                .tooltip("Velt GPU-Inspector (⌘⇧I)")
                .on_click(|_| toggle_inspector()),
        );

    let messages = thread.map(|th| th.messages).unwrap_or_default();
    let stream = scroll()
        .grow(1.0)
        .w_full()
        .key(active)
        .child(
            col()
                .w_full()
                .max_w(780.0)
                .mx_auto()
                .px(24.0)
                .py(20.0)
                .gap(18.0)
                .children(messages.into_iter().map(message_view)),
        );

    let composer = col()
        .w_full()
        .max_w(780.0)
        .mx_auto()
        .px(24.0)
        .pb(18.0)
        .pt(8.0)
        .gap(8.0)
        .child(
            row()
                .gap(6.0)
                .wrap()
                .child(quick_chip(s, "Tests prüfen"))
                .child(quick_chip(s, "macOS .app Bundle bauen"))
                .child(quick_chip(s, "Delta-Update checken")),
        )
        .child(
            col()
                .w_full()
                .p(10.0)
                .gap(8.0)
                .bg(t.surface_input())
                .concentric_corners(8.0)
                .hairline(t.border)
                .shadows(t.shadow_sm())
                .child(
                    input(s.draft, "Schreib eine Aufgabe an Good Harness … (Enter zum Senden)")
                        .bg(Color::TRANSPARENT)
                        .border(0.0, Color::TRANSPARENT)
                        .shadows([Shadow::NONE, Shadow::NONE])
                        .px(4.0)
                        .w_full()
                        .test_id("composer")
                        .on_submit(move |v| send_message(s, v.to_string())),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            row()
                                .gap(6.0)
                                .items_center()
                                .child(badge_secondary(MODELS[model_idx].0))
                                .child(caption(format!(
                                    "SafeTop {:.0} pt · Ecken {:.0} pt · {:.2} ms/Frame",
                                    win.safe_area.top,
                                    win.corner_radius,
                                    cx.stats().cpu_ms
                                ))),
                        )
                        .child(
                            button_icon(Icon::ArrowRight, "Senden")
                                .h(30.0)
                                .on_click(move |_| send_message(s, s.draft.get())),
                        ),
                ),
        );

    col()
        .grow(1.0)
        .h_full()
        .child(header)
        .child(separator())
        .child(stream)
        .child(composer)
}

fn quick_chip(s: AppState, prompt: &'static str) -> Element {
    let t = theme();
    let hover = t.accent;
    row()
        .h(26.0)
        .px(10.0)
        .center()
        .rounded_full()
        .bg(t.card)
        .hairline(t.border)
        .color(t.muted_foreground)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(t.foreground))
        .cursor(Cursor::Pointer)
        .on_click(move |_| send_message(s, prompt.into()))
        .child(text(prompt).font_size(11.5).medium().nowrap())
}

fn message_view(m: Message) -> Element {
    let t = theme();
    if m.from_user {
        return row()
            .w_full()
            .justify_end()
            .child(
                col()
                    .max_w(560.0)
                    .px(15.0)
                    .py(11.0)
                    .gap(4.0)
                    .bg(t.secondary)
                    .color(t.secondary_foreground)
                    .squircle(t.radius_xl())
                    .child(body(m.body))
                    .child(row().justify_end().child(caption(m.meta))),
            );
    }
    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    stack()
                        .size(22.0, 22.0)
                        .rounded_full()
                        .bg(t.primary)
                        .center()
                        .child(icon(Icon::Sparkles).icon_size(11.5).color(t.primary_foreground)),
                )
                .child(text("Good Harness").font_size(12.5).semibold())
                .child(caption(m.meta)),
        )
        .child_if(!m.tools.is_empty(), || {
            col().gap(6.0).pl(30.0).children(m.tools.into_iter().map(|st| {
                row()
                    .w_full()
                    .px(11.0)
                    .py(7.0)
                    .gap(9.0)
                    .items_center()
                    .bg(t.card)
                    .squircle(t.radius_md())
                    .hairline(t.border)
                    .child(icon(if st.ok { Icon::CheckCircle } else { Icon::AlertTriangle }).icon_size(13.5).color(if st.ok { t.success } else { t.destructive }))
                    .child(text(st.tool).mono().font_size(11.5).semibold().color(t.foreground).nowrap())
                    .child(text(st.summary).mono().font_size(11.5).color(t.muted_foreground).truncate().grow(1.0))
                    .child(text(st.duration).mono().font_size(10.5).tabular().color(t.muted_foreground).nowrap())
            }))
        })
        .child(div().pl(30.0).child(markdown(&m.body)))
}

// ====================================================================== Right Pane (Diff / Terminal / Updates)

fn right_pane(s: AppState, win: WindowMetrics) -> Element {
    let t = theme();
    let tab = s.right_tab.get();
    let header_h = win.titlebar_height.max(52.0);

    let body_view = match tab {
        0 => diff_tab(s, t),
        1 => terminal_tab(t, win),
        _ => updates_tab(s, t, win),
    };

    col()
        .w_full()
        .h_full()
        .bg(t.sidebar)
        .child(
            row()
                .h(header_h)
                .w_full()
                .px(14.0)
                .items_center()
                .drag_window()
                .child(tabs(&["Diff", "Telemetry", "Updates"], s.right_tab).test_id("tab-telemetry")),
        )
        .child(separator())
        .child(scroll().grow(1.0).w_full().child(col().p(14.0).gap(12.0).w_full().child(body_view)))
}

fn diff_tab(s: AppState, t: Theme) -> Element {
    let lines = [
        (" ", "pub fn measure_window(w: &Window) -> WindowMetrics {"),
        ("+", "    let controls = detect_traffic_lights(&view, &win);"),
        ("+", "    let radius = detect_corner_radius(&view, &win);"),
        ("+", "    let safe = detect_safe_area_insets(&view);"),
        (" ", "    WindowMetrics { safe_area: safe, corner_radius: radius, .. }"),
        (" ", "}"),
    ];
    let git_rows = s.git_files.get();
    let ws_name = std::path::Path::new(&s.workspace_dir.get())
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("workspace")
        .to_string();
    col()
        .gap(12.0)
        .w_full()
        .child(
            row()
                .justify_between()
                .items_center()
                .child(text("macos.rs").mono().font_size(12.5).semibold())
                .child(row().gap(6.0).child(badge("+340", t.success)).child(badge("-21", t.destructive))),
        )
        .child(
            col()
                .w_full()
                .py(8.0)
                .bg(t.card)
                .squircle(t.radius_lg())
                .hairline(t.border)
                .clip()
                .children(lines.into_iter().map(|(sign, code)| {
                    let bg = match sign {
                        "+" => t.success.fade(0.11),
                        "-" => t.destructive.fade(0.11),
                        _ => Color::TRANSPARENT,
                    };
                    let fg = match sign {
                        "+" => t.success,
                        "-" => t.destructive,
                        _ => t.muted_foreground,
                    };
                    row()
                        .w_full()
                        .px(10.0)
                        .py(3.5)
                        .gap(8.0)
                        .bg(bg)
                        .child(text(sign).mono().font_size(11.5).bold().color(fg).w(10.0))
                        .child(text(code).mono().font_size(11.0).color(t.foreground).truncate())
                })),
        )
        .child(
            card()
                .p(14.0)
                .gap(7.0)
                .child(
                    row()
                        .justify_between()
                        .items_center()
                        .child(heading(format!("Git Status · {ws_name}")))
                        .child(badge_outline("Live")),
                )
                .children(git_rows.into_iter().map(|(st, path)| {
                    let c = match st.as_str() {
                        "M" | "MM" => t.warning,
                        "??" | "A" => t.success,
                        "D" => t.destructive,
                        _ => t.muted_foreground,
                    };
                    file_row(&path, &st, c)
                })),
        )
}

fn file_row(path: &str, delta: &str, c: Color) -> Element {
    row()
        .justify_between()
        .items_center()
        .child(text(path).mono().font_size(11.5).truncate().grow(1.0))
        .child(text(delta).mono().font_size(11.0).semibold().color(c).nowrap())
}

fn terminal_tab(t: Theme, win: WindowMetrics) -> Element {
    col()
        .gap(12.0)
        .w_full()
        .child(
            card()
                .p(14.0)
                .gap(10.0)
                .child(
                    row()
                        .justify_between()
                        .items_center()
                        .child(heading("GPU Durchsatz & Frame-Budget"))
                        .child(badge("202 FPS", t.success)),
                )
                .child(area_chart(
                    &[
                        ("Velt (FPS)", &[186.0, 202.0, 198.0, 205.0, 192.0, 201.0, 194.0, 208.0]),
                        ("60Hz Ziel", &[60.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0, 60.0]),
                    ],
                    &["C10", "C20", "C30", "C40", "C50", "R50", "List", "Idle"],
                    118.0,
                )),
        )
        .child(
            card()
                .p(14.0)
                .gap(10.0)
                .child(
                    row()
                        .justify_between()
                        .items_center()
                        .child(heading("Speicherbedarf im Vergleich (MB)"))
                        .child(badge_outline("M1 Mac")),
                )
                .child(donut_chart(
                    &[("Velt", 85.0), ("Tauri", 210.0), ("Electron", 480.0)],
                    98.0,
                    "Velt RAM",
                    "85 MB",
                )),
        )
        .child(
            card()
                .p(14.0)
                .gap(7.0)
                .child(row().justify_between().child(heading("macOS Fenster-Geometrie")).child(badge("Live", t.success)))
                .child(kv_line(
                    "Traffic-Lights",
                    if win.window_controls.w > 0.5 {
                        format!(
                            "x:{:.0} y:{:.0} ({:.0}×{:.0} pt)",
                            win.window_controls.x, win.window_controls.y, win.window_controls.w, win.window_controls.h
                        )
                    } else {
                        "Vollbild (ausgeblendet)".into()
                    },
                ))
                .child(kv_line("Fenster-Eckenradius", format!("{:.0} pt", win.corner_radius)))
                .child(kv_line("SafeArea / Titelleiste", format!("{:.0} / {:.0} pt", win.safe_area.top, win.titlebar_height)))
                .child(kv_line("Display / Bewegung", format!("{} Hz · {}", win.refresh_rate_hz, if win.reduce_motion { "Reduziert" } else { "Federn aktiv" }))),
        )
}

fn trigger_update_check(s: AppState) {
    if update_configured() {
        check_for_updates();
        return;
    }
    s.preview_update.set(LocalUpdatePreview::Checking);
    set_timeout(Duration::from_millis(550), move || {
        s.preview_update.set(LocalUpdatePreview::Available);
        s.update_modal.set(true);
        os::haptic();
    });
}

fn trigger_update_install(s: AppState) {
    if update_configured() {
        install_update();
        return;
    }
    s.preview_update.set(LocalUpdatePreview::Downloading(18));
    set_timeout(Duration::from_millis(260), move || s.preview_update.set(LocalUpdatePreview::Downloading(54)));
    set_timeout(Duration::from_millis(560), move || s.preview_update.set(LocalUpdatePreview::Downloading(89)));
    set_timeout(Duration::from_millis(860), move || {
        s.preview_update.set(LocalUpdatePreview::Ready);
        os::haptic();
        push_toast(s, "v0.2.0 verifiziert (Ed25519 ✓ · 342 KB Delta)");
    });
}

fn update_sidebar_strip(s: AppState) -> Element {
    let t = theme();
    let live = update_status();
    let preview = s.preview_update.get();

    let (dot_col, status_lbl, action_lbl) = match (&live, &preview) {
        (UpdateStatus::ReadyToRestart { version, .. }, _) => (t.success, format!("v{version} bereit"), "Neustart"),
        (UpdateStatus::Available { version, .. }, _) => (t.info, format!("v{version} verfügbar"), "Details"),
        (UpdateStatus::Downloading { percent, .. }, _) => (t.info, format!("Lädt Delta {percent}%"), "Status"),
        (UpdateStatus::Checking, _) => (t.warning, "Prüfe Updates …".into(), "…"),
        (_, LocalUpdatePreview::Ready) => (t.success, "v0.2.0 bereit".into(), "Neustart"),
        (_, LocalUpdatePreview::Available) => (t.info, "v0.2.0 verfügbar".into(), "Details"),
        (_, LocalUpdatePreview::Downloading(p)) => (t.info, format!("Lädt Delta {p}%"), "Status"),
        (_, LocalUpdatePreview::Checking) => (t.warning, "Prüfe Manifest …".into(), "…"),
        _ => (t.success, "v0.1.0 · Auto-Update".into(), "Update"),
    };

    row()
        .w_full()
        .justify_between()
        .items_center()
        .px(4.0)
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(div().size(7.0, 7.0).rounded_full().bg(dot_col))
                .child(text(status_lbl).font_size(11.5).color(t.muted_foreground)),
        )
        .child(
            button_ghost(action_lbl)
                .h(24.0)
                .px(8.0)
                .test_id("update-modal")
                .on_click(move |_| {
                    s.update_modal.set(true);
                }),
        )
}

fn updates_tab(s: AppState, t: Theme, _win: WindowMetrics) -> Element {
    let live = update_status();
    let preview = s.preview_update.get();
    let is_busy = matches!(live, UpdateStatus::Checking | UpdateStatus::Downloading { .. } | UpdateStatus::Verifying { .. })
        || matches!(preview, LocalUpdatePreview::Checking | LocalUpdatePreview::Downloading(_));

    let status_text = match &live {
        UpdateStatus::Idle => match &preview {
            LocalUpdatePreview::Idle => "v0.1.0 aktuell · Auto-Check bereit".into(),
            LocalUpdatePreview::Checking => "Signatur & Manifest prüfen …".into(),
            LocalUpdatePreview::Available => "v0.2.0 verfügbar (342 KB bsdiff)".into(),
            LocalUpdatePreview::Downloading(p) => format!("Lade Delta-Patch … {p}%"),
            LocalUpdatePreview::Ready => "v0.2.0 bereit zum Neustart ✓".into(),
        },
        UpdateStatus::Checking => "Prüfe Ed25519-Manifest …".into(),
        UpdateStatus::UpToDate { checked_at } => format!("Aktuell (geprüft {checked_at} UTC)"),
        UpdateStatus::Available { version, delta_bytes, .. } => {
            format!("v{version} verfügbar ({} Delta)", velt_update::format_bytes(*delta_bytes))
        }
        UpdateStatus::Downloading { percent, .. } => format!("Lade bsdiff-Delta … {percent}%"),
        UpdateStatus::Verifying { version } => format!("Prüfe SHA-256 & codesign (v{version}) …"),
        UpdateStatus::ReadyToRestart { version, saved_pct, .. } => {
            format!("v{version} bereit (-{saved_pct}% gespart)")
        }
        UpdateStatus::Error(e) => format!("Hinweis: {e}"),
    };

    col()
        .gap(12.0)
        .w_full()
        .child(
            card()
                .p(16.0)
                .gap(11.0)
                .child(card_header("Auto-Updater", "Signierte Delta-Updates über velt-update (Ed25519 + bsdiff) mit atomarem Swap & Auto-Rollback."))
                .child(separator())
                .child(kv_line("Installiert", format!("v{} (stable)", update_current_version())))
                .child(kv_line("Status", status_text))
                .child(kv_line("Delta-Engine", format!("bsdiff v{} · APFS CoW", velt_update::FORMAT)))
                .child(kv_line("Schutz", "Ed25519 + Startup-Guard".into()))
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .pt(2.0)
                        .child(
                            col()
                                .gap(1.0)
                                .child(text("Automatisch im Hintergrund laden").font_size(12.5).medium())
                                .child(caption("Lädt geprüfte Deltas lautlos vor")),
                        )
                        .child(toggle(s.auto_update)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .pt(2.0)
                        .child(
                            button_primary(if is_busy { "Prüfe …" } else { "Nach Updates suchen" })
                                .grow(1.0)
                                .disabled(is_busy)
                                .on_click(move |_| trigger_update_check(s)),
                        )
                        .child(
                            button_outline("Modal")
                                .on_click(move |_| {
                                    if matches!(s.preview_update.get(), LocalUpdatePreview::Idle) && !update_configured() {
                                        s.preview_update.set(LocalUpdatePreview::Available);
                                    }
                                    s.update_modal.set(true);
                                }),
                        ),
                ),
        )
        .child(
            card()
                .p(14.0)
                .gap(7.0)
                .child(row().justify_between().child(heading("1-Befehl Release-Pipeline")).child(badge("CLI", t.info)))
                .child(code_inline("velt keygen"))
                .child(caption("Erzeugt Ed25519-Schlüsselpaar für signierte Manifeste."))
                .child(code_inline("velt bundle --dmg"))
                .child(caption("Baut signiertes .app-Bundle & gestylten macOS .dmg-Installer."))
                .child(code_inline("velt release --prev old.app"))
                .child(caption("Erzeugt signierte bsdiff-Delta-Patches (~94 % kleiner).")),
        )
}

fn update_modal_view(s: AppState) -> Element {
    let t = theme();
    let live = update_status();
    let preview = s.preview_update.get();

    let (heading_str, desc_str, target_ver, notes_md, pct_opt, ready, delta_badge) = match &live {
        UpdateStatus::Available { version, current, notes, bundle_bytes, delta_bytes, .. } => {
            let saved = if *bundle_bytes > 0 && *delta_bytes < *bundle_bytes {
                (((bundle_bytes - delta_bytes) as f64 / *bundle_bytes as f64) * 100.0).round() as u8
            } else {
                0
            };
            (
                format!("Update verfügbar · v{version}"),
                format!("v{current} → v{version} · Ed25519-Signatur bestätigt"),
                version.clone(),
                if notes.trim().is_empty() {
                    "### Änderungen\n- Performance- & Stabilitätsverbesserungen\n- Signiertes Delta-Paket mit APFS Copy-on-Write".into()
                } else {
                    notes.clone()
                },
                None,
                false,
                format!("{} statt {} (-{saved}%)", velt_update::format_bytes(*delta_bytes), velt_update::format_bytes(*bundle_bytes)),
            )
        }
        UpdateStatus::Downloading { version, percent, done_bytes, total_bytes } => (
            format!("Lade v{version} …"),
            format!("{} / {} · bsdiff-Delta wird übertragen", velt_update::format_bytes(*done_bytes), velt_update::format_bytes(*total_bytes)),
            version.clone(),
            "### Hintergrund-Download aktiv\n- Jede Datei wird per SHA-256 gegen das signierte Manifest geprüft\n- Unveränderte Dateien werden per APFS-Clone übernommen".into(),
            Some(*percent),
            false,
            format!("{percent}% geladen"),
        ),
        UpdateStatus::ReadyToRestart { version, saved_pct, transferred_bytes } => (
            format!("v{version} ist bereit"),
            format!("Atomar installiert ({} · -{saved_pct}% gespart) · Auto-Rollback scharf", velt_update::format_bytes(*transferred_bytes)),
            version.clone(),
            "### Bereit zum Neustart\n- Das neue `.app`-Bundle liegt geprüft bereit\n- Bei einem unerwarteten Startfehler rollt Velt automatisch auf die Vorversion zurück".into(),
            Some(100),
            true,
            "Verifiziert ✓".into(),
        ),
        _ => match preview {
            LocalUpdatePreview::Downloading(p) => (
                "Lade Good Harness v0.2.0 …".into(),
                "bsdiff-Delta wird verifiziert & atomar vorbereitet".into(),
                "0.2.0".into(),
                "### Was ist neu in v0.2.0\n- **Natives Dark & Light Mode** mit seidiger OKLab-Überblendung & macOS-Sync\n- **Zero-Lag Live-Resize** über `CAMetalLayer.presentsWithTransaction`\n- **Clean Auto-Updater** mit Ed25519-Signatur & Auto-Rollback".into(),
                Some(p),
                false,
                format!("342 KB · {p}%"),
            ),
            LocalUpdatePreview::Ready => (
                "Good Harness v0.2.0 ist bereit".into(),
                "Ed25519 + SHA-256 geprüft · 342 KB statt 6,6 MB (-94 %)".into(),
                "0.2.0".into(),
                "### Atomar bereitgestellt\n- Das alte Bundle bleibt als sicheres Backup erhalten\n- Ein Klick auf **Neustart** wechselt sofort auf v0.2.0".into(),
                Some(100),
                true,
                "Signatur OK ✓".into(),
            ),
            _ => (
                "Update verfügbar · v0.2.0".into(),
                "v0.1.0 → v0.2.0 · Ed25519-Signatur & bsdiff-Delta bereit".into(),
                "0.2.0".into(),
                "### Was ist neu in v0.2.0\n- **Natives Dark & Light Mode**: synchronisiert mit macOS, seidiger OKLab-Übergang ohne Sprünge\n- **Flüssiges Live-Resizing**: 0 µs AppKit-Overhead während des Ziehens\n- **Clean Auto-Updater**: automatischer Check, bsdiff-Delta & Auto-Rollback".into(),
                None,
                false,
                "342 KB statt 6,6 MB (-94 %)".into(),
            ),
        },
    };

    let content = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(badge("Ed25519 Verifiziert", t.success))
                        .child(badge_outline(&delta_badge)),
                )
                .child(theme_switcher_width(60.0)),
        )
        .child(
            col()
                .w_full()
                .p(14.0)
                .bg(t.muted.fade(0.45))
                .squircle(t.radius_lg())
                .hairline(t.border)
                .child(markdown(&notes_md)),
        )
        .child_opt(pct_opt.map(|pct| {
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(caption(if ready { "Verifiziert & atomar vorbereitet" } else { "Lade & patche Delta …" }))
                        .child(text(format!("{pct}%")).mono().font_size(11.5).semibold().tabular()),
                )
                .child(progress(pct as f32 / 100.0))
        }))
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .px(2.0)
                .child(
                    row()
                        .gap(7.0)
                        .items_center()
                        .child(icon(Icon::CheckCircle).icon_size(14.0).color(t.success))
                        .child(text("Zukünftige Updates automatisch laden").font_size(12.5).color(t.muted_foreground)),
                )
                .child(toggle(s.auto_update)),
        );

    let footer = card_footer()
        .child(button_outline("Später").on_click(move |_| s.update_modal.set(false)))
        .child(if ready {
            button_icon(Icon::Zap, "Neustart & anwenden").on_click(move |_| {
                if update_configured() {
                    relaunch_app();
                } else {
                    s.update_modal.set(false);
                    s.preview_update.set(LocalUpdatePreview::Idle);
                    push_toast(s, format!("v{target_ver} übernommen (Demo-Neustart)"));
                }
            })
        } else {
            let busy = pct_opt.is_some();
            button_icon(Icon::ArrowRight, if busy { "Lädt …" } else { "Jetzt installieren" })
                .disabled(busy)
                .on_click(move |_| trigger_update_install(s))
        });

    dialog_with_width(s.update_modal, 550.0, &heading_str, &desc_str, content, footer)
}

fn kv_line(k: &str, v: String) -> Element {
    let t = theme();
    row()
        .justify_between()
        .child(text(k).font_size(12.0).color(t.muted_foreground))
        .child(text(v).mono().font_size(11.5).medium().color(t.foreground))
}

// ====================================================================== ⌘K Palette & Toasts

fn command_palette(s: AppState) -> Element {
    if !s.cmd_open.get() {
        return div().hidden(true);
    }
    let t = theme();
    let q = s.cmd_query.get().to_lowercase();
    let ok = |lbl: &str| q.is_empty() || lbl.to_lowercase().contains(&q);
    let mut list = col().p(6.0).gap(2.0).w_full();
    if ok("Neuer Chat erstellen") {
        list = list.child(menu_item(Some(Icon::Plus), "Neuer Chat", Some("⌘N")).on_click(move |_| {
            s.cmd_open.set(false);
            new_thread(s);
        }));
    }
    if ok("Sidebar ein ausblenden") {
        list = list.child(menu_item(Some(Icon::List), "Sidebar ein-/ausblenden", Some("⌘B")).on_click(move |_| {
            s.cmd_open.set(false);
            s.sidebar_open.toggle();
        }));
    }
    if ok("Vollbild Fullscreen umschalten") {
        list = list.child(menu_item(Some(Icon::ExternalLink), "macOS Vollbild umschalten", Some("^⌘F")).on_click(move |_| {
            s.cmd_open.set(false);
            window_action(WindowAction::ToggleFullscreen);
        }));
    }
    if ok("Updates prüfen Modal") {
        list = list.child(menu_item(Some(Icon::Zap), "Update-Modal öffnen", None).on_click(move |_| {
            s.cmd_open.set(false);
            if matches!(s.preview_update.get(), LocalUpdatePreview::Idle) && !update_configured() {
                s.preview_update.set(LocalUpdatePreview::Available);
            }
            s.update_modal.set(true);
        }));
    }
    if ok("Hell Dunkel Theme Mode wechseln") {
        list = list.child(menu_item(Some(if is_dark() { Icon::Sun } else { Icon::Moon }), "Hell / Dunkel umschalten", Some("⌘⇧L")).on_click(move |_| {
            s.cmd_open.set(false);
            set_theme_mode(if is_dark() { ThemeMode::Light } else { ThemeMode::Dark });
        }));
    }
    if ok("Inspector FPS GPU") {
        list = list.child(menu_item(Some(Icon::Terminal), "Velt Inspector öffnen", Some("⌘⇧I")).on_click(move |_| {
            s.cmd_open.set(false);
            toggle_inspector();
        }));
    }

    let box_el = col()
        .w(480.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_xl())
        .hairline(t.elevated_border())
        .shadows(t.shadow_2xl())
        .clip()
        .opaque()
        .enter(Enter { opacity: 0.0, scale: 0.96, offset: Point::new(0.0, 8.0) })
        .child(
            row()
                .h(44.0)
                .px(14.0)
                .gap(10.0)
                .items_center()
                .child(icon(Icon::Search).icon_size(14.5).color(t.muted_foreground))
                .child(
                    input(s.cmd_query, "Befehl suchen …")
                        .bg(Color::TRANSPARENT)
                        .border(0.0, Color::TRANSPARENT)
                        .shadows([Shadow::NONE, Shadow::NONE])
                        .px(0.0)
                        .grow(1.0),
                )
                .child(kbd("ESC")),
        )
        .child(separator())
        .child(list);

    viewport_portal(
        col()
            .full()
            .glass(t.overlay)
            .pt(110.0)
            .items_center()
            .opaque()
            .on_click(move |_| s.cmd_open.set(false))
            .enter(Enter::FADE)
            .child(box_el),
    )
}

fn toast_layer(s: AppState) -> Element {
    let t = theme();
    col()
        .absolute()
        .right(18.0)
        .bottom(18.0)
        .gap(8.0)
        .items_end()
        .children(s.toasts.get().into_iter().map(|(id, msg)| {
            row()
                .key(id)
                .h(40.0)
                .px(14.0)
                .gap(9.0)
                .items_center()
                .bg(t.popover)
                .color(t.popover_foreground)
                .squircle(t.radius_lg())
                .hairline(t.border)
                .shadows(t.shadow_lg())
                .enter(Enter { opacity: 0.0, scale: 0.94, offset: Point::new(0.0, 12.0) })
                .transition(Spring::SNAPPY)
                .child(icon(Icon::CheckCircle).icon_size(14.5).color(t.success))
                .child(text(msg).font_size(12.5).medium().nowrap())
        }))
}
