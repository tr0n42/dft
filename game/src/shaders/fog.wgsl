// The fog of war (fog.rs), shaded here on the graphics card a pixel of the
// overlay at a time (each two screen pixels square, as the picture the
// processor made until 14 Dec: the code review of 14 Dec 2026). fog.rs's
// `draw_cpu` is the same, written for the processor, and the reference.
//
// Everything here is in metres from the view's middle (dx, dy), never in
// the body's own coordinates: those are millions of metres on a large body,
// past what 32-bit numbers hold to a metre. Whatever needs the body's
// coordinates is worked out on the processor, in 64-bit numbers, as an
// offset from the view's middle (the grids' corners, the dots' and the
// pulse's phases, the outline's radii from the middle's).

struct FogParams {
    // x, y: the view's size (screen px); z: metres a pixel; w: the overlay's
    // pixel (screen px).
    view: vec4<f32>,
    // x, y: the overlay's size (its pixels); z: the outline's samples
    // (ns); w: craters listed.
    size: vec4<f32>,
    // The charted and live grid: x, y: where the view's middle is on it (in
    // cells, less a half); z: 1 / its cell (m); w: its cell (m).
    grid: vec4<f32>,
    // x, y: that grid's size (cells); z, w: the near grid's.
    dims: vec4<f32>,
    // The near grid: x, y: as `grid`; z: 1 / its cell.
    near: vec4<f32>,
    // x: the view's middle's distance from the body's centre (m); y, z: the
    // direction to it; w: whether anything is closer in than the outline's
    // lowest (1) or everything is (0).
    radial: vec4<f32>,
    // x, y: the view's middle (m, for the direction only); z: the edge's
    // block (m).
    middle: vec4<f32>,
    // From the view's middle's distance: x: the body's reach; y: the
    // nearest the outline or a crater's floor comes, less a metre; z: the
    // outline's lowest.
    limits: vec4<f32>,
    // The sonar dots: x, y: the view's middle in dot spacings (its fraction);
    // z: 1 / the spacing; w: a dot's radius (spacings).
    dots: vec4<f32>,
    // x: the rings' spacing (m); y: a ring's width (a share of it); z: the
    // pulse's phase at the view's middle; w: 3 / the body's radius.
    rings: vec4<f32>,
    // x: the edge's breathing phase at the view's middle (unused since 28
    // Dec); y: 1 / (two cells); z, w: the view's middle in edge blocks, less
    // whole 1024s.
    edge: vec4<f32>,
    // Where in `d` each list starts: live, near, the outline, the craters.
    offs: vec4<f32>,
};

@group(2) @binding(0) var<uniform> p: FogParams;
// The charted grid, the live grid, the near grid (each 0 to 1, by rows from
// the bottom), the outline's radii (m from the view's middle's distance),
// then each crater's middle (m from the view's middle) and radius.
@group(2) @binding(1) var<storage, read> d: array<f32>;

struct FragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(2) uv: vec2<f32>,
};

const TAU: f32 = 6.2831853;

fn at(off: u32, w: i32, h: i32, i: i32, j: i32) -> f32 {
    if i < 0 || j < 0 || i >= w || j >= h {
        return 0.0;
    }
    return d[off + u32(j * w + i)];
}

// A grid sampled with smoothstep weights: soft, round-looking edges.
fn sample(off: u32, w: i32, h: i32, fx: f32, fy: f32) -> f32 {
    let fi = floor(fx);
    let fj = floor(fy);
    let tx = fx - fi;
    let ty = fy - fj;
    let i = i32(fi);
    let j = i32(fj);
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let a = at(off, w, h, i, j);
    let b = at(off, w, h, i + 1, j);
    let c = at(off, w, h, i, j + 1);
    let e = at(off, w, h, i + 1, j + 1);
    let top = a + (b - a) * sx;
    let bot = c + (e - c) * sx;
    return top + (bot - top) * sy;
}

// The outline's radius in the direction of (dx, dy) from the view's
// middle, from the view's middle's distance.
fn ground(dx: f32, dy: f32) -> f32 {
    let ns = u32(p.size.z);
    var a = atan2(p.middle.y + dy, p.middle.x + dx);
    if a < 0.0 {
        a = a + TAU;
    }
    let s = a / TAU * f32(ns);
    let i = u32(floor(s)) % ns;
    let f = s - floor(s);
    let o = u32(p.offs.z);
    return d[o + i] * (1.0 - f) + d[o + i + 1u] * f;
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

@fragment
fn fragment(in: FragmentIn) -> @location(0) vec4<f32> {
    let ow = p.size.x;
    let oh = p.size.y;
    let pc = min(floor(in.uv.x * ow), ow - 1.0);
    let pr = min(floor(in.uv.y * oh), oh - 1.0);
    let px = p.view.w;
    let mpp = p.view.z;
    let dx = ((pc + 0.5) * px - p.view.x * 0.5) * mpp;
    let dy = (p.view.y * 0.5 - (pr + 0.5) * px) * mpp;
    // How much further from the body's centre than the view's middle.
    let rc = p.radial.x;
    let num = 2.0 * rc * (p.radial.y * dx + p.radial.z * dy) + dx * dx + dy * dy;
    let dr = num / max(rc + sqrt(max(rc * rc + num, 0.0)), 1e-6);
    if dr > p.limits.x {
        discard;
    }
    // Open sky (and crater bowls) is never fogged.
    let near_surface = p.radial.w < 0.5 || dr > p.limits.y;
    if near_surface {
        if dr > ground(dx, dy) {
            discard;
        }
        let nc = u32(p.size.w);
        let oc = u32(p.offs.w);
        for (var k = 0u; k < nc; k = k + 1u) {
            let cx = d[oc + 3u * k] - dx;
            let cy = d[oc + 3u * k + 1u] - dy;
            let cr = d[oc + 3u * k + 2u];
            if cx * cx + cy * cy < cr * cr {
                discard;
            }
        }
    }
    let gw = i32(p.dims.x);
    let gh = i32(p.dims.y);
    let gx = p.grid.x + dx * p.grid.z;
    let gy = p.grid.y + dy * p.grid.z;
    // The charted edge in blocks (the art critic, 28 Dec: a soft vignette with a
    // thin smooth line broke the 1 m block rule): how charted is worked out at
    // the middle of each world-anchored block (`middle.z` m), four samples a
    // little apart rounding off the grid's corners so the edge follows the
    // charted shape, then put in quarters, dithered by 2x2-block patches.
    let bs = p.middle.z;
    let bx = floor(p.edge.z + dx / bs);
    let by = floor(p.edge.w + dy / bs);
    let cgx = p.grid.x + (bx + 0.5 - p.edge.z) * bs * p.grid.z;
    let cgy = p.grid.y + (by + 0.5 - p.edge.w) * bs * p.grid.z;
    let c0 = 0.25 * (sample(0u, gw, gh, cgx - 0.35, cgy - 0.35) + sample(0u, gw, gh, cgx + 0.35, cgy - 0.35) + sample(0u, gw, gh, cgx - 0.35, cgy + 0.35) + sample(0u, gw, gh, cgx + 0.35, cgy + 0.35));
    let dith = fract(sin(floor(bx * 0.5) * 12.9898 + floor(by * 0.5) * 78.233) * 43758.547);
    let c = clamp(floor(c0 * 4.0 + dith * 0.98) / 4.0, 0.0, 1.0);
    let lv = sample(u32(p.offs.x), gw, gh, gx, gy);
    let u = 1.0 - c;
    // How near charted ground: 0 far off (all dark), 1 beside it.
    let prox = max(sample(u32(p.offs.y), i32(p.dims.z), i32(p.dims.w), p.near.x + dx * p.near.z, p.near.y + dy * p.near.z), c);
    var alpha = u * (1.0 - 0.015 * prox) + c * (1.0 - lv) * 0.5;
    let dark = vec3<f32>(3.0, 3.0, 4.0);
    let bg = vec3<f32>(8.0, 9.0, 11.0);
    let memory = vec3<f32>(10.0, 13.0, 24.0);
    let dot = vec3<f32>(74.0, 90.0, 88.0);
    let glow = vec3<f32>(150.0, 150.0, 148.0);
    var rgb = mix(mix(dark, bg, prox), memory, c);
    if u > 0.01 && prox > 0.01 {
        let fx = fract(p.dots.x + dx * p.dots.z) - 0.5;
        let fy = fract(p.dots.y + dy * p.dots.z) - 0.5;
        if fx * fx + fy * fy < p.dots.w * p.dots.w {
            var depth: f32;
            if near_surface {
                depth = ground(dx, dy) - dr;
            } else {
                depth = p.limits.z - dr;
            }
            let ring = abs(fract(depth / p.rings.x) - 0.5);
            let on_ring = select(0.0, 1.0, ring > 0.5 - p.rings.y);
            let pulse = max(fract(p.rings.z + dr * p.rings.w) - 0.85, 0.0) / 0.15;
            let bright = 0.26 + 0.45 * on_ring + 0.35 * pulse;
            rgb = mix(rgb, dot, min(u * prox * bright * 0.8, 1.0));
        }
    }
    // The charted edge: its part-charted blocks a little paler (no line, no
    // breathing).
    if c > 0.02 && c < 0.98 {
        rgb = mix(rgb, glow, 0.14);
    }
    if alpha <= 0.0 {
        discard;
    }
    // As the processor's picture was: whole bytes, in sRGB.
    let b = floor(clamp(rgb, vec3<f32>(0.0), vec3<f32>(255.0))) / 255.0;
    return vec4<f32>(to_linear(b.x), to_linear(b.y), to_linear(b.z), floor(clamp(alpha, 0.0, 1.0) * 255.0) / 255.0);
}
