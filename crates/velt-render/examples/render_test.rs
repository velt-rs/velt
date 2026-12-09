//! Headless-Test des Renderers: zeichnet alle Primitive und speichert ein PNG.
//! `cargo run -p velt-render --example render_test -- out.png`
use velt_core::{Color, Corners, Point, Rect};
use velt_render::{Clip, Fill, Renderer, Scene, wgpu};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "render_test.png".into());
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("adapter");
    println!("GPU: {:?}", adapter.get_info().name);
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("device");
    let mut r = Renderer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    let (w, h) = (900u32, 520u32);
    let mut s = Scene::new();
    s.reset(Color::hex(0x0f1014));
    // Verlauf-Hintergrundblobs
    s.quad(
        Rect::new(40.0, 40.0, 380.0, 200.0),
        Corners::all(28.0),
        1.0,
        Fill::Linear {
            from: Point::new(40.0, 40.0),
            to: Point::new(420.0, 240.0),
            start: Color::oklch(0.65, 0.25, 290.0),
            end: Color::oklch(0.78, 0.17, 60.0),
        },
        0.0,
        Color::TRANSPARENT,
        Clip::NONE,
    );
    // Karte mit Schatten + Haarlinie
    let card = Rect::new(470.0, 40.0, 380.0, 200.0);
    s.shadow(
        card.translate(Point::new(0.0, 12.0)),
        Corners::all(20.0),
        18.0,
        Color::rgba(0.0, 0.0, 0.0, 0.55),
        Some(card),
        false,
        Clip::NONE,
    );
    s.quad(
        card,
        Corners::all(20.0),
        1.0,
        Fill::Solid(Color::hex(0x1b1c22)),
        1.0,
        Color::rgba(1.0, 1.0, 1.0, 0.10),
        Clip::NONE,
    );
    // Pillen-Buttons
    for i in 0..4 {
        let x = 500.0 + i as f32 * 86.0;
        s.quad(
            Rect::new(x, 180.0, 76.0, 36.0),
            Corners::all(18.0),
            1.0,
            Fill::Solid(Color::oklch(0.62, 0.2, 260.0 + i as f32 * 30.0)),
            0.0,
            Color::TRANSPARENT,
            Clip::NONE,
        );
    }
    // Squircle vs. Kreisbogen
    s.quad(
        Rect::new(60.0, 290.0, 180.0, 180.0),
        Corners::all(48.0),
        0.0,
        Fill::Solid(Color::hex(0x3b82f6)),
        0.0,
        Color::TRANSPARENT,
        Clip::NONE,
    );
    s.quad(
        Rect::new(270.0, 290.0, 180.0, 180.0),
        Corners::all(48.0),
        1.0,
        Fill::Solid(Color::hex(0x22c55e)),
        0.0,
        Color::TRANSPARENT,
        Clip::NONE,
    );
    // Clip mit runden Ecken
    s.quad(
        Rect::new(480.0, 280.0, 400.0, 100.0),
        Corners::ZERO,
        0.0,
        Fill::Solid(Color::hex(0xef4444)),
        0.0,
        Color::TRANSPARENT,
        Clip { rect: Rect::new(500.0, 290.0, 160.0, 160.0), radius: 30.0 },
    );
    // Glas über allem
    s.backdrop(
        Rect::new(300.0, 120.0, 300.0, 260.0),
        Corners::all(24.0),
        1.0,
        Color::rgba(0.12, 0.12, 0.16, 0.35),
        1.6,
        1.0,
        Clip::NONE,
    );
    s.quad(
        Rect::new(300.0, 120.0, 300.0, 260.0),
        Corners::all(24.0),
        1.0,
        Fill::Solid(Color::TRANSPARENT),
        1.0,
        Color::rgba(1.0, 1.0, 1.0, 0.18),
        Clip::NONE,
    );
    let t = std::time::Instant::now();
    let px = r.capture(&s, w, h);
    println!("capture {} Instanzen in {:?}", s.len(), t.elapsed());
    let file = std::fs::File::create(&out).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&px).unwrap();
    println!("gespeichert: {out}");
}
