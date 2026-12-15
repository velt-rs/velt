// Velt FX-Shader – Gauß-Schatten (analytisch), Milchglas (Backdrop-Blur), Area-Strips & Ringbögen.
// Wird erst kompiliert, wenn eine Szene FX-Instanzen enthält (oder nach Frame 1 im Hintergrund).
// Der Renderer hängt diese Datei an ui.wgsl an (Bindungen, Instanzen, SDF, Flächen, Glyphen): „fx“
// zeichnet auch die Flächen, Glyphen und Linien zwischen zwei Effekten – mit demselben Code wie „ui“,
// ohne Pipeline-Wechsel und eigenen Draw-Call (siehe `compute_runs`).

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
        case 0u: { out = quad(v, inst); }
        case 1u: { out = shadow(v, inst); }
        case 2u: { out = mono_glyph(v, inst); }
        case 3u: { out = color_glyph(v, inst); }
        case 4u: { out = backdrop(v, inst); }
        case 5u: { out = line_seg(v, inst); }
        case 6u: { out = area_strip(v, inst); }
        case 7u: { out = arc_seg(v, inst); }
        default: { }
    }
    return out * clip_a;
}
