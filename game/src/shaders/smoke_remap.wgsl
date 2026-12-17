// The smoke module's hand-over (game/src/smoke/): when the one grid of air
// grows or moves, the new grid takes the old one's air: its wind, smoke,
// heat, smoke's age, dust's colour and the ground's mask, each new cell the mean of the old
// grid over it (`s` x `s` looks, bilinear), nothing where the old grid
// didn't reach. The grain is started afresh by the new grid's first step.

struct R {
    n: u32,   // cells across (both grids)
    s: u32,   // looks across a new cell
    _a: u32,
    _b: u32,
    oh: f32,  // the old grid's cell (m)
    nh: f32,  // the new grid's cell (m)
    dx: f32,  // the new grid's corner less the old one's (m)
    dy: f32,
};

@group(0) @binding(0) var<uniform> r: R;
@group(0) @binding(1) var<storage, read> src: array<f32>;
@group(0) @binding(2) var<storage, read_write> dst: array<f32>;

fn at(slot: u32, x: i32, y: i32) -> f32 {
    let n = i32(r.n);
    if x < 0 || y < 0 || x >= n || y >= n {
        return 0.0;
    }
    return src[slot * r.n * r.n + u32(y * n + x)];
}

// The old grid at (fx, fy) in its cells (a cell's middle at +0.5).
fn look(slot: u32, fx: f32, fy: f32) -> f32 {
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

@compute @workgroup_size(8, 8, 1)
fn remap(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= r.n || id.y >= r.n {
        return;
    }
    // Wind (0, 1), dust, soot, steam, heat (6..9), the ground (22), smoke's
    // age times its mass (26).
    // (And dust's colour and light, 28..31.)
    // (And coarse dust, 37.)
    // (And fire's fuel and its rate, 47 and 49.)
    var slots = array<u32, 15>(0u, 1u, 6u, 7u, 8u, 9u, 22u, 26u, 28u, 29u, 30u, 31u, 37u, 47u, 49u);
    let s = max(r.s, 1u);
    // (Only where the old grid reached: grids merging are copied in turn
    // onto the cleared buffer, each leaving the others' air alone.)
    let mid = vec2<f32>(r.dx + (f32(id.x) + 0.5) * r.nh, r.dy + (f32(id.y) + 0.5) * r.nh) / r.oh;
    if mid.x < 0.0 || mid.y < 0.0 || mid.x >= f32(r.n) || mid.y >= f32(r.n) {
        return;
    }
    for (var k = 0u; k < 15u; k++) {
        let slot = slots[k];
        var acc = 0.0;
        for (var j = 0u; j < s; j++) {
            for (var i = 0u; i < s; i++) {
                let qx = r.dx + (f32(id.x) + (f32(i) + 0.5) / f32(s)) * r.nh;
                let qy = r.dy + (f32(id.y) + (f32(j) + 0.5) / f32(s)) * r.nh;
                acc += look(slot, qx / r.oh, qy / r.oh);
            }
        }
        var v = acc / f32(s * s);
        // (Nothing that is not a number goes over into the new grid.)
        if !(abs(v) < 1e12) {
            v = 0.0;
        }
        if slot == 22u {
            v = select(0.0, 1.0, v > 0.5);
        }
        dst[slot * r.n * r.n + id.y * r.n + id.x] = v;
    }
}
