// Effect blocks (rects.rs): each an upright rectangle on screen in one
// colour, read from a buffer of them (16 bytes each), its corners made here.

struct ViewHead {
    clip_from_world: mat4x4<f32>,
};

struct RectParams {
    // x: how many are listed; y: the depth drawn at; z: pixels a unit of
    // the corners (1, or 0.5: rects.rs's `RectLayer`).
    a: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: ViewHead;
@group(2) @binding(0) var<uniform> p: RectParams;
// x: left and bottom (px, two signed 16-bit halves); y: right and top; z:
// colour (sRGB bytes, alpha last).
@group(2) @binding(1) var<storage, read> rects: array<vec4<u32>>;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) colour: vec4<f32>,
};

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn lo(v: u32) -> f32 {
    return f32(bitcast<i32>(v << 16u) >> 16u);
}

fn hi(v: u32) -> f32 {
    return f32(bitcast<i32>(v) >> 16u);
}

@vertex
fn vertex(@location(0) which: vec3<f32>) -> Out {
    var out: Out;
    let k = u32(which.x + 0.5);
    if which.x + 0.5 >= p.a.x {
        out.clip = vec4<f32>(-2.0, -2.0, 0.0, 1.0);
        out.colour = vec4<f32>(0.0);
        return out;
    }
    let r = rects[k];
    // The two triangles' corners (a b c, a c d).
    let ci = array<u32, 6>(0u, 1u, 1u, 0u, 1u, 0u);
    let cj = array<u32, 6>(0u, 0u, 1u, 0u, 1u, 1u);
    let corner = u32(which.y + 0.5);
    let x = select(lo(r.x), lo(r.y), ci[corner] == 1u) * p.a.z;
    let y = select(hi(r.x), hi(r.y), cj[corner] == 1u) * p.a.z;
    out.clip = view.clip_from_world * vec4<f32>(x, y, p.a.y, 1.0);
    let c = unpack4x8unorm(r.z);
    out.colour = vec4<f32>(to_linear(c.r), to_linear(c.g), to_linear(c.b), c.a);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    return in.colour;
}
