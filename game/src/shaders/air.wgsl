// Rock in the air (air.rs): each cell (or each texel of it, close in) a
// square read from a buffer of them, its corners made here by their number,
// and moved on from where the simulation last had it to the moment drawn by
// its own speed and turn, so the list is sent only when the simulation has
// moved on, not every frame.

// The start of the view's uniform (Bevy's View): only its first matrix is
// read.
struct ViewHead {
    clip_from_world: mat4x4<f32>,
};

struct AirParams {
    // x, y: the list's origin less the middle of the view (m); z: pixels a
    // metre; w: game seconds since the simulation had the cells where the
    // list has them.
    a: vec4<f32>,
    // x: a cell's side on screen (px, at least one); y: the depth drawn at;
    // z: how many squares are listed; w: a tick (s).
    b: vec4<f32>,
};

// One square: a.xy its cell's middle from the origin (m), a.z its turn
// (rad), a.w which square of its cell (across + 9 x up + 81 x log2 of the
// squares a cell across); b.xy its speed (m/s), b.z its spin (rad/s), b.w
// its colour (sRGB bytes, as the float's bits).
struct Square {
    a: vec4<f32>,
    b: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: ViewHead;
@group(2) @binding(0) var<uniform> p: AirParams;
@group(2) @binding(1) var<storage, read> squares: array<Square>;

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

@vertex
fn vertex(@location(0) which: u32) -> Out {
    var out: Out;
    // (Which square, and which of its corners.)
    let k = which >> 3u;
    if f32(k) + 0.5 >= p.b.z {
        // (Room not listed: nothing drawn.)
        out.clip = vec4<f32>(-2.0, -2.0, 0.0, 1.0);
        out.colour = vec4<f32>(0.0);
        return out;
    }
    let sq = squares[k];
    // The two triangles' corners (a b c, a c d), across and up.
    let ci = array<u32, 6>(0u, 1u, 1u, 0u, 1u, 0u);
    let cj = array<u32, 6>(0u, 0u, 1u, 0u, 1u, 1u);
    let corner = which & 7u;
    var t = p.a.w;
    var code = u32(sq.a.w + 0.5);
    // A whole clump of ground drawn as one square (1000 on: its side in
    // cells; see dft_sim::bodies::AirCell::size).
    // (2000 on: a square of pouring ground, kept between its last two
    // places as below.)
    var big = 1.0;
    if code >= 2000u {
        big = f32(code - 2000u);
        code = 400u;
    } else if code >= 1000u {
        big = f32(code - 1000u);
        code = 0u;
    }
    // Pouring ground (its code 400 on) goes only from where it was at the
    // last tick to where it is now, never past.
    if code >= 400u {
        code = code - 400u;
        t = clamp(t, 0.0, p.b.w);
    }
    // On the world's own grid, whole metres (the list's origin is on it),
    // and never turned: everything is drawn in the world's blocks. (Until 9
    // Dec at its exact place, turned by its spin: tiles off any grid, their
    // seams falling anywhere; the critics, 8 Dec.)
    let size_m = max(big, 1.0);
    let mid = floor(sq.a.xy + sq.b.xy * t - vec2<f32>(0.5 * size_m) + vec2<f32>(0.5)) + vec2<f32>(0.5 * size_m);
    let turn = 0.0;
    let n = f32(1u << (code / 81u));
    let u = -0.5 + f32(code % 9u + ci[corner]) / n;
    let w = -0.5 + f32((code / 9u) % 9u + cj[corner]) / n;
    // (A clump: its side in pixels, at least one.)
    let s = select(p.b.x, max(p.a.z * big, 1.0), big > 1.0);
    let x = u * s;
    let y = w * s;
    let cs = cos(turn);
    let sn = sin(turn);
    let screen = (mid + p.a.xy) * p.a.z + vec2<f32>(x * cs - y * sn, x * sn + y * cs);
    out.clip = view.clip_from_world * vec4<f32>(screen, p.b.y, 1.0);
    let c = unpack4x8unorm(bitcast<u32>(sq.b.w));
    out.colour = vec4<f32>(to_linear(c.r), to_linear(c.g), to_linear(c.b), 1.0);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    return in.colour;
}
