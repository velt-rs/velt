//! Head-to-Head GPU + Layout + Live-Resize Benchmark für Velt (identisches Stress-Modell wie LoopUI).
//!
//! Ausführen: `cargo run --release -p velt-bench`

use std::time::Instant;
use velt::prelude::*;
use velt_render::{Renderer, Scene, wgpu};
use velt_text::TextSystem;
use velt_ui::Ui;

struct BenchGpu {
    device: wgpu::Device,
    _queue: wgpu::Queue,
    renderer: Renderer,
    view: wgpu::TextureView,
    w: u32,
    h: u32,
}

impl BenchGpu {
    fn new(w: u32, h: u32) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            ..Default::default()
        }))
        .expect("GPU-Adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("velt-bench"),
            ..Default::default()
        }))
        .expect("GPU-Device");
        let format = wgpu::TextureFormat::Bgra8Unorm;
        let renderer = Renderer::new(&device, &queue, format);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("bench-target"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        Self { device, _queue: queue, renderer, view, w, h }
    }
}

fn loopui_field(idx: u32, depth: u32, t: Theme) -> Element {
    row()
        .gap(4.0)
        .items_center()
        .child(icon(Icon::Layers).icon_size(12.0).color(t.muted_foreground))
        .child(text(format!("Field {idx}")).font_size(12.0).color(t.muted_foreground))
        .child(text(format!("{} items", idx * 7 + depth)).font_size(12.0))
}

fn loopui_group(idx: u32, depth: u32, t: Theme) -> Element {
    if depth == 0 {
        return loopui_field(idx, depth, t);
    }
    let container = if depth % 2 == 1 {
        row().gap(8.0).p(4.0).items_start()
    } else {
        col().gap(8.0).p(4.0).squircle(4.0).hairline(t.border)
    };
    container
        .child(loopui_field(0, depth, t))
        .child(loopui_group(1, depth - 1, t))
        .child(loopui_group(2, depth - 1, t))
}

fn loopui_card(idx: u32, depth: u32, t: Theme) -> Element {
    let tags = ["design", "layout", "measure", "arrange", "render"];
    col()
        .w_full()
        .p(12.0)
        .gap(8.0)
        .bg(t.card)
        .squircle(8.0)
        .hairline(t.border)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(icon(Icon::Sparkles).icon_size(14.0).color(t.muted_foreground))
                .child(text(format!("Card {idx}")).font_size(13.0).bold())
                .child(if !idx.is_multiple_of(3) { badge("Open", t.info) } else { badge_secondary("Closed") })
                .child(spacer())
                .child(button_outline("Open").h(26.0).px(8.0))
                .child(button_ghost("Share").h(26.0).px(8.0)),
        )
        .child(body(
            "A paragraph that wraps across the card, long enough to take two or three lines at most widths, \
             so that measuring it depends on the width the card is given.",
        ))
        .child(loopui_group(0, depth, t))
        .child(row().w_full().wrap().gap(4.0).children(tags.into_iter().map(badge_secondary)))
}

fn bench_scenario(
    gpu: &mut BenchGpu,
    name: &str,
    frames: usize,
    force_rebuild: bool,
    live_resize: bool,
    mut view_fn: impl FnMut(&mut Cx) -> Element,
) -> (f64, f64, u32, u32, u32) {
    let mut ui = Ui::new(TextSystem::new_fast());
    ui.set_viewport(Size::new(gpu.w as f32 / 2.0, gpu.h as f32 / 2.0), 2.0);
    let mut scene = Scene::new();

    // 3 Aufwärm-Frames (Font-Atlas + Shader-Cache)
    for _ in 0..3 {
        velt_core::mark_dirty();
        ui.frame(&mut view_fn, &mut scene, &mut gpu.renderer.atlas);
        gpu.renderer.render(&scene, &gpu.view, gpu.w, gpu.h);
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    }

    let mut times_ms = Vec::with_capacity(frames);
    let mut last_el = 0;
    let mut last_inst = 0;
    let mut last_dc = 0;

    for i in 0..frames {
        if live_resize {
            let phase = (i as f32 * 0.25).sin();
            let w_pt = 1090.0 + phase * 270.0; // 820 pt ↔ 1360 pt jeden Frame!
            ui.set_viewport(Size::new(w_pt, gpu.h as f32 / 2.0), 2.0);
        }
        if force_rebuild {
            velt_core::mark_dirty();
        }
        let t0 = Instant::now();
        ui.frame(&mut view_fn, &mut scene, &mut gpu.renderer.atlas);
        let rs = gpu.renderer.render(&scene, &gpu.view, gpu.w, gpu.h);
        let cpu_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let _ = cpu_ms;
        times_ms.push(ms);
        last_el = ui.stats().elements;
        last_inst = rs.instances;
        last_dc = rs.draw_calls;
    }

    times_ms.sort_by(|a, b| a.total_cmp(b));
    let med = times_ms[times_ms.len() / 2];
    let fps = 1000.0 / med;
    let st = ui.stats();
    println!(
        "  {name:<42} | {med:>7.2} ms | {fps:>7.1} fps | b:{:>5} l:{:>5} p:{:>5} µs | {last_el:>5} el | {last_dc} dc",
        st.build_us, st.layout_us, st.paint_us
    );
    (med, fps, last_el, last_inst, last_dc)
}

fn main() {
    velt_ui::set_theme_instant(Theme::zinc(true));
    let mut gpu = BenchGpu::new(2560, 1600);
    let t = theme();

    println!("═══════════════════════════════════════════════════════════════════════════════════════════");
    println!(" Velt (Rust + wgpu/Metal) Stress & Live-Resize Benchmark  (Retina 2560×1600, CPU+GPU sync)");
    println!("═══════════════════════════════════════════════════════════════════════════════════════════");
    println!("  {:<42} | {:>10} | {:>11} | {:>9} | {:>11} | {:>5}", "Szenario", "Median", "FPS", "Elemente", "Instanzen", "Draws");
    println!("  {:-<42}-+-{:-<10}-+-{:-<11}-+-{:-<9}-+-{:-<11}-+-{:-<5}", "", "", "", "", "", "");

    // 1) Identischer LoopUI-Karten-Stress (Rebuild jeden Frame = Worst-Case wie Immediate Mode)
    for cards in [10u32, 50, 200, 500] {
        bench_scenario(
            &mut gpu,
            &format!("LoopUI-Cards × {cards} (depth=2, full rebuild)"),
            20,
            true,
            false,
            move |_cx| {
                scroll().full().child(
                    col()
                        .w_full()
                        .p(16.0)
                        .gap(10.0)
                        .children((0..cards).map(|i| loopui_card(i, 2, t))),
                )
            },
        );
    }

    // 2) Live-Resize-Stress: Fensterbreite ändert sich JEDEN Frame (820 ↔ 1360 pt)
    for cards in [10u32, 50, 200] {
        bench_scenario(
            &mut gpu,
            &format!("LIVE-RESIZE Cards × {cards} (820↔1360 pt)"),
            25,
            false,
            true,
            move |_cx| {
                scroll().full().child(
                    col()
                        .w_full()
                        .p(16.0)
                        .gap(10.0)
                        .children((0..cards).map(|i| loopui_card(i, 2, t))),
                )
            },
        );
    }

    // 3) 1.000.000 Zeilen Virtual-List (wie LoopUI ListView 1M)
    bench_scenario(
        &mut gpu,
        "Virtual-List 1.000.000 Zeilen (full rebuild)",
        30,
        true,
        false,
        move |_cx| {
            virtual_list(1_000_000, 32.0, move |i| {
                row()
                    .w_full()
                    .h(32.0)
                    .px(12.0)
                    .items_center()
                    .justify_between()
                    .border_b(HAIRLINE, t.border)
                    .child(text(format!("Row {i}")).font_size(12.5))
                    .child(text(format!("{} KB", (i * 17) % 4096)).mono().font_size(11.5).color(t.muted_foreground))
            })
            .full()
        },
    );

    // 4) Roh-Element-Sweep: Wo bricht Velt erstmals unter 60 FPS bzw. 30 FPS?
    println!("  {:-<42}-+-{:-<10}-+-{:-<11}-+-{:-<9}-+-{:-<11}-+-{:-<5}", "", "", "", "", "", "");
    for count in [1_000usize, 5_000, 10_000, 20_000, 30_000, 50_000] {
        let (med, fps, ..) = bench_scenario(
            &mut gpu,
            &format!("Raw Quads × {count} (full rebuild)"),
            12,
            true,
            false,
            move |_cx| {
                row()
                    .w_full()
                    .h(600.0)
                    .wrap()
                    .clip()
                    .children((0..count).map(|i| {
                        div()
                            .size(4.0, 4.0)
                            .bg(if i % 2 == 0 { t.primary } else { t.muted })
                    }))
            },
        );
        let _ = (med, fps);
    }

    // 5) Retained-Vorteil (Animation / Theme-Wechsel / Hover ohne Full-Layout bei 30.000 Quads)
    bench_scenario(
        &mut gpu,
        "Raw Quads × 30000 (cached layout, paint+GPU)",
        20,
        false,
        false,
        move |_cx| {
            row()
                .w_full()
                .h(600.0)
                .wrap()
                .clip()
                .children((0..30_000).map(|i| {
                    div()
                        .size(4.0, 4.0)
                        .bg(if i % 2 == 0 { t.primary } else { t.muted })
                }))
        },
    );
    println!("═══════════════════════════════════════════════════════════════════════════════════════════");
}
