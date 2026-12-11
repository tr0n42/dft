// The smoke module's drawing (game/src/smoke/): the world's blocks at the
// screen's grain, read from the step's fields (shaders/smoke.wgsl's slots).
// Opacity from thickness in quarter steps; colour from heat, sky light and
// the carried grain, one palette a block; every dither keyed to the grain
// the smoke carries, so it rides with the smoke.

struct ViewHead {
    clip_from_world: mat4x4<f32>,
};

struct D {
    // x, y: the grid's corner less the view's middle (m); z: pixels a
    // metre; w: depth drawn at.
    a: vec4<f32>,
    // x: cell (m); y: cells across; z: block (m); w: the depth of smoke a
    // block looks through (m).
    b: vec4<f32>,
    // x, y: the grid's corner (m, from the body's middle), for the blocks'
    // world grid; z: the share of phase B shown (0..1); w: the grain's
    // scale (m).
    c: vec4<f32>,
    // Palettes in the palette buffer: x FIRE's first entry, y its count;
    // z DUST's, w its count.
    pa: vec4<u32>,
    // x SOOT's, y its count; z STEAM's, w its count.
    pb: vec4<u32>,
};

@group(0) @binding(0) var<uniform> view: ViewHead;
@group(2) @binding(0) var<uniform> d: D;
@group(2) @binding(1) var<storage, read> f: array<f32>;
@group(2) @binding(2) var<storage, read> pal: array<vec4<f32>>;

const DUST: u32 = 6u;
const GA: u32 = 14u;
const LIGHT: u32 = 25u;
const SOLID: u32 = 22u;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec2<f32>,
};

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn at(slot: u32, x: i32, y: i32) -> f32 {
    let n = i32(d.b.y);
    let cx = clamp(x, 0, n - 1);
    let cy = clamp(y, 0, n - 1);
    let nn = u32(n);
    return f[slot * nn * nn + u32(cy * n + cx)];
}

fn sample(slot: u32, fx: f32, fy: f32) -> f32 {
    let gx = fx - 0.5;
    let gy = fy - 0.5;
    let x0 = i32(floor(gx));
    let y0 = i32(floor(gy));
    let tx = gx - f32(x0);
    let ty = gy - f32(y0);
    let a = mix(at(slot, x0, y0), at(slot, x0 + 1, y0), tx);
    let b = mix(at(slot, x0, y0 + 1), at(slot, x0 + 1, y0 + 1), tx);
    return mix(a, b, ty);
}

fn hash(q: vec2<i32>) -> f32 {
    var h = u32(q.x) * 73856093u ^ u32(q.y) * 19349663u;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffu) / 65536.0;
}

// Value noise over the carried coordinates, two octaves: -0.5..0.5.
fn vnoise(q: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(q));
    let t = q - floor(q);
    let s = t * t * (3.0 - 2.0 * t);
    let a = mix(hash(i), hash(i + vec2<i32>(1, 0)), s.x);
    let b = mix(hash(i + vec2<i32>(0, 1)), hash(i + vec2<i32>(1, 1)), s.x);
    return mix(a, b, s.y);
}

fn grain_at(q: vec2<f32>) -> f32 {
    return 0.65 * vnoise(q) + 0.35 * vnoise(q * 2.7 + vec2<f32>(3.1, 0.0)) - 0.5;
}

fn palette(first: u32, count: u32, t: f32) -> vec3<f32> {
    let i = min(u32(clamp(t, 0.0, 0.9999) * f32(count)), count - 1u);
    return pal[first + i].rgb;
}

@vertex
fn vertex(@location(0) pos: vec3<f32>) -> Out {
    var out: Out;
    let size = d.b.x * d.b.y;
    let local = pos.xy * size;
    let screen = (d.a.xy + local) * d.a.z;
    out.clip = view.clip_from_world * vec4<f32>(screen, d.a.w, 1.0);
    out.local = local;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    // The world block this pixel is in, and its middle in the grid's cells.
    let m = d.b.z;
    let world = d.c.xy + in.local;
    let blk = floor(world / m);
    let mid = (blk + 0.5) * m - d.c.xy;
    let fx = mid.x / d.b.x;
    let fy = mid.y / d.b.x;
    let n = d.b.y;
    if fx < 0.0 || fy < 0.0 || fx >= n || fy >= n {
        discard;
    }
    // (Never over the ground's cells.)
    if at(SOLID, i32(fx), i32(fy)) > 0.5 {
        discard;
    }
    let dust = max(sample(DUST, fx, fy), 0.0);
    let soot = max(sample(DUST + 1u, fx, fy), 0.0);
    let steam = max(sample(DUST + 2u, fx, fy), 0.0);
    let heat = max(sample(DUST + 3u, fx, fy), 0.0);
    let c = dust + soot + steam;
    if c < 1e-5 {
        discard;
    }
    // The grain the smoke carries: phase A or B by a fixed pattern of
    // blocks in the share of B shown, never blended.
    let ga = vec2<f32>(sample(GA, fx, fy), sample(GA + 1u, fx, fy));
    let gb = vec2<f32>(sample(GA + 2u, fx, fy), sample(GA + 3u, fx, fy));
    let use_b = hash(vec2<i32>(blk)) < d.c.z;
    // (The carried grain for the shapes, each block's own roll for the
    // dither: smooth noise alone stepped the colours in marbled contour
    // lines.)
    let g = 0.6 * grain_at(select(ga, gb, use_b)) + 0.4 * (hash(vec2<i32>(blk) + vec2<i32>(7919, 104729)) - 0.5);
    // How opaque: thickness only, by each kind's own mass extinction (soot
    // some 8,700 m² a kg, coarse rock dust 300, cloud droplets 1,500) over
    // the depth looked through; in quarter steps, dithered by the grain.
    let alpha = 1.0 - exp(-(8700.0 * soot + 300.0 * dust + 1500.0 * steam) * d.b.w);
    let a = clamp(round(alpha * 4.0 + g) / 4.0, 0.0, 1.0);
    if a < 0.25 {
        discard;
    }
    // One palette for a patch of blocks: the kind most of it is, chosen in
    // patches several blocks across by the carried grain, never block by
    // block (a lottery between SOOT and DUST read as speckle four steps
    // apart: the art critic, 11 Dec). Light from above a step or two along
    // it. (No fire's colours: the fireball is drawn once, by look::cloud.)
    let blot = vnoise(select(ga, gb, use_b) * 0.5) - 0.5;
    var col: vec3<f32>;
    let light = sample(LIGHT, fx, fy);
    let tone = clamp(0.5 + 0.35 * g + 0.6 * (1.0 - light) - 0.15 * (1.0 - min(c * 400.0, 1.0)), 0.0, 0.9999);
    let soot_share = soot / max(c, 1e-9);
    let dust_share = dust / max(c, 1e-9);
    if dust_share > 0.5 + 0.3 * blot {
        col = palette(d.pa.z, d.pa.w, tone);
    } else if soot_share + dust_share > 0.5 + 0.3 * blot {
        col = palette(d.pb.x, d.pb.y, tone);
    } else {
        col = palette(d.pb.z, d.pb.w, tone);
    }
    let _h = heat;
    return vec4<f32>(to_linear(col.r), to_linear(col.g), to_linear(col.b), a);
}
