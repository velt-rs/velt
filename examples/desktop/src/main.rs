//! Desktop-Integration in einer App: Tray-Symbol mit Menü, Mitteilungen, globales Tastenkürzel,
//! native Dialoge, gemerkter Fensterzustand, Single-Instance, Deep Links, Autostart und weitere
//! Fenster.
//!
//! `cargo run -p desktop`, dann zum Ausprobieren:
//! - zweiter Start `cargo run -p desktop -- --hallo welt`: die Argumente landen im ersten Fenster,
//!   der zweite Prozess endet sofort
//! - Deep Link `veltdemo://notiz/42` (Windows/Linux nach dem ersten Start registriert; macOS nur
//!   als Bundle mit `CFBundleURLTypes`, siehe Guide-Kapitel 16) – oder als Argument:
//!   `cargo run -p desktop -- veltdemo://notiz/42`
//! - ⌘⇧K bzw. Strg+Umschalt+K holt das Fenster aus jedem Programm nach vorn
//! - Schließen versteckt das Fenster nur; zurück über das Tray-Symbol (macOS: auch das Dock),
//!   beenden über dessen Menü oder von der Kommandozeile: `cargo run -p desktop -- --quit`
//!   (`--notify` schickt eine Mitteilung aus der laufenden Instanz)
//! - `cargo run -p desktop -- --autostart` startet wie beim Anmelden: nur das Tray-Symbol
//! - „Einstellungen …“ öffnet ein zweites Fenster (höchstens eins; seine Position merkt es sich
//!   wie das Hauptfenster), „Neue Notiz“ beliebig viele. Sie teilen sich die Signals mit dem
//!   Hauptfenster und schließen sich selbst; das Verstecken des Hauptfensters lässt sie offen.
//!
//! Alle Ereignisse stehen auch im Terminal.

use velt::prelude::*;

const TRAY_PNG: &[u8] = include_bytes!("../assets/tray.png");
const SHORTCUT: &str = "CmdOrCtrl+Shift+K";

fn main() {
    let log = Signal::new(Vec::<String>::new());
    let autostart = Signal::new(false);
    let notes = Signal::new(Vec::<WindowHandle>::new());
    let add = move |line: String| {
        println!("desktop: {line}");
        log.update(|l| {
            l.insert(0, line);
            l.truncate(10);
        })
    };

    // Die App-ID zuerst: Autostart-Eintrag, URL-Schema und Fensterzustand hängen an ihr.
    let app = App::new(move |_cx| view(log, autostart, notes, add)).app_id("rs.velt.desktop-demo");
    autostart.set(os::autostart_enabled());
    if os::autostarted() {
        add("Vom Autostart gestartet".into());
    }
    // Windows/Linux: Schema bei jedem Start eintragen (zeigt so immer auf den aktuellen Pfad).
    // macOS: steht im Info.plist des Bundles – ohne Bundle kommt hier der Hinweis.
    match os::register_url_scheme("veltdemo") {
        Ok(()) => add("URL-Schema veltdemo:// registriert".into()),
        Err(e) => add(format!("Deep Links: {e}")),
    }

    let tray_menu = os::TrayMenu::new()
        .item("Fenster zeigen", os::show_window)
        .item("Mitteilung senden", move || notify(add))
        .check("Beim Anmelden starten", autostart.get(), move |on| toggle_autostart(autostart, on, add))
        .separator()
        .item("Beenden", os::quit);

    app.title("Velt Desktop")
        .size(720.0, 640.0)
        .min_size(520.0, 420.0)
        .remember_window_state()
        .hide_on_close(true)
        // Beim Anmelden gestartet: nur das Tray-Symbol, das Fenster bleibt versteckt.
        .start_hidden(os::autostarted())
        .tray(os::Tray::new().icon(TRAY_PNG).template(true).tooltip("Velt Desktop").menu(tray_menu))
        .single_instance(move |args| {
            add(format!("Zweiter Start: {args:?}"));
            // Die laufende Instanz von der Kommandozeile aus steuern.
            if args.iter().any(|a| a == "--notify") {
                notify(add);
            }
            if args.iter().any(|a| a == "--quit") {
                os::quit();
            }
        })
        .on_open_url(move |url| add(format!("Deep Link: {url}")))
        .global_shortcut(SHORTCUT, move || {
            os::show_window();
            add(format!("{SHORTCUT} gedrückt"));
        })
        .run();
}

fn notify(add: impl Fn(String) + Copy + 'static) {
    let shown = os::Notification::new("Velt Desktop")
        .body("Hallo aus der Mitteilungszentrale")
        .action("Antworten", move || add("Mitteilung: Aktion „Antworten“".into()))
        .on_click(move || add("Mitteilung angeklickt".into()))
        .show();
    if let Err(e) = shown {
        add(format!("Mitteilung: {e}"));
    }
}

fn toggle_autostart(autostart: Signal<bool>, on: bool, add: impl Fn(String)) {
    match os::set_autostart(on) {
        Ok(()) => {
            autostart.set(on);
            add(format!("Autostart {}", if on { "an" } else { "aus" }));
        }
        Err(e) => add(format!("Autostart: {e}")),
    }
}

// ---------------------------------------------------------------------- weitere Fenster

/// Einstellungen: höchstens ein Fenster (`id`), feste Größe; mit `remember_window_state()` merkt
/// es sich seine Position wie das Hauptfenster.
fn open_settings(autostart: Signal<bool>, add: impl Fn(String) + Copy + 'static) {
    let settings = Window::new("Einstellungen").size(440.0, 330.0).resizable(false).id("settings");
    open_window(settings, move |_cx| settings_view(autostart, add));
}

fn settings_view(autostart: Signal<bool>, add: impl Fn(String) + Copy + 'static) -> Element {
    let mode = theme_mode();
    let pick = move |label: &str, m: ThemeMode| {
        let b = if mode == m { button_primary(label) } else { button_outline(label) };
        b.on_click(move |_| set_theme_mode(m))
    };
    vstack![
        titlebar_spacer(),
        col().tw("w-full flex-1 px-6 pb-6 gap-4").children(vec![
            card_header("Einstellungen", "Ein zweites Fenster – dieselben Signals wie das Hauptfenster."),
            field_label("Erscheinungsbild"),
            hstack![pick("Hell", ThemeMode::Light), pick("Dunkel", ThemeMode::Dark), pick("System", ThemeMode::System)]
                .gap(8.0),
            field_label("Beim Anmelden"),
            hstack![
                button_outline(if autostart.get() { "Autostart aus" } else { "Autostart an" })
                    .test_id("settings-autostart")
                    .on_click(move |_| toggle_autostart(autostart, !autostart.get(), add))
            ],
            spacer(),
            hstack![spacer(), button_primary("Fertig").test_id("settings-done").on_click(|_| current_window().close())],
        ]),
    ]
    .tw("w-full h-full bg-background")
}

/// Eine Notiz je Fenster: eigener Hook-Zustand (`use_state`), eigener Fokus, eigener Titel.
fn open_note(notes: Signal<Vec<WindowHandle>>, add: impl Fn(String) + Copy + 'static) {
    let n = notes.get().len() + 1;
    let note = Window::new(format!("Notiz {n}")).size(380.0, 300.0).min_size(300.0, 220.0);
    let handle = open_window(note, move |_cx| note_view(n));
    notes.update(|v| v.push(handle));
    add(format!("Notiz {n} geöffnet (Fenster #{})", handle.index()));
}

fn note_view(n: usize) -> Element {
    let body = use_state(String::new);
    let chars = body.get().chars().count();
    vstack![
        titlebar_spacer(),
        col().tw("w-full flex-1 px-5 pb-5 gap-3").children(vec![
            textarea(body, &format!("Notiz {n} …")).test_id("note-body").tw("flex-1"),
            hstack![
                muted(format!("{chars} Zeichen")),
                spacer(),
                button_outline("Als Titel").on_click(move |_| {
                    let first = body.get().lines().next().unwrap_or_default().trim().to_string();
                    current_window().set_title(if first.is_empty() { format!("Notiz {n}") } else { first });
                }),
                button_primary("Schließen").on_click(|_| current_window().close()),
            ]
            .gap(8.0),
        ]),
    ]
    .tw("w-full h-full bg-background")
}

fn view(
    log: Signal<Vec<String>>,
    autostart: Signal<bool>,
    notes: Signal<Vec<WindowHandle>>,
    add: impl Fn(String) + Copy + 'static,
) -> Element {
    let files = hstack![
        button_outline("Datei öffnen …").test_id("open").on_click(move |_| {
            let picked = os::FileDialog::new()
                .title("Bilder oder Texte wählen")
                .filter("Bilder", &["png", "jpg"])
                .filter("Text", &["txt", "md"])
                .pick_files();
            add(format!("Gewählt: {picked:?}"));
        }),
        button_outline("Ordner …").on_click(move |_| add(format!("Ordner: {:?}", os::pick_folder("Ordner wählen")))),
        button_outline("Speichern unter …").on_click(move |_| {
            let target = os::FileDialog::new().filter("Text", &["txt"]).file_name("notiz.txt").save_file();
            add(format!("Speichern: {target:?}"));
        }),
    ]
    .gap(8.0);
    let messages = hstack![
        button_outline("Meldung").on_click(move |_| {
            os::MessageDialog::new("Velt Desktop", "Alles gespeichert.").kind(os::MessageKind::Info).show();
            add("Meldung geschlossen".into());
        }),
        button_outline("Bestätigen").on_click(move |_| {
            let ok = os::confirm("Entwurf löschen?", "Das lässt sich nicht rückgängig machen.");
            add(format!("Bestätigen: {ok}"));
        }),
        button_outline("Ja/Nein")
            .on_click(move |_| add(format!("Frage: {}", os::ask("Velt Desktop", "Gefällt dir das?")))),
    ]
    .gap(8.0);
    let system = hstack![
        button_primary("Mitteilung senden").test_id("notify").on_click(move |_| notify(add)),
        button_outline(if autostart.get() { "Autostart aus" } else { "Autostart an" })
            .on_click(move |_| toggle_autostart(autostart, !autostart.get(), add)),
        button_ghost("Fenster verstecken").on_click(|_| os::hide_window()),
    ]
    .gap(8.0);
    // `is_open()` ist in Views immer aktuell: Öffnen und Schließen bauen alle Views neu.
    let open_notes = notes.get().into_iter().filter(|h| h.is_open()).count();
    let windows = hstack![
        button_outline("Einstellungen …").test_id("open-settings").on_click(move |_| open_settings(autostart, add)),
        button_outline("Neue Notiz").test_id("new-note").on_click(move |_| open_note(notes, add)),
        button_ghost("Notizen schließen").on_click(move |_| notes.get().into_iter().for_each(WindowHandle::close)),
        muted(format!("{open_notes} offen")),
    ]
    .gap(8.0);

    let entries = log.get();
    let log_lines = col().gap(4.0).children(if entries.is_empty() {
        vec![muted("Noch nichts passiert – probiere die Knöpfe, das Tray-Menü oder einen zweiten Start.")]
    } else {
        entries.into_iter().map(|l| text(l).font_size(13.0)).collect()
    });

    vstack![
        titlebar_spacer(),
        col().tw("w-full flex-1 p-6 gap-4").children(vec![
            card_header(
                "Desktop-Integration",
                &format!("App-ID {} · globales Kürzel {SHORTCUT} · Schließen versteckt ins Tray", os::app_id()),
            ),
            field_label("Dialoge"),
            files,
            messages,
            field_label("System"),
            system,
            field_label("Fenster"),
            windows,
            separator(),
            field_label("Ereignisse"),
            log_lines,
        ]),
    ]
    .tw("w-full h-full bg-background")
}
