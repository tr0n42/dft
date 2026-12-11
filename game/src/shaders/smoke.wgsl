// The smoke module's step (game/src/smoke/; docs/design/smoke-module.md):
// one simulated air on a world-anchored grid, every field in one buffer.
// Each entry point is one pass; the processor runs them in order a step.
//
// Units: metres, seconds, kelvin, kg per cubic metre. Cell (x, y) of a grid
// of n x n cells of h m, its corner `o` (m, from the body's middle).

struct P {
    n: u32,        // cells across the grid (level 0)
    ln: u32,       // cells across this pass's level
    off_p: u32,    // this level's pressure, right side, residual
    off_rhs: u32,
    off_res: u32,
    off_pc: u32,   // the next coarser level's pressure and right side
    off_rhsc: u32,
    color: u32,    // red-black colour (0, 1)
    nsrc: u32,
    flags: u32,    // 1: reset grain phase A, 2: reset phase B
    off_sol: u32,  // this level's ground mask, and the next coarser's
    off_solc: u32,
    h: f32,        // cell size (m), level 0
    lh: f32,       // this level's cell size
    dt: f32,
    g: f32,        // the body's pull (m/s²)
    ox: f32,       // the grid's corner (m, from the body's middle)
    oy: f32,
    time: f32,
    curl_eps: f32,
    buoy: f32,     // buoyancy multiplier (1 real)
    cool_s: f32,   // heat's cooling time (s)
    settle: f32,   // dust's fall speed (m/s)
    light_k: f32,  // how quickly sky light dims through smoke (per kg/m²)
    grain_m: f32,  // the carried texture's scale (m)
    expand_k: f32, // the expansion's share (1 real)
    mg_damp: f32,  // the coarse correction's share (multigrid)
    surf_r: f32,   // the ground's radius under the grid (m, from the middle)
    entrain: f32,  // out-of-plane entrainment's α (0.25 a lab thermal's)
    npulse: f32,   // how many of `srcs` are blast fronts (first in the list)
    r0: f32,       // the cloud's first radius (m): its virtual origin
    _h: f32,
};

// What acts on the air, by `kind`:
// 0 a source: where (m, grid-relative), radius (m), concentrations added
//   (kg/m³: dust, soot, steam), heat (K over the air, the most it raises a
//   cell to), velocity (m/s) and how much of it to take (0..1).
// 1 a blast's air front: its middle (x, y); `r` the front's radius at grid
//   time `heat`, moving out at `steam` m/s; `dust` the air's speed just
//   behind it (m/s), `soot` the positive phase's length (m). The air behind
//   the front moves out then back by Friedlander's form; it carries the
//   smoke (and its grain) and is not made to obey the pressure solve (the
//   accuracy critic's option b), so the solve can't take it away.
// 2 a body moving through: (x, y), radius `r`, velocity (vx, vy), and
//   `dust` how quickly it drags the air it sweeps to its own speed (1/s).
struct Src {
    x: f32,
    y: f32,
    r: f32,
    dust: f32,
    soot: f32,
    steam: f32,
    heat: f32,
    take: f32,
    vx: f32,
    vy: f32,
    kind: f32,
    _b: f32,
};

@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var<storage, read_write> f: array<f32>;
@group(0) @binding(2) var<storage, read> srcs: array<Src>;

// Field slots (each n*n), in order; the multigrid's levels after them.
const VX0: u32 = 0u;
const VY0: u32 = 1u;
const VX1: u32 = 2u;
const VY1: u32 = 3u;
const VX2: u32 = 4u;
const VY2: u32 = 5u;
const DUST: u32 = 6u;   // 6..9: dust, soot, steam, heat
const DUST1: u32 = 10u; // 10..13: the same, the step's new values
const GA: u32 = 14u;    // 14..17: grain phases A (x, y) and B (x, y)
const GA1: u32 = 18u;   // 18..21: their new values
const SOLID: u32 = 22u;
const CURL: u32 = 23u;
const EXPAND: u32 = 24u;
const LIGHT: u32 = 25u;
const T_AIR: f32 = 288.0;
const RHO_AIR: f32 = 1.2;

fn at(slot: u32, x: i32, y: i32) -> f32 {
    let n = i32(p.n);
    let cx = clamp(x, 0, n - 1);
    let cy = clamp(y, 0, n - 1);
    return f[slot * p.n * p.n + u32(cy * n + cx)];
}

fn idx(slot: u32, x: u32, y: u32) -> u32 {
    return slot * p.n * p.n + y * p.n + x;
}

fn solid(x: i32, y: i32) -> bool {
    let n = i32(p.n);
    if x < 0 || y < 0 || x >= n || y >= n {
        return false;
    }
    return f[SOLID * p.n * p.n + u32(y * n + x)] > 0.5;
}

// A slot between cells, at (fx, fy) in cells (a cell's middle at +0.5).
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

fn pos(x: u32, y: u32) -> vec2<f32> {
    return vec2<f32>(p.ox + (f32(x) + 0.5) * p.h, p.oy + (f32(y) + 0.5) * p.h);
}

fn up_at(q: vec2<f32>) -> vec2<f32> {
    return q / max(length(q), 1.0);
}

fn hash01(q: vec2<i32>) -> f32 {
    var h = u32(q.x) * 73856093u ^ u32(q.y) * 19349663u;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffu) / 65536.0;
}

fn inside(id: vec3<u32>) -> bool {
    return id.x < p.n && id.y < p.n;
}

// ---- 1. Forces: sources, buoyancy, dust's weight, cooling; the air's
// expansion from heat put in (a divergence the pressure solve keeps).
@compute @workgroup_size(8, 8, 1)
fn forces(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = id.x;
    let y = id.y;
    let q = pos(x, y);
    let up = up_at(q);
    var v = vec2<f32>(f[idx(VX0, x, y)], f[idx(VY0, x, y)]);
    var dust = f[idx(DUST, x, y)];
    var soot = f[idx(DUST + 1u, x, y)];
    var steam = f[idx(DUST + 2u, x, y)];
    // (The heat slot holds how much lighter than the air round it a cell
    // is, δ = 1 − T_air/T, the density deficit: mixed, it keeps the
    // energy; as kelvin over the air, mixing hot gas with air kept it eight
    // times too hot: the accuracy critic's ledger, 11 Dec. Sources still
    // give kelvin, turned into δ here.)
    let z = length(q) - p.surf_r;
    let gk = p.g / 9.81;
    let tropo = min(11000.0 / max(gk, 0.05), 200000.0);
    let t_air = max(T_AIR - 0.0065 * gk * min(max(z, 0.0), tropo), 216.65);
    let lapse = select(0.0065 * gk, 0.0, z > tropo);
    let heat0 = f[idx(DUST + 3u, x, y)];
    var heat = heat0;
    let local = vec2<f32>((f32(x) + 0.5) * p.h, (f32(y) + 0.5) * p.h);
    // (Nothing poured into the ground's cells: what went in there never
    // came out, and a surface burst's fireball, half in the ground, stuck.)
    let ground = solid(i32(x), i32(y));
    for (var i = u32(p.npulse); i < p.nsrc; i++) {
        if ground {
            break;
        }
        let s = srcs[i];
        let d = length(local - vec2<f32>(s.x, s.y));
        if d > 2.0 * s.r {
            continue;
        }
        // (Its edge torn by a noise of a third its size, so what it pours is
        // never a smooth disc: the build critics, 11 Dec.)
        let qn = q / max(s.r / 3.0, 1.0);
        let i0 = vec2<i32>(floor(qn));
        let tq = fract(qn);
        let sq = tq * tq * (3.0 - 2.0 * tq);
        let nz = mix(mix(hash01(i0), hash01(i0 + vec2<i32>(1, 0)), sq.x), mix(hash01(i0 + vec2<i32>(0, 1)), hash01(i0 + vec2<i32>(1, 1)), sq.x), sq.y);
        let w = exp(-2.0 * (d / s.r) * (d / s.r)) * clamp(1.6 * nz - 0.3 + 0.5 * exp(-2.0 * (d / s.r) * (d / s.r)), 0.0, 1.0);
        if s.kind > 1.5 {
            // A body passing: the air it sweeps dragged toward its speed.
            v = mix(v, vec2<f32>(s.vx, s.vy), clamp(w * s.dust * p.dt, 0.0, 1.0));
            continue;
        }
        dust += w * s.dust;
        soot += w * s.soot;
        steam += w * s.steam;
        heat = max(heat, w * (1.0 - t_air / (t_air + s.heat)));
        v = mix(v, vec2<f32>(s.vx, s.vy), clamp(w * s.take, 0.0, 1.0));
    }
    // A blast front crossing this cell this step: a light (hot) parcel is
    // pushed harder by the same pressure than the air round it, a heavy
    // (dusty) one less, so the front leaves spin at a cloud's edges
    // (baroclinic, ∇ρ × ∇p; the cinematic critic's challenge, 11 Dec): the
    // air's own speed behind the front times (ρ_air/ρ − 1), in the wind
    // itself so the solve keeps its curl and the cloud churns on after.
    {
        let rho_rel = (1.0 - heat0) + (dust + soot) / RHO_AIR;
        for (var i = 0u; i < u32(p.npulse); i++) {
            let s = srcs[i];
            let rel = local - vec2<f32>(s.x, s.y);
            let d = length(rel);
            let front = s.r + s.steam * (p.time - s.heat);
            if d < 1.0 || d > front || d < front - s.steam * p.dt - p.h {
                continue;
            }
            let kick = clamp(1.0 / max(rho_rel, 0.05) - 1.0, -1.0, 6.0) * min(s.dust, 400.0) * s.take;
            v += rel / d * kick;
        }
    }
    // The air round it: colder with height (6.5 K a km to the tropopause at
    // 11 km, then even), and the gas rising through it cools as it expands
    // (g/cp, 9.8 K a km), so a cloud stops where the air stops it.
    // (On the body's own pull: Earth's lapse and tropopause scaled by g
    // (a lapse past g/cp made rising air warm itself on a weak-gravity
    // body: the accuracy critic, 11 Dec).)
    let w_up = dot(v, up);
    // (Its temperature falls by g/cp less the air's lapse as it rises.)
    let heat_src = heat;
    {
        let t_parcel = t_air / max(1.0 - heat, 0.02);
        let t_new = max(t_parcel - (p.g / 1004.0 - lapse) * w_up * p.dt, 1.0);
        heat = clamp(1.0 - t_air / t_new, -0.5, 0.98);
    }
    // Buoyancy, as a round cloud of light gas feels it: (ρ_air − ρ)g on its
    // own small mass plus half its volume of air dragged along (a sphere's
    // added mass), gδ/(1.5 − δ). The grid is a constant-density slice, where
    // a force f moves a blob at f/2 (a cylinder's added mass, and the air's
    // inertia for the gas's), so it is given 2gδ/(1.5 − δ). As g·δ, a 1 Mt
    // cloud rose a third as fast as Glasstone's; the blob test rose exactly
    // as that slice predicts (11 Dec).
    let t = t_air / max(1.0 - heat, 0.02);
    let dl = clamp(heat, -0.5, 0.95);
    let lift = p.g * 2.0 * dl / (1.5 - dl) * p.buoy;
    let load = p.g * (dust + soot) / RHO_AIR;
    v += up * (lift - load) * p.dt;
    // Out of the slice: the cloud is a cut through a round one, which draws
    // in the still air round it at α|w|/r (r its local half-width, from how
    // quickly its smoke thins): it slows, cools and thins by dilution as a
    // real thermal does (the accuracy critic's challenge).
    let c_here = dust + soot + steam;
    // (The heat before mixing, so mixing doesn't count as the air cooling
    // in on itself; mixing adds volume instead: 2α|w|/R.)
    let heat_pre = heat;
    var entrain_div = 0.0;
    if c_here > 1e-6 || abs(heat) > 1e-4 {
        // (Its half-width as a rising thermal's: about a quarter of its
        // height over the ground, never under a few cells. Taken from how
        // sharply its smoke thins, it was its edge's width, and it mixed
        // away in seconds.)
        // (On its own rise through the air, not the whole wind: on the
        // blast's wind as well, it stripped a cloud near the ground in a
        // second or two; the cinematic critic, 11 Dec.)
        // (Its half-width from its virtual origin: its first radius and a
        // quarter of the height it has risen since; from the ground alone a
        // 1 Mt cloud over-mixed three- to fourfold: the accuracy critic.)
        let r_loc = max(p.r0 + 0.25 * max(z, 0.0), 4.0 * p.h);
        let rate = p.entrain * max(dot(v, up), 0.0) / r_loc;
        let mixr = exp(-rate * p.dt);
        entrain_div = 2.0 * rate;
        dust *= mixr;
        soot *= mixr;
        steam *= mixr;
        heat *= mixr;
        v *= mix(1.0, mixr, 0.5);
    }
    // A fireball radiates its first heat fast (above 1000 K over the air).
    var heat1 = heat;
    {
        let ex = t_air / max(1.0 - heat, 0.02) - t_air;
        if ex > 1000.0 {
            let ex1 = 1000.0 + (ex - 1000.0) * exp(-p.dt / max(p.cool_s, 0.1));
            heat1 = 1.0 - t_air / (t_air + ex1);
        }
    }
    // The air's expansion from heat put in and contraction as it cools
    // (sources, radiation; not mixing, which adds volume instead): at
    // constant pressure dV/V = dT/T = dδ/(1 − δ).
    let expand = ((heat_src - heat0) + (heat1 - heat)) / (max(1.0 - heat1, 0.02) * max(p.dt, 1e-4)) + entrain_div;
    let _t = t;
    let _hp = heat_pre;
    if ground {
        // (Smoke the ground's mask found in rock, put in before the mask
        // came, let go: it could never leave, and stood as a dark disc in
        // the ground under an ion beam.)
        v = vec2<f32>(0.0);
        dust = 0.0;
        soot = 0.0;
        steam = 0.0;
    }
    f[idx(VX0, x, y)] = v.x;
    f[idx(VY0, x, y)] = v.y;
    f[idx(DUST, x, y)] = dust;
    f[idx(DUST + 1u, x, y)] = soot;
    f[idx(DUST + 2u, x, y)] = steam;
    f[idx(DUST + 3u, x, y)] = heat1;
    f[idx(EXPAND, x, y)] = clamp(expand * p.expand_k, -5.0, 5.0);
}

// ---- 2. The wind carried by itself (MacCormack: forward, back, fixed).
fn back_trace(slotx: u32, sloty: u32, x: u32, y: u32, sign: f32) -> vec2<f32> {
    let vx = f[idx(slotx, x, y)];
    let vy = f[idx(sloty, x, y)];
    return vec2<f32>(f32(x) + 0.5, f32(y) + 0.5) - sign * vec2<f32>(vx, vy) * p.dt / p.h;
}

@compute @workgroup_size(8, 8, 1)
fn adv_fwd(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let b = back_trace(VX0, VY0, id.x, id.y, 1.0);
    f[idx(VX1, id.x, id.y)] = sample(VX0, b.x, b.y);
    f[idx(VY1, id.x, id.y)] = sample(VY0, b.x, b.y);
}

@compute @workgroup_size(8, 8, 1)
fn adv_back(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let b = back_trace(VX1, VY1, id.x, id.y, -1.0);
    f[idx(VX2, id.x, id.y)] = sample(VX1, b.x, b.y);
    f[idx(VY2, id.x, id.y)] = sample(VY1, b.x, b.y);
}

@compute @workgroup_size(8, 8, 1)
fn adv_fix(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = id.x;
    let y = id.y;
    let b = back_trace(VX0, VY0, x, y, 1.0);
    let x0 = i32(floor(b.x - 0.5));
    let y0 = i32(floor(b.y - 0.5));
    for (var c = 0u; c < 2u; c++) {
        let s0 = VX0 + c;
        let v = f[idx(VX1 + c, x, y)] + 0.5 * (f[idx(s0, x, y)] - f[idx(VX2 + c, x, y)]);
        let a = at(s0, x0, y0);
        let bb = at(s0, x0 + 1, y0);
        let cc = at(s0, x0, y0 + 1);
        let d = at(s0, x0 + 1, y0 + 1);
        let lo = min(min(a, bb), min(cc, d));
        let hi = max(max(a, bb), max(cc, d));
        f[idx(VX2 + c, x, y)] = clamp(v, lo, hi);
    }
}

// ---- 3. Vorticity confinement (keeps the eddies the grid would smear).
@compute @workgroup_size(8, 8, 1)
fn curl(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let w = (at(VY2, x + 1, y) - at(VY2, x - 1, y) - at(VX2, x, y + 1) + at(VX2, x, y - 1)) * 0.5 / p.h;
    f[idx(CURL, id.x, id.y)] = w;
}

@compute @workgroup_size(8, 8, 1)
fn confine(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let gx = (abs(at(CURL, x + 1, y)) - abs(at(CURL, x - 1, y))) * 0.5 / p.h;
    let gy = (abs(at(CURL, x, y + 1)) - abs(at(CURL, x, y - 1))) * 0.5 / p.h;
    let l = length(vec2<f32>(gx, gy));
    if l < 1e-6 {
        return;
    }
    let nn = vec2<f32>(gx, gy) / l;
    let w = at(CURL, x, y);
    let force = p.curl_eps * p.h * vec2<f32>(nn.y * w, -nn.x * w);
    f[idx(VX2, id.x, id.y)] += force.x * p.dt;
    f[idx(VY2, id.x, id.y)] += force.y * p.dt;
}

// ---- 4. Pressure: ∇²p = (∇·u − S)/dt, by a multigrid V-cycle over levels
// of the grid (level l has ln cells of lh m), red-black Gauss-Seidel.
fn vel_face(slot: u32, x: i32, y: i32) -> f32 {
    if solid(x, y) {
        return 0.0;
    }
    return at(slot, x, y);
}

@compute @workgroup_size(8, 8, 1)
fn divergence(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let d = (vel_face(VX2, x + 1, y) - vel_face(VX2, x - 1, y) + vel_face(VY2, x, y + 1) - vel_face(VY2, x, y - 1)) * 0.5 / p.h;
    let s = f[idx(EXPAND, id.x, id.y)];
    f[p.off_rhs + id.y * p.n + id.x] = select((d - s) / max(p.dt, 1e-4), 0.0, solid(x, y));
}

fn lp(x: i32, y: i32) -> f32 {
    // (Outside the grid: open air, no pressure over the ambient.)
    let n = i32(p.ln);
    if x < 0 || y < 0 || x >= n || y >= n {
        return 0.0;
    }
    return f[p.off_p + u32(y * n + x)];
}

// Whether a level's cell is ground: level 0's own mask; a coarser level's
// cell is ground where all four of the finer level's under it are (so the
// coarse corrections see the same walls as the fine level).
fn lsolid(x: i32, y: i32) -> bool {
    if p.ln == p.n {
        return solid(x, y);
    }
    let n = i32(p.ln);
    if x < 0 || y < 0 || x >= n || y >= n {
        return false;
    }
    return f[p.off_sol + u32(y * n + x)] > 0.5;
}

@compute @workgroup_size(8, 8, 1)
fn relax(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= p.ln || id.y >= p.ln || ((id.x + id.y) & 1u) != p.color {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    if lsolid(x, y) {
        return;
    }
    let c = lp(x, y);
    var sum = 0.0;
    var k = 0.0;
    for (var j = 0; j < 4; j++) {
        let dx = select(select(0, 1, j == 0), -1, j == 1);
        let dy = select(select(0, 1, j == 2), -1, j == 3);
        if lsolid(x + dx, y + dy) {
            continue;
        }
        sum += lp(x + dx, y + dy);
        k += 1.0;
    }
    if k < 0.5 {
        return;
    }
    let i = p.off_p + id.y * p.ln + id.x;
    f[i] = (sum - p.lh * p.lh * f[p.off_rhs + id.y * p.ln + id.x]) / k;
}

@compute @workgroup_size(8, 8, 1)
fn residual(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= p.ln || id.y >= p.ln {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let i = id.y * p.ln + id.x;
    if lsolid(x, y) {
        f[p.off_res + i] = 0.0;
        return;
    }
    let c = lp(x, y);
    var lap = 0.0;
    for (var j = 0; j < 4; j++) {
        let dx = select(select(0, 1, j == 0), -1, j == 1);
        let dy = select(select(0, 1, j == 2), -1, j == 3);
        if lsolid(x + dx, y + dy) {
            continue;
        }
        lap += lp(x + dx, y + dy) - c;
    }
    f[p.off_res + i] = f[p.off_rhs + i] - lap / (p.lh * p.lh);
}

// The residual down to the next coarser level's right side (its pressure
// cleared); `ln` is the coarser level's size here.
@compute @workgroup_size(8, 8, 1)
fn coarsen(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= p.ln || id.y >= p.ln {
        return;
    }
    let fine = p.ln * 2u;
    let x = id.x * 2u;
    let y = id.y * 2u;
    let r = f[p.off_res + y * fine + x] + f[p.off_res + y * fine + x + 1u] + f[p.off_res + (y + 1u) * fine + x] + f[p.off_res + (y + 1u) * fine + x + 1u];
    let i = id.y * p.ln + id.x;
    // (The ground under it: all four finer cells ground.)
    var all = true;
    for (var k = 0u; k < 4u; k++) {
        let fx = i32(x + (k & 1u));
        let fy = i32(y + (k >> 1u));
        var g = false;
        if fine == p.n {
            g = solid(fx, fy);
        } else {
            g = f[p.off_sol + u32(fy) * fine + u32(fx)] > 0.5;
        }
        all = all && g;
    }
    f[p.off_solc + i] = select(0.0, 1.0, all);
    f[p.off_rhsc + i] = select(0.25 * r, 0.0, all);
    f[p.off_pc + i] = 0.0;
}

// The coarser level's correction added to this level's pressure (`ln`
// this level's size).
@compute @workgroup_size(8, 8, 1)
fn prolong(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= p.ln || id.y >= p.ln {
        return;
    }
    let cn = p.ln / 2u;
    let cx = min(id.x / 2u, cn - 1u);
    let cy = min(id.y / 2u, cn - 1u);
    // (Damped: undamped, the coarse levels' rougher picture of the ground
    // made the solve diverge on a 512 grid; 0.6 with three sweeps either
    // side converges, tested on the processor first, 11 Dec.)
    f[p.off_p + id.y * p.ln + id.x] += p.mg_damp * f[p.off_pc + cy * cn + cx];
}

// ---- 5. The wind made to obey it: u = u* − dt ∇p.
@compute @workgroup_size(8, 8, 1)
fn project(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    if solid(x, y) {
        f[idx(VX0, id.x, id.y)] = 0.0;
        f[idx(VY0, id.x, id.y)] = 0.0;
        return;
    }
    let c = lp(x, y);
    let pe = select(lp(x + 1, y), c, solid(x + 1, y));
    let pw = select(lp(x - 1, y), c, solid(x - 1, y));
    let pn = select(lp(x, y + 1), c, solid(x, y + 1));
    let ps = select(lp(x, y - 1), c, solid(x, y - 1));
    let gx = (pe - pw) * 0.5 / p.h;
    let gy = (pn - ps) * 0.5 / p.h;
    f[idx(VX0, id.x, id.y)] = f[idx(VX2, id.x, id.y)] - p.dt * gx;
    f[idx(VY0, id.x, id.y)] = f[idx(VY2, id.x, id.y)] - p.dt * gy;
}

// The blasts' air fronts' wind at a place (m, grid-relative), now.
fn pulse_wind(local: vec2<f32>) -> vec2<f32> {
    var w = vec2<f32>(0.0);
    for (var i = 0u; i < u32(p.npulse); i++) {
        let s = srcs[i];
        let rel = local - vec2<f32>(s.x, s.y);
        let d = length(rel);
        let front = s.r + s.steam * (p.time - s.heat);
        let xi = front - d;
        let l = max(s.soot, 1.0);
        if xi < 0.0 || xi > 4.0 * l || d < 1.0 {
            continue;
        }
        // Friedlander: out behind the front, back after its positive phase.
        let u = s.dust * (1.0 - xi / l) * exp(-xi / l);
        w += rel / d * u;
    }
    // (No faster than 400 m/s, nor than the grid carries in a step: close
    // in, at the lever's movie end, thousands of m/s tore it into streaks.)
    let most = min(400.0, 0.8 * p.h / max(p.dt, 1e-4));
    let lw = length(w);
    if lw > most {
        w *= most / lw;
    }
    return w;
}

// ---- 6. Smoke and heat carried, in flux form (mass kept): each face's
// flux from the cell upwind of it, with a limited slope (MUSCL, minmod);
// dust falls through the air at its own speed.
fn minmod(a: f32, b: f32) -> f32 {
    if a * b <= 0.0 {
        return 0.0;
    }
    return select(b, a, abs(a) < abs(b));
}

// A slot's value, nothing outside the grid (so no smoke flows in from its
// edges out of nothing: the accuracy critic, 11 Dec).
fn at0(slot: u32, x: i32, y: i32) -> f32 {
    let n = i32(p.n);
    if x < 0 || y < 0 || x >= n || y >= n {
        return 0.0;
    }
    return f[slot * p.n * p.n + u32(y * n + x)];
}

fn face_flux(slot: u32, xl: i32, yl: i32, dx: i32, dy: i32, u_in: f32) -> f32 {
    // (Never more than a cell a step, or the update makes mass.)
    let lim = 0.9 * p.h / max(p.dt, 1e-4);
    let u = clamp(u_in, -lim, lim);
    // Upwind cell, and its neighbours along the face's normal.
    let up_l = u >= 0.0;
    let cx = select(xl + dx, xl, up_l);
    let cy = select(yl + dy, yl, up_l);
    let c = at0(slot, cx, cy);
    let a = at0(slot, cx - dx, cy - dy);
    let b = at0(slot, cx + dx, cy + dy);
    let s = minmod(c - a, b - c);
    let cfl = abs(u) * p.dt / p.h;
    let face_v = c + select(-0.5, 0.5, up_l) * s * (1.0 - cfl);
    return u * face_v;
}

@compute @workgroup_size(8, 8, 1)
fn carry(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let q = pos(id.x, id.y);
    let up = up_at(q);
    // Each face's wind once (east, west, north, south), the blast fronts'
    // with it; dust's own fall added below.
    var face_u = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
    var open_f = array<bool, 4>(false, false, false, false);
    for (var j = 0; j < 4; j++) {
        let dx = select(select(0, 1, j == 0), -1, j == 1);
        let dy = select(select(0, 1, j == 2), -1, j == 3);
        let xl = min(x, x + dx);
        let yl = min(y, y + dy);
        let ex = abs(dx);
        let ey = abs(dy);
        if solid(x, y) || solid(x + dx, y + dy) {
            continue;
        }
        open_f[j] = true;
        let face = (vec2<f32>(f32(xl), f32(yl)) + 0.5 + 0.5 * vec2<f32>(f32(ex), f32(ey))) * p.h;
        let pw = pulse_wind(face);
        if ex == 1 {
            face_u[j] = 0.5 * (at(VX0, xl, yl) + at(VX0, xl + 1, yl)) + pw.x;
        } else {
            face_u[j] = 0.5 * (at(VY0, xl, yl) + at(VY0, xl, yl + 1)) + pw.y;
        }
    }
    for (var k = 0u; k < 4u; k++) {
        let slot = DUST + k;
        // Dust's fall (the soot and steam float with the air).
        let fall = select(vec2<f32>(0.0), -up * p.settle, k == 0u);
        var fl = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
        for (var j = 0; j < 4; j++) {
            if !open_f[j] {
                // (Dust settles out onto the ground, at its own fall, from
                // an open cell above it: gone from the air.)
                let dx0 = select(select(0, 1, j == 0), -1, j == 1);
                let dy0 = select(select(0, 1, j == 2), -1, j == 3);
                if k == 0u && !solid(x, y) && solid(x + dx0, y + dy0) {
                    let into = dot(fall, vec2<f32>(f32(dx0), f32(dy0)));
                    if into > 0.0 {
                        let out = into * at(slot, x, y);
                        fl[j] = select(-out, out, j == 0 || j == 2);
                    }
                }
                continue;
            }
            let dx = select(select(0, 1, j == 0), -1, j == 1);
            let dy = select(select(0, 1, j == 2), -1, j == 3);
            let xl = min(x, x + dx);
            let yl = min(y, y + dy);
            let ex = abs(dx);
            let ey = abs(dy);
            let u = face_u[j] + select(fall.y, fall.x, ex == 1);
            fl[j] = face_flux(slot, xl, yl, ex, ey, u);
        }
        // East and north faces out, west and south in.
        let v = at0(slot, x, y) - p.dt / p.h * (fl[0] - fl[1] + fl[2] - fl[3]);
        f[idx(DUST1 + k, id.x, id.y)] = max(v, 0.0);
    }
}

@compute @workgroup_size(8, 8, 1)
fn carry_done(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    for (var k = 0u; k < 4u; k++) {
        f[idx(DUST + k, id.x, id.y)] = f[idx(DUST1 + k, id.x, id.y)];
    }
}

// ---- 7. The carried texture: two phases of world coordinates carried by
// the wind, each started afresh on its own cycle (`flags`), so the grain
// rides the smoke without stretching for ever.
@compute @workgroup_size(8, 8, 1)
fn grain(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let pw = pulse_wind(vec2<f32>((f32(id.x) + 0.5) * p.h, (f32(id.y) + 0.5) * p.h));
    let b = back_trace(VX0, VY0, id.x, id.y, 1.0) - pw * p.dt / p.h;
    let q = pos(id.x, id.y);
    for (var k = 0u; k < 2u; k++) {
        let reset = (p.flags & (1u << k)) != 0u;
        let sx = GA + 2u * k;
        var gx = sample(sx, b.x, b.y);
        var gy = sample(sx + 1u, b.x, b.y);
        if reset {
            gx = q.x / p.grain_m;
            gy = q.y / p.grain_m;
        }
        f[idx(GA1 + 2u * k, id.x, id.y)] = gx;
        f[idx(GA1 + 2u * k + 1u, id.x, id.y)] = gy;
    }
}

@compute @workgroup_size(8, 8, 1)
fn grain_done(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    for (var k = 0u; k < 4u; k++) {
        f[idx(GA + k, id.x, id.y)] = f[idx(GA1 + k, id.x, id.y)];
    }
}

// ---- 8. Light from the sky, down along each place's own up, dimmed by
// the smoke over it, stopped by rock.
@compute @workgroup_size(8, 8, 1)
fn light(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) {
        return;
    }
    let q = pos(id.x, id.y);
    let up = up_at(q);
    var fx = f32(id.x) + 0.5;
    var fy = f32(id.y) + 0.5;
    var over = 0.0;
    for (var k = 0; k < 64; k++) {
        fx += up.x;
        fy += up.y;
        if fx < 0.0 || fy < 0.0 || fx >= f32(p.n) || fy >= f32(p.n) {
            break;
        }
        if solid(i32(fx), i32(fy)) {
            over += 1e3;
            break;
        }
        over += (sample(DUST, fx, fy) + sample(DUST + 1u, fx, fy) + sample(DUST + 2u, fx, fy)) * p.h;
    }
    f[idx(LIGHT, id.x, id.y)] = exp(-p.light_k * over);
}
