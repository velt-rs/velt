//! Headless-Modus: rendert ohne Fenster in ein PNG, dumpt den JSON-UI-Baum für KI-Agents
//! (`--dump-tree`) und prüft automatische Script-Schritte inkl. Assertions (`--script`).
//!
//! ```text
//! good-harness --dump-tree tree.json --script "assert-id new-chat; click-id update-modal; wait 10; assert-text Ed25519"
//! good-harness --screenshot out.png --size 1360x860 --script "theme light; wait 15"
//! ```

use std::time::Instant;
use velt_core::{Point, Size};
use velt_render::{Renderer, Scene, wgpu};
use velt_text::TextSystem;
use velt_ui::{Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, ThemeMode, Ui, WindowMetrics};

use crate::View;

pub(crate) struct Options {
    pub path: Option<String>,
    pub dump_tree: Option<String>,
    pub size: (f32, f32),
    pub scale: f32,
    pub frames: u32,
    pub script: String,
    pub inspector: bool,
    pub fullscreen: bool,
}

impl Options {
    pub fn from_args() -> Option<Options> {
        let args: Vec<String> = std::env::args().collect();
        let get = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
        let path = get("--screenshot");
        let dump_tree = args
            .iter()
            .position(|a| a == "--dump-tree")
            .map(|i| args.get(i + 1).filter(|s| !s.starts_with("--")).cloned().unwrap_or_else(|| "-".into()));
        let script = get("--script").unwrap_or_default();
        if path.is_none() && dump_tree.is_none() && script.is_empty() {
            return None;
        }
        let size = get("--size")
            .and_then(|s| {
                let (w, h) = s.split_once('x')?;
                Some((w.parse().ok()?, h.parse().ok()?))
            })
            .unwrap_or((1280.0, 820.0));
        let default_frames = if path.is_some() { 90 } else { 4 };
        Some(Options {
            path,
            dump_tree,
            size,
            scale: get("--scale").and_then(|s| s.parse().ok()).unwrap_or(2.0),
            frames: get("--frames").and_then(|s| s.parse().ok()).unwrap_or(default_frames),
            script,
            inspector: args.iter().any(|a| a == "--inspector"),
            fullscreen: args.iter().any(|a| a == "--fullscreen"),
        })
    }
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
        c => Key::Char(c.to_string()),
    };
    let text = match &key {
        Key::Char(c) if !modifiers.cmd && !modifiers.ctrl => Some(c.clone()),
        Key::Space => Some(" ".into()),
        _ => None,
    };
    KeyEvent { key, text, modifiers, repeat: false }
}

pub(crate) fn run(mut view: View, o: Options) {
    let t0 = Instant::now();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("GPU");
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("Device");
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

    let mut step_frame = |ui: &mut Ui, scene: &mut Scene, renderer: &mut Renderer, tv: &wgpu::TextureView, pw: u32, ph: u32| {
        ui.frame(&mut *view, scene, &mut renderer.atlas);
        if renderer.atlas.take_overflow() {
            renderer.atlas.clear();
        }
        let t = Instant::now();
        let stats = renderer.render(scene, tv, pw, ph);
        ui.report_render(stats, t.elapsed().as_micros() as u32);
        if first {
            first = false;
            ui.set_startup_ms(t0.elapsed().as_secs_f32() * 1000.0);
        }
    };

    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);

    for step in o.script.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let parts: Vec<&str> = step.split_whitespace().collect();
        let num = |i: usize| parts.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let rest_arg = |cmd: &str| step.strip_prefix(cmd).unwrap_or("").trim();

        match parts[0] {
            "move" => ui.pointer_move(Point::new(num(1), num(2))),
            "click" => {
                ui.pointer_move(Point::new(num(1), num(2)));
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_down(MouseButton::Left);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_up(MouseButton::Left);
            }
            "click-id" => {
                let tid = rest_arg("click-id");
                let rect = ui.find_by_test_id(tid).unwrap_or_else(|| {
                    eprintln!("velt headless FAIL: click-id '{tid}' nicht gefunden");
                    std::process::exit(1);
                });
                let c = rect.center();
                ui.pointer_move(c);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_down(MouseButton::Left);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_up(MouseButton::Left);
            }
            "click-text" => {
                let needle = rest_arg("click-text");
                let rect = ui.find_by_text(needle).unwrap_or_else(|| {
                    eprintln!("velt headless FAIL: click-text '{needle}' nicht gefunden");
                    std::process::exit(1);
                });
                let c = rect.center();
                ui.pointer_move(c);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_down(MouseButton::Left);
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_up(MouseButton::Left);
            }
            "assert-id" => {
                let tid = rest_arg("assert-id");
                if ui.find_by_test_id(tid).is_none() {
                    eprintln!("velt headless FAIL: assert-id '{tid}' fehlt im UI-Baum");
                    std::process::exit(1);
                }
            }
            "assert-text" => {
                let needle = rest_arg("assert-text");
                if ui.find_by_text(needle).is_none() {
                    eprintln!("velt headless FAIL: assert-text '{needle}' nicht sichtbar");
                    std::process::exit(1);
                }
            }
            "resize" => {
                let nw = num(1).max(200.0);
                let nh = num(2).max(200.0);
                w = (nw * o.scale) as u32;
                h = (nh * o.scale) as u32;
                target_view = make_target(&device, w, h);
                ui.set_viewport(Size::new(nw, nh), o.scale);
            }
            "theme" => {
                let dark = !matches!(parts.get(1).copied(), Some("light" | "hell"));
                velt_ui::set_theme_mode(if dark { ThemeMode::Dark } else { ThemeMode::Light });
            }
            "drag" => {
                ui.pointer_move(Point::new(num(1), num(2)));
                step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                ui.pointer_down(MouseButton::Left);
                for i in 1..=10 {
                    let k = i as f32 / 10.0;
                    ui.pointer_move(Point::new(num(1) + (num(3) - num(1)) * k, num(2) + (num(4) - num(2)) * k));
                    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                }
                ui.pointer_up(MouseButton::Left);
            }
            "scroll" => {
                ui.pointer_move(Point::new(num(1), num(2)));
                ui.scroll(Point::new(0.0, -num(3)), true, ScrollPhase::Moved);
                ui.scroll(Point::ZERO, true, ScrollPhase::Ended);
            }
            "wheel" => {
                ui.pointer_move(Point::new(num(1), num(2)));
                ui.scroll(Point::new(0.0, -num(3)), false, ScrollPhase::None);
            }
            "key" => {
                ui.key(key_event(parts.get(1).copied().unwrap_or(""), parts.get(2).copied().unwrap_or("")));
            }
            "type" => {
                let s = step.trim_start_matches("type").trim_start();
                for ch in s.chars() {
                    let c = ch.to_string();
                    ui.key(KeyEvent { key: Key::Char(c.clone()), text: Some(c), modifiers: Modifiers::default(), repeat: false });
                }
            }
            "wait" => {
                for _ in 0..(num(1) as u32) {
                    step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
                }
            }
            other => eprintln!("velt headless: unbekannter Schritt '{other}'"),
        }
        step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
    }

    for i in 0..o.frames {
        if i + 2 == o.frames {
            velt_core::mark_dirty();
        }
        step_frame(&mut ui, &mut scene, &mut renderer, &target_view, w, h);
    }

    if let Some(tree_out) = &o.dump_tree {
        let json = ui.dump_tree_json();
        if tree_out == "-" {
            println!("{json}");
        } else {
            std::fs::write(tree_out, &json).expect("Tree-JSON schreiben");
            eprintln!("velt headless: UI-Baum -> {tree_out} ({} Bytes)", json.len());
        }
    }

    if let Some(path) = &o.path {
        let px = renderer.capture(&scene, w, h);
        let file = std::fs::File::create(path).expect("PNG-Datei");
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().and_then(|mut wr| wr.write_image_data(&px)).expect("PNG schreiben");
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
}
