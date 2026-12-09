// Velt FX-Shader – Gauß-Schatten (analytisch), Milchglas (Backdrop-Blur), Area-Strips & Ringbögen.
// Wird erst kompiliert, wenn eine Szene FX-Instanzen enthält (oder nach Frame 1 im Hintergrund).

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

fn pick_radius(p: vec2<f32>, r: vec4<f32>) -> f32 {
    if (p.x < 0.0) {
        return select(r.w, r.x, p.y < 0.0);
    }
    return select(r.z, r.y, p.y < 0.0);
}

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

fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

fn premul(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.rgb * c.a, c.a);
}

fn clip_alpha(v: VOut, inst: Inst) -> f32 {
    if ((inst.kind.y & 8u) == 0u) {
        return 1.0;
    }
    let ch = inst.clip.zw * 0.5;
    let cd = sd_box(v.p - (inst.clip.xy + ch), ch, min(inst.params.w, min(ch.x, ch.y)), 0.0);
    return saturate(0.5 - cd);
}

// ------------------------------------------------------------ Schatten ----
const PI: f32 = 3.14159265;

fn gaussian(x: f32, sigma: f32) -> f32 {
    return exp(-(x * x) / (2.0 * sigma * sigma)) / (sqrt(2.0 * PI) * sigma);
}

fn erf2(x: vec2<f32>) -> vec2<f32> {
    let s = sign(x);
    let a = abs(x);
    var r = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    r = r * r;
    return s - s / (r * r);
}

fn blur_x(x: f32, y: f32, sigma: f32, corner: f32, half: vec2<f32>) -> f32 {
    let delta = min(half.y - corner - abs(y), 0.0);
    let curved = half.x - corner + sqrt(max(0.0, corner * corner - delta * delta));
    let integral = 0.5 + 0.5 * erf2((x + vec2<f32>(-curved, curved)) * (sqrt(0.5) / sigma));
    return integral.y - integral.x;
}

fn shadow_alpha(p: vec2<f32>, half: vec2<f32>, corner: f32, sigma: f32) -> f32 {
    let low = p.y - half.y;
    let high = p.y + half.y;
    let start = clamp(-3.0 * sigma, low, high);
    let end = clamp(3.0 * sigma, low, high);
    let stp = (end - start) / 4.0;
    var y = start + stp * 0.5;
    var alpha = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        alpha = alpha + blur_x(p.x, p.y - y, sigma, corner, half) * gaussian(y, sigma) * stp;
        y = y + stp;
    }
    return alpha;
}

fn shadow(v: VOut, inst: Inst) -> vec4<f32> {
    let shape = inst.shape;
    let radii = inst.radii;
    let half = shape.zw * 0.5;
    let rel = v.p - (shape.xy + half);
    let r = pick_radius(rel, radii);
    let sigma = inst.params.z;
    let flags = inst.kind.y;
    if ((flags & 4u) != 0u) {
        let g = inst.grad;
        let gh = g.zw * 0.5;
        let grel = abs(v.p - (g.xy + gh));
        let inset = max(max(radii.x, radii.y), max(radii.z, radii.w)) + 1.5;
        if (grel.x < gh.x - inset && grel.y < gh.y - inset) {
            return vec4<f32>(0.0);
        }
    }
    var a = 0.0;
    if (sigma < 0.25) {
        a = saturate(0.5 - sd_box(rel, half, r, 0.0));
    } else {
        a = shadow_alpha(rel, half, r, sigma);
    }
    if ((flags & 2u) != 0u) {
        let g = inst.grad;
        let ch = g.zw * 0.5;
        let crel = v.p - (g.xy + ch);
        let cd = sd_box(crel, ch, pick_radius(crel, radii), 0.0);
        a = a * saturate(0.5 + cd);
    }
    return premul(inst.color) * a;
}

fn backdrop(v: VOut, inst: Inst) -> vec4<f32> {
    let shape = inst.shape;
    let params = inst.params;
    let tint = inst.color;
    let half = shape.zw * 0.5;
    let rel = v.p - (shape.xy + half);
    let d = sd_box(rel, half, pick_radius(rel, inst.radii), params.y);
    let a = saturate(0.5 - d);
    let uv = v.p / globals.viewport;
    var bg = textureSampleLevel(backdrop_tex, samp, uv, 0.0).rgb;
    let l = dot(bg, vec3<f32>(0.2126, 0.7152, 0.0722));
    bg = mix(vec3<f32>(l), bg, params.z);
    let rgb = mix(bg, tint.rgb, tint.a) + (ign(v.p) - 0.5) / 255.0;
    return vec4<f32>(rgb, 1.0) * a * params.x;
}

fn area_strip(v: VOut, inst: Inst) -> vec4<f32> {
    let x0 = inst.shape.x;
    let y0 = inst.shape.y;
    let x1 = inst.shape.z;
    let y1 = inst.shape.w;
    let dx = max(x1 - x0, 1e-4);
    let t = saturate((v.p.x - x0) / dx);
    let cy = mix(y0, y1, t);
    let slope = (y1 - y0) / dx;
    let inv_norm = inverseSqrt(1.0 + slope * slope);
    let top_a = saturate(0.5 + (v.p.y - cy) * inv_norm);
    let bot_a = saturate(0.5 + (inst.grad.y - v.p.y));
    let a = top_a * bot_a;
    if (a <= 0.0) {
        return vec4<f32>(0.0);
    }
    let gt = saturate((v.p.y - inst.grad.x) / max(inst.grad.y - inst.grad.x, 1.0));
    var c = mix(inst.color, inst.color2, gt);
    c = vec4<f32>(c.rgb + (ign(v.p) - 0.5) / 255.0, c.a);
    return premul(c) * a;
}

fn arc_seg(v: VOut, inst: Inst) -> vec4<f32> {
    let rel = v.p - inst.shape.xy;
    let r = length(rel);
    let outer_r = inst.shape.z;
    let inner_r = inst.shape.w;
    let mid_r = 0.5 * (outer_r + inner_r);
    let half_t = 0.5 * (outer_r - inner_r);
    let sweep = inst.grad.y;
    if (sweep >= 6.2830) {
        let d = abs(r - mid_r) - half_t;
        return premul(inst.color) * saturate(0.5 - d);
    }
    let start = inst.grad.x;
    let ang = atan2(rel.y, rel.x);
    var diff = ang - start;
    let tau = 6.283185307;
    diff = diff - floor(diff / tau) * tau;
    var d = 1e6;
    if (diff <= sweep) {
        d = abs(r - mid_r) - half_t;
    } else {
        let end_ang = start + sweep;
        let c0 = vec2<f32>(cos(start), sin(start));
        let c1 = vec2<f32>(cos(end_ang), sin(end_ang));
        if (inst.grad.z > 0.5) {
            d = min(length(rel - c0 * mid_r), length(rel - c1 * mid_r)) - half_t;
        } else {
            let q0 = c0 * clamp(dot(rel, c0), inner_r, outer_r);
            let q1 = c1 * clamp(dot(rel, c1), inner_r, outer_r);
            d = min(length(rel - q0), length(rel - q1));
        }
    }
    return premul(inst.color) * saturate(0.5 - d);
}

@fragment
fn fs_fx(v: VOut) -> @location(0) vec4<f32> {
    let inst = insts[v.idx];
    let clip_a = clip_alpha(v, inst);
    if (clip_a <= 0.0) {
        discard;
    }
    var out = vec4<f32>(0.0);
    switch inst.kind.x {
        case 1u: { out = shadow(v, inst); }
        case 4u: { out = backdrop(v, inst); }
        case 6u: { out = area_strip(v, inst); }
        case 7u: { out = arc_seg(v, inst); }
        default: { }
    }
    return out * clip_a;
}
