// Dual-Kawase-Blur (Down/Up) + Kopier-Pass. Vollbild-Dreieck, keine Vertexbuffer.

struct BlurParams {
    half_texel: vec2<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> params: BlurParams;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> VOut {
    let x = f32((vi << 1u) & 2u);
    let y = f32(vi & 2u);
    var o: VOut;
    o.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    o.uv = vec2<f32>(x, y);
    return o;
}

fn tap(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(src, samp, uv, 0.0);
}

@fragment
fn fs_down(i: VOut) -> @location(0) vec4<f32> {
    let o = params.half_texel * params.offset;
    var sum = tap(i.uv) * 4.0;
    sum = sum + tap(i.uv - o);
    sum = sum + tap(i.uv + o);
    sum = sum + tap(i.uv + vec2<f32>(o.x, -o.y));
    sum = sum + tap(i.uv - vec2<f32>(o.x, -o.y));
    return sum / 8.0;
}

@fragment
fn fs_up(i: VOut) -> @location(0) vec4<f32> {
    let o = params.half_texel * params.offset;
    var sum = tap(i.uv + vec2<f32>(-o.x * 2.0, 0.0));
    sum = sum + tap(i.uv + vec2<f32>(-o.x, o.y)) * 2.0;
    sum = sum + tap(i.uv + vec2<f32>(0.0, o.y * 2.0));
    sum = sum + tap(i.uv + vec2<f32>(o.x, o.y)) * 2.0;
    sum = sum + tap(i.uv + vec2<f32>(o.x * 2.0, 0.0));
    sum = sum + tap(i.uv + vec2<f32>(o.x, -o.y)) * 2.0;
    sum = sum + tap(i.uv + vec2<f32>(0.0, -o.y * 2.0));
    sum = sum + tap(i.uv + vec2<f32>(-o.x, -o.y)) * 2.0;
    return sum / 12.0;
}

@fragment
fn fs_copy(i: VOut) -> @location(0) vec4<f32> {
    return tap(i.uv);
}
