//! Das Test-Werkzeug selbst: Klicks, Tippen, Kürzel, virtuelle Zeit, Hintergrund-Threads,
//! Fehlermeldungen, Snapshots (in einem Temp-Ordner) und parallele Apps.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use velt_core::{Color, Signal};
use velt_testing::{__Location, SnapshotOptions, TestApp};
use velt_ui::widgets::{button_primary, input};
use velt_ui::{Element, col, div, row, text};

fn counter() -> TestApp {
    let count = Signal::new(0);
    TestApp::new(move |_cx| {
        col()
            .p(16.0)
            .gap(8.0)
            .child(text(format!("Klicks: {}", count.get())).test_id("count"))
            .child(button_primary("+1").test_id("inc").on_click(move |_| count.update(|n| *n += 1)))
    })
}

/// Panic-Meldung eines fehlschlagenden Aufrufs.
fn failure(f: impl FnOnce()) -> String {
    let err = catch_unwind(AssertUnwindSafe(f)).expect_err("sollte scheitern");
    err.downcast_ref::<String>().cloned().or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string())).unwrap()
}

/// Eigener leerer Ordner je Test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("velt-testing-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn location(dir: &Path) -> __Location {
    // Die Pfade leben bis zum Prozessende – für den Test genügt das.
    let dir: &'static str = Box::leak(dir.display().to_string().into_boxed_str());
    __Location { manifest_dir: dir, file: "ui.rs" }
}

/// CI setzt `VELT_UPDATE_SNAPSHOTS=no`: Dann legt der Snapshot-Check kein Golden an, sondern
/// meldet es als fehlend. Die Tests prüfen in dem Fall genau das und legen das Golden selbst an.
fn strict_update_mode() -> bool {
    matches!(
        std::env::var("VELT_UPDATE_SNAPSHOTS").unwrap_or_default().trim().to_ascii_lowercase().as_str(),
        "no" | "none" | "never" | "0" | "false"
    )
}

#[test]
fn klicken_und_pruefen() {
    let mut app = counter();
    app.click("#inc").click("+1");
    app.assert_text("#count", "Klicks: 2");
    let n = app.find("#count");
    assert_eq!((n.role.as_str(), n.text.as_str()), ("label", "Klicks: 2"));
    assert!(n.bounds.w > 0.0 && n.bounds.h > 0.0, "{n}");
    let b = app.find("role:button:+1");
    assert!(b.clickable);
    assert_eq!(b.test_id.as_deref(), Some("inc"));
    assert_eq!(app.find_all("role:button").len(), 1);
    assert!(app.exists("Klicks") && !app.exists("#gibt-es-nicht"));
    // Klick per Koordinate (Mitte des Buttons) wie `velt devtools click --x --y`.
    let c = b.center();
    app.click(&format!("{},{}", c.x, c.y));
    app.assert_text("#count", "Klicks: 3");
    // Script-Schritte wie bei --script.
    app.run_script("click-id inc; assert-text Klicks: 4");
    app.assert_no_errors();
}

#[test]
fn keymap_action_im_fokussierten_editor() {
    use velt_ui::{Keymap, clear_keymap, set_keymap};
    clear_keymap();
    set_keymap(Keymap::new().bind_in("editor", "mod-shift-k", "editor.kill").bind("mod-s", "file.save"));
    let name = Signal::new(String::new());
    let log = Signal::new(String::new());
    let l1 = log;
    let l2 = log;
    let mut app = TestApp::new(move |_cx| {
        col()
            .p(16.0)
            .gap(8.0)
            .key_context("editor")
            .on_action("file.save", move |_| l1.update(|s| s.push('S')))
            .on_action("editor.kill", move |_| l2.update(|s| s.push('K')))
            .child(input(name, "Name").test_id("name"))
            .child(text(format!("Aktionen: {}", log.get())).test_id("log"))
    });
    app.type_into("#name", "Ada");
    app.press("CmdOrCtrl+Shift+K");
    app.assert_text("#log", "Aktionen: K");
    app.assert_text("#name", "Ada");
    app.press("CmdOrCtrl+S");
    app.assert_text("#log", "Aktionen: KS");
    app.assert_text("#name", "Ada");
    clear_keymap();
}

#[test]
fn tippen_fuellen_und_kuerzel() {
    let name = Signal::new(String::new());
    let saved = Signal::new(String::new());
    let mut app = TestApp::new(move |_cx| {
        col()
            .p(16.0)
            .gap(8.0)
            .on_key(move |k| {
                if k.modifiers.primary() && k.is_char("s") {
                    saved.set(name.get());
                    return true;
                }
                false
            })
            .child(input(name, "Name").test_id("name"))
            .child(text(format!("Gespeichert: {}", saved.get())).test_id("saved"))
    });
    app.type_into("#name", "Ada");
    app.assert_focused("#name");
    app.type_text(" Lovelace");
    app.assert_text("#name", "Ada Lovelace");
    app.fill("#name", "Grace");
    app.assert_text("#name", "Grace");
    // ⌘S auf macOS, Strg+S sonst – `primary()` in der App.
    app.press("CmdOrCtrl+S");
    app.assert_text("#saved", "Gespeichert: Grace");
    app.press("Backspace").press("Backspace");
    app.assert_text("#name", "Gra");

    let msg = failure(|| {
        app.press("Hyper+Q");
    });
    assert!(msg.contains("press(\"Hyper+Q\")"), "{msg}");
}

#[test]
fn tippen_ohne_fokus_scheitert_verstaendlich() {
    let mut app = counter();
    let msg = failure(|| {
        app.type_text("hallo");
    });
    assert!(msg.contains("no text field focused"), "{msg}");
    assert!(msg.contains("type_into"), "{msg}");
}

#[test]
fn virtuelle_zeit() {
    let fired = Signal::new(false);
    let mut app = TestApp::new(move |_cx| {
        col()
            .child(button_primary("Start").on_click(move |_| {
                velt_ui::set_timeout(Duration::from_secs(10), move || fired.set(true));
            }))
            .child(text(if fired.get() { "fertig" } else { "läuft" }).test_id("state"))
    });
    let real = Instant::now();
    app.click("Start");
    app.wait_ms(9_000);
    app.assert_text("#state", "läuft");
    app.wait_ms(1_100);
    app.assert_text("#state", "fertig");
    assert!(real.elapsed() < Duration::from_secs(8), "10 s virtuell dauern nicht 10 s: {:?}", real.elapsed());
    // Kalender: fest auf den 15.01.2026, 12:00 UTC (plus vergangene virtuelle Zeit).
    let now = velt_core::clock::system_now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    assert!((1_768_478_400..1_768_478_400 + 60).contains(&now), "{now}");
}

#[test]
fn hintergrund_thread_mit_wake_ui() {
    let result = Signal::new(String::from("–"));
    let rx: Rc<RefCell<Option<mpsc::Receiver<String>>>> = Rc::new(RefCell::new(None));
    let rx_view = rx.clone();
    let mut app = TestApp::new(move |_cx| {
        if let Some(r) = rx_view.borrow().as_ref()
            && let Ok(v) = r.try_recv()
        {
            result.set(v);
        }
        let rx = rx_view.clone();
        col()
            .child(button_primary("Laden").on_click(move |_| {
                let (tx, r) = mpsc::channel();
                *rx.borrow_mut() = Some(r);
                velt_shell::spawn_bg(move || {
                    std::thread::sleep(Duration::from_millis(120));
                    let _ = tx.send("geladen".to_string());
                    velt_shell::wake_ui();
                });
            }))
            .child(text(format!("Ergebnis: {}", result.get())).test_id("result"))
    });
    app.click("Laden");
    app.wait_for("Ergebnis: geladen");
    app.assert_text("#result", "Ergebnis: geladen");
    let _ = rx;
}

#[test]
fn background_wake_targets_only_its_own_test_app() {
    let builds = Rc::new(Cell::new(0));
    let next = builds.clone();
    let mut other = TestApp::new(move |_| {
        next.set(next.get() + 1);
        text("Andere App").test_id("app")
    });
    other.find("#app");
    let count = builds.get();
    std::thread::spawn(|| {
        let _owner = TestApp::new(|_| div());
        let (tx, rx) = mpsc::channel();
        velt_shell::spawn_bg(move || {
            velt_shell::wake_ui();
            tx.send(()).unwrap();
        });
        rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(velt_core::wake::rebuild_pending());
    })
    .join()
    .unwrap();
    other.find("#app");
    assert_eq!(builds.get(), count);
}

#[test]
fn wait_until_queries_share_one_frame_and_respect_the_time_budget() {
    let frame = Duration::from_nanos(16_666_667);
    let running = Signal::new(false);
    let fired = Signal::new(false);
    let mut app = TestApp::new(move |_| {
        if running.get() {
            velt_ui::request_rebuild();
        }
        col().child(text(if fired.get() { "fertig" } else { "wartet" }).test_id("status"))
    });
    app.find("#status");
    running.set(true);
    velt_ui::set_timeout(frame * 4, move || fired.set(true));
    let started = velt_core::clock::now();
    assert!(!app.try_wait_until(
        |app| {
            assert!(!app.tree_text().is_empty());
            app.find("#status").text == "fertig"
        },
        3,
    ));
    assert_eq!(velt_core::clock::now() - started, frame * 3);
    assert!(!fired.get());
    app.wait_frames(1);
    assert!(fired.get());
}

#[test]
fn fehler_der_app_werden_gemeldet() {
    let mut app = TestApp::new(|_cx| {
        col().child(button_primary("Kaputt").on_click(|_| {
            let v: Vec<u8> = Vec::new();
            let _ = v[3];
        }))
    });
    app.click("Kaputt");
    let errors = app.errors();
    assert!(errors.iter().any(|e| e.contains("index out of bounds")), "{errors:?}");
    let msg = failure(|| {
        app.assert_no_errors();
    });
    assert!(msg.contains("assert_no_errors: the app reported 1 error(s)"), "{msg}");
    // Auch andere Fehlschläge zeigen die Fehler der App.
    let msg = failure(|| {
        app.click("#fehlt");
    });
    assert!(msg.contains("Errors in the app:") && msg.contains("index out of bounds"), "{msg}");
}

#[test]
fn meldungen_nennen_aehnliches_und_was_sichtbar_ist() {
    let mut app = counter();
    let msg = failure(|| {
        app.click("#incc");
    });
    assert!(msg.contains("click(\"#incc\") failed: no visible element with test_id 'incc'"), "{msg}");
    assert!(msg.contains("Similar: #inc"), "{msg}");
    assert!(msg.contains("Visible (app.tree_text()):"), "{msg}");
    assert!(msg.contains("button \"+1\" #inc"), "{msg}");

    let msg = failure(|| {
        app.assert_text("#count", "Klicks: 5");
    });
    assert!(msg.contains("shows:    \"Klicks: 0\"\n  expected: \"Klicks: 5\""), "{msg}");

    let msg = failure(|| {
        app.assert_focused("#inc");
    });
    assert!(msg.contains("focus is on: nothing"), "{msg}");

    let msg = failure(|| {
        app.wait_for("Gleich da");
    });
    assert!(msg.contains("did not appear within 5 s"), "{msg}");

    let msg = failure(|| {
        app.click("role:");
    });
    assert!(msg.contains("role missing"), "{msg}");
}

#[test]
fn baum_snapshot() {
    let dir = temp_dir("baum");
    let at = location(&dir);
    let mut app = counter();
    let golden = dir.join("snapshots/start.tree.txt");
    if strict_update_mode() {
        let msg = failure(|| app.__assert_tree_snapshot("start", at));
        assert!(msg.contains("golden missing"), "{msg}");
        let actual = dir.join("snapshots/start.tree.actual.txt");
        let text = std::fs::read_to_string(&actual).expect("actual angelegt");
        let _ = std::fs::create_dir_all(golden.parent().unwrap());
        std::fs::write(&golden, text).unwrap();
    } else {
        app.__assert_tree_snapshot("start", at);
    }
    let text = std::fs::read_to_string(&golden).expect("Golden angelegt");
    assert!(text.starts_with("window \"Velt\" 800x600\n"), "{text}");
    assert!(text.contains("label \"Klicks: 0\" #count"), "{text}");
    assert!(!text.contains('@'), "keine Koordinaten:\n{text}");
    app.__assert_tree_snapshot("start", at);

    app.click("#inc");
    let msg = failure(|| app.__assert_tree_snapshot("start", at));
    assert!(msg.contains("-   label \"Klicks: 0\" #count\n  +   label \"Klicks: 1\" #count"), "{msg}");
    assert!(dir.join("snapshots/start.tree.actual.txt").exists());
    assert!(dir.join("snapshots/.gitignore").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

fn boxes(color: Signal<Color>) -> TestApp {
    TestApp::new(move |_cx| {
        row()
            .p(20.0)
            .gap(10.0)
            .child(div().size(60.0, 40.0).bg(color.get()))
            .child(div().size(60.0, 40.0).bg(Color::BLACK))
    })
    .size(200.0, 100.0)
    .light()
}

#[test]
fn bild_snapshot() {
    if !velt_testing::gpu_available() {
        eprintln!("übersprungen: keine GPU ({:?})", velt_testing::renderer_info());
        return;
    }
    let dir = temp_dir("bild");
    let at = location(&dir);
    let color = Signal::new(Color::rgb(0.86, 0.16, 0.16));
    let mut app = boxes(color).scale(2.0);
    let img = app.screenshot();
    assert_eq!((img.width, img.height), (400, 200), "scale 2");
    let [r, g, b, _] = img.pixel(2 * 50, 2 * 40);
    assert!(r > 200 && g < 80 && b < 80, "rotes Kästchen: {r} {g} {b}");

    let opts = SnapshotOptions { per_os: false, ..Default::default() };
    let golden = dir.join("snapshots/kaesten.png");
    if strict_update_mode() {
        let msg = failure(|| app.__assert_snapshot("kaesten", &opts, at));
        assert!(msg.contains("golden missing"), "{msg}");
        let actual = dir.join("snapshots/kaesten.actual.png");
        assert!(actual.exists());
        let _ = std::fs::create_dir_all(golden.parent().unwrap());
        std::fs::copy(&actual, &golden).unwrap();
    } else {
        app.__assert_snapshot("kaesten", &opts, at);
    }
    assert!(golden.exists());
    app.__assert_snapshot("kaesten", &opts, at);

    color.set(Color::rgb(0.16, 0.16, 0.86));
    let msg = failure(|| app.__assert_snapshot("kaesten", &opts, at));
    assert!(msg.contains("image differs from the golden"), "{msg}");
    assert!(dir.join("snapshots/kaesten.actual.png").exists());
    assert!(dir.join("snapshots/kaesten.diff.png").exists());
    // Großzügige Toleranz lässt die Änderung durch.
    let loose = SnapshotOptions { max_diff_ratio: 0.2, ..opts.clone() };
    app.__assert_snapshot("kaesten", &loose, at);
    assert!(!dir.join("snapshots/kaesten.actual.png").exists(), "alte Ergebnisse aufgeräumt");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hell_dunkel_groesse_sprache() {
    let mut app = counter().size(320.0, 200.0).dark().locale("de-DE");
    assert_eq!(app.viewport(), (320.0, 200.0));
    assert!(velt_ui::is_dark());
    assert_eq!(velt_ui::i18n::locale(), "de-DE");
    app.set_dark(false);
    assert!(!velt_ui::is_dark());
    app.resize(400.0, 300.0);
    assert_eq!(app.viewport(), (400.0, 300.0));
    assert!(app.tree_text().starts_with("window \"Velt\" 400x300\n"));
}

/// `App::theme(t)` bleibt nach dem Start stehen (früher baute der Hell/Dunkel-Abgleich das
/// Standard-Theme neu), `App::theme_recipe` folgt dem Modus.
#[test]
fn app_theme_und_theme_rezept() {
    use velt_ui::Theme;
    let blau = Theme::zinc(false).with_primary("blue");
    let mut app = TestApp::from_app(velt_shell::App::new(|_cx| text("x")).theme(blau));
    app.assert_visible("x");
    assert_eq!(velt_ui::theme(), blau, "festes Theme überlebt den Start");
    app.set_dark(true);
    assert!(velt_ui::is_dark());
    app.set_dark(false);
    assert_eq!(velt_ui::theme(), blau, "zurück im eigenen Modus: wieder das eigene Theme");

    std::thread::spawn(|| {
        let app = velt_shell::App::new(|_cx| text("y")).theme_recipe(|dark| Theme::zinc(dark).with_primary("violet"));
        let mut app = TestApp::from_app(app).dark();
        app.assert_visible("y");
        assert_eq!(velt_ui::theme(), Theme::zinc(true).with_primary("violet"));
        app.set_dark(false);
        assert_eq!(velt_ui::theme(), Theme::zinc(false).with_primary("violet"));
    })
    .join()
    .unwrap();
}

#[test]
fn viele_apps_parallel() {
    let handles: Vec<_> = (1..=4)
        .map(|n| {
            std::thread::spawn(move || {
                let mut app = counter();
                for _ in 0..n {
                    app.click("#inc");
                }
                app.find("#count").text
            })
        })
        .collect();
    for (i, h) in handles.into_iter().enumerate() {
        assert_eq!(h.join().unwrap(), format!("Klicks: {}", i + 1));
    }
}

#[test]
fn from_main_sammelt_die_app_ein() {
    fn main_like() {
        let count = Signal::new(0);
        velt_shell::App::new(move |_cx| -> Element {
            col().child(button_primary(&format!("Klicks {}", count.get())).on_click(move |_| count.update(|n| *n += 1)))
        })
        .title("Meine App")
        .size(500.0, 300.0)
        .run();
    }
    let mut app = TestApp::from_main(main_like);
    app.click("Klicks 0");
    assert!(app.tree_text().starts_with("window \"Meine App\" 500x300\n"));
    app.assert_visible("Klicks 1");

    let msg = failure(|| {
        TestApp::from_main(|| {});
    });
    assert!(msg.contains("did not start an app"), "{msg}");
}

/// Zusammenspiel mit `use_resource`: Das Ergebnis kommt aus einem Hintergrund-Thread über
/// `velt_core::wake` – `wait_for` muss es abholen, ohne dass der Test echte Zeit schätzt.
/// Der Lader wartet, bis der Test „Lädt …“ gesehen hat (früher 30 ms Schlaf – auf einer
/// ausgelasteten Maschine war das Ergebnis manchmal schon vor dem ersten Blick da).
#[test]
fn use_resource_ergebnis_kommt_im_test_an() {
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = std::sync::Arc::new(std::sync::Mutex::new(go_rx));
    let mut app = TestApp::new(move |_cx| {
        let go = go_rx.clone();
        let r = velt_ui::use_resource((), move || {
            let _ = go.lock().map(|rx| rx.recv_timeout(Duration::from_secs(10)));
            Ok::<u32, String>(42)
        });
        let label = match r.get() {
            velt_ui::ResourceState::Ready(v) => format!("Wert: {v}"),
            velt_ui::ResourceState::Error(e) => format!("Fehler: {e}"),
            velt_ui::ResourceState::Loading(_) => "Lädt …".to_string(),
        };
        col().p(16.0).child(text(label))
    });
    app.assert_visible("Lädt …");
    go_tx.send(()).expect("Lader wartet");
    app.wait_for("Wert: 42");
    app.assert_gone("Lädt …");
}

/// Ein zweites Fenster: öffnet sich offscreen mit, kommt nach vorn, teilt die Signals mit dem
/// Hauptfenster und schließt sich selbst; danach geht es im Hauptfenster weiter.
#[test]
fn zweites_fenster_oeffnen_bedienen_schliessen() {
    use velt_ui::{Window, current_window, open_window};

    let name = Signal::new(String::from("Anna"));
    let mut app = TestApp::new(move |_cx| {
        col().p(16.0).child(text(format!("Hallo {}", name.get())).test_id("greeting")).child(
            button_primary("Einstellungen").on_click(move |_| {
                open_window(Window::new("Einstellungen").size(320.0, 200.0).id("settings"), move |_cx| {
                    col()
                        .p(12.0)
                        .child(input(name, "Name").test_id("name"))
                        .child(button_primary("Fertig").on_click(|_| current_window().close()))
                });
            }),
        )
    })
    .title("Haupt");
    assert_eq!(app.windows(), ["Haupt"]);

    app.click("Einstellungen");
    assert_eq!(app.windows(), ["Haupt", "Einstellungen"]);
    assert!(app.has_window("settings"));
    // Das neue Fenster ist vorn: Abfragen gelten ihm.
    assert_eq!(app.viewport(), (320.0, 200.0));
    let tree = app.tree_text();
    assert!(tree.starts_with("window \"Einstellungen\" 320x200\n"), "{tree}");
    app.fill("#name", "Bea");

    // Ein zweiter Aufruf mit derselben Kennung öffnet kein weiteres Fenster.
    app.main_window().click("Einstellungen");
    assert_eq!(app.windows().len(), 2);

    // Das Hauptfenster sieht das geteilte Signal.
    app.main_window().assert_text("#greeting", "Hallo Bea");

    app.window("settings").click("Fertig");
    assert_eq!(app.windows(), ["Haupt"]);
    assert!(!app.has_window("settings"));
    app.assert_text("#greeting", "Hallo Bea");

    let msg = failure(|| {
        app.window("settings");
    });
    assert!(msg.contains("no open window 'settings'") && msg.contains("Haupt"), "{msg}");
}

/// „Ein Pausenfenster je Bildschirm, immer oben“ (wie eine Pausen-App): Tests sehen gedachte
/// Bildschirme statt der des Rechners, und „immer oben“ ist abfragbar.
#[test]
fn ein_fenster_je_bildschirm_immer_oben() {
    thread_local! {
        static OPENED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }
    use velt_core::Rect;
    use velt_shell::os::{self, Monitor};
    use velt_ui::{Window, WindowHandle, current_window, open_window};

    let mut app = TestApp::new(|_cx| {
        col().child(text(format!("{} Bildschirme", os::monitors().len())).test_id("count")).child(
            button_primary("Pause").on_click(|_| {
                for (i, m) in os::monitors().iter().enumerate() {
                    let w = Window::new(format!("Pause {}", i + 1))
                        .on_open(|w| OPENED.with(|o| o.borrow_mut().push(w.index())))
                        .monitor(i)
                        .centered()
                        .size(m.work_area.w / 2.0, 300.0)
                        .always_on_top(true)
                        .skip_taskbar(true);
                    open_window(w, |_cx| button_primary("Weiter").on_click(|_| current_window().close()));
                }
            }),
        )
    })
    .title("Haupt");
    app.assert_text("#count", "1 Bildschirme");
    assert_eq!(os::monitors()[0].bounds, Rect::new(0.0, 0.0, 1920.0, 1080.0));

    let work = Rect::new(0.0, 0.0, 1920.0, 1040.0);
    let right = Rect::new(1920.0, 0.0, 2560.0, 1440.0);
    let mut app = app
        .monitors(vec![Monitor::new(Rect::new(0.0, 0.0, 1920.0, 1080.0), work, 1.0), Monitor::new(right, right, 1.5)]);
    assert!(os::monitors()[0].primary && !os::monitors()[1].primary);
    app.click("Pause");
    assert_eq!(app.windows(), ["Haupt", "Pause 1", "Pause 2"]);
    // `on_open` lief für beide (nach ihrem ersten Frame), ohne nativen Griff.
    assert_eq!(OPENED.with(|o| o.borrow().len()), 2);
    assert!(WindowHandle::MAIN.raw_window_handle().is_none());
    // Das zuletzt geöffnete ist vorn: halb so breit wie sein Bildschirm, immer oben.
    assert_eq!(app.viewport(), (1280.0, 300.0));
    assert!(app.is_always_on_top());
    assert!(!app.main_window().is_always_on_top());
    WindowHandle::MAIN.set_always_on_top(true);
    assert!(app.is_always_on_top());
    app.window("Pause 1").click("Weiter");
    app.window("Pause 2").click("Weiter");
    assert_eq!(app.windows(), ["Haupt"]);
}

/// `App::on_open` und `App::always_on_top` gelten auch im Test: der Rückruf läuft nach dem ersten
/// Frame im Kontext des Hauptfensters.
#[test]
fn app_on_open_und_immer_oben() {
    use velt_shell::App;
    use velt_ui::{WindowHandle, current_window};

    let opened = Rc::new(Cell::new(None));
    let seen = opened.clone();
    let app = App::new(|_cx| text("Hallo"))
        .always_on_top(true)
        .centered()
        .on_open(move |w| seen.set(Some((w, current_window()))));
    let mut app = TestApp::from_app(app);
    app.assert_text("Hallo", "Hallo");
    assert_eq!(opened.get(), Some((WindowHandle::MAIN, WindowHandle::MAIN)));
    assert!(app.is_always_on_top());
}

/// Automatischer Barrierefreiheits-Audit: findet fehlende Namen und akzeptiert behobene.
#[test]
fn accessibility_audit_finds_missing_names() {
    let labelled = Signal::new(false);
    let mut app = TestApp::new(move |_cx| {
        let mut area = row().size(48.0, 32.0).on_click(|_| {}).test_id("area");
        if labelled.get() {
            area = area.aria_label("Aktion");
        }
        col().p(12.0).child(area)
    });
    let issues = app.a11y_issues();
    assert!(issues.iter().any(|i| i.contains("button") && i.contains("name")), "{issues:?}");
    let msg = failure(|| {
        app.assert_accessibility();
    });
    assert!(msg.contains("no accessible name"), "{msg}");
    labelled.set(true);
    app.assert_accessibility();
    assert!(app.a11y_issues().is_empty());
}
