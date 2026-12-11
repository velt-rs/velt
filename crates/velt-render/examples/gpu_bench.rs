//! GPU-Mikrobenchmark: misst die reine GPU-Zeit je Primitiv-Art (offscreen, 2640x1680).
use std::time::Instant;
use velt_core::{Color, Corners, Point, Rect};
use velt_render::{Clip, Fill, Renderer, Scene, wgpu};

type Build = Box<dyn Fn(&mut Scene)>;

fn main() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let mut r = Renderer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    let (w, h) = (2640u32, 1680u32);
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&Default::default());
    let clip = Clip { rect: Rect::new(10.0, 10.0, 2600.0, 1600.0), radius: 20.0 };
    let scenes: Vec<(&str, Build)> = vec![
        ("empty (clear only)", Box::new(|_s: &mut Scene| {})),
        (
            "1 fullscreen quad",
            Box::new(|s: &mut Scene| {
                s.rect(Rect::new(0.0, 0.0, 2640.0, 1680.0), 0.0, Color::hex(0x202020), Clip::NONE)
            }),
        ),
        (
            "1000 Quads 200x60",
            Box::new(|s: &mut Scene| {
                for i in 0..1000 {
                    let (x, y) = ((i % 12) as f32 * 215.0, (i / 12) as f32 * 20.0);
                    s.rect(Rect::new(x, y, 200.0, 60.0), 8.0, Color::hex(0x334455), Clip::NONE);
                }
            }),
        ),
        (
            "1000 Squircles 200x60",
            Box::new(|s: &mut Scene| {
                for i in 0..1000 {
                    let (x, y) = ((i % 12) as f32 * 215.0, (i / 12) as f32 * 20.0);
                    s.quad(
                        Rect::new(x, y, 200.0, 60.0),
                        Corners::all(16.0),
                        1.0,
                        Fill::Solid(Color::hex(0x334455)),
                        1.0,
                        Color::WHITE,
                        Clip::NONE,
                    );
                }
            }),
        ),
        (
            "1000 quads with clip",
            Box::new(move |s: &mut Scene| {
                for i in 0..1000 {
                    let (x, y) = ((i % 12) as f32 * 215.0, (i / 12) as f32 * 20.0);
                    s.rect(Rect::new(x, y, 200.0, 60.0), 8.0, Color::hex(0x334455), clip);
                }
            }),
        ),
        (
            "1000 gradients",
            Box::new(|s: &mut Scene| {
                for i in 0..1000 {
                    let (x, y) = ((i % 12) as f32 * 215.0, (i / 12) as f32 * 20.0);
                    s.quad(
                        Rect::new(x, y, 200.0, 60.0),
                        Corners::all(8.0),
                        0.0,
                        Fill::Linear {
                            from: Point::new(x, y),
                            to: Point::new(x + 200.0, y),
                            start: Color::hex(0x7c5cff),
                            end: Color::hex(0xff7c5c),
                        },
                        0.0,
                        Color::TRANSPARENT,
                        Clip::NONE,
                    );
                }
            }),
        ),
        (
            "100 shadows σ=20",
            Box::new(|s: &mut Scene| {
                for i in 0..100 {
                    let (x, y) = ((i % 10) as f32 * 260.0, (i / 10) as f32 * 160.0);
                    s.shadow(
                        Rect::new(x + 40.0, y + 40.0, 180.0, 90.0),
                        Corners::all(16.0),
                        20.0,
                        Color::rgba(0.0, 0.0, 0.0, 0.5),
                        Some(Rect::new(x + 40.0, y + 34.0, 180.0, 90.0)),
                        false,
                        Clip::NONE,
                    );
                }
            }),
        ),
        (
            "2000 Glyph-Quads 20x28",
            Box::new(|s: &mut Scene| {
                for i in 0..2000 {
                    let (x, y) = ((i % 100) as f32 * 26.0, (i / 100) as f32 * 80.0);
                    s.glyph(Rect::new(x, y, 20.0, 28.0), [0.0, 0.0, 0.01, 0.014], Color::WHITE, false, Clip::NONE);
                }
            }),
        ),
    ];
    let mut scene = Scene::new();
    for (name, build) in &scenes {
        scene.reset(Color::hex(0x111111));
        build(&mut scene);
        // aufwärmen
        for _ in 0..5 {
            r.render(&scene, &view, w, h);
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
        }
        // Dauerlast: 120 Frames am Stück einreichen, dann einmal warten → GPU taktet hoch.
        let n = 120;
        let mut best = f32::MAX;
        for _round in 0..3 {
            let t = Instant::now();
            for _ in 0..n {
                r.render(&scene, &view, w, h);
            }
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            best = best.min(t.elapsed().as_secs_f32() * 1000.0 / n as f32);
        }
        println!(
            "{:<26} {:>5} instances   {:>6.3} ms/frame (sustained)  → {:>5.0} fps possible",
            name,
            scene.len(),
            best,
            1000.0 / best
        );
    }
}
