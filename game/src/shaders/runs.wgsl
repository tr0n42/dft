// Big falling columns of pouring ground (runs.rs): each cell a square read
// from a buffer made once for its column, moved along the column's way down
// by how far the column has fallen, from a small table sent every tick (one
// entry a column), so a collapse of hundreds of thousands of cells is not
// listed again every tick.

struct ViewHead {
    clip_from_world: mat4x4<f32>,
};

struct RunParams {
    // x, y: the list's origin less the middle of the view (m); z: pixels a
    // metre; w: game seconds since the simulation had the columns where the
    // table has them.
    a: vec4<f32>,
    // x: a cell's side on screen (px, at least one); y: the depth drawn at;
    // z: how many squares are listed; w: a tick (s).
    b: vec4<f32>,
};

// One cell: a.xy where it is with its column fallen nothing, from the
// origin (m); a.z its column's entry in the table; b.w its colour (sRGB
// bytes, as the float's bits).
struct Square {
    a: vec4<f32>,
    b: vec4<f32>,
};

// A column: xy its way down (one of the eight steps; nothing for a column
// gone), z how far it had fallen at the last tick and w now (cells).
struct Slot {
    v: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: ViewHead;
@group(2) @binding(0) var<uniform> p: RunParams;
@group(2) @binding(1) var<storage, read> squares: array<Square>;
@group(2) @binding(2) var<storage, read> slots: array<Slot>;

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
    let k = which >> 3u;
    out.clip = vec4<f32>(-2.0, -2.0, 0.0, 1.0);
    out.colour = vec4<f32>(0.0);
    if f32(k) + 0.5 >= p.b.z {
        return out;
    }
    let sq = squares[k];
    let s = slots[u32(sq.a.z + 0.5)].v;
    if s.x == 0.0 && s.y == 0.0 {
        // (Its column has landed or gone.)
        return out;
    }
    let ci = array<u32, 6>(0u, 1u, 1u, 0u, 1u, 0u);
    let cj = array<u32, 6>(0u, 0u, 1u, 0u, 1u, 1u);
    let corner = which & 7u;
    // From where it was at the last tick to where it is now, never past.
    let f = clamp(p.a.w / p.b.w, 0.0, 1.0);
    let off = s.z + (s.w - s.z) * f;
    let mid = sq.a.xy + s.xy * off;
    let side = p.b.x;
    let x = (-0.5 + f32(ci[corner])) * side;
    let y = (-0.5 + f32(cj[corner])) * side;
    let screen = (mid + p.a.xy) * p.a.z + vec2<f32>(x, y);
    out.clip = view.clip_from_world * vec4<f32>(screen, p.b.y, 1.0);
    let c = unpack4x8unorm(bitcast<u32>(sq.b.w));
    out.colour = vec4<f32>(to_linear(c.r), to_linear(c.g), to_linear(c.b), 1.0);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    return in.colour;
}
