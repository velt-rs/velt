//! Headless-Modus: rendert ohne Fenster in ein PNG, dumpt den JSON-UI-Baum für KI-Agents
//! (`--dump-tree`) und prüft automatische Script-Schritte inkl. Assertions (`--script`).
//! Mit `--headless` bzw. `VELT_HEADLESS=1` läuft die App offscreen weiter und bedient den
//! Devtools-Endpunkt (`velt devtools`, `velt mcp`) – für Agents und CI ohne Bildschirm.
//!
//! ```text
//! good-harness --dump-tree tree.json --script "assert-id new-chat; click-id update-modal; wait 10; assert-text Ed25519"
//! good-harness --screenshot out.png --size 1360x860 --script "theme light; wait 15"
//! good-harness --script @ui-test.txt        # Script aus Datei (Zeilen oder `;`, `#` = Kommentar)
//! VELT_HEADLESS=1 good-harness              # offscreen + Devtools, bis `quit` oder Elternprozess endet
//! ```
//!
//! Das ganze Script wird **vor** dem ersten Frame geprüft. Exit-Codes (für CI):
//! - `0` alles bestanden
//! - `1` eine Prüfung ist fehlgeschlagen (`assert-*`, `click-id`/`click-text` ohne Treffer)
//! - `2` Script- oder Aufruffehler (unbekannter Schritt, falsche Argumente) – nichts ausgeführt
//!
//! Scripts laufen über denselben Befehls-Ausführer wie der Devtools-Endpunkt (`devtools_exec`).
//!
//! Weitere Fenster (`velt::open_window`) entstehen offscreen genauso; der Script-Schritt
//! `window <kennung>` bzw. `"window"` einer Devtools-Anfrage wählt, welchem Fenster die Befehle
//! gelten. `--screenshot` und `--dump-tree` zeigen das am Ende gewählte Fenster.

use std::rc::Rc;
use std::time::{Duration, Instant};
use velt_core::Size;
use velt_render::{RenderTarget, Renderer, Scene, wgpu};
use velt_text::TextSystem;
use velt_ui::{Ui, WindowHandle, WindowMetrics, WindowRequest};

use crate::View;
use crate::devtools_exec::{CmdError, Host, ScriptRun, WindowInfo, parse_script, pick_window};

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
    /// `--size` angegeben (sonst gilt im Server-Modus die Fenstergröße der App).
    pub size_given: bool,
    /// `--headless` / `VELT_HEADLESS=1`: offscreen weiterlaufen und Devtools bedienen.
    pub serve: bool,
}

/// Aufruffehler im Headless-Modus: melden und mit Exit-Code 2 beenden.
fn usage_error(msg: &str) -> ! {
    eprintln!("velt headless: {msg}");
    eprintln!("velt headless: ERROR – invalid invocation, nothing was run (exit code {EXIT_SCRIPT_ERROR})");
    std::process::exit(EXIT_SCRIPT_ERROR);
}

/// Velts eigene Startoptionen. Alles andere auf der Kommandozeile gehört der App.
pub(crate) const VELT_FLAGS: [&str; 11] = [
    "--screenshot",
    "--dump-tree",
    "--script",
    "--headless",
    "--size",
    "--scale",
    "--frames",
    "--inspector",
    "--fullscreen",
    "--locale",
    "--autostart", // autostart::AUTOSTART_ARG (Feature `autostart`)
];

/// Optionen, die wie ein Tippfehler einer Velt-Option aussehen (`--screenshoot`, `-size`,
/// `--size=800x600`). Unbekannte Optionen reicht Velt still an die App weiter – die eigenen der
/// App (`--open`) bleiben ohne Warnung, nur Beinahe-Treffer werden gemeldet.
pub(crate) fn flag_warnings(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for a in args.iter().skip(1) {
        if a == "--" {
            break;
        }
        if !a.starts_with('-') || VELT_FLAGS.contains(&a.as_str()) {
            continue;
        }
        let (name, value) = match a.split_once('=') {
            Some((n, v)) => (n, Some(v)),
            None => (a.as_str(), None),
        };
        if let Some(v) = value
            && VELT_FLAGS.contains(&name)
        {
            out.push(format!("option `{a}` is ignored – write it with a space: `{name} {v}`"));
            continue;
        }
        let dashed = format!("--{}", name.trim_start_matches('-'));
        if dashed.len() < 5 {
            continue;
        }
        let near = VELT_FLAGS.iter().find(|f| **f == dashed).or_else(|| {
            VELT_FLAGS
                .iter()
                .filter(|f| velt_ui::devtools::edit_distance(&dashed, f) <= 2)
                .min_by_key(|f| velt_ui::devtools::edit_distance(&dashed, f))
        });
        if let Some(f) = near {
            out.push(format!(
                "unknown option `{a}` – did you mean `{f}`? Velt passes options it does not know on to the app"
            ));
        }
    }
    out
}

impl Options {
    pub fn from_args() -> Option<Options> {
        let args: Vec<String> = std::env::args().collect();
        for w in flag_warnings(&args) {
            eprintln!("velt: {w}");
        }
        Options::parse(&args, velt_core::devtools::headless_by_env()).unwrap_or_else(|e| usage_error(&e))
    }

    /// Ohne Velt-Kommandozeile (`App::cli_flags(false)`): nur `VELT_HEADLESS=1` zählt.
    pub fn from_env() -> Option<Options> {
        let serve = velt_core::devtools::headless_by_env();
        Options::parse(&[], serve).ok().flatten()
    }

    /// `Ok(None)` = kein Headless-Aufruf; `Err` = Headless gewollt, aber Argumente kaputt.
    /// `serve_env`: `VELT_HEADLESS=1` ist gesetzt.
    fn parse(args: &[String], serve_env: bool) -> Result<Option<Options>, String> {
        let get = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
        let path = get("--screenshot");
        let dump_tree = args
            .iter()
            .position(|a| a == "--dump-tree")
            .map(|i| args.get(i + 1).filter(|s| !s.starts_with("--")).cloned().unwrap_or_else(|| "-".into()));
        let has_script = args.iter().any(|a| a == "--script");
        // Ein Einmal-Lauf (Screenshot, Baum, Script) geht vor dem Server-Modus.
        let one_shot = path.is_some() || dump_tree.is_some() || has_script;
        let serve = !one_shot && (serve_env || args.iter().any(|a| a == "--headless"));
        if !one_shot && !serve {
            return Ok(None);
        }
        let script = match get("--script") {
            None if has_script => {
                return Err("`--script` needs a script, e.g. --script \"assert-id btn; click-id btn\"".into());
            }
            None => String::new(),
            Some(s) => match s.strip_prefix('@') {
                Some(file) => {
                    std::fs::read_to_string(file).map_err(|e| format!("cannot read script file '{file}': {e}"))?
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
                .ok_or_else(|| format!("invalid `--size {s}` – expected <width>x<height>, e.g. 1280x820"))?,
        };
        let scale = match get("--scale") {
            None => 2.0,
            Some(s) => s
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.0 && *v <= 8.0)
                .ok_or_else(|| format!("invalid `--scale {s}` – expected a number like 1 or 2"))?,
        };
        // GPU-Texturen sind auf 8192 px je Kante begrenzt – lieber klar melden als in wgpu abstürzen.
        let (pw, ph) = (size.0 * scale, size.1 * scale);
        if pw > 8192.0 || ph > 8192.0 {
            return Err(format!(
                "`--size {}x{}` with `--scale {scale}` gives {pw:.0}×{ph:.0} pixels – at most 8192 per edge \
                 (use a smaller size or `--scale 1`)",
                size.0, size.1
            ));
        }
        let default_frames = if path.is_some() { 90 } else { 4 };
        let frames = match get("--frames") {
            None => default_frames,
            Some(s) => s.parse::<u32>().map_err(|_| format!("invalid `--frames {s}` – expected a whole number ≥ 0"))?,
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
            size_given: get("--size").is_some(),
            serve,
        }))
    }
}

/// Erzeugt das Render-Ziel in Größe (b, h) – im Format der gewählten GPU.
type MakeTarget = Box<dyn Fn(&wgpu::Device, u32, u32) -> wgpu::TextureView>;

/// Ein Fenster offscreen (das Hauptfenster an Stelle 0, weitere über `velt::open_window`).
struct OffWindow {
    handle: WindowHandle,
    key: Option<String>,
    title: String,
    view: View,
    ui: Ui,
    scene: Scene,
    /// Textur, in die gezeichnet wird.
    target: wgpu::TextureView,
    /// Zeichenziel im Renderer; `None` = dessen eigenes (Hauptfenster).
    rt: Option<RenderTarget>,
    w: u32,
    h: u32,
}

/// Offscreen-Ziel: rendert in Texturen statt in Fenster.
struct Offscreen {
    windows: Vec<OffWindow>,
    renderer: Renderer,
    device: wgpu::Device,
    // Kennt das Zielformat der gewählten GPU (Metal: BGRA, Software-Renderer oft RGBA).
    make_target: MakeTarget,
    scale: f32,
    /// Fensterrahmen für weitere Fenster (wie beim Hauptfenster).
    metrics: WindowMetrics,
    t0: Instant,
    first: bool,
    quit: bool,
    /// `VELT_BENCH=1`: Messung je Frame (siehe `crate::Bench`).
    bench: Option<crate::Bench>,
    /// „Fokussiert“: das zuletzt geöffnete Fenster, nach dessen Schließen das Hauptfenster.
    focused: WindowHandle,
    /// Gewählt per Script-Schritt `window` bzw. Devtools-Feld `"window"`.
    selected: Option<WindowHandle>,
    /// `on_open` der Fenster, die seit dem letzten Frame aufgingen – läuft nach ihrem ersten Frame.
    pending_open: Vec<(WindowHandle, OnOpen)>,
}

/// Rückruf aus `Window::on_open` / `App::on_open`.
type OnOpen = Rc<dyn Fn(WindowHandle)>;

impl Offscreen {
    fn index_of(&self, h: WindowHandle) -> Option<usize> {
        self.windows.iter().position(|w| w.handle == h)
    }

    /// Ziel der Befehle: gewählt, sonst fokussiert, sonst das Hauptfenster.
    fn current(&self) -> usize {
        self.selected.and_then(|h| self.index_of(h)).or_else(|| self.index_of(self.focused)).unwrap_or(0)
    }

    fn cur(&mut self) -> &mut OffWindow {
        let i = self.current();
        &mut self.windows[i]
    }

    fn needs_frame(&self) -> bool {
        self.windows.iter().any(|w| w.ui.needs_frame())
    }

    fn next_paint_wakeup(&self) -> Option<Instant> {
        self.windows.iter().filter_map(|w| w.ui.paint_wakeup()).min()
    }

    /// `open_window`, `WindowHandle::{close, focus, set_title}` ausführen.
    fn handle_requests(&mut self) {
        if !velt_ui::has_window_requests() {
            return;
        }
        for req in velt_ui::take_window_requests() {
            match req {
                WindowRequest::Open { handle, window, view } => self.open(handle, &window, view),
                WindowRequest::Close(h) => self.close(h),
                WindowRequest::Focus(h) => {
                    if self.index_of(h).is_some() {
                        self.focused = h;
                        self.selected = None;
                    }
                }
                WindowRequest::SetTitle(h, title) => {
                    if let Some(i) = self.index_of(h) {
                        self.windows[i].title = title;
                    }
                }
                // Steht schon im Fenster-Register (`WindowHandle::is_always_on_top`, `list`).
                WindowRequest::SetAlwaysOnTop(..) => {}
            }
        }
    }

    fn open(&mut self, handle: WindowHandle, spec: &velt_ui::Window, view: View) {
        let p = spec.parts();
        if let Some(f) = p.on_open {
            self.pending_open.push((handle, f.clone()));
        }
        let max = 8192.0 / self.scale;
        let (w, h) = (p.size.0.clamp(1.0, max), p.size.1.clamp(1.0, max));
        let main = &self.windows[0].ui;
        let mut ui = Ui::for_window(main.text.fork(), handle);
        ui.fixed_dt = main.fixed_dt;
        ui.set_window_metrics(self.metrics);
        ui.set_viewport(Size::new(w, h), self.scale);
        ui.set_a11y_active(true);
        let (pw, ph) = ((w * self.scale) as u32, (h * self.scale) as u32);
        let target = (self.make_target)(&self.device, pw, ph);
        self.windows.push(OffWindow {
            handle,
            key: p.id.map(str::to_string),
            title: p.title.to_string(),
            view,
            ui,
            scene: Scene::new(),
            target,
            rt: Some(self.renderer.new_target()),
            w: pw,
            h: ph,
        });
        // Wie im echten Fenster: das neue Fenster kommt nach vorn und ist ab jetzt das Ziel –
        // auch nach einem Script-Schritt `window` (wie `TestApp::window`).
        self.focused = handle;
        self.selected = None;
    }

    /// Ein weiteres Fenster schließen (das Hauptfenster bleibt – headless beendet `quit`).
    fn close(&mut self, h: WindowHandle) {
        if h.is_main() {
            return;
        }
        let Some(i) = self.index_of(h) else { return };
        let win = self.windows.remove(i);
        velt_ui::window_closed(win.handle);
        if self.focused == h {
            self.focused = WindowHandle::MAIN;
        }
        if self.selected == Some(h) {
            self.selected = None;
        }
    }

    /// Fenster `i` bauen und zeichnen; `true`, wenn dabei der geteilte Glyphen-Atlas geleert wurde.
    fn frame_window(&mut self, i: usize) -> bool {
        let Offscreen { windows, renderer, .. } = self;
        let w = &mut windows[i];
        w.ui.frame(&mut *w.view, &mut w.scene, &mut renderer.atlas);
        let mut cleared = false;
        if renderer.atlas.take_overflow() {
            // Wie im Fenster: Atlas leeren und den Frame gleich nochmal zeichnen – sonst zeigte
            // die Szene auf Atlas-Plätze, deren Pixel mit dem Leeren verworfen wurden.
            renderer.atlas.clear();
            cleared = true;
            w.ui.frame(&mut *w.view, &mut w.scene, &mut renderer.atlas);
        }
        let t = Instant::now();
        let stats = match &mut w.rt {
            Some(rt) => renderer.render_to(rt, &w.scene, &w.target, w.w, w.h),
            None => renderer.render(&w.scene, &w.target, w.w, w.h),
        };
        w.ui.report_render(stats, t.elapsed().as_micros() as u32);
        cleared
    }
}

impl Host for Offscreen {
    fn ui(&mut self) -> &mut Ui {
        &mut self.cur().ui
    }

    fn frame(&mut self) {
        self.handle_requests();
        let cpu0 = crate::perf::thread_cpu_us();
        if self.bench.as_ref().is_some_and(|b| b.rebuild) {
            velt_core::mark_dirty();
        }
        // Alle Fenster: Animationen und Zustand laufen überall im selben Takt.
        let mut cleared = None;
        for i in 0..self.windows.len() {
            if self.frame_window(i) {
                cleared = Some(i);
            }
        }
        if let Some(c) = cleared {
            // Geteilter Atlas geleert: die anderen Fenster zeigen auf verworfene Plätze.
            for i in (0..self.windows.len()).filter(|&i| i != c) {
                self.windows[i].ui.invalidate();
                self.frame_window(i);
            }
        }
        let main = &mut self.windows[0];
        if let Some(b) = &mut self.bench {
            b.record(*main.ui.stats(), 0, crate::perf::thread_cpu_us().saturating_sub(cpu0) as u32);
            // GPU nicht davonlaufen lassen (außerhalb der Messung): wie VSync im Fenster.
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        }
        if self.first {
            self.first = false;
            main.ui.set_startup_ms(self.t0.elapsed().as_secs_f32() * 1000.0);
        }
        // Fensteraktionen: weitere Fenster schließen sich (`WindowAction::Close`); Ziehen,
        // Maximieren & Co. gibt es offscreen nicht.
        let mut close = Vec::new();
        for w in &mut self.windows {
            for a in w.ui.take_actions() {
                if a == velt_ui::WindowAction::Close {
                    close.push(w.handle);
                }
            }
        }
        for h in close {
            self.close(h);
        }
        // Wie im Fenster: `on_open` nach dem ersten Frame (nur ohne nativen Griff).
        for (h, f) in std::mem::take(&mut self.pending_open) {
            if self.index_of(h).is_some() {
                crate::desktop::call("on_open", || velt_ui::in_window(h, || f(h)));
            }
        }
    }

    fn tick(&mut self) {
        self.frame();
    }

    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        let i = self.current();
        let Offscreen { windows, renderer, .. } = self;
        let w = &mut windows[i];
        let px = match &mut w.rt {
            Some(rt) => renderer.capture_to(rt, &w.scene, w.w, w.h),
            None => renderer.capture(&w.scene, w.w, w.h),
        };
        Ok((w.w, w.h, px))
    }

    fn resize(&mut self, w: f32, h: f32) {
        // GPU-Texturen: höchstens 8192 px je Kante.
        let max = 8192.0 / self.scale;
        let (nw, nh) = (w.max(200.0).min(max), h.max(200.0).min(max));
        let (scale, i) = (self.scale, self.current());
        let win = &mut self.windows[i];
        win.w = (nw * scale) as u32;
        win.h = (nh * scale) as u32;
        win.target = (self.make_target)(&self.device, win.w, win.h);
        win.ui.set_viewport(Size::new(nw, nh), scale);
    }

    fn title(&self) -> String {
        self.windows[self.current()].title.clone()
    }

    fn quit(&mut self) {
        self.quit = true;
    }

    fn headless(&self) -> bool {
        true
    }

    fn windows(&mut self) -> Vec<WindowInfo> {
        let cur = self.current();
        self.windows
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let v = w.ui.viewport();
                WindowInfo {
                    handle: w.handle.index(),
                    id: w.key.clone(),
                    title: w.title.clone(),
                    focused: w.handle == self.focused,
                    visible: true,
                    selected: i == cur,
                    size: (v.w, v.h),
                    always_on_top: w.handle.is_always_on_top(),
                }
            })
            .collect()
    }

    fn select_window(&mut self, sel: Option<&str>) -> Result<(), CmdError> {
        self.selected = match sel {
            None => None,
            Some(sel) => Some(WindowHandle::from_index(pick_window(&Host::windows(self), sel)?)),
        };
        Ok(())
    }
}

fn sleep_until(t: Instant) {
    let now = Instant::now();
    if t > now {
        std::thread::sleep(t - now);
    }
}

pub(crate) fn run(view: View, o: Options, title: &str, app_size: (f32, f32), on_open: Option<OnOpen>) {
    // Snapshots look the same on every system; `VELT_KEYS=pc` shows the Windows spelling.
    if std::env::var_os("VELT_KEYS").is_none() {
        velt_ui::default_key_style_if_unset(velt_ui::KeyStyle::Mac);
    }
    // Erst das ganze Script prüfen – kein Frame, keine GPU, solange etwas nicht stimmt.
    let steps = match parse_script(&o.script) {
        Ok(steps) => steps,
        Err(errors) => {
            for e in &errors {
                eprintln!("velt headless: script error in {e}");
            }
            eprintln!(
                "velt headless: ERROR – invalid script ({} errors), nothing was run (exit code {EXIT_SCRIPT_ERROR})",
                errors.len()
            );
            std::process::exit(EXIT_SCRIPT_ERROR);
        }
    };
    if o.serve {
        check_serve_allowed();
    }
    // Server-Modus ohne `--size`: so groß wie das Fenster der App.
    let size = if o.serve && !o.size_given {
        let max = 8192.0 / o.scale;
        (app_size.0.clamp(200.0, max), app_size.1.clamp(200.0, max))
    } else {
        o.size
    };

    let t0 = Instant::now();
    // Ohne Fenster: echte GPU, sonst Software-Rendering (Mesa lavapipe/llvmpipe) – siehe velt_render::offscreen_gpu.
    let gpu = pollster::block_on(velt_render::offscreen_gpu()).unwrap_or_else(|e| crate::fatal(&e));
    if gpu.is_software() {
        eprintln!("velt headless: GPU {}", gpu.describe());
    }
    let (device, target_format) = (gpu.device.clone(), gpu.format);
    velt_ui::set_gpu_info(crate::gpu_info(&gpu.adapter, target_format, None));
    let renderer = Renderer::new(&device, &gpu.queue, target_format);
    let mut ui = Ui::new(TextSystem::new());
    ui.fixed_dt = Some(1.0 / 120.0);
    ui.inspector = o.inspector;
    // Fensterrahmen wie auf diesem System (macOS: Ampeln; Windows/Linux: native Titelleiste).
    let mut metrics = WindowMetrics::platform_default(velt_ui::is_dark());
    if o.fullscreen {
        metrics.fullscreen = true;
        metrics.window_controls = velt_core::Rect::ZERO;
        metrics.safe_area = velt_core::Edges::ZERO;
        metrics.corner_radius = 0.0;
        metrics.titlebar_height = 0.0;
    }
    ui.set_window_metrics(metrics);
    ui.set_viewport(Size::new(size.0, size.1), o.scale);
    // Rechtecke aller Elemente mitschreiben: Grundlage für click-text, assert-text und den Baum.
    velt_ui::devtools::set_capture(true);
    ui.set_a11y_active(true);
    let scene = Scene::new();

    let (w, h) = ((size.0 * o.scale) as u32, (size.1 * o.scale) as u32);
    let make_target = move |dev: &wgpu::Device, tw: u32, th: u32| {
        let tex = dev.create_texture(&wgpu::TextureDescriptor {
            label: Some("velt-headless-target"),
            size: wgpu::Extent3d { width: tw.max(1), height: th.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        tex.create_view(&wgpu::TextureViewDescriptor::default())
    };
    let target_view = make_target(&device, w, h);
    let main = OffWindow {
        handle: WindowHandle::MAIN,
        key: None,
        title: title.to_string(),
        view,
        ui,
        scene,
        target: target_view,
        rt: None,
        w,
        h,
    };
    let mut host = Offscreen {
        windows: vec![main],
        renderer,
        device,
        make_target: Box::new(make_target),
        scale: o.scale,
        metrics,
        t0,
        first: true,
        quit: false,
        // `VELT_BENCH=1`: jeden Frame messen (Thread-CPU), am Ende Statistik + `velt-bench:`-Zeile.
        bench: crate::Bench::from_env().map(crate::Bench::headless),
        focused: WindowHandle::MAIN,
        selected: None,
        pending_open: on_open.map(|f| (WindowHandle::MAIN, f)).into_iter().collect(),
    };
    host.frame();

    if o.serve {
        serve(&mut host);
        return;
    }

    let mut script = ScriptRun::new(steps);
    while let Some(t) = script.poll(&mut host) {
        sleep_until(t);
    }
    let outcome = script.outcome().clone();
    if let Some((step, msg)) = &outcome.failure {
        eprintln!("velt headless FAIL: {msg} (line {}, step {}/{})", step.line, step.index, outcome.total);
    }

    // Auch bei einem Fehlschlag noch Baum und Screenshot schreiben – genau dann braucht man sie.
    for i in 0..o.frames {
        if i + 2 == o.frames {
            velt_core::mark_dirty();
        }
        host.frame();
    }
    if let Some(b) = &host.bench {
        b.report();
    }

    let mut io_error = false;
    // Baum und Bild zeigen das gewählte Fenster (ohne `window`-Schritt: das zuletzt geöffnete).
    let cur = host.current();
    if let Some(tree_out) = &o.dump_tree {
        let json = host.windows[cur].ui.dump_tree_json();
        if tree_out == "-" {
            println!("{json}");
        } else if let Err(e) = std::fs::write(tree_out, &json) {
            eprintln!("velt headless: writing UI tree to {tree_out} failed: {e}");
            io_error = true;
        } else {
            eprintln!("velt headless: UI tree -> {tree_out} ({} bytes)", json.len());
        }
    }

    if let Some(path) = &o.path {
        let (w, h, px) = match host.capture() {
            Ok(c) => c,
            Err(e) => crate::fatal(&e),
        };
        let written = std::fs::File::create(path).map_err(|e| e.to_string()).and_then(|file| {
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().and_then(|mut wr| wr.write_image_data(&px)).map_err(|e| e.to_string())
        });
        match written {
            Ok(()) => {
                let win = &host.windows[cur];
                let s = win.ui.stats();
                eprintln!(
                    "velt headless: {} ({}x{}) in {:.0} ms · {} elements · {} instances · layout {} µs · paint {} µs",
                    path,
                    w,
                    h,
                    t0.elapsed().as_secs_f32() * 1000.0,
                    s.elements,
                    win.scene.len(),
                    s.layout_us,
                    s.paint_us
                );
            }
            Err(e) => {
                eprintln!("velt headless: writing screenshot {path} failed: {e}");
                io_error = true;
            }
        }
    }

    if outcome.total > 0 || outcome.failure.is_some() {
        eprintln!("{}", outcome.summary());
    }
    if outcome.failure.is_some() || io_error {
        std::process::exit(EXIT_ASSERT_FAILED);
    }
}

/// Der Server-Modus braucht die Devtools: im Debug-Build von selbst, im Release-Build nur mit
/// `VELT_DEVTOOLS=1`; `VELT_DEVTOOLS=0` verbietet ihn.
fn check_serve_allowed() {
    match velt_core::devtools::forced_by_env() {
        Some(false) => usage_error("headless server (--headless / VELT_HEADLESS=1) is disabled by VELT_DEVTOOLS=0"),
        None if !cfg!(debug_assertions) => usage_error(
            "headless server (--headless / VELT_HEADLESS=1) needs VELT_DEVTOOLS=1 in a release build – \
             for a single screenshot --screenshot out.png is enough",
        ),
        _ => {}
    }
}

/// Ohne Auftrag laufen Animationen gemächlich weiter (niemand schaut zu).
const IDLE_FRAME: Duration = Duration::from_millis(100);

/// Was der Headless-Server als Nächstes tut.
#[derive(Debug, PartialEq, Eq)]
enum ServeStep {
    /// Ein Auftrag oder Timer ist fällig: gleich wieder bedienen.
    Pump,
    /// Ein Leerlauf-Frame ist fällig.
    Draw,
    /// Schlafen bis dahin – oder bis ein Auftrag oder Weckruf kommt.
    Wait(Instant),
}

/// Nächster Schritt: `command` ist die Frist des laufenden Devtools-Auftrags, `timer` der früheste
/// Timer, `idle_frame` sagt, wann ohne Auftrag gezeichnet wird.
fn serve_step(
    now: Instant,
    command: Option<Instant>,
    timer: Option<Instant>,
    idle_frame: impl FnOnce() -> Option<Instant>,
) -> ServeStep {
    if [command, timer].into_iter().flatten().any(|at| at <= now) {
        return ServeStep::Pump;
    }
    // Ein laufender Auftrag (z. B. settle) bestimmt seinen eigenen Zeichentakt. Eine schon
    // abgelaufene Leerlauf-Frist darf die Schleife solange nicht im Kreis laufen lassen.
    let frame = command.is_none().then(idle_frame).flatten();
    if frame.is_some_and(|at| at <= now) {
        return ServeStep::Draw;
    }
    let parent_check = now + Duration::from_millis(250);
    ServeStep::Wait([command, timer, frame].into_iter().flatten().fold(parent_check, Instant::min))
}

/// Offscreen weiterlaufen und Devtools-Aufträge bedienen – bis `quit` oder der Elternprozess endet.
fn serve(host: &mut Offscreen) {
    // Feste Zeitschritte: nach einer Aktion spult `settle` Animationen in wenigen ms ab.
    host.windows[0].ui.fixed_dt = Some(1.0 / 60.0);
    let title = host.windows[0].title.clone();
    let mut live = match crate::devtools::start_headless(&title) {
        Ok(live) => live,
        Err(e) => {
            eprintln!("velt headless: devtools endpoint not started: {e}");
            std::process::exit(1);
        }
    };
    let parent = parent_pid();
    let mut last_frame = Instant::now();
    loop {
        // Timer, Weckrufe und Hintergrund-Ergebnisse gelten der App – auch während ein Auftrag
        // den Zeichentakt bestimmt (wie im Fenster: einmal für alle Fenster).
        host.windows[0].ui.run_pending();
        host.handle_requests();
        let next = live.pump(host);
        if host.quit {
            break;
        }
        if parent.is_some() && parent_pid() != parent {
            velt_ui::devtools::log::info("parent process exited – headless app exits too");
            break;
        }
        match serve_step(Instant::now(), next, velt_ui::next_timer(), || {
            if host.needs_frame() { Some(last_frame + IDLE_FRAME) } else { host.next_paint_wakeup() }
        }) {
            ServeStep::Pump => {}
            ServeStep::Draw => {
                host.frame();
                last_frame = Instant::now();
            }
            ServeStep::Wait(until) => live.wait(until),
        }
    }
    drop(live);
}

#[cfg(unix)]
fn parent_pid() -> Option<u32> {
    Some(std::os::unix::process::parent_id())
}

#[cfg(not(unix))]
fn parent_pid() -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        std::iter::once("app").chain(v.iter().copied()).map(String::from).collect()
    }

    #[test]
    fn near_misses_of_velt_flags_warn_but_app_flags_do_not() {
        let w = flag_warnings(&args(&["--screenshoot", "out.png", "--open", "break", "-size", "900x600"]));
        assert_eq!(w.len(), 2, "{w:?}");
        assert!(w[0].contains("`--screenshoot`") && w[0].contains("did you mean `--screenshot`"), "{w:?}");
        assert!(w[1].contains("`-size`") && w[1].contains("`--size`"), "{w:?}");
        let w = flag_warnings(&args(&["--size=900x600"]));
        assert_eq!(w, ["option `--size=900x600` is ignored – write it with a space: `--size 900x600`"]);
        // Richtige Velt-Optionen, Werte, eigene Optionen der App und alles nach `--`: still.
        let quiet = ["--screenshot", "a.png", "--script", "click-id x", "--open", "--verbose", "--", "--sise"];
        assert!(flag_warnings(&args(&quiet)).is_empty());
    }

    #[test]
    fn pending_command_takes_precedence_over_idle_paint_but_keeps_timers() {
        let now = Instant::now();
        let command = now + Duration::from_millis(50);
        let timer = now + Duration::from_millis(10);
        assert_eq!(serve_step(now, Some(command), None, || Some(now)), ServeStep::Wait(command));
        assert_eq!(serve_step(now, Some(command), Some(timer), || Some(now)), ServeStep::Wait(timer));
        assert_eq!(serve_step(timer, Some(command), Some(timer), || Some(now)), ServeStep::Pump);
        assert_eq!(serve_step(now, None, None, || Some(now)), ServeStep::Draw);
    }

    #[test]
    fn options_validation() {
        let a = args;
        assert!(Options::parse(&a(&[]), false).unwrap().is_none());
        assert!(Options::parse(&a(&["--script", "wait 1"]), false).unwrap().is_some());
        assert!(Options::parse(&a(&["--script"]), false).is_err());
        assert!(Options::parse(&a(&["--screenshot", "x.png", "--size", "breit"]), false).is_err());
        assert!(Options::parse(&a(&["--screenshot", "x.png", "--frames", "-3"]), false).is_err());
        assert!(Options::parse(&a(&["--screenshot", "x.png", "--size", "5000x900"]), false).is_err());
        assert!(
            Options::parse(&a(&["--screenshot", "x.png", "--size", "5000x900", "--scale", "1"]), false)
                .unwrap()
                .is_some()
        );
        let o = Options::parse(&a(&["--screenshot", "x.png", "--size", "900x600", "--scale", "1"]), false)
            .unwrap()
            .unwrap();
        assert_eq!((o.size, o.scale, o.frames), ((900.0, 600.0), 1.0, 90));
        assert!(o.size_given && !o.serve);
        let missing = Options::parse(&a(&["--script", "@/gibt/es/nicht.txt"]), false);
        assert!(missing.is_err());
    }

    #[test]
    fn serve_mode_from_flag_or_env() {
        let o = Options::parse(&args(&["--headless"]), false).unwrap().unwrap();
        assert!(o.serve && !o.size_given);
        assert!(Options::parse(&args(&[]), true).unwrap().unwrap().serve);
        assert!(Options::parse(&[], true).unwrap().unwrap().serve);
        assert!(Options::parse(&[], false).unwrap().is_none());
        // Ein Einmal-Lauf geht vor: Screenshot bleibt Screenshot.
        assert!(!Options::parse(&args(&["--screenshot", "x.png"]), true).unwrap().unwrap().serve);
        assert!(!Options::parse(&args(&["--script", "wait 1", "--headless"]), false).unwrap().unwrap().serve);
    }
}
