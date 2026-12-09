//! Headless-Modus: rendert ohne Fenster in ein PNG, dumpt den JSON-UI-Baum für KI-Agents
//! (`--dump-tree`) und prüft automatische Script-Schritte inkl. Assertions (`--script`).
//!
//! ```text
//! good-harness --dump-tree tree.json --script "assert-id new-chat; click-id update-modal; wait 10; assert-text Ed25519"
//! good-harness --screenshot out.png --size 1360x860 --script "theme light; wait 15"
//! good-harness --script @ui-test.txt        # Script aus Datei (Zeilen oder `;`, `#` = Kommentar)
//! ```
//!
//! Das ganze Script wird **vor** dem ersten Frame geprüft. Exit-Codes (für CI):
//! - `0` alles bestanden
//! - `1` eine Prüfung ist fehlgeschlagen (`assert-*`, `click-id`/`click-text` ohne Treffer)
//! - `2` Script- oder Aufruffehler (unbekannter Schritt, falsche Argumente) – nichts ausgeführt

use std::time::Instant;
use velt_core::{Point, Size};
use velt_render::{Renderer, Scene, wgpu};
use velt_text::TextSystem;
use velt_ui::{Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, ThemeMode, Ui, WindowMetrics};

use crate::View;

/// Exit-Code: eine Prüfung im Script ist fehlgeschlagen.
const EXIT_ASSERT_FAILED: i32 = 1;
/// Exit-Code: Script oder Aufruf ungültig (nichts wurde ausgeführt).
const EXIT_SCRIPT_ERROR: i32 = 2;

pub(crate) struct Options {
    pub path: Option<String>,
    pub dump_tree: Option<String>,
    pub size: (f32, f32),
    pub scale: f32,
    pub frames: u32,
    pub script: String,
    pub inspector: bool,
    pub fullscreen: bool,
    /// `--locale de-DE`: Sprache festnageln (sonst Systemsprache).
    pub locale: Option<String>,
}

/// Aufruffehler im Headless-Modus: melden und mit Exit-Code 2 beenden.
fn usage_error(msg: &str) -> ! {
    eprintln!("velt headless: {msg}");
    eprintln!("velt headless: FEHLER – ungültiger Aufruf, nichts ausgeführt (Exit-Code {EXIT_SCRIPT_ERROR})");
    std::process::exit(EXIT_SCRIPT_ERROR);
}

impl Options {
    pub fn from_args() -> Option<Options> {
        let args: Vec<String> = std::env::args().collect();
        Options::parse(&args).unwrap_or_else(|e| usage_error(&e))
    }

    /// `Ok(None)` = kein Headless-Aufruf; `Err` = Headless gewollt, aber Argumente kaputt.
    fn parse(args: &[String]) -> Result<Option<Options>, String> {
        let get = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
        let path = get("--screenshot");
        let dump_tree = args
            .iter()
            .position(|a| a == "--dump-tree")
            .map(|i| args.get(i + 1).filter(|s| !s.starts_with("--")).cloned().unwrap_or_else(|| "-".into()));
        let has_script = args.iter().any(|a| a == "--script");
        if path.is_none() && dump_tree.is_none() && !has_script {
            return Ok(None);
        }
        let script = match get("--script") {
            None if has_script => {
                return Err("`--script` braucht ein Script, z. B. --script \"assert-id btn; click-id btn\"".into());
            }
            None => String::new(),
            Some(s) => match s.strip_prefix('@') {
                Some(file) => {
                    std::fs::read_to_string(file).map_err(|e| format!("Script-Datei '{file}' nicht lesbar: {e}"))?
                }
                None => s,
            },
        };
        let size = match get("--size") {
            None => (1280.0, 820.0),
            Some(s) => s
                .split_once('x')
                .and_then(|(w, h)| Some((w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?)))
                .filter(|(w, h)| w.is_finite() && h.is_finite() && *w >= 1.0 && *h >= 1.0)
                .ok_or_else(|| format!("`--size {s}` ungültig – erwartet <breite>x<höhe>, z. B. 1280x820"))?,
        };
        let scale = match get("--scale") {
            None => 2.0,
            Some(s) => s
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.0 && *v <= 8.0)
                .ok_or_else(|| format!("`--scale {s}` ungültig – erwartet eine Zahl wie 1 oder 2"))?,
        };
        // GPU-Texturen sind auf 8192 px je Kante begrenzt – lieber klar melden als in wgpu abstürzen.
        let (pw, ph) = (size.0 * scale, size.1 * scale);
        if pw > 8192.0 || ph > 8192.0 {
            return Err(format!(
                "`--size {}x{}` mit `--scale {scale}` ergibt {pw:.0}×{ph:.0} Pixel – höchstens 8192 je Kante \
                 (kleinere Größe oder `--scale 1`)",
                size.0, size.1
            ));
        }
        let default_frames = if path.is_some() { 90 } else { 4 };
        let frames = match get("--frames") {
            None => default_frames,
            Some(s) => {
                s.parse::<u32>().map_err(|_| format!("`--frames {s}` ungültig – erwartet eine ganze Zahl ≥ 0"))?
            }
        };
        Ok(Some(Options {
            path,
            dump_tree,
            size,
            scale,
            frames,
            script,
            inspector: args.iter().any(|a| a == "--inspector"),
            fullscreen: args.iter().any(|a| a == "--fullscreen"),
            locale: get("--locale"),
        }))
    }
}

// ====================================================================== Script-Parser

/// Alle bekannten Schritte mit Kurzhilfe (für Fehlermeldungen und Vorschläge).
const STEPS: &[(&str, &str)] = &[
    ("move", "move <x> <y>"),
    ("click", "click <x> <y>"),
    ("click-id", "click-id <test-id>"),
    ("click-text", "click-text <text>"),
    ("right-click", "right-click <x> <y>"),
    ("right-click-id", "right-click-id <test-id>"),
    ("right-click-text", "right-click-text <text>"),
    ("assert-id", "assert-id <test-id>"),
    ("assert-text", "assert-text <text>"),
    ("resize", "resize <breite> <höhe>"),
    ("theme", "theme light|dark|system"),
    ("drag", "drag <x1> <y1> <x2> <y2>"),
    ("scroll", "scroll <x> <y> <dy>"),
    ("wheel", "wheel <x> <y> <dy>"),
    ("key", "key <taste> [shift+ctrl+alt+cmd]"),
    ("type", "type <text>"),
    ("wait", "wait <frames> | wait <n>ms | wait <n>s"),
];

/// Benannte Tasten für `key` (daneben geht jedes einzelne Zeichen, z. B. `key s cmd`).
const KEY_NAMES: &[&str] = &[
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

const MODIFIER_NAMES: &[&str] = &["shift", "ctrl", "alt", "cmd"];

#[derive(Clone, Debug, PartialEq)]
enum Action {
    Move(f32, f32),
    Click(f32, f32),
    ClickId(String),
    ClickText(String),
    RightClick(f32, f32),
    RightClickId(String),
    RightClickText(String),
    AssertId(String),
    AssertText(String),
    Resize(f32, f32),
    Theme(ThemeMode),
    Drag(f32, f32, f32, f32),
    Scroll(f32, f32, f32),
    Wheel(f32, f32, f32),
    Key(String, String),
    Type(String),
    Wait(u32),
    /// Echtzeit warten (Timer, Tooltips, Hover-Verzögerungen) – Frames laufen weiter.
    WaitMs(u32),
}

/// Ein geprüfter Schritt mit Herkunft (für Meldungen).
#[derive(Clone, Debug, PartialEq)]
struct Step {
    action: Action,
    /// 1-basiert: Zeile im Script.
    line: usize,
    /// 1-basiert: laufende Nummer des Schritts.
    index: usize,
    src: String,
}

#[derive(Clone, Debug, PartialEq)]
struct ScriptError {
    line: usize,
    index: usize,
    src: String,
    msg: String,
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Zeile {}, Schritt {} (`{}`): {}", self.line, self.index, self.src, self.msg)
    }
}

/// Prüft das ganze Script, bevor irgendetwas ausgeführt wird. Schritte sind durch `;` oder
/// Zeilenumbrüche getrennt; Zeilen, die mit `#` beginnen, sind Kommentare.
/// Liefert *alle* Fehler auf einmal, damit man sie in einem Durchgang beheben kann.
fn parse_script(src: &str) -> Result<Vec<Step>, Vec<ScriptError>> {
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
                Ok(action) => steps.push(Step { action, line: li + 1, index, src: raw.to_string() }),
                Err(msg) => errors.push(ScriptError { line: li + 1, index, src: raw.to_string(), msg }),
            }
        }
    }
    if errors.is_empty() { Ok(steps) } else { Err(errors) }
}

fn usage(cmd: &str) -> &'static str {
    STEPS.iter().find(|(n, _)| *n == cmd).map(|(_, u)| *u).unwrap_or("")
}

fn parse_step(raw: &str) -> Result<Action, String> {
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
    Ok(match cmd {
        "move" => {
            let v = nums(2)?;
            Action::Move(v[0], v[1])
        }
        "click" => {
            let v = nums(2)?;
            Action::Click(v[0], v[1])
        }
        "click-id" => Action::ClickId(text()?),
        "click-text" => Action::ClickText(text()?),
        "right-click" => {
            let v = nums(2)?;
            Action::RightClick(v[0], v[1])
        }
        "right-click-id" => Action::RightClickId(text()?),
        "right-click-text" => Action::RightClickText(text()?),
        "assert-id" => Action::AssertId(text()?),
        "assert-text" => Action::AssertText(text()?),
        "resize" => {
            let v = nums(2)?;
            if v[0] <= 0.0 || v[1] <= 0.0 {
                return Err(format!("Größe muss positiv sein – Aufbau: {}", usage(cmd)));
            }
            Action::Resize(v[0], v[1])
        }
        "theme" => match args.as_slice() {
            ["light" | "hell"] => Action::Theme(ThemeMode::Light),
            ["dark" | "dunkel"] => Action::Theme(ThemeMode::Dark),
            ["system" | "auto"] => Action::Theme(ThemeMode::System),
            _ => return Err(format!("erwartet light, dark oder system – Aufbau: {}", usage(cmd))),
        },
        "drag" => {
            let v = nums(4)?;
            Action::Drag(v[0], v[1], v[2], v[3])
        }
        "scroll" => {
            let v = nums(3)?;
            Action::Scroll(v[0], v[1], v[2])
        }
        "wheel" => {
            let v = nums(3)?;
            Action::Wheel(v[0], v[1], v[2])
        }
        "key" => {
            let (name, mods) = match args.as_slice() {
                [name] => (*name, ""),
                [name, mods] => (*name, *mods),
                _ => return Err(format!("erwartet Taste und optional Modifier – Aufbau: {}", usage(cmd))),
            };
            if !KEY_NAMES.contains(&name) && name.chars().count() != 1 {
                let hint = closest(name, KEY_NAMES.iter().copied())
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
            Action::Key(name.to_string(), mods.to_string())
        }
        "type" => {
            if rest.is_empty() {
                return Err(format!("Text fehlt – Aufbau: {}", usage(cmd)));
            }
            Action::Type(rest.to_string())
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
                Action::WaitMs((v * scale).round() as u32)
            }
            [n] => Action::Wait(
                n.parse::<u32>().map_err(|_| format!("'{n}' ist keine ganze Zahl ≥ 0 – Aufbau: {}", usage(cmd)))?,
            ),
            _ => return Err(format!("erwartet genau eine Frame-Anzahl – Aufbau: {}", usage(cmd))),
        },
        other => {
            let hint = closest(other, STEPS.iter().map(|(n, _)| *n))
                .map(|n| format!(" – meintest du `{n}`?"))
                .unwrap_or_default();
            let all: Vec<&str> = STEPS.iter().map(|(n, _)| *n).collect();
            return Err(format!("unbekannter Schritt '{other}'{hint} (bekannt: {})", all.join(", ")));
        }
    })
}

/// Ähnlichster bekannter Name (Tippfehler, vertauschte Buchstaben), falls nah genug dran.
fn closest<'a>(word: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let w = word.to_lowercase();
    candidates
        .map(|c| (edit_distance(&w, c), c))
        .filter(|(d, c)| *d <= 2.max(c.chars().count() / 3))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

/// Editierdistanz mit Vertauschungen (Damerau–Levenshtein, „optimal string alignment“):
/// `assret-id` → `assert-id` kostet 1.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}

fn key_event(name: &str, mods: &str) -> KeyEvent {
    let modifiers = Modifiers {
        shift: mods.contains("shift"),
        ctrl: mods.contains("ctrl"),
        alt: mods.contains("alt"),
        cmd: mods.contains("cmd"),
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

/// Ergebnis eines Laufs (für die Schlusszeile).
struct Outcome {
    total: usize,
    done: usize,
    checks: usize,
    failure: Option<(Step, String)>,
}

impl Outcome {
    fn summary(&self) -> String {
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

pub(crate) fn run(mut view: View, o: Options) {
    // Erst das ganze Script prüfen – kein Frame, keine GPU, solange etwas nicht stimmt.
    let steps = match parse_script(&o.script) {
        Ok(steps) => steps,
        Err(errors) => {
            for e in &errors {
                eprintln!("velt headless: Script-Fehler in {e}");
            }
            eprintln!(
                "velt headless: FEHLER – Script ungültig ({} Fehler), nichts ausgeführt (Exit-Code {EXIT_SCRIPT_ERROR})",
                errors.len()
            );
            std::process::exit(EXIT_SCRIPT_ERROR);
        }
    };

    let t0 = Instant::now();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("GPU");
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("Device");
    let mut renderer = Renderer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    let mut ui = Ui::new(TextSystem::new());
    ui.fixed_dt = Some(1.0 / 120.0);
    ui.inspector = o.inspector;
    let mut metrics = WindowMetrics::macos_default(velt_ui::is_dark());
    if o.fullscreen {
        metrics.fullscreen = true;
        metrics.window_controls = velt_core::Rect::ZERO;
        metrics.safe_area = velt_core::Edges::ZERO;
        metrics.corner_radius = 0.0;
        metrics.titlebar_height = 0.0;
    }
    ui.set_window_metrics(metrics);
    ui.set_viewport(Size::new(o.size.0, o.size.1), o.scale);
    let mut scene = Scene::new();

    let (mut w, mut h) = ((o.size.0 * o.scale) as u32, (o.size.1 * o.scale) as u32);
    let make_target = |dev: &wgpu::Device, tw: u32, th: u32| {
        let tex = dev.create_texture(&wgpu::TextureDescriptor {
            label: Some("velt-headless-target"),
            size: wgpu::Extent3d { width: tw.max(1), height: th.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        tex.create_view(&wgpu::TextureViewDescriptor::default())
    };
    let mut target_view = make_target(&device, w, h);
    let mut first = true;
    // `VELT_BENCH=1`: jeden Frame messen (Thread-CPU), am Ende Statistik + `velt-bench:`-Zeile.
    let mut bench = crate::Bench::from_env().map(crate::Bench::headless);

    let mut step_frame =
        |ui: &mut Ui, scene: &mut Scene, renderer: &mut Renderer, tv: &wgpu::TextureView, pw: u32, ph: u32| {
            let cpu0 = crate::perf::thread_cpu_us();
            if bench.as_ref().is_some_and(|b| b.rebuild) {
                velt_core::mark_dirty();
            }
            ui.frame(&mut *view, scene, &mut renderer.atlas);
            if renderer.atlas.take_overflow() {
                renderer.atlas.clear();
            }
            let t = Instant::now();
            let stats = renderer.render(scene, tv, pw, ph);
            ui.report_render(stats, t.elapsed().as_micros() as u32);
            if let Some(b) = &mut bench {
                b.record(*ui.stats(), 0, crate::perf::thread_cpu_us().saturating_sub(cpu0) as u32);
                // GPU nicht davonlaufen lassen (außerhalb der Messung): wie VSync im Fenster.
                let _ = device.poll(wgpu::PollType::wait_indefinitely());
            }
            if first {
                first = false;
                ui.set_startup_ms(t0.elapsed().as_secs_f32() * 1000.0);
            }
        };

    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);

    let mut outcome = Outcome { total: steps.len(), done: 0, checks: 0, failure: None };
    for step in &steps {
        // Klick auf einen Punkt: hin, drücken, loslassen – je mit einem Frame dazwischen.
        macro_rules! click_at {
            ($p:expr) => {
                click_at!($p, MouseButton::Left)
            };
            ($p:expr, $button:expr) => {{
                ui.pointer_move($p);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_down($button);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_up($button);
            }};
        }
        let failed: Option<String> = match &step.action {
            Action::Move(x, y) => {
                ui.pointer_move(Point::new(*x, *y));
                None
            }
            Action::Click(x, y) => {
                click_at!(Point::new(*x, *y));
                None
            }
            Action::ClickId(tid) => match ui.find_by_test_id(tid) {
                Some(rect) => {
                    outcome.checks += 1;
                    click_at!(rect.center());
                    None
                }
                None => Some(format!("click-id '{tid}' nicht gefunden")),
            },
            Action::ClickText(needle) => match ui.find_by_text(needle) {
                Some(rect) => {
                    outcome.checks += 1;
                    click_at!(rect.center());
                    None
                }
                None => Some(format!("click-text '{needle}' nicht gefunden")),
            },
            Action::RightClick(x, y) => {
                click_at!(Point::new(*x, *y), MouseButton::Right);
                None
            }
            Action::RightClickId(tid) => match ui.find_by_test_id(tid) {
                Some(rect) => {
                    outcome.checks += 1;
                    click_at!(rect.center(), MouseButton::Right);
                    None
                }
                None => Some(format!("right-click-id '{tid}' nicht gefunden")),
            },
            Action::RightClickText(needle) => match ui.find_by_text(needle) {
                Some(rect) => {
                    outcome.checks += 1;
                    click_at!(rect.center(), MouseButton::Right);
                    None
                }
                None => Some(format!("right-click-text '{needle}' nicht gefunden")),
            },
            Action::AssertId(tid) => match ui.find_by_test_id(tid) {
                Some(_) => {
                    outcome.checks += 1;
                    None
                }
                None => Some(format!("assert-id '{tid}' fehlt im UI-Baum")),
            },
            Action::AssertText(needle) => match ui.find_by_text(needle) {
                Some(_) => {
                    outcome.checks += 1;
                    None
                }
                None => Some(format!("assert-text '{needle}' nicht sichtbar")),
            },
            Action::Resize(nw, nh) => {
                let (nw, nh) = (nw.max(200.0), nh.max(200.0));
                w = (nw * o.scale) as u32;
                h = (nh * o.scale) as u32;
                target_view = make_target(&device, w, h);
                ui.set_viewport(Size::new(nw, nh), o.scale);
                None
            }
            Action::Theme(mode) => {
                velt_ui::set_theme_mode(*mode);
                None
            }
            Action::Drag(x1, y1, x2, y2) => {
                ui.pointer_move(Point::new(*x1, *y1));
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_down(MouseButton::Left);
                for i in 1..=10 {
                    let k = i as f32 / 10.0;
                    ui.pointer_move(Point::new(x1 + (x2 - x1) * k, y1 + (y2 - y1) * k));
                    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                }
                ui.pointer_up(MouseButton::Left);
                None
            }
            Action::Scroll(x, y, dy) => {
                ui.pointer_move(Point::new(*x, *y));
                ui.scroll(Point::new(0.0, -dy), true, ScrollPhase::Moved);
                ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
                None
            }
            Action::Wheel(x, y, dy) => {
                ui.pointer_move(Point::new(*x, *y));
                ui.scroll(Point::new(0.0, -dy), false, ScrollPhase::None);
                None
            }
            Action::Key(name, mods) => {
                ui.key(key_event(name, mods));
                None
            }
            Action::Type(text) => {
                for ch in text.chars() {
                    let c = ch.to_string();
                    ui.key(KeyEvent {
                        key: Key::Char(c.clone()),
                        text: Some(c),
                        modifiers: Modifiers::default(),
                        repeat: false,
                    });
                }
                None
            }
            Action::Wait(n) => {
                for _ in 0..*n {
                    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                }
                None
            }
            Action::WaitMs(ms) => {
                let until = Instant::now() + std::time::Duration::from_millis(*ms as u64);
                loop {
                    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        break;
                    }
                    std::thread::sleep(left.min(std::time::Duration::from_millis(8)));
                }
                None
            }
        };
        if let Some(msg) = failed {
            eprintln!("velt headless FAIL: {msg} (Zeile {}, Schritt {}/{})", step.line, step.index, outcome.total);
            outcome.failure = Some((step.clone(), msg));
            break;
        }
        outcome.done += 1;
        step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
    }

    // Auch bei einem Fehlschlag noch Baum und Screenshot schreiben – genau dann braucht man sie.
    for i in 0..o.frames {
        if i + 2 == o.frames {
            velt_core::mark_dirty();
        }
        step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
    }
    if let Some(b) = &bench {
        b.report();
    }

    let mut io_error = false;
    if let Some(tree_out) = &o.dump_tree {
        let json = ui.dump_tree_json();
        if tree_out == "-" {
            println!("{json}");
        } else if let Err(e) = std::fs::write(tree_out, &json) {
            eprintln!("velt headless: UI-Baum nach {tree_out} schreiben fehlgeschlagen: {e}");
            io_error = true;
        } else {
            eprintln!("velt headless: UI-Baum -> {tree_out} ({} Bytes)", json.len());
        }
    }

    if let Some(path) = &o.path {
        let px = renderer.capture(&scene, w, h);
        let written = std::fs::File::create(path).map_err(|e| e.to_string()).and_then(|file| {
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().and_then(|mut wr| wr.write_image_data(&px)).map_err(|e| e.to_string())
        });
        match written {
            Ok(()) => {
                let s = ui.stats();
                eprintln!(
                    "velt headless: {} ({}x{}) in {:.0} ms · {} Elemente · {} Instanzen · Layout {} µs · Paint {} µs",
                    path,
                    w,
                    h,
                    t0.elapsed().as_secs_f32() * 1000.0,
                    s.elements,
                    scene.len(),
                    s.layout_us,
                    s.paint_us
                );
            }
            Err(e) => {
                eprintln!("velt headless: Screenshot {path} schreiben fehlgeschlagen: {e}");
                io_error = true;
            }
        }
    }

    if !steps.is_empty() || outcome.failure.is_some() {
        eprintln!("{}", outcome.summary());
    }
    if outcome.failure.is_some() || io_error {
        std::process::exit(EXIT_ASSERT_FAILED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(src: &str) -> Vec<Action> {
        parse_script(src).unwrap_or_else(|e| panic!("{e:?}")).into_iter().map(|s| s.action).collect()
    }

    fn errors(src: &str) -> Vec<ScriptError> {
        parse_script(src).expect_err("Fehler erwartet")
    }

    #[test]
    fn right_click_and_real_time_waits() {
        let got =
            steps("right-click 10 20; right-click-id menu; right-click-text Datei; wait 400ms; wait 1.5s; wait 3");
        assert_eq!(got[0], Action::RightClick(10.0, 20.0));
        assert_eq!(got[1], Action::RightClickId("menu".into()));
        assert_eq!(got[2], Action::RightClickText("Datei".into()));
        assert_eq!(got[3], Action::WaitMs(400));
        assert_eq!(got[4], Action::WaitMs(1500));
        assert_eq!(got[5], Action::Wait(3));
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
        assert_eq!(got[0], Action::AssertId("new-chat".into()));
        assert_eq!(got[2], Action::Wait(10));
        assert_eq!(got[3], Action::AssertText("Ed25519 v2".into()));
        assert_eq!(got[5], Action::Theme(ThemeMode::Light));
        assert_eq!(got[8], Action::ClickText("Neuer Chat".into()));
        assert_eq!(got[9], Action::Drag(1.0, 2.0, 3.0, 4.0));
        assert_eq!(got[10], Action::Scroll(5.0, 6.0, -120.0));
        assert_eq!(got[13], Action::Key("s".into(), "cmd+shift".into()));
        assert_eq!(got[15], Action::Type("Hallo Welt".into()));
        assert_eq!(got.len(), 18);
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
        let step = Step { action: Action::AssertId("x".into()), line: 1, index: 2, src: "assert-id x".into() };
        let ok = Outcome { total: 3, done: 3, checks: 1, failure: None };
        assert_eq!(ok.summary(), "velt headless: OK – 3 von 3 Schritten ausgeführt, 1 Prüfung bestanden");
        let bad =
            Outcome { total: 3, done: 1, checks: 0, failure: Some((step, "assert-id 'x' fehlt im UI-Baum".into())) };
        assert!(bad.summary().starts_with("velt headless: FEHLGESCHLAGEN – Schritt 2/3 (Zeile 1, `assert-id x`)"));
    }

    #[test]
    fn options_validation() {
        let a = |v: &[&str]| std::iter::once("app").chain(v.iter().copied()).map(String::from).collect::<Vec<_>>();
        assert!(Options::parse(&a(&[])).unwrap().is_none());
        assert!(Options::parse(&a(&["--script", "wait 1"])).unwrap().is_some());
        assert!(Options::parse(&a(&["--script"])).is_err());
        assert!(Options::parse(&a(&["--screenshot", "x.png", "--size", "breit"])).is_err());
        assert!(Options::parse(&a(&["--screenshot", "x.png", "--frames", "-3"])).is_err());
        assert!(Options::parse(&a(&["--screenshot", "x.png", "--size", "5000x900"])).is_err());
        assert!(
            Options::parse(&a(&["--screenshot", "x.png", "--size", "5000x900", "--scale", "1"])).unwrap().is_some()
        );
        let o = Options::parse(&a(&["--screenshot", "x.png", "--size", "900x600", "--scale", "1"])).unwrap().unwrap();
        assert_eq!((o.size, o.scale, o.frames), ((900.0, 600.0), 1.0, 90));
        let missing = Options::parse(&a(&["--script", "@/gibt/es/nicht.txt"]));
        assert!(missing.is_err());
    }

    #[test]
    fn closest_name() {
        assert_eq!(edit_distance("assret-id", "assert-id"), 1);
        assert_eq!(closest("Click-ID", STEPS.iter().map(|(n, _)| *n)), Some("click-id"));
        assert_eq!(closest("zzzzzz", STEPS.iter().map(|(n, _)| *n)), None);
    }
}
