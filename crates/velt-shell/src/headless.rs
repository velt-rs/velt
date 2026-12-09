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

use std::time::{Duration, Instant};
use velt_core::Size;
use velt_render::{Renderer, Scene, wgpu};
use velt_text::TextSystem;
use velt_ui::{Ui, WindowMetrics};

use crate::View;
use crate::devtools_exec::{Host, ScriptRun, parse_script};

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
    eprintln!("velt headless: FEHLER – ungültiger Aufruf, nichts ausgeführt (Exit-Code {EXIT_SCRIPT_ERROR})");
    std::process::exit(EXIT_SCRIPT_ERROR);
}

impl Options {
    pub fn from_args() -> Option<Options> {
        let args: Vec<String> = std::env::args().collect();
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
            size_given: get("--size").is_some(),
            serve,
        }))
    }
}

/// Erzeugt das Render-Ziel in Größe (b, h) – im Format der gewählten GPU.
type MakeTarget = Box<dyn Fn(&wgpu::Device, u32, u32) -> wgpu::TextureView>;

/// Offscreen-Ziel: rendert in eine Textur statt in ein Fenster.
struct Offscreen {
    view: View,
    ui: Ui,
    renderer: Renderer,
    device: wgpu::Device,
    scene: Scene,
    target: wgpu::TextureView,
    // Kennt das Zielformat der gewählten GPU (Metal: BGRA, Software-Renderer oft RGBA).
    make_target: MakeTarget,
    w: u32,
    h: u32,
    scale: f32,
    t0: Instant,
    first: bool,
    title: String,
    quit: bool,
    /// `VELT_BENCH=1`: Messung je Frame (siehe `crate::Bench`).
    bench: Option<crate::Bench>,
}

impl Host for Offscreen {
    fn ui(&mut self) -> &mut Ui {
        &mut self.ui
    }

    fn frame(&mut self) {
        let cpu0 = crate::perf::thread_cpu_us();
        if self.bench.as_ref().is_some_and(|b| b.rebuild) {
            velt_core::mark_dirty();
        }
        self.ui.frame(&mut *self.view, &mut self.scene, &mut self.renderer.atlas);
        if self.renderer.atlas.take_overflow() {
            // Wie im Fenster: Atlas leeren und den Frame gleich nochmal zeichnen – sonst zeigte
            // die Szene auf Atlas-Plätze, deren Pixel mit dem Leeren verworfen wurden.
            self.renderer.atlas.clear();
            self.ui.frame(&mut *self.view, &mut self.scene, &mut self.renderer.atlas);
        }
        let t = Instant::now();
        let stats = self.renderer.render(&self.scene, &self.target, self.w, self.h);
        self.ui.report_render(stats, t.elapsed().as_micros() as u32);
        if let Some(b) = &mut self.bench {
            b.record(*self.ui.stats(), 0, crate::perf::thread_cpu_us().saturating_sub(cpu0) as u32);
            // GPU nicht davonlaufen lassen (außerhalb der Messung): wie VSync im Fenster.
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        }
        if self.first {
            self.first = false;
            self.ui.set_startup_ms(self.t0.elapsed().as_secs_f32() * 1000.0);
        }
    }

    fn tick(&mut self) {
        self.frame();
    }

    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        Ok((self.w, self.h, self.renderer.capture(&self.scene, self.w, self.h)))
    }

    fn resize(&mut self, w: f32, h: f32) {
        // GPU-Texturen: höchstens 8192 px je Kante.
        let max = 8192.0 / self.scale;
        let (nw, nh) = (w.max(200.0).min(max), h.max(200.0).min(max));
        self.w = (nw * self.scale) as u32;
        self.h = (nh * self.scale) as u32;
        self.target = (self.make_target)(&self.device, self.w, self.h);
        self.ui.set_viewport(Size::new(nw, nh), self.scale);
    }

    fn title(&self) -> String {
        self.title.clone()
    }

    fn quit(&mut self) {
        self.quit = true;
    }

    fn headless(&self) -> bool {
        true
    }
}

fn sleep_until(t: Instant) {
    let now = Instant::now();
    if t > now {
        std::thread::sleep(t - now);
    }
}

pub(crate) fn run(view: View, o: Options, title: &str, app_size: (f32, f32)) {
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
    let mut host = Offscreen {
        view,
        ui,
        renderer,
        device,
        scene,
        target: target_view,
        make_target: Box::new(make_target),
        w,
        h,
        scale: o.scale,
        t0,
        first: true,
        title: title.to_string(),
        quit: false,
        // `VELT_BENCH=1`: jeden Frame messen (Thread-CPU), am Ende Statistik + `velt-bench:`-Zeile.
        bench: crate::Bench::from_env().map(crate::Bench::headless),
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
        eprintln!("velt headless FAIL: {msg} (Zeile {}, Schritt {}/{})", step.line, step.index, outcome.total);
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
    if let Some(tree_out) = &o.dump_tree {
        let json = host.ui.dump_tree_json();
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
        let (w, h) = (host.w, host.h);
        let px = host.renderer.capture(&host.scene, w, h);
        let written = std::fs::File::create(path).map_err(|e| e.to_string()).and_then(|file| {
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().and_then(|mut wr| wr.write_image_data(&px)).map_err(|e| e.to_string())
        });
        match written {
            Ok(()) => {
                let s = host.ui.stats();
                eprintln!(
                    "velt headless: {} ({}x{}) in {:.0} ms · {} Elemente · {} Instanzen · Layout {} µs · Paint {} µs",
                    path,
                    w,
                    h,
                    t0.elapsed().as_secs_f32() * 1000.0,
                    s.elements,
                    host.scene.len(),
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
        Some(false) => {
            usage_error("Headless-Server (--headless / VELT_HEADLESS=1) ist mit VELT_DEVTOOLS=0 abgeschaltet")
        }
        None if !cfg!(debug_assertions) => usage_error(
            "Headless-Server (--headless / VELT_HEADLESS=1) braucht im Release-Build VELT_DEVTOOLS=1 – \
             für einen einzelnen Screenshot reicht --screenshot out.png",
        ),
        _ => {}
    }
}

/// Ohne Auftrag laufen Animationen gemächlich weiter (niemand schaut zu).
const IDLE_FRAME: Duration = Duration::from_millis(100);

/// Offscreen weiterlaufen und Devtools-Aufträge bedienen – bis `quit` oder der Elternprozess endet.
fn serve(host: &mut Offscreen) {
    // Feste Zeitschritte: nach einer Aktion spult `settle` Animationen in wenigen ms ab.
    host.ui.fixed_dt = Some(1.0 / 60.0);
    let mut live = match crate::devtools::start_headless(&host.title) {
        Ok(live) => live,
        Err(e) => {
            eprintln!("velt headless: Devtools-Endpunkt nicht gestartet: {e}");
            std::process::exit(1);
        }
    };
    let parent = parent_pid();
    let mut last_frame = Instant::now();
    loop {
        let next = live.pump(host);
        if host.quit {
            break;
        }
        if parent.is_some() && parent_pid() != parent {
            velt_ui::devtools::log::info("Elternprozess beendet – headless App endet ebenfalls");
            break;
        }
        let now = Instant::now();
        if next.is_some_and(|t| t <= now) {
            continue;
        }
        let due = if host.ui.needs_frame() { Some(last_frame + IDLE_FRAME) } else { host.ui.next_wakeup() };
        if next.is_none() && due.is_some_and(|t| t <= now) {
            host.frame();
            last_frame = Instant::now();
            continue;
        }
        let until = [next, due, Some(now + Duration::from_millis(250))].into_iter().flatten().min().unwrap_or(now);
        live.wait(until);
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
