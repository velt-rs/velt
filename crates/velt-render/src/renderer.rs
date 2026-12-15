//! wgpu-Renderer: ein Uber-Shader, ein Instanz-Buffer, ein Draw-Call pro Pass.
//!
//! Ohne Glas: 1 Pass direkt in die Swapchain. Mit Glas: Offscreen-Ziel, an jeder
//! Glas-Fläche ein Dual-Kawase-Blur (4 Stufen, halbe → 1/16 Auflösung), dann weiter.

use crate::atlas::{COLOR_ATLAS_SIZE, GlyphAtlas, MASK_ATLAS_SIZE};
use crate::scene::{Instance, Scene};
use bytemuck::{Pod, Zeroable};
use std::mem::size_of;
use std::ops::Range;
use std::sync::mpsc::{self, Receiver};
use velt_core::Color;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
struct Globals {
    viewport: [f32; 2],
    text_contrast: f32,
    _pad: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BlurParams {
    half_texel: [f32; 2],
    offset: f32,
    _pad: f32,
}

const GLOBALS_SIZE: wgpu::BufferSize = wgpu::BufferSize::new(size_of::<Globals>() as u64).unwrap();
const COPY_ALIGN: wgpu::BufferSize = wgpu::BufferSize::new(wgpu::COPY_BUFFER_ALIGNMENT).unwrap();
/// Mindestgröße der wiederverwendeten Upload-Puffer (Globals + Instanzen eines Frames).
const UPLOAD_CHUNK: u64 = 64 * 1024;

const BLUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const BLUR_LEVELS: usize = 4;
const BLUR_OFFSET: f32 = 1.6;

/// Zahlen eines gerenderten Frames (für den Inspector).
#[derive(Clone, Copy, Debug, Default)]
pub struct RenderStats {
    pub instances: u32,
    pub draw_calls: u32,
    pub passes: u32,
    pub uploaded_glyphs: u32,
}

struct BlurPipelines {
    bgl: wgpu::BindGroupLayout,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    copy: wgpu::RenderPipeline,
}

struct BlurPass {
    bind_group: wgpu::BindGroup,
    dst: usize,
    dst_size: (u32, u32),
    up: bool,
    _params: wgpu::Buffer,
}

struct Offscreen {
    width: u32,
    height: u32,
    _scene_tex: wgpu::Texture,
    scene_view: wgpu::TextureView,
    levels: Vec<(wgpu::Texture, wgpu::TextureView)>,
    passes: Vec<BlurPass>,
    copy_bind_group: wgpu::BindGroup,
    _copy_params: wgpu::Buffer,
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    /// Haupt-Pipeline „ui“ (Flächen + Glyphen + Linien) – sofort zum Kaltstart kompiliert.
    ui_pipeline: wgpu::RenderPipeline,
    /// Lazy-Pipeline „fx“ (Schatten, Glas, Area, Arcs) – im Hintergrund kompiliert (parallel zur
    /// „ui“-Pipeline mit [`Renderer::new_warm`], sonst nach Frame 1) oder bei Bedarf sofort.
    fx_pipeline: Option<wgpu::RenderPipeline>,
    fx_warmup: Option<Receiver<wgpu::RenderPipeline>>,
    /// Blur-Pipelines aus dem Hintergrund-Thread (nach „fx“ kompiliert), falls angestoßen.
    blur_warmup: Option<Receiver<BlurPipelines>>,
    bgl: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    sampler: wgpu::Sampler,
    mask_tex: wgpu::Texture,
    mask_view: wgpu::TextureView,
    /// Farb-Atlas (RGBA): bis zur ersten farbigen Glyphe (Emoji, Bild, farbiges SVG, Verlauf) nur
    /// 1×1 – volle Größe kostet 16 MB, auf Grafik im Prozessor direkt Arbeitsspeicher.
    color_tex: wgpu::Texture,
    color_view: wgpu::TextureView,
    /// Zählt jeden Austausch von `color_tex`; Zeichenziele mit älterem Stand binden neu.
    color_gen: u32,
    /// Lazy: wird erst kompiliert, wenn tatsächlich eine Glas-Fläche gezeichnet wird (schnellerer Kaltstart).
    blur: Option<BlurPipelines>,
    dummy_view: wgpu::TextureView,
    /// Das Zeichenziel von [`Renderer::render`] (Hauptfenster, Headless); weitere Fenster bringen
    /// ihr eigenes mit ([`Renderer::render_to`]).
    t: RenderTarget,
    /// Upload-Ring: gemappte Staging-Puffer, die Frame für Frame wiederverwendet werden. Die Kopien
    /// landen im Command-Buffer des Frames. `queue.write_buffer`/`write_texture` legten dagegen je
    /// Aufruf einen neuen Puffer an (Metal: Allokation + Freigabe pro Frame) und einen zweiten
    /// Command-Buffer obendrauf.
    belt: wgpu::util::StagingBelt,
    /// Glyphen-Atlas (CPU-Seite) – der Painter legt hier Glyphen ab.
    pub atlas: GlyphAtlas,
    /// < 1.0 macht helle Schrift kräftiger (Gamma-Ausgleich).
    pub text_contrast: f32,
}

/// Was je Zeichenziel gilt: Instanz- und Globals-Puffer, Bind-Group, Blur-Zwischenbilder und der
/// zuletzt hochgeladene Stand. Mehrere Fenster teilen sich Device, Pipelines und Glyphen-Atlas
/// eines [`Renderer`]s; jedes weitere Fenster bekommt ein eigenes Ziel ([`Renderer::new_target`]),
/// sonst würden sich Upload-Cache und Blur-Texturen (Fenstergröße) gegenseitig verdrängen.
pub struct RenderTarget {
    runs: Vec<(u32, u32, u8)>,
    bind_group: wgpu::BindGroup,
    globals: wgpu::Buffer,
    /// Zuletzt hochgeladene Globals – unverändert (fast immer) wird nichts geschrieben.
    globals_written: Option<Globals>,
    instances: wgpu::Buffer,
    instance_cap: usize,
    /// Stand des Farb-Atlas (`Renderer::color_gen`), auf den `bind_group` zeigt.
    color_gen: u32,
    offscreen: Option<Offscreen>,
    uploaded: Option<(u64, usize)>,
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    w: u32,
    h: u32,
    usage: wgpu::TextureUsages,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

fn fullscreen_pipeline(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    fs: &str,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_full"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fs),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn wgpu_color(c: Color) -> wgpu::Color {
    // Ziel ist ein Nicht-sRGB-Format: Werte landen 1:1 im Framebuffer.
    wgpu::Color { r: c.r as f64, g: c.g as f64, b: c.b as f64, a: c.a as f64 }
}

impl Renderer {
    /// Renderer mit sofort kompilierter „ui“-Pipeline; „fx“ und Blur folgen bei Bedarf (oder mit
    /// [`Renderer::spawn_fx_warmup`] im Hintergrund).
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::build(device, queue, format, false)
    }

    /// Für den Fensterstart: wie [`Renderer::new`], kompiliert aber „fx“ und danach die
    /// Blur-Pipelines sofort in einem eigenen Thread – parallel zur „ui“-Pipeline. Der erste Frame
    /// wartet so auf keinen Shader-Compiler mehr, auch wenn er Schatten oder Glas zeichnet
    /// (DirectX 12 übersetzt jede Pipeline über FXC/DXC und braucht dafür ein Vielfaches von Metal).
    pub fn new_warm(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::build(device, queue, format, true)
    }

    fn build(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, warm: bool) -> Self {
        let device = device.clone();
        let queue = queue.clone();

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("velt-linear"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let sampled = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let (mask_tex, mask_view) = texture(
            &device,
            "velt-mask-atlas",
            wgpu::TextureFormat::R8Unorm,
            MASK_ATLAS_SIZE,
            MASK_ATLAS_SIZE,
            sampled,
        );
        // Platzhalter; die volle Größe legt `flush_atlas` bei der ersten farbigen Glyphe an.
        let (color_tex, color_view) =
            texture(&device, "velt-color-atlas", wgpu::TextureFormat::Rgba8Unorm, 1, 1, sampled);
        let (_dummy_tex, dummy_view) = texture(&device, "velt-dummy", wgpu::TextureFormat::Rgba8Unorm, 1, 1, sampled);

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("velt-ui-bgl"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                sampler_entry(1),
                tex_entry(2),
                tex_entry(3),
                tex_entry(4),
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("velt-ui-layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        // Erst den Hintergrund-Thread starten, dann „ui“ hier kompilieren: beide Compiler laufen parallel.
        let (fx_warmup, blur_warmup) =
            if warm { Self::spawn_warmup(&device, &pipeline_layout, format, true) } else { (None, None) };
        let ui_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("velt-ui-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui.wgsl").into()),
        });
        let ui_pipeline = Self::build_pipeline(&device, &pipeline_layout, &ui_shader, "velt-ui", "fs_ui", format);

        let t = Self::make_target(&device, &bgl, &sampler, &mask_view, &color_view, &dummy_view, 0);
        let belt = wgpu::util::StagingBelt::new(device.clone(), UPLOAD_CHUNK);

        Self {
            device,
            queue,
            format,
            ui_pipeline,
            fx_pipeline: None,
            fx_warmup,
            blur_warmup,
            bgl,
            pipeline_layout,
            sampler,
            mask_tex,
            mask_view,
            color_tex,
            color_view,
            color_gen: 0,
            blur: None,
            dummy_view,
            t,
            belt,
            atlas: GlyphAtlas::new(),
            text_contrast: 0.82,
        }
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Puffer und Bind-Group eines Zeichenziels (Instanzen, Globals; Backdrop zunächst leer).
    fn make_target(
        device: &wgpu::Device,
        bgl: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        mask_view: &wgpu::TextureView,
        color_view: &wgpu::TextureView,
        dummy_view: &wgpu::TextureView,
        color_gen: u32,
    ) -> RenderTarget {
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("velt-globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instance_cap = 4096;
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("velt-instances"),
            size: (instance_cap * size_of::<Instance>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group =
            Self::make_main_bind_group(device, bgl, &globals, sampler, mask_view, color_view, dummy_view, &instances);
        RenderTarget {
            runs: Vec::new(),
            bind_group,
            globals,
            globals_written: None,
            instances,
            instance_cap,
            color_gen,
            offscreen: None,
            uploaded: None,
        }
    }

    /// Eigenes Zeichenziel für ein weiteres Fenster: teilt Device, Pipelines und Glyphen-Atlas mit
    /// diesem Renderer. Zeichnen mit [`Renderer::render_to`].
    pub fn new_target(&self) -> RenderTarget {
        Self::make_target(
            &self.device,
            &self.bgl,
            &self.sampler,
            &self.mask_view,
            &self.color_view,
            &self.dummy_view,
            self.color_gen,
        )
    }

    /// Wie [`Renderer::render`], aber mit dem Zeichenziel eines weiteren Fensters.
    pub fn render_to(
        &mut self,
        target: &mut RenderTarget,
        scene: &Scene,
        view: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) -> RenderStats {
        std::mem::swap(&mut self.t, target);
        let stats = self.render(scene, view, width, height);
        std::mem::swap(&mut self.t, target);
        stats
    }

    /// Wie [`Renderer::capture`], aber mit dem Zeichenziel eines weiteren Fensters.
    pub fn capture_to(&mut self, target: &mut RenderTarget, scene: &Scene, width: u32, height: u32) -> Vec<u8> {
        std::mem::swap(&mut self.t, target);
        let px = self.capture(scene, width, height);
        std::mem::swap(&mut self.t, target);
        px
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    fn build_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        label: &str,
        fs: &str,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn build_fx_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let fx_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("velt-fx-shader"),
            // „fx“ kann alles, was „ui“ kann (siehe `compute_runs`): fx.wgsl baut auf ui.wgsl auf.
            source: wgpu::ShaderSource::Wgsl(
                concat!(include_str!("shaders/ui.wgsl"), "\n", include_str!("shaders/fx.wgsl")).into(),
            ),
        });
        Self::build_pipeline(device, layout, &fx_shader, "velt-fx", "fs_fx", format)
    }

    /// Kompiliert die FX-Pipeline (`shadow`/`backdrop`/`area`/`arc`) nach dem ersten sichtbaren Frame
    /// im Hintergrund, damit weder Kaltstart noch spätere Schatten/Charts ruckeln. Ohne Wirkung,
    /// wenn sie schon da ist oder läuft ([`Renderer::new_warm`]).
    pub fn spawn_fx_warmup(&mut self) {
        if self.fx_pipeline.is_some() || self.fx_warmup.is_some() {
            return;
        }
        let (fx, _) = Self::spawn_warmup(&self.device, &self.pipeline_layout, self.format, false);
        self.fx_warmup = fx;
    }

    /// Ein Hintergrund-Thread kompiliert „fx“ und – mit `blur` – danach die Blur-Pipelines; jedes
    /// Ergebnis kommt über seinen eigenen Kanal, sobald es fertig ist.
    #[allow(clippy::type_complexity)]
    fn spawn_warmup(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        format: wgpu::TextureFormat,
        blur: bool,
    ) -> (Option<Receiver<wgpu::RenderPipeline>>, Option<Receiver<BlurPipelines>>) {
        let (device, layout) = (device.clone(), layout.clone());
        let (fx_tx, fx_rx) = mpsc::channel();
        let (blur_tx, blur_rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("velt-pipelines".into()).spawn(move || {
            let _ = fx_tx.send(Self::build_fx_pipeline(&device, &layout, format));
            if blur {
                let _ = blur_tx.send(Self::build_blur_pipelines(&device, format));
            }
        });
        // Kein Thread: alles bleibt bei Bedarf synchron (`ensure_*`).
        if spawned.is_err() {
            return (None, None);
        }
        (Some(fx_rx), blur.then_some(blur_rx))
    }

    fn ensure_fx_pipeline(&mut self) {
        if self.fx_pipeline.is_some() {
            return;
        }
        if let Some(rx) = self.fx_warmup.take()
            && let Ok(p) = rx.recv()
        {
            self.fx_pipeline = Some(p);
            return;
        }
        self.fx_pipeline = Some(Self::build_fx_pipeline(&self.device, &self.pipeline_layout, self.format));
    }

    #[allow(clippy::too_many_arguments)]
    fn make_main_bind_group(
        device: &wgpu::Device,
        bgl: &wgpu::BindGroupLayout,
        globals: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        mask: &wgpu::TextureView,
        color: &wgpu::TextureView,
        backdrop: &wgpu::TextureView,
        instances: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("velt-ui-bg"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(mask) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(color) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(backdrop) },
                wgpu::BindGroupEntry { binding: 5, resource: instances.as_entire_binding() },
            ],
        })
    }

    fn ensure_blur_pipelines(&mut self) {
        if self.blur.is_some() {
            return;
        }
        if let Some(rx) = self.blur_warmup.take()
            && let Ok(b) = rx.recv()
        {
            self.blur = Some(b);
            return;
        }
        self.blur = Some(Self::build_blur_pipelines(&self.device, self.format));
    }

    fn build_blur_pipelines(device: &wgpu::Device, format: wgpu::TextureFormat) -> BlurPipelines {
        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("velt-blur-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/blur.wgsl").into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("velt-blur-bgl"),
            entries: &[tex_entry(0), sampler_entry(1), uniform_entry(2, wgpu::ShaderStages::FRAGMENT)],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("velt-blur-layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let down = fullscreen_pipeline(device, "velt-blur-down", &layout, &blur_shader, "fs_down", BLUR_FORMAT);
        let up = fullscreen_pipeline(device, "velt-blur-up", &layout, &blur_shader, "fs_up", BLUR_FORMAT);
        let copy = fullscreen_pipeline(device, "velt-copy", &layout, &blur_shader, "fs_copy", format);
        BlurPipelines { bgl, down, up, copy }
    }

    fn blur_bind_group(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bgl: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        src: &wgpu::TextureView,
        sw: u32,
        sh: u32,
    ) -> (wgpu::BindGroup, wgpu::Buffer) {
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("velt-blur-params"),
            size: size_of::<BlurParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let p = BlurParams { half_texel: [0.5 / sw as f32, 0.5 / sh as f32], offset: BLUR_OFFSET, _pad: 0.0 };
        queue.write_buffer(&params, 0, bytemuck::bytes_of(&p));
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("velt-blur-bg"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(src) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: params.as_entire_binding() },
            ],
        });
        (bg, params)
    }

    fn ensure_offscreen(&mut self, w: u32, h: u32) {
        self.ensure_blur_pipelines();
        if let Some(o) = &self.t.offscreen
            && o.width == w
            && o.height == h
        {
            return;
        }
        let bgl = &self.blur.as_ref().expect("blur pipelines").bgl;
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC;
        let (scene_tex, scene_view) = texture(&self.device, "velt-offscreen", self.format, w, h, usage);
        let level_size = |i: usize| ((w >> (i + 1)).max(1), (h >> (i + 1)).max(1));
        let levels: Vec<_> = (0..BLUR_LEVELS)
            .map(|i| {
                let (lw, lh) = level_size(i);
                texture(&self.device, "velt-blur-level", BLUR_FORMAT, lw, lh, usage)
            })
            .collect();
        let mut passes = Vec::new();
        for i in 0..BLUR_LEVELS {
            let (src, sw, sh) = if i == 0 {
                (&scene_view, w, h)
            } else {
                let (lw, lh) = level_size(i - 1);
                (&levels[i - 1].1, lw, lh)
            };
            let (bind_group, params) =
                Self::blur_bind_group(&self.device, &self.queue, bgl, &self.sampler, src, sw, sh);
            passes.push(BlurPass { bind_group, dst: i, dst_size: level_size(i), up: false, _params: params });
        }
        for i in (0..BLUR_LEVELS - 1).rev() {
            let (sw, sh) = level_size(i + 1);
            let (bind_group, params) =
                Self::blur_bind_group(&self.device, &self.queue, bgl, &self.sampler, &levels[i + 1].1, sw, sh);
            passes.push(BlurPass { bind_group, dst: i, dst_size: level_size(i), up: true, _params: params });
        }
        let (copy_bind_group, copy_params) =
            Self::blur_bind_group(&self.device, &self.queue, bgl, &self.sampler, &scene_view, w, h);
        self.t.bind_group = Self::make_main_bind_group(
            &self.device,
            &self.bgl,
            &self.t.globals,
            &self.sampler,
            &self.mask_view,
            &self.color_view,
            &levels[0].1,
            &self.t.instances,
        );
        self.t.color_gen = self.color_gen;
        self.t.offscreen = Some(Offscreen {
            width: w,
            height: h,
            _scene_tex: scene_tex,
            scene_view,
            levels,
            passes,
            copy_bind_group,
            _copy_params: copy_params,
        });
    }

    /// Neue Glyphen hochladen; zählt die Glyphen, nicht die (zusammengefassten) Kopien.
    fn flush_atlas(&mut self) -> u32 {
        let glyphs = self.atlas.uploads.len() as u32;
        let uploads = self.atlas.take_uploads();
        if self.color_gen == 0 && uploads.iter().any(|u| u.color) {
            let sampled = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
            (self.color_tex, self.color_view) = texture(
                &self.device,
                "velt-color-atlas",
                wgpu::TextureFormat::Rgba8Unorm,
                COLOR_ATLAS_SIZE,
                COLOR_ATLAS_SIZE,
                sampled,
            );
            self.color_gen = 1;
        }
        for u in &uploads {
            let (tex, bpp) = if u.color { (&self.color_tex, 4) } else { (&self.mask_tex, 1) };
            if u.data.len() < (u.w * u.h * bpp) as usize {
                continue;
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: u.x, y: u.y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                &u.data,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(u.w * bpp), rows_per_image: Some(u.h) },
                wgpu::Extent3d { width: u.w, height: u.h, depth_or_array_layers: 1 },
            );
        }
        glyphs
    }

    /// Bind-Group des aktuellen Zeichenziels neu bauen (nach einem Austausch des Farb-Atlas).
    fn rebind_target(&mut self) {
        let backdrop = self.t.offscreen.as_ref().map(|o| &o.levels[0].1).unwrap_or(&self.dummy_view);
        self.t.bind_group = Self::make_main_bind_group(
            &self.device,
            &self.bgl,
            &self.t.globals,
            &self.sampler,
            &self.mask_view,
            &self.color_view,
            backdrop,
            &self.t.instances,
        );
        self.t.color_gen = self.color_gen;
    }

    fn upload_instances(&mut self, encoder: &mut wgpu::CommandEncoder, inst: &[Instance]) {
        let bytes: &[u8] = bytemuck::cast_slice(inst);
        if bytes.is_empty() {
            return;
        }
        if inst.len() > self.t.instance_cap {
            self.t.instance_cap = inst.len().next_power_of_two();
            self.t.instances = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("velt-instances"),
                size: (self.t.instance_cap * size_of::<Instance>()) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.rebind_target();
        }
        // Auf Zweierpotenzen aufgerundet: der Ring braucht dann nur wenige Puffergrößen, auch wenn die
        // Instanzzahl von Frame zu Frame schwankt (Scrollen, Tippen).
        let len = bytes.len() as u64;
        let slice =
            self.belt.allocate(wgpu::BufferSize::new(len.next_power_of_two()).unwrap_or(COPY_ALIGN), COPY_ALIGN);
        let (staging, at) = (slice.buffer().clone(), slice.offset());
        slice.get_mapped_range_mut().expect("upload buffer is mapped").slice(..bytes.len()).copy_from_slice(bytes);
        encoder.copy_buffer_to_buffer(&staging, at, &self.t.instances, 0, len);
    }

    fn main_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        range: Range<u32>,
        clear: Option<wgpu::Color>,
    ) -> u32 {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("velt-main-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: match clear {
                        Some(c) => wgpu::LoadOp::Clear(c),
                        None => wgpu::LoadOp::Load,
                    },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if range.is_empty() {
            return 0;
        }
        pass.set_bind_group(0, &self.t.bind_group, &[]);
        let mut current = u8::MAX;
        let mut draws = 0;
        for &(start, end, p) in &self.t.runs {
            let (s, e) = (start.max(range.start), end.min(range.end));
            if s >= e {
                continue;
            }
            if p != current {
                let pipe = if p == 0 { &self.ui_pipeline } else { self.fx_pipeline.as_ref().expect("fx pipeline") };
                pass.set_pipeline(pipe);
                current = p;
            }
            pass.draw(0..6, s..e);
            draws += 1;
        }
        draws
    }

    /// Zusammenhängende Läufe gleicher Pipeline (für möglichst wenige Draw-Calls).
    /// Läufe je Pipeline (Anfang, Ende, 0 = „ui“, 1 = „fx“). Flächen, Glyphen und Linien zwischen
    /// zwei FX-Läufen zeichnet „fx“ gleich mit, solange es höchstens [`ABSORB_UI`] sind – in
    /// derselben Reihenfolge, ein Draw-Call statt drei (Karten mit Schatten: zwei je Karte).
    /// Längere Strecken (Text) bleiben bei der schlanken „ui“-Pipeline.
    fn compute_runs(&mut self, inst: &[Instance]) {
        compute_runs(inst, &mut self.t.runs);
    }

    fn fullscreen_pass(
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        bind_group: &wgpu::BindGroup,
        target: &wgpu::TextureView,
        scissor: Option<[u32; 4]>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("velt-fullscreen-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: if scissor.is_some() { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        if let Some([x, y, w, h]) = scissor {
            pass.set_scissor_rect(x, y, w, h);
        }
        pass.draw(0..3, 0..1);
    }

    /// Fasst nicht-überlappende Glas-Flächen in gemeinsame Blur-Batches zusammen und
    /// berechnet pro Batch die minimale Scissor-Region (spart bei mehreren Glas-Karten
    /// 3–10× GPU-Arbeit).
    fn plan_backdrop_batches(scene: &Scene, width: u32, height: u32) -> Vec<(u32, [f32; 4])> {
        let pad = 36.0f32; // Kawase-Halo für 4 Stufen
        let overlaps = |a: [f32; 4], b: [f32; 4]| -> bool {
            a[0] < b[0] + b[2] && a[0] + a[2] > b[0] && a[1] < b[1] + b[3] && a[1] + a[3] > b[1]
        };
        let expand = |r: [f32; 4]| -> [f32; 4] {
            let x0 = (r[0] - pad).max(0.0);
            let y0 = (r[1] - pad).max(0.0);
            let x1 = (r[0] + r[2] + pad).min(width as f32);
            let y1 = (r[1] + r[3] + pad).min(height as f32);
            [x0, y0, (x1 - x0).max(1.0), (y1 - y0).max(1.0)]
        };
        let union = |a: [f32; 4], b: [f32; 4]| -> [f32; 4] {
            let x0 = a[0].min(b[0]);
            let y0 = a[1].min(b[1]);
            let x1 = (a[0] + a[2]).max(b[0] + b[2]);
            let y1 = (a[1] + a[3]).max(b[1] + b[3]);
            [x0, y0, x1 - x0, y1 - y0]
        };
        let mut batches: Vec<(u32, [f32; 4])> = Vec::new();
        for &b in &scene.backdrops {
            let rect = expand(scene.instances[b as usize].bounds);
            let can_merge = if let Some(&(batch_start, _)) = batches.last() {
                // Prüfen, ob seit Beginn des aktuellen Batches irgendetwas innerhalb von `rect` gezeichnet wurde.
                let mut dirty = false;
                for idx in batch_start..b {
                    if overlaps(scene.instances[idx as usize].bounds, rect) {
                        dirty = true;
                        break;
                    }
                }
                !dirty
            } else {
                false
            };
            if can_merge {
                let last = batches.last_mut().unwrap();
                last.1 = union(last.1, rect);
            } else {
                batches.push((b, rect));
            }
        }
        batches
    }

    /// Rendert die Szene in `target` (Swapchain oder Textur im selben Format).
    pub fn render(&mut self, scene: &Scene, target: &wgpu::TextureView, width: u32, height: u32) -> RenderStats {
        let mut stats = RenderStats { instances: scene.instances.len() as u32, ..Default::default() };
        let mut encoder =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("velt-frame") });
        stats.uploaded_glyphs = self.flush_atlas();
        if self.t.color_gen != self.color_gen {
            self.rebind_target();
        }
        let g = Globals { viewport: [width as f32, height as f32], text_contrast: self.text_contrast, _pad: 0.0 };
        if self.t.globals_written != Some(g) {
            self.belt
                .write_buffer(&mut encoder, &self.t.globals, 0, GLOBALS_SIZE)
                .copy_from_slice(bytemuck::bytes_of(&g));
            self.t.globals_written = Some(g);
        }
        let key = (scene.version, scene.instances.len());
        if self.t.uploaded != Some(key) {
            self.upload_instances(&mut encoder, &scene.instances);
            self.compute_runs(&scene.instances);
            self.t.uploaded = Some(key);
        }
        if self.fx_pipeline.is_none() {
            if let Some(rx) = &self.fx_warmup
                && let Ok(p) = rx.try_recv()
            {
                self.fx_pipeline = Some(p);
                self.fx_warmup = None;
            }
            if self.fx_pipeline.is_none() && self.t.runs.iter().any(|&(_, _, p)| p == 1) {
                self.ensure_fx_pipeline();
            }
        }

        let clear = wgpu_color(scene.clear_color);
        let n = scene.instances.len() as u32;

        if scene.backdrops.is_empty() {
            stats.draw_calls += self.main_pass(&mut encoder, target, 0..n, Some(clear));
            stats.passes = 1;
        } else {
            self.ensure_offscreen(width, height);
            let batches = Self::plan_backdrop_batches(scene, width, height);
            let off = self.t.offscreen.as_ref().expect("offscreen");
            let blur = self.blur.as_ref().expect("blur");
            let mut start = 0u32;
            let mut first = true;
            for (b, region) in batches {
                stats.draw_calls +=
                    self.main_pass(&mut encoder, &off.scene_view, start..b, if first { Some(clear) } else { None });
                stats.passes += 1;
                first = false;
                for pass in &off.passes {
                    let pipeline = if pass.up { &blur.up } else { &blur.down };
                    let (dw, dh) = pass.dst_size;
                    let sx_scale = dw as f32 / width.max(1) as f32;
                    let sy_scale = dh as f32 / height.max(1) as f32;
                    let margin = 4u32;
                    let x0 = ((region[0] * sx_scale).floor() as u32).saturating_sub(margin);
                    let y0 = ((region[1] * sy_scale).floor() as u32).saturating_sub(margin);
                    let x1 = (((region[0] + region[2]) * sx_scale).ceil() as u32 + margin).min(dw);
                    let y1 = (((region[1] + region[3]) * sy_scale).ceil() as u32 + margin).min(dh);
                    let sc = if x1 > x0 && y1 > y0 { Some([x0, y0, x1 - x0, y1 - y0]) } else { None };
                    Self::fullscreen_pass(&mut encoder, pipeline, &pass.bind_group, &off.levels[pass.dst].1, sc);
                    stats.passes += 1;
                    stats.draw_calls += 1;
                }
                start = b;
            }
            stats.draw_calls +=
                self.main_pass(&mut encoder, &off.scene_view, start..n, if first { Some(clear) } else { None });
            Self::fullscreen_pass(&mut encoder, &blur.copy, &off.copy_bind_group, target, None);
            stats.passes += 2;
            stats.draw_calls += 1;
        }
        self.belt.finish();
        self.queue.submit(Some(encoder.finish()));
        // Upload-Puffer zurückholen: werden wieder gemappt, sobald die GPU mit ihnen fertig ist.
        self.belt.recall();
        stats
    }

    /// Headless: rendert in eine Textur und liest RGBA8 zurück (Screenshots, Snapshot-Tests).
    pub fn capture(&mut self, scene: &Scene, width: u32, height: u32) -> Vec<u8> {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::TEXTURE_BINDING;
        let (tex, view) = texture(&self.device, "velt-capture", self.format, width, height, usage);
        self.render(scene, &view, width, height);

        let bpr = (width * 4).div_ceil(256) * 256;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("velt-readback"),
            size: (bpr * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("velt-capture") });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.queue.submit(Some(enc.finish()));
        buf.map_async(wgpu::MapMode::Read, .., |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());

        let bgra = matches!(self.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        {
            let data = buf.get_mapped_range(..).expect("readback buffer is mapped");
            for y in 0..height {
                let row = &data[(y * bpr) as usize..][..(width * 4) as usize];
                for px in row.as_chunks::<4>().0 {
                    if bgra {
                        out.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                    } else {
                        out.extend_from_slice(px);
                    }
                }
            }
        }
        buf.unmap();
        out
    }
}

/// Höchstens so viele Instanzen der „ui“-Pipeline zwischen zwei FX-Läufen zeichnet „fx“ mit.
const ABSORB_UI: u32 = 128;

/// Siehe [`Renderer::compute_runs`].
fn compute_runs(inst: &[Instance], runs: &mut Vec<(u32, u32, u8)>) {
    runs.clear();
    let group = |k: u32| -> u8 {
        if matches!(
            k,
            crate::scene::KIND_SHADOW | crate::scene::KIND_BACKDROP | crate::scene::KIND_AREA | crate::scene::KIND_ARC
        ) {
            1
        } else {
            0
        }
    };
    let mut start = 0u32;
    for (i, x) in inst.iter().enumerate() {
        if i > 0 && group(x.kind[0]) != group(inst[i - 1].kind[0]) {
            runs.push((start, i as u32, group(inst[i - 1].kind[0])));
            start = i as u32;
        }
    }
    if let Some(last) = inst.last() {
        runs.push((start, inst.len() as u32, group(last.kind[0])));
    }
    // Kurze „ui“-Läufe zwischen zwei FX-Läufen an „fx“ geben und Nachbarn zusammenlegen.
    let mut w = 0;
    for r in 0..runs.len() {
        let (s, e, mut p) = runs[r];
        if p == 0 && e - s <= ABSORB_UI && w > 0 && runs[w - 1].2 == 1 && runs.get(r + 1).is_some_and(|n| n.2 == 1) {
            p = 1;
        }
        if w > 0 && runs[w - 1].2 == p {
            runs[w - 1].1 = e;
        } else {
            runs[w] = (s, e, p);
            w += 1;
        }
    }
    runs.truncate(w);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{KIND_GLYPH, KIND_QUAD, KIND_SHADOW};

    fn inst(kinds: &[(u32, usize)]) -> Vec<Instance> {
        let mut out = Vec::new();
        for &(k, n) in kinds {
            for _ in 0..n {
                let mut i: Instance = bytemuck::Zeroable::zeroed();
                i.kind[0] = k;
                out.push(i);
            }
        }
        out
    }

    /// Kurze Flächen-Läufe zwischen zwei Schatten zeichnet „fx“ mit, Anfang und Ende und lange
    /// Strecken bleiben bei „ui“; die Läufe decken alle Instanzen lückenlos in Reihenfolge ab.
    #[test]
    fn short_ui_runs_between_effects_join_the_fx_run() {
        let mut runs = Vec::new();
        let long = ABSORB_UI as usize + 1;
        // (Art, Anzahl) je Strecke → erwartete Läufe (Anfang, Ende, Pipeline).
        type Case<'a> = (&'a [(u32, usize)], &'a [(u32, u32, u8)]);
        let cases: [Case; 5] = [
            (&[(KIND_QUAD, 3)], &[(0, 3, 0)]),
            // Hintergrund, dann Karten: Schatten, Fläche, Glyphen, Schatten, Fläche.
            (
                &[(KIND_QUAD, 1), (KIND_SHADOW, 2), (KIND_QUAD, 3), (KIND_GLYPH, 5), (KIND_SHADOW, 2), (KIND_QUAD, 3)],
                &[(0, 1, 0), (1, 13, 1), (13, 16, 0)],
            ),
            (&[(KIND_SHADOW, 1), (KIND_QUAD, 4), (KIND_SHADOW, 1)], &[(0, 6, 1)]),
            (
                &[(KIND_SHADOW, 1), (KIND_GLYPH, long), (KIND_SHADOW, 1)],
                &[(0, 1, 1), (1, 1 + long as u32, 0), (1 + long as u32, 2 + long as u32, 1)],
            ),
            (&[], &[]),
        ];
        for (kinds, want) in cases {
            compute_runs(&inst(kinds), &mut runs);
            assert_eq!(runs, want, "{kinds:?}");
        }
    }
}
