// A fluid's picture on the graphics card (fluidpic.rs): its last step's
// blocks, one texel a block, drawn every frame with each block moved along
// the fluid's own wind by the time since that step, in whole blocks, so the
// smoke flows at the screen's rate between its steps instead of holding
// still and jumping a step at a time.

struct ViewHead {
    clip_from_world: mat4x4<f32>,
};

struct PicParams {
    // x, y: the picture's corner less the view's middle (m); z: pixels a
    // metre; w: game seconds since the step it was painted for.
    a: vec4<f32>,
    // x: a block's side (m); y, z: the picture's size in blocks; w: the
    // depth drawn at.
    b: vec4<f32>,
    // x, y: the wind grid's corner less the picture's (m); z: its cell (m);
    // w: 1 with a wind grid, 0 without.
    c: vec4<f32>,
    // x, y: the wind grid's size in cells.
    d: vec4<f32>,
    // The last picture, handed over from: x how far the handover is (0 to
    // 1: a block whose pattern number is under it shows this picture); y, z
    // its corner less this one's (blocks); w game seconds since its step.
    e: vec4<f32>,
    // x, y: its size in blocks (0: none); z, w: this picture's corner in the
    // world's blocks (mod 4096), for the pattern.
    f: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: ViewHead;
@group(2) @binding(0) var<uniform> p: PicParams;
@group(2) @binding(1) var pic: texture_2d<f32>;
@group(2) @binding(2) var wind: texture_2d<f32>;
@group(2) @binding(3) var prev: texture_2d<f32>;

// A block's number in the handover's pattern (0 to 1), fixed to the world's
// block.
fn pattern(b: vec2<i32>) -> f32 {
    var h = u32(b.x) * 73856093u ^ u32(b.y) * 19349663u;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffu) / 65536.0;
}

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

// Ground, as the picture marks it (alpha 1/255, no colour): never drawn
// over, never moved from.
fn ground(c: vec4<f32>) -> bool {
    return c.a > 0.5 / 255.0 && c.a < 1.5 / 255.0 && c.r + c.g + c.b < 0.5 / 255.0;
}

fn wind_at(k: vec2<i32>) -> vec2<f32> {
    let n = vec2<i32>(i32(p.d.x), i32(p.d.y));
    if k.x < 0 || k.y < 0 || k.x >= n.x || k.y >= n.y {
        return vec2<f32>(0.0);
    }
    return textureLoad(wind, k, 0).xy;
}

@vertex
fn vertex(@location(0) pos: vec3<f32>) -> Out {
    var out: Out;
    let local = pos.xy * p.b.yz;
    let screen = (p.a.xy + local * p.b.x) * p.a.z;
    out.clip = view.clip_from_world * vec4<f32>(screen, p.b.w, 1.0);
    out.local = local;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let size = vec2<i32>(i32(p.b.y), i32(p.b.z));
    let blk = vec2<i32>(floor(in.local));
    if blk.x < 0 || blk.y < 0 || blk.x >= size.x || blk.y >= size.y {
        discard;
    }
    let own = textureLoad(pic, blk, 0);
    if ground(own) {
        discard;
    }
    var c = own;
    var age = p.a.w;
    // (Not yet handed over: the last picture, moved on from its own step.)
    let world = vec2<i32>(i32(p.f.z), i32(p.f.w)) + blk;
    let old = p.f.x > 0.5 && pattern(world) >= p.e.x;
    if old {
        age = p.e.w;
    }
    if p.c.w > 0.5 && age > 0.0 {
        // The wind at the block's middle, between the grid's cells; the
        // block drawn is the one the wind brought here since the step.
        let mid = (vec2<f32>(blk) + 0.5) * p.b.x;
        let g = (mid - p.c.xy) / p.c.z - 0.5;
        let g0 = floor(g);
        let t = g - g0;
        let k = vec2<i32>(g0);
        let w = mix(mix(wind_at(k), wind_at(k + vec2<i32>(1, 0)), t.x), mix(wind_at(k + vec2<i32>(0, 1)), wind_at(k + vec2<i32>(1, 1)), t.x), t.y);
        var back = vec2<i32>(floor((mid - w * age) / p.b.x));
        if old {
            back = back - vec2<i32>(i32(p.e.y), i32(p.e.z));
            let ps = vec2<i32>(i32(p.f.x), i32(p.f.y));
            if back.x < 0 || back.y < 0 || back.x >= ps.x || back.y >= ps.y {
                c = vec4<f32>(0.0);
            } else {
                let s = textureLoad(prev, back, 0);
                if !ground(s) {
                    c = s;
                }
            }
        } else if back.x < 0 || back.y < 0 || back.x >= size.x || back.y >= size.y {
            c = vec4<f32>(0.0);
        } else {
            let s = textureLoad(pic, back, 0);
            // (From the ground: what is here stays, so its foot stays on it.)
            if !ground(s) {
                c = s;
            }
        }
    } else if old {
        let back = blk - vec2<i32>(i32(p.e.y), i32(p.e.z));
        let ps = vec2<i32>(i32(p.f.x), i32(p.f.y));
        if back.x < 0 || back.y < 0 || back.x >= ps.x || back.y >= ps.y {
            c = vec4<f32>(0.0);
        } else {
            let s = textureLoad(prev, back, 0);
            if !ground(s) {
                c = s;
            }
        }
    }
    if c.a < 0.004 {
        discard;
    }
    return vec4<f32>(to_linear(c.r), to_linear(c.g), to_linear(c.b), c.a);
}
