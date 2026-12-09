// Velt UI-Shader – Flächen (Squircle/Verlauf/Rahmen), Glyphen & Linien in einem Draw-Call.
// FX (Schatten, Milchglas, Area-Strips, Ringbögen) liegen getrennt in fx.wgsl für schnellen Kaltstart.
// Alle Koordinaten in physischen Pixeln. Antialiasing über SDF auf 1 px genau.

struct Globals {
    viewport: vec2<f32>,
    text_contrast: f32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var mask_atlas: texture_2d<f32>;
@group(0) @binding(3) var color_atlas: texture_2d<f32>;
@group(0) @binding(4) var backdrop_tex: texture_2d<f32>;

// Instanzdaten liegen in einem Storage-Buffer. Pro Pixel werden nur Position, UV und
// der Instanz-Index interpoliert – die Felder lädt jeder Zweig selbst, nur was er braucht.
// (11 Vec4-Varyings pro Pixel waren auf Apple-GPUs ~6x teurer als die ganze SDF-Mathe.)
struct Inst {
    bounds: vec4<f32>,
    shape: vec4<f32>,
    radii: vec4<f32>,
    color: vec4<f32>,
    color2: vec4<f32>,
    border: vec4<f32>,
    grad: vec4<f32>,
    clip: vec4<f32>,
    params: vec4<f32>,
    kind: vec4<u32>,
};

@group(0) @binding(5) var<storage, read> insts: array<Inst>;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) p: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) idx: u32,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let c = corners[vi];
    let bounds = insts[ii].bounds;
    let shape = insts[ii].shape;
    let p = bounds.xy + c * bounds.zw;
    var o: VOut;
    o.pos = vec4<f32>(p.x / globals.viewport.x * 2.0 - 1.0, 1.0 - p.y / globals.viewport.y * 2.0, 0.0, 1.0);
    o.p = p;
    o.uv = shape.xy + c * shape.zw;
    o.idx = ii;
    return o;
}

// ---------------------------------------------------------------- SDF ----

// Radius je Quadrant (y zeigt nach unten): r = (tl, tr, br, bl)
fn pick_radius(p: vec2<f32>, r: vec4<f32>) -> f32 {
    if (p.x < 0.0) {
        return select(r.w, r.x, p.y < 0.0);
    }
    return select(r.z, r.y, p.y < 0.0);
}

// Abgerundete Box; smooth > 0 → Superellipsen-Ecke (Squircle, G2-stetig wie bei Apple).
fn sd_box(p: vec2<f32>, half: vec2<f32>, rad: f32, smoothing: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(rad);
    let m = max(q, vec2<f32>(0.0));
    var outer = length(m);
    if (smoothing > 0.01) {
        let n = 2.0 + 2.0 * smoothing;
        let k = max(m.x, m.y);
        if (k > 0.0) {
            let u = m / k;
            outer = k * pow(pow(u.x, n) + pow(u.y, n), 1.0 / n);
        }
    }
    return outer + min(max(q.x, q.y), 0.0) - rad;
}

// ------------------------------------------------------------- Farbe ----

fn oklab_to_srgb(lab: vec3<f32>) -> vec3<f32> {
    let l_ = lab.x + 0.3963377774 * lab.y + 0.2158037573 * lab.z;
    let m_ = lab.x - 0.1055613458 * lab.y - 0.0638541728 * lab.z;
    let s_ = lab.x - 0.0894841775 * lab.y - 1.2914855480 * lab.z;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let lin = clamp(vec3<f32>(
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ), vec3<f32>(0.0), vec3<f32>(1.0));
    let lo = lin * 12.92;
    let hi = 1.055 * pow(lin, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, lin <= vec3<f32>(0.0031308));
}

// Interleaved Gradient Noise – Dithering gegen Banding in Verläufen.
fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

// Verlauf in OKLab (Farben vormultipliziert) → gerades sRGB-Alpha.
fn gradient(p: vec2<f32>, g: vec4<f32>, c0: vec4<f32>, c1: vec4<f32>) -> vec4<f32> {
    let dir = g.zw - g.xy;
    let t = saturate(dot(p - g.xy, dir) / max(dot(dir, dir), 1e-6));
    let m = mix(c0, c1, t);
    if (m.a <= 0.0001) {
        return vec4<f32>(0.0);
    }
    var rgb = oklab_to_srgb(m.xyz / m.a);
    rgb = rgb + (ign(p) - 0.5) / 255.0;
    return vec4<f32>(rgb, m.a);
}

// -------------------------------------------------------------- Arten ----

fn premul(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.rgb * c.a, c.a);
}

fn quad(v: VOut, inst: Inst) -> vec4<f32> {
    let shape = inst.shape;
    let params = inst.params;
    let half = shape.zw * 0.5;
    let rel = v.p - (shape.xy + half);
    let d = sd_box(rel, half, pick_radius(rel, inst.radii), params.y);
    let a = saturate(0.5 - d);
    if (a <= 0.0) {
        return vec4<f32>(0.0);
    }
    var fill = inst.color;
    if ((inst.kind.y & 1u) != 0u) {
        fill = gradient(v.p, inst.grad, fill, inst.color2);
    }
    var col = premul(fill);
    let bw = params.x;
    if (bw > 0.0) {
        let inner = saturate(0.5 - (d + bw));
        let b = premul(inst.border) * (1.0 - inner);
        col = b + col * (1.0 - b.a);
    }
    return col * a;
}

fn mono_glyph(v: VOut, inst: Inst) -> vec4<f32> {
    let color = inst.color;
    var a = textureSampleLevel(mask_atlas, samp, v.uv, 0.0).r;
    // Helle Schrift auf dunklem Grund wirkt in Gamma-Blending zu dünn → leicht anheben.
    let lum = dot(color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    a = pow(a, mix(1.0, globals.text_contrast, lum));
    return premul(color) * a;
}

fn color_glyph(v: VOut, inst: Inst) -> vec4<f32> {
    let c = textureSampleLevel(color_atlas, samp, v.uv, 0.0);
    return premul(c) * inst.color.a;
}

fn clip_alpha(v: VOut, inst: Inst) -> f32 {
    if ((inst.kind.y & 8u) == 0u) {
        return 1.0;
    }
    let ch = inst.clip.zw * 0.5;
    let cd = sd_box(v.p - (inst.clip.xy + ch), ch, min(inst.params.w, min(ch.x, ch.y)), 0.0);
    return saturate(0.5 - cd);
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let denom = max(dot(ba, ba), 1e-6);
    let h = clamp(dot(pa, ba) / denom, 0.0, 1.0);
    return length(pa - ba * h);
}

// Anti-aliased Kapsel-Linie in einem Draw-Call.
fn line_seg(v: VOut, inst: Inst) -> vec4<f32> {
    let d = sd_segment(v.p, inst.shape.xy, inst.shape.zw) - inst.params.x;
    let a = saturate(0.5 - d);
    return premul(inst.color) * a;
}

// Pipeline „ui“: Flächen (Squircle, Rahmen, Verlauf), Linien & Glyphen – niedrige Registerlast für Maximal-FPS.
@fragment
fn fs_ui(v: VOut) -> @location(0) vec4<f32> {
    let inst = insts[v.idx];
    let clip_a = clip_alpha(v, inst);
    if (clip_a <= 0.0) {
        discard;
    }
    var out = vec4<f32>(0.0);
    switch inst.kind.x {
        case 0u: { out = quad(v, inst); }
        case 2u: { out = mono_glyph(v, inst); }
        case 3u: { out = color_glyph(v, inst); }
        case 5u: { out = line_seg(v, inst); }
        default: { }
    }
    return out * clip_a;
}
