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
    light_k: f32,  // how much of the optical depth dims light diffused through smoke (no units)
    grain_m: f32,  // the carried texture's scale (m)
    expand_k: f32, // the expansion's share (1 real)
    mg_damp: f32,  // the coarse correction's share (multigrid)
    surf_r: f32,   // the ground's radius under the grid (m, from the middle)
    entrain: f32,  // out-of-plane entrainment's α (0.25 a lab thermal's)
    npulse: f32,   // how many of `srcs` are blast fronts (first in the list)
    r0: f32,       // the cloud's first radius (m): its virtual origin
    life: f32,     // smoke's life (s): older smoke is taken out
    front_b: f32,  // Friedlander's decay for a blast front's wind
    edge: f32,     // cells at the grid's edges over which smoke drains away
    fines: f32,    // the share of dust put in that is fine (stays up, stops light)
    quiet_lo: f32, // the share of its peak stirring under which the air is quiet
    quiet_hi: f32, // and over which it is stirred
    busy: f32,     // how fast smoke's clock runs while busy (1 while quiet)
    fed: f32,      // 1 while a blast feeds the grid (its fronts, its sources)
    mg_mode: f32,  // how a coarser level's correction is handed back: 0 its cell's, 1 bilinear
    // The box this pass works in, in this pass's level's cells (corner, size; size 0: the whole
    // level): the cells round the smoke and what feeds it, so a grid's step costs what its smoke
    // covers, not its whole 512 x 512 (Benjamin, 18 Dec: "Optimize it").
    rx: u32,
    ry: u32,
    rw: u32,
    rh: u32,
    wind: f32,     // the body's wind along the ground at 100 m up (m/s; 0 none)
    stir: f32,     // its slow eddies' speed (m/s)
    settle_from: f32, // smoke's age (s, its clock) from which it stops rising
    settle_s: f32,    // over how long (s; 0 never)
};

// A smooth value noise, 0..1.
fn vn2(s: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(s));
    let t = s - floor(s);
    let u = t * t * (3.0 - 2.0 * t);
    let a = mix(hash01(i), hash01(i + vec2<i32>(1, 0)), u.x);
    let b = mix(hash01(i + vec2<i32>(0, 1)), hash01(i + vec2<i32>(1, 1)), u.x);
    return mix(a, b, u.y);
}

// Whether level cell (x, y) is in this pass's box.
fn in_box(x: i32, y: i32) -> bool {
    if p.rw == 0u {
        return true;
    }
    return x >= i32(p.rx) && y >= i32(p.ry) && x < i32(p.rx + p.rw) && y < i32(p.ry + p.rh);
}

// The grid's activity, in the buffer's last floats (written by `activity`
// once a frame): its smoke's mean speed by mass (m/s), and the most that
// has been lately.
fn act_slot() -> u32 {
    return arrayLength(&f) - 16u;
}

// ---- A coarse copy of the smoke for the processor (read back every few
// frames): each 8 x 8 cells' mean smoke (kg/m3), 64 x 64, before the
// activity's floats. For what asks how thick the smoke is somewhere (the
// ion beam's lightning, a laser's line of sight: Benjamin, 12 Dec,
// "re-implement lightning where applicable").
@compute @workgroup_size(8, 8, 1)
fn coarse_map(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= 64u || id.y >= 64u {
        return;
    }
    let k = p.n / 64u;
    var sum = 0.0;
    for (var j = 0u; j < k; j++) {
        for (var i = 0u; i < k; i++) {
            let x = id.x * k + i;
            let y = id.y * k + j;
            // (Its extinction a metre, as the drawing takes each kind; by
            // mass at one figure, soot read eleven times too thin and grit
            // forty too thick: the accuracy critic, 12 Dec.)
            let dd = f[idx(DUST, x, y)];
            let te = f[idx(TINT + 3u, x, y)];
            let kd = select(800.0, te / max(dd, 1e-12), dd > 1e-9 && te > 1e-9 * dd);
            sum += kd * dd + COARSE_K * f[idx(COARSE, x, y)] + 8700.0 * f[idx(DUST + 1u, x, y)] + 1500.0 * f[idx(DUST + 2u, x, y)];
        }
    }
    f[arrayLength(&f) - 16u - 4096u + id.y * 64u + id.x] = sum / f32(k * k);
}

// How fast smoke's clock runs: at `busy` while the grid's air is stirred,
// fully once its smoke's mean speed has fallen to `quiet_lo` of the most it
// has been lately, or while a blast feeds it (Benjamin, 12 Dec: "perhaps it
// should begin fading when it's been relatively inactive for a while,
// dynamically"). One clock for the grid, so a cloud fades as one, never in
// pieces: by each cell's own stillness, a 1 kt cloud's still edges went
// first and its moving cap broke into solid shrinking pieces (12 Dec,
// filmed). Against its own peak, so a small blast's cloud and a megaton's
// each go quiet on their own scale: a 1 kt cap still churns at 15 m/s a
// minute on, nearly half what it did at first.
fn clock_rate() -> f32 {
    let a = f[act_slot()];
    let peak = f[act_slot() + 1u];
    // (No blast's stirring to measure against, only fires': quiet.)
    let still = select(1.0 - smoothstep(p.quiet_lo, max(p.quiet_hi, p.quiet_lo + 0.01), a / max(peak, 1e-3)), 1.0, peak < 1.0);
    return mix(p.busy, 1.0, still * (1.0 - p.fed));
}

// ---- The grid's activity, once a frame (one workgroup): its smoke's mean
// speed by mass over every other cell. It rises at once and falls over a
// few seconds, so a lull of a moment doesn't start the fade; the peak,
// the stirring blasts gave it, falls away over a few minutes.
var<workgroup> act_c: array<f32, 256>;
var<workgroup> act_v: array<f32, 256>;

@compute @workgroup_size(16, 16, 1)
fn activity(@builtin(local_invocation_index) li: u32) {
    var sc = 0.0;
    var sv = 0.0;
    // (Over the step's box, every other cell: the smoke is all in it.)
    var bx = vec4<u32>(0u, 0u, p.n, p.n);
    if p.rw > 0u {
        bx = vec4<u32>(p.rx, p.ry, p.rw, p.rh);
    }
    let hw = bx.z / 2u;
    let hh = bx.w / 2u;
    for (var i = li; i < hw * hh; i += 256u) {
        let x = bx.x + (i % hw) * 2u;
        let y = bx.y + (i / hw) * 2u;
        let c = f[idx(DUST, x, y)] + f[idx(COARSE, x, y)] + f[idx(DUST + 1u, x, y)] + f[idx(DUST + 2u, x, y)];
        sc += c;
        sv += c * length(vec2<f32>(f[idx(VX0, x, y)], f[idx(VY0, x, y)]));
    }
    act_c[li] = sc;
    act_v[li] = sv;
    workgroupBarrier();
    for (var s = 128u; s > 0u; s = s >> 1u) {
        if li < s {
            act_c[li] += act_c[li + s];
            act_v[li] += act_v[li + s];
        }
        workgroupBarrier();
    }
    if li == 0u {
        let a = select(0.0, act_v[0] / act_c[0], act_c[0] > 1e-12);
        let old = f[act_slot()];
        let now = max(a, mix(old, a, 1.0 - exp(-p.dt / 4.0)));
        f[act_slot()] = now;
        // (The peak set only while a blast feeds the grid: a fire's steady
        // plume stirred a grid as much as its blast had, held its smoke's
        // clock slow for minutes, and its smoke piled up: 12 Dec, filmed.)
        let decayed = f[act_slot() + 1u] * exp(-p.dt / 180.0);
        f[act_slot() + 1u] = select(decayed, max(now, decayed), p.fed > 0.5);
    }
}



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
    age0: f32, // a source: its smoke's age as put in (s)
    tr: f32,   // a source: its dust's colour (0..1; all 0: none given)
    tg: f32,
    tb: f32,
    kext: f32, // a source: light its dust stops a kilogram (m²/kg; 0 none given)
    fuel: f32, // a source: fuel put in (kg/m³: burnt gas, vapour, char), burning once hot
    rate: f32, // a source: how fast its fuel burns where it has air (1/s: its own turnover, U/R)
    _f0: f32,
    _f1: f32,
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
const AGE: u32 = 26u;   // smoke's age times its mass (s kg/m³)
const AGE1: u32 = 27u;  // the step's new value
// 28..31: dust's colour (r, g, b) and the light it stops a kilogram, each
// times the dust's mass (0 where none was given: the drawing's own); 32..35
// the step's new values.
const TINT: u32 = 28u;
const TINT1: u32 = 32u;
// How far to the nearest ground cell (cells, at most 4), for the drawing.
const NEAR: u32 = 36u;
// Fire's light up through the smoke (the light pass), for the drawing.
const FIRELIT: u32 = 51u;
// Coarse dust (grit, tens of µm and up: falls at `settle`, stops little
// light), and the step's new value. The DUST slot is the fines (a few µm:
// stay up, stop the light). One size for both, the dust stopped light as
// fines and fell as sand: the accuracy critic, 12 Dec.
const COARSE: u32 = 37u;
const COARSE1: u32 = 38u;
const COARSE_K: f32 = 20.0;
// Fire (docs/design/fluid-fire.md): fuel carried with the gas (kg/m³), and
// its burn rate times its mass (1/s kg/m³: a mean of the rates mixed, as
// the age is), and the step's new values.
const FUEL: u32 = 47u;
const FUEL1: u32 = 48u;
const RATE: u32 = 49u;
const RATE1: u32 = 50u;
// Its heat of burning (J/kg: hydrocarbons, char, vapour), the air's pressure
// it burns at (Pa), the flame's temperature in air (K: hydrocarbons' adiabatic
// flame, the hottest a cell's burning takes it), the least it burns at (K),
// the fuel in a cubic metre of air that burns it all (kg/m³: air's 1.2 over
// its fuel-air ratio of 15; richer, it burns only as fast as air mixes in,
// and smokes), and the soot it leaves a kilogram burnt, lean and rich.
const FUEL_HC: f32 = 4.5e7;
const FUEL_P: f32 = 101325.0;
const FLAME_K: f32 = 2250.0;
const IGNITE_K: f32 = 500.0;
const FUEL_STOICH: f32 = 0.08;
const SOOT_LEAN: f32 = 0.01;
const FUEL_QUENCH: f32 = 3.0;
const RATE_LEAST: f32 = 0.5;
const FUEL_MOST: f32 = 0.2;
const SOOT_COOL_S: f32 = 0.5;
const SOOT_COOL_FLOOR: f32 = 250.0;
const SOOT_RICH: f32 = 0.12;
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

const NEAR_MOST: u32 = 256u;
var<workgroup> near: array<u32, 256>;
var<workgroup> near_n: atomic<u32>;

// ---- 1. Forces: sources, buoyancy, dust's weight, cooling; the air's
// expansion from heat put in (a divergence the pressure solve keeps).
@compute @workgroup_size(8, 8, 1)
fn forces(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(local_invocation_index) li: u32, @builtin(workgroup_id) wg0: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    let wg = wg0 + vec3<u32>(p.rx / 8u, p.ry / 8u, 0u);
    // The sources and bodies near this workgroup's 8 x 8 cells, listed once
    // by the workgroup: every cell looked at every one, some 270 a step on
    // a busy frame (12 Dec, the budget pass).
    if li == 0u {
        atomicStore(&near_n, 0u);
    }
    workgroupBarrier();
    {
        let lo = vec2<f32>(f32(wg.x * 8u), f32(wg.y * 8u)) * p.h;
        let hi = lo + vec2<f32>(8.0 * p.h);
        for (var i = u32(p.npulse) + li; i < p.nsrc; i += 64u) {
            let s = srcs[i];
            let c = clamp(vec2<f32>(s.x, s.y), lo, hi);
            if length(c - vec2<f32>(s.x, s.y)) <= 2.0 * s.r {
                let k = atomicAdd(&near_n, 1u);
                if k < NEAR_MOST {
                    near[k] = i;
                }
            }
        }
    }
    workgroupBarrier();
    let n_near = min(atomicLoad(&near_n), NEAR_MOST);
    if !inside(id) {
        return;
    }
    let x = id.x;
    let y = id.y;
    let q = pos(x, y);
    let up = up_at(q);
    var v = vec2<f32>(f[idx(VX0, x, y)], f[idx(VY0, x, y)]);
    var dust = f[idx(DUST, x, y)];
    var coarse = f[idx(COARSE, x, y)];
    var soot = f[idx(DUST + 1u, x, y)];
    var steam = f[idx(DUST + 2u, x, y)];
    var agem = f[idx(AGE, x, y)];
    var fuel = max(f[idx(FUEL, x, y)], 0.0);
    var ratem = max(f[idx(RATE, x, y)], 0.0);
    var tint = vec4<f32>(f[idx(TINT, x, y)], f[idx(TINT + 1u, x, y)], f[idx(TINT + 2u, x, y)], f[idx(TINT + 3u, x, y)]);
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
    for (var j = 0u; j < n_near; j++) {
        if ground {
            break;
        }
        let s = srcs[near[j]];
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
        // (A light in the smoke (kind 3) acts on nothing here: `light`.)
        if s.kind > 2.5 {
            continue;
        }
        if s.kind > 1.5 {
            // A body passing: the air it sweeps dragged toward its speed.
            v = mix(v, vec2<f32>(s.vx, s.vy), clamp(w * s.dust * p.dt, 0.0, 1.0));
            continue;
        }
        agem += w * (s.dust + s.soot + s.steam) * s.age0;
        tint += w * s.dust * p.fines * vec4<f32>(s.tr, s.tg, s.tb, s.kext);
        dust += w * s.dust * p.fines;
        coarse += w * s.dust * (1.0 - p.fines);
        soot += w * s.soot;
        steam += w * s.steam;
        fuel += w * s.fuel;
        ratem += w * s.fuel * s.rate;
        heat = max(heat, w * (1.0 - t_air / (t_air + s.heat)));
        v = mix(v, vec2<f32>(s.vx, s.vy), clamp(w * s.take, 0.0, 1.0));
    }
    let dust_in = dust;
    // A blast front crossing this cell this step: a light (hot) parcel is
    // pushed harder by the same pressure than the air round it, a heavy
    // (dusty) one less, so the front leaves spin at a cloud's edges
    // (baroclinic, ∇ρ × ∇p; the cinematic critic's challenge, 11 Dec): the
    // air's own speed behind the front times (ρ_air/ρ − 1), in the wind
    // itself so the solve keeps its curl and the cloud churns on after.
    {
        let rho_rel = (1.0 - heat0) + (dust + coarse + soot) / RHO_AIR;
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
    // Its fuel burning: where it is hot enough, at its own rate (carried
    // with it, its source's turnover: never from the grid's resolved
    // swirl, which depends on the cell's size), slowed where it is richer
    // than the air can burn (only its edge gets air: it smokes). The heat
    // given goes into the gas before its expansion is worked out (so the
    // room the burning makes is counted once, by its heat), raising it by
    // q T / (3.5 p) (air at constant pressure holds 3.5 p a cubic metre),
    // never past the flame's own temperature. Nothing burns with no air.
    // (At most FUEL_MOST in a cell.)
    fuel = min(fuel, FUEL_MOST);
    if fuel > 1e-9 && p.cool_s >= 0.0 && !ground {
        // (At least RATE_LEAST: the rate is carried apart from the fuel, and
        // where it thinned to next to nothing its fuel neither burned nor
        // went out; it stayed, kept hot by its neighbours, and over twelve
        // minutes the furnace's grid filled with it, drawn as fire over the
        // whole sky: Benjamin, 17 Dec, recorded.)
        let rate_c = max(ratem / fuel, RATE_LEAST);
        let t_now = t_air / max(1.0 - heat, 0.02);
        if t_now > IGNITE_K {
            // (How rich: against the fuel the air in the cell can burn, which
            // is less as the gas is hotter (thinner, by T_air / T: the
            // accuracy critic, 17 Dec); richer, it burns only as fast as air
            // mixes in, and smokes.)
            let rich = fuel / (FUEL_STOICH * clamp(t_air / t_now, 0.05, 1.0));
            let burned = fuel * (1.0 - exp(-rate_c * p.dt / (1.0 + rich)));
            fuel -= burned;
            ratem = fuel * rate_c;
            // (Its heat paid for by what burnt and nothing else: no floor.
            // A floor at the flame's temperature, written into the gas, made
            // heat no fuel paid for (the accuracy critic, 17 Dec); the
            // flame's look is the drawing's, from the fuel.)
            let t_new = min(t_now + t_now * burned * FUEL_HC / (3.5 * FUEL_P), max(t_now, FLAME_K));
            heat = clamp(1.0 - t_air / t_new, -0.5, 0.98);
            soot += burned * mix(SOOT_LEAN, SOOT_RICH, clamp(rich - 1.0, 0.0, 1.0));
        } else {
            // (Fuel that has cooled under its ignition, mixed out into cold
            // air, condenses into smoke, its mass kept as soot: carried on as
            // fuel it drifted off and lit again wherever it met hot gas: 17
            // Dec, filmed.)
            let gone = fuel * (1.0 - exp(-FUEL_QUENCH * p.dt));
            fuel -= gone;
            ratem = fuel * rate_c;
            soot += gone;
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
    let load = p.g * (dust + coarse + soot) / RHO_AIR;
    v += up * (lift - load) * p.dt;
    // Out of the slice: the cloud is a cut through a round one, which draws
    // in the still air round it at α|w|/r (r its local half-width, from how
    // quickly its smoke thins): it slows, cools and thins by dilution as a
    // real thermal does (the accuracy critic's challenge).
    let c_here = dust + coarse + soot + steam;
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
        coarse *= mixr;
        soot *= mixr;
        steam *= mixr;
        heat *= mixr;
        agem *= mixr;
        fuel *= mixr;
        ratem *= mixr;
        v *= mix(1.0, mixr, 0.5);
    }
    // Smoke ages; new smoke came in at age 0, so the mean falls where it
    // mixes. Its clock runs fully once the grid's air has calmed, slowly
    // while it is stirred (`clock_rate`). Past its life it is taken out; the
    // drawing has faded it out by then.
    {
        let cn = dust + coarse + soot + steam;
        agem += cn * p.dt * clock_rate();
        if cn < 1e-12 || agem > p.life * cn {
            fuel = 0.0;
            ratem = 0.0;
            dust = 0.0;
            coarse = 0.0;
            soot = 0.0;
            steam = 0.0;
            agem = 0.0;
        }
    }
    // Smoke drains away over the last cells before the grid's edge, so a
    // cloud running out of the grid thins out, never cut at a line.
    {
        let e = f32(min(min(x, p.n - 1u - x), min(y, p.n - 1u - y)));
        if e < p.edge {
            let k = 1.0 - e / max(p.edge, 1.0);
            let s = exp(-p.dt * 4.0 * k * k);
            dust *= s;
            coarse *= s;
            soot *= s;
            steam *= s;
            agem *= s;
            fuel *= s;
            ratem *= s;
        }
    }
    // A fireball radiates its first heat fast (above 1000 K over the air).
    var heat1 = heat;
    {
        let ex = t_air / max(1.0 - heat, 0.02) - t_air;
        // (`cool_s` under nothing: a body with no air, where hot dust and
        // gas radiate all their heat away, in that many seconds.)
        let floor_k = select(1000.0, 0.0, p.cool_s < 0.0);
        if ex > floor_k {
            let ex1 = floor_k + (ex - floor_k) * exp(-p.dt / max(abs(p.cool_s), 0.1));
            heat1 = 1.0 - t_air / (t_air + ex1);
        }
        // Burnt gas, sooty and no longer burning, radiates its heat in
        // about SOOT_COOL_S down to a few hundred kelvin over the air (soot
        // stops some 0.5 a metre at 1,500 K: the accuracy critic, 17 Dec);
        // only where soot outweighs dust, so the calibrated cooling of a
        // dusty fireball's cloud is left as it was. (Left at the fireball's
        // 3 s over 1,000 K and slower under, a furnace's flue gas glowed as
        // a hot cloud over the machine for seconds.)
        let ex_n = t_air / max(1.0 - heat1, 0.02) - t_air;
        if p.cool_s >= 0.0 && fuel < 1e-4 && soot > 2.0 * (dust + coarse) && ex_n > SOOT_COOL_FLOOR {
            // (By its soot and heat: optically thin soot radiates as its
            // load and T³; 0.5 s at 0.0008 kg/m³ and 1,500 K, a thinned wisp
            // tens of seconds: the accuracy critic, 17 Dec.)
            let t_n = t_air + ex_n;
            let tau = clamp(SOOT_COOL_S * (0.0008 / max(soot, 1e-7)) * pow(1500.0 / t_n, 3.0), 0.2, 30.0);
            let ex2 = SOOT_COOL_FLOOR + (ex_n - SOOT_COOL_FLOOR) * exp(-p.dt / tau);
            heat1 = 1.0 - t_air / (t_air + ex2);
        }
    }
    // The air's expansion from heat put in and contraction as it cools
    // (sources, radiation; not mixing, which adds volume instead): at
    // constant pressure dV/V = dT/T = dδ/(1 − δ).
    // (With no air, `cool_s` under nothing, cooling draws nothing in: there
    // is no air round it to fill the room it leaves.)
    let cooled = select(heat1 - heat, 0.0, p.cool_s < 0.0);
    let expand = ((heat_src - heat0) + cooled) / (max(1.0 - heat1, 0.02) * max(p.dt, 1e-4)) + entrain_div;
    let _t = t;
    let _hp = heat_pre;
    if ground {
        // (Smoke the ground's mask found in rock, put in before the mask
        // came, let go: it could never leave, and stood as a dark disc in
        // the ground under an ion beam.)
        v = vec2<f32>(0.0);
        dust = 0.0;
        coarse = 0.0;
        soot = 0.0;
        steam = 0.0;
        agem = 0.0;
        fuel = 0.0;
        ratem = 0.0;
    }
    if !(fuel >= 0.0 && fuel < 1e6) { fuel = 0.0; }
    if !(ratem >= 0.0 && ratem < 1e9) { ratem = 0.0; }
    f[idx(FUEL, x, y)] = fuel;
    f[idx(RATE, x, y)] = ratem;
    // (Nothing that is not a number is written back: the grit, the smoke's
    // age and the dust's colour here, the rest below.)
    if !(coarse >= 0.0 && coarse < 1e6) { coarse = 0.0; }
    if !(agem >= 0.0 && agem < 1e12) { agem = 0.0; }
    f[idx(AGE, x, y)] = agem;
    f[idx(COARSE, x, y)] = coarse;
    // (The dust's colour and light kept with it as it thins or goes.)
    tint *= select(clamp(dust / dust_in, 0.0, 1.0), 0.0, dust_in <= 0.0);
    for (var k = 0u; k < 4u; k++) {
        if !(abs(tint[k]) < 1e9) { tint[k] = 0.0; }
        f[idx(TINT + k, x, y)] = tint[k];
    }
    // The wind never faster than the grid can carry in a step (nine tenths
    // of a cell), and never not a number: pushed past that on a fine grid
    // (a crowd's churn at 100 m/s and more in 2 m cells), the air's own
    // carrying overshot step after step until the whole grid was wind,
    // heat and nothing, drawn as orange blocks and then black over the
    // screen (Benjamin, 14 Dec, watching a tape of it). A blast's grid is
    // coarse (its room picks it), so its winds of hundreds of m/s fit.
    {
        // The body's wind (docs/design/smoke-module.md: "the body's wind, growing with height,
        // always"; the lever's smoke_wind and smoke_stir, never wired till 18 Dec): the air eased
        // over some 8 s toward a wind along the ground, on a log profile (none at the ground, the
        // full speed 100 m up), gusting slowly, with slow eddies some 240 m across. Old smoke
        // drifts off in banners and is torn open, instead of standing over the view as one grey
        // sheet (the cinematic critic, 18 Dec).
        if p.wind != 0.0 || p.stir > 0.0 {
            let z = max(length(q) - p.surf_r, 0.0);
            let along = vec2<f32>(-up.y, up.x);
            let prof = log(1.0 + z / 2.0) / log(51.0);
            let gust = 1.0 + 0.3 * sin(p.time / 23.0) + 0.15 * sin(p.time / 7.3);
            var wtarget = along * p.wind * prof * gust;
            if p.stir > 0.0 {
                let s = q / 240.0 + vec2<f32>(p.time / 90.0, p.time / 130.0);
                let e = 0.05;
                let dy = vn2(s + vec2<f32>(0.0, e)) - vn2(s - vec2<f32>(0.0, e));
                let dx = vn2(s + vec2<f32>(e, 0.0)) - vn2(s - vec2<f32>(e, 0.0));
                wtarget += p.stir * vec2<f32>(dy, -dx) / (2.0 * e) * min(prof, 1.0);
            }
            v = mix(v, wtarget, 1.0 - exp(-p.dt / 8.0));
        }
        // Old quiet smoke stops rising and lies in layers at its height, so the wind's shear draws
        // it out into banners that tear, instead of standing as a blob that fades (the art
        // director, 18 Dec, "Fanning Banners": a stack's plume in stable night air): the up
        // part of its air's motion eased away as its age passes `settle_from` over `settle_s`.
        if p.settle_s > 0.0 {
            let cn0 = dust + soot + steam + coarse;
            if cn0 > 1e-7 {
                let age = agem / cn0;
                let k = smoothstep(p.settle_from, p.settle_from + p.settle_s, age);
                if k > 0.0 {
                    let vz = dot(v, up);
                    v -= up * vz * (1.0 - exp(-p.dt * k / 4.0));
                }
            }
        }
        let vmax = 0.9 * p.h / max(p.dt, 1e-4);
        let sp = length(v);
        if !(sp < 1e9) {
            v = vec2<f32>(0.0);
        } else if sp > vmax {
            v *= vmax / sp;
        }
        if !(heat1 > -1.0 && heat1 < 1.0) {
            heat1 = 0.0;
        }
        heat1 = clamp(heat1, -0.5, 0.98);
        if !(dust >= 0.0 && dust < 1e6) { dust = 0.0; }
        if !(soot >= 0.0 && soot < 1e6) { soot = 0.0; }
        if !(steam >= 0.0 && steam < 1e6) { steam = 0.0; }
    }
    // (And the room heat makes, worked out from heat as it came in.)
    let expand_ok = select(0.0, expand, abs(expand) < 1e9);
    f[idx(VX0, x, y)] = v.x;
    f[idx(VY0, x, y)] = v.y;
    f[idx(DUST, x, y)] = dust;
    f[idx(DUST + 1u, x, y)] = soot;
    f[idx(DUST + 2u, x, y)] = steam;
    f[idx(DUST + 3u, x, y)] = heat1;
    f[idx(EXPAND, x, y)] = clamp(expand_ok * p.expand_k, -5.0, 5.0);
}

// ---- 2. The wind carried by itself (MacCormack: forward, back, fixed).
fn back_trace(slotx: u32, sloty: u32, x: u32, y: u32, sign: f32) -> vec2<f32> {
    let vx = f[idx(slotx, x, y)];
    let vy = f[idx(sloty, x, y)];
    return vec2<f32>(f32(x) + 0.5, f32(y) + 0.5) - sign * vec2<f32>(vx, vy) * p.dt / p.h;
}

@compute @workgroup_size(8, 8, 1)
fn adv_fwd(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    let b = back_trace(VX0, VY0, id.x, id.y, 1.0);
    f[idx(VX1, id.x, id.y)] = sample(VX0, b.x, b.y);
    f[idx(VY1, id.x, id.y)] = sample(VY0, b.x, b.y);
}

@compute @workgroup_size(8, 8, 1)
fn adv_back(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    let b = back_trace(VX1, VY1, id.x, id.y, -1.0);
    f[idx(VX2, id.x, id.y)] = sample(VX1, b.x, b.y);
    f[idx(VY2, id.x, id.y)] = sample(VY1, b.x, b.y);
}

@compute @workgroup_size(8, 8, 1)
fn adv_fix(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
fn curl(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let w = (at(VY2, x + 1, y) - at(VY2, x - 1, y) - at(VX2, x, y + 1) + at(VX2, x, y - 1)) * 0.5 / p.h;
    f[idx(CURL, id.x, id.y)] = w;
}

@compute @workgroup_size(8, 8, 1)
fn confine(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
fn divergence(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    // (On the cells' faces, as the compact Laplacian the solve uses: each
    // face's speed the mean of the two cells', none through the ground.)
    let d = (face_star(0u, x, y) - face_star(0u, x - 1, y) + face_star(1u, x, y) - face_star(1u, x, y - 1)) / p.h;
    let s = f[idx(EXPAND, id.x, id.y)];
    var rhs = select((d - s) / max(p.dt, 1e-4), 0.0, solid(x, y));
    // (The pressure starts each solve from the last one's, and nothing else
    // ever clears it: once it holds something that is not a number, every
    // solve spreads that over the whole grid and the grid is dead for good.
    // Here, once a step, it and this step's right side are made whole.)
    if !(abs(rhs) < 1e12) {
        rhs = 0.0;
    }
    f[p.off_rhs + id.y * p.n + id.x] = rhs;
    let pi = p.off_p + id.y * p.n + id.x;
    if !(abs(f[pi]) < 1e12) {
        f[pi] = 0.0;
    }
}

// A face's speed before the projection: between (x, y) and the next cell
// along `axis` (0 east, 1 north), the mean of the two, none through ground.
fn face_star(axis: u32, x: i32, y: i32) -> f32 {
    let x1 = x + select(0, 1, axis == 0u);
    let y1 = y + select(0, 1, axis == 1u);
    if solid(x, y) || solid(x1, y1) {
        return 0.0;
    }
    let slot = select(VY2, VX2, axis == 0u);
    return 0.5 * (at(slot, x, y) + at(slot, x1, y1));
}

// ...and after it: less the pressure's gradient across that face. These are
// what carry the smoke. (The cells' speeds take the central gradient, two
// cells apart, which can't match the compact Laplacian the solve uses: the
// projection then left the air as divergent as before it, at any number of
// V-cycles (DFT_SMOKERESID, 12 Dec; the accuracy and performance critics).
// On the faces, the solve's own operator, the smoke's fluxes obey it.)
fn face_proj(axis: u32, x: i32, y: i32) -> f32 {
    let x1 = x + select(0, 1, axis == 0u);
    let y1 = y + select(0, 1, axis == 1u);
    if solid(x, y) || solid(x1, y1) {
        return 0.0;
    }
    return face_star(axis, x, y) - p.dt * (lp(x1, y1) - lp(x, y)) / p.h;
}

// (DFT_SMOKERESID: the divergence the smoke's face speeds leave after the
// solve, into the finest level's right side, for the readback.)
@compute @workgroup_size(8, 8, 1)
fn facediv(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let d = (face_proj(0u, x, y) - face_proj(0u, x - 1, y) + face_proj(1u, x, y) - face_proj(1u, x, y - 1)) / p.h;
    let s = f[idx(EXPAND, id.x, id.y)];
    f[p.off_rhs + id.y * p.n + id.x] = select((d - s) / max(p.dt, 1e-4), 0.0, solid(x, y));
}

fn lp(x: i32, y: i32) -> f32 {
    // (Outside the grid: open air, no pressure over the ambient; so too outside the box.)
    let n = i32(p.ln);
    if x < 0 || y < 0 || x >= n || y >= n || !in_box(x, y) {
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
fn relax(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
fn residual(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
    // (Run over the whole coarser level: outside the box (`rx`.. in its cells) nothing drives
    // it, so the coarse levels never see a residual left from before.)
    f[p.off_rhsc + i] = select(select(0.25 * r, 0.0, all), 0.0, !in_box(i32(id.x), i32(id.y)));
    f[p.off_pc + i] = 0.0;
}

// ---- Outside the box (`calm`, on the frames the box changes): the air stilled and the smoke
// there (too thin to see: the box holds all that shows) taken out, and level 0's pressure
// cleared, so when the box grows again it meets calm air, never a wind left from before.
@compute @workgroup_size(8, 8, 1)
fn calm(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) || in_box(i32(id.x), i32(id.y)) {
        return;
    }
    let x = id.x;
    let y = id.y;
    for (var k = 0u; k < 6u; k++) {
        f[idx(VX0 + k, x, y)] = 0.0;
    }
    for (var k = 0u; k < 8u; k++) {
        f[idx(DUST + k, x, y)] = 0.0;
    }
    f[idx(CURL, x, y)] = 0.0;
    f[idx(EXPAND, x, y)] = 0.0;
    f[idx(AGE, x, y)] = 0.0;
    f[idx(AGE1, x, y)] = 0.0;
    for (var k = 0u; k < 8u; k++) {
        f[idx(TINT + k, x, y)] = 0.0;
    }
    f[idx(COARSE, x, y)] = 0.0;
    f[idx(COARSE1, x, y)] = 0.0;
    for (var k = 0u; k < 4u; k++) {
        f[idx(FUEL + k, x, y)] = 0.0;
    }
    let i = y * p.n + x;
    f[p.off_p + i] = 0.0;
    f[p.off_rhs + i] = 0.0;
}

// The coarser level's correction added to this level's pressure (`ln`
// this level's size).
@compute @workgroup_size(8, 8, 1)
fn prolong(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if id.x >= p.ln || id.y >= p.ln {
        return;
    }
    let cn = p.ln / 2u;
    let cx = min(id.x / 2u, cn - 1u);
    let cy = min(id.y / 2u, cn - 1u);
    // (Damped: undamped, the coarse levels' rougher picture of the ground
    // made the solve diverge on a 512 grid; 0.6 with three sweeps either
    // side converges, tested on the processor first, 11 Dec.)
    f[p.off_p + id.y * p.ln + id.x] += p.mg_damp * prolong_at(p.off_pc, p.off_solc, cn, id.x, id.y);
}

// A coarser level's correction at this level's cell (x, y): its own coarse cell's (`mg_mode`
// 0), or bilinear from the four nearest coarse cells that aren't ground (1), as a cell-centred
// multigrid hands back (the code review of 14 Dec: the piecewise one made the solve weak, so
// a second V-cycle bought almost nothing).
fn prolong_at(offc: u32, solc: u32, C: u32, x: u32, y: u32) -> f32 {
    if p.mg_mode < 0.5 {
        let cx = min(x / 2u, C - 1u);
        let cy = min(y / 2u, C - 1u);
        return f[offc + cy * C + cx];
    }
    let u = f32(x) * 0.5 - 0.25;
    let v = f32(y) * 0.5 - 0.25;
    let x0 = i32(floor(u));
    let y0 = i32(floor(v));
    let tx = u - f32(x0);
    let ty = v - f32(y0);
    var sum = 0.0;
    var ws = 0.0;
    for (var k = 0; k < 4; k++) {
        let cx = clamp(x0 + (k & 1), 0, i32(C) - 1);
        let cy = clamp(y0 + (k >> 1), 0, i32(C) - 1);
        let ci = u32(cy) * C + u32(cx);
        if f[solc + ci] > 0.5 {
            continue;
        }
        let w = select(1.0 - tx, tx, (k & 1) == 1) * select(1.0 - ty, ty, (k >> 1) == 1);
        sum += w * f[offc + ci];
        ws += w;
    }
    return select(0.0, sum / ws, ws > 1e-6);
}

// ---- 4b. The multigrid's bottom: every level from `ln` (64 cells) down to
// the coarsest and back up, in one workgroup, one dispatch. Each of those
// levels was its own handful of dispatches, some 77 a V-cycle, each costing
// the card's fixed overhead more than its work: the pressure solve was 85%
// of the smoke's time, and most of it the levels under 128 cells (12 Dec,
// DFT_SMOKETIME). `off_p` is level `ln`'s pressure; each level's pressure,
// right side, residual and ground follow one another, and the next coarser
// level comes after (see gpu.rs `levels`).
const BOTTOM_T: u32 = 256u;

fn b_solid(L: u32, off: u32, x: i32, y: i32) -> bool {
    let n = i32(L);
    if x < 0 || y < 0 || x >= n || y >= n {
        return false;
    }
    return f[off + 3u * L * L + u32(y * n + x)] > 0.5;
}

fn b_p(L: u32, off: u32, x: i32, y: i32) -> f32 {
    let n = i32(L);
    if x < 0 || y < 0 || x >= n || y >= n {
        return 0.0;
    }
    return f[off + u32(y * n + x)];
}

// The bottom's box at a level `d` halvings under its first (`rx`.. in its first level's cells;
// the whole level when `rw` is 0): corner and size.
fn b_box(L: u32, d: u32) -> vec4<u32> {
    if p.rw == 0u {
        return vec4<u32>(0u, 0u, L, L);
    }
    let w = max(p.rw >> d, 1u);
    let h = max(p.rh >> d, 1u);
    return vec4<u32>(min(p.rx >> d, L - w), min(p.ry >> d, L - h), w, h);
}

fn b_relax(L: u32, off: u32, h: f32, sweeps: u32, li: u32, bx: vec4<u32>) {
    for (var s = 0u; s < sweeps; s++) {
        for (var color = 0u; color < 2u; color++) {
            for (var j = li; j < bx.z * bx.w; j += BOTTOM_T) {
                let x = i32(bx.x + j % bx.z);
                let y = i32(bx.y + j / bx.z);
                let i = u32(y) * L + u32(x);
                if ((u32(x) + u32(y)) & 1u) != color || b_solid(L, off, x, y) {
                    continue;
                }
                var sum = 0.0;
                var k = 0.0;
                for (var q4 = 0; q4 < 4; q4++) {
                    let dx = select(select(0, 1, q4 == 0), -1, q4 == 1);
                    let dy = select(select(0, 1, q4 == 2), -1, q4 == 3);
                    if b_solid(L, off, x + dx, y + dy) {
                        continue;
                    }
                    sum += b_p(L, off, x + dx, y + dy);
                    k += 1.0;
                }
                if k > 0.5 {
                    f[off + i] = (sum - h * h * f[off + L * L + i]) / k;
                }
            }
            storageBarrier();
        }
    }
}

@compute @workgroup_size(16, 16, 1)
fn bottom(@builtin(local_invocation_index) li: u32) {
    var offs = array<u32, 8>(0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u);
    var L = p.ln;
    var off = p.off_p;
    var h = p.lh;
    var depth = 0u;
    // Down: relax, residual, the residual onto the next coarser level.
    loop {
        offs[depth] = off;
        if L <= 8u || depth >= 7u {
            break;
        }
        let bx = b_box(L, depth);
        b_relax(L, off, h, 3u, li, bx);
        // (The residual over the box; outside it nothing drives the solve and it stays 0.)
        for (var j = li; j < L * L; j += BOTTOM_T) {
            let x = i32(j % L);
            let y = i32(j / L);
            if u32(x) >= bx.x && u32(y) >= bx.y && u32(x) < bx.x + bx.z && u32(y) < bx.y + bx.w {
                continue;
            }
            f[off + 2u * L * L + j] = 0.0;
        }
        for (var j = li; j < bx.z * bx.w; j += BOTTOM_T) {
            let x = i32(bx.x + j % bx.z);
            let y = i32(bx.y + j / bx.z);
            let i = u32(y) * L + u32(x);
            if b_solid(L, off, x, y) {
                f[off + 2u * L * L + i] = 0.0;
                continue;
            }
            let c = b_p(L, off, x, y);
            var lap = 0.0;
            for (var q4 = 0; q4 < 4; q4++) {
                let dx = select(select(0, 1, q4 == 0), -1, q4 == 1);
                let dy = select(select(0, 1, q4 == 2), -1, q4 == 3);
                if b_solid(L, off, x + dx, y + dy) {
                    continue;
                }
                lap += b_p(L, off, x + dx, y + dy) - c;
            }
            f[off + 2u * L * L + i] = f[off + L * L + i] - lap / (h * h);
        }
        storageBarrier();
        let C = L / 2u;
        let coff = off + 4u * L * L;
        for (var i = li; i < C * C; i += BOTTOM_T) {
            let x = (i % C) * 2u;
            let y = (i / C) * 2u;
            var r = 0.0;
            var all = true;
            for (var k = 0u; k < 4u; k++) {
                let fi = (y + (k >> 1u)) * L + x + (k & 1u);
                r += f[off + 2u * L * L + fi];
                all = all && f[off + 3u * L * L + fi] > 0.5;
            }
            f[coff + 3u * C * C + i] = select(0.0, 1.0, all);
            f[coff + C * C + i] = select(0.25 * r, 0.0, all);
            f[coff + i] = 0.0;
        }
        storageBarrier();
        off = coff;
        L = C;
        h = 2.0 * h;
        depth++;
    }
    b_relax(L, off, h, 16u, li, b_box(L, depth));
    // Up: each finer level takes the coarser one's correction, then relaxes.
    loop {
        if depth == 0u {
            break;
        }
        let C = L;
        let coff = off;
        depth--;
        L = 2u * C;
        h = 0.5 * h;
        off = offs[depth];
        let bx = b_box(L, depth);
        for (var j = li; j < bx.z * bx.w; j += BOTTOM_T) {
            let x = bx.x + j % bx.z;
            let y = bx.y + j / bx.z;
            f[off + y * L + x] += p.mg_damp * prolong_at(coff, coff + 3u * C * C, C, x, y);
        }
        storageBarrier();
        b_relax(L, off, h, 3u, li, bx);
    }
}

// ---- 5. The wind made to obey it: u = u* − dt ∇p.
@compute @workgroup_size(8, 8, 1)
fn project(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
        // Friedlander: out behind the front, back after its positive phase,
        // decaying at `front_b` (over 1, as a real front's wind does, so
        // the back flow is weaker and what it crosses is left pushed out; at
        // 1, as before, it came back exactly where it was: Benjamin, 12 Dec,
        // "vastly delayed and muted").
        let u = s.dust * (1.0 - xi / l) * exp(-p.front_b * xi / l);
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
fn carry(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
        // (The projected face speeds: see `face_proj`.)
        if ex == 1 {
            face_u[j] = face_proj(0u, xl, yl) + pw.x;
        } else {
            face_u[j] = face_proj(1u, xl, yl) + pw.y;
        }
    }
    // Smoke's mass through each face (dust, soot, steam), for its age.
    var mf = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
    var fd = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
    for (var k = 0u; k < 7u; k++) {
        let slot = select(select(select(DUST + k, COARSE, k == 4u), FUEL, k == 5u), RATE, k == 6u);
        // Coarse dust's fall; the fines' a three-thousandth of it (Stokes,
        // as the square of the size); soot and steam float with the air.
        let fall = select(select(vec2<f32>(0.0), -up * p.settle * 0.0003, k == 0u), -up * p.settle, k == 4u);
        var fl = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
        for (var j = 0; j < 4; j++) {
            if !open_f[j] {
                // (Dust settles out onto the ground, at its own fall, from
                // an open cell above it: gone from the air.)
                let dx0 = select(select(0, 1, j == 0), -1, j == 1);
                let dy0 = select(select(0, 1, j == 2), -1, j == 3);
                if (k == 0u || k == 4u) && !solid(x, y) && solid(x + dx0, y + dy0) {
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
        f[idx(select(select(select(DUST1 + k, COARSE1, k == 4u), FUEL1, k == 5u), RATE1, k == 6u), id.x, id.y)] = max(v, 0.0);
        if k < 3u || k == 4u {
            for (var j = 0; j < 4; j++) {
                mf[j] += fl[j];
            }
        }
        if k == 0u {
            for (var j = 0; j < 4; j++) {
                fd[j] = fl[j];
            }
        }
    }
    // Its age carried with its mass: each face's mass flux at the age of
    // the cell it comes from (so the age stays a mean of the ages mixed).
    var fa = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
    for (var j = 0; j < 4; j++) {
        let dx = select(select(0, 1, j == 0), -1, j == 1);
        let dy = select(select(0, 1, j == 2), -1, j == 3);
        let from_self = (j == 0 || j == 2) == (mf[j] >= 0.0);
        fa[j] = mf[j] * select(age_of(x + dx, y + dy), age_of(x, y), from_self);
    }
    let am = at0(AGE, x, y) - p.dt / p.h * (fa[0] - fa[1] + fa[2] - fa[3]);
    f[idx(AGE1, id.x, id.y)] = max(am, 0.0);
    // The dust's colour and light with the dust's own flux, at the upwind
    // cell's (per kilogram).
    for (var c = 0u; c < 4u; c++) {
        var ft = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
        for (var j = 0; j < 4; j++) {
            let dx = select(select(0, 1, j == 0), -1, j == 1);
            let dy = select(select(0, 1, j == 2), -1, j == 3);
            let from_self = (j == 0 || j == 2) == (fd[j] >= 0.0);
            ft[j] = fd[j] * select(per_dust(TINT + c, x + dx, y + dy), per_dust(TINT + c, x, y), from_self);
        }
        let tv = at0(TINT + c, x, y) - p.dt / p.h * (ft[0] - ft[1] + ft[2] - ft[3]);
        f[idx(TINT1 + c, id.x, id.y)] = max(tv, 0.0);
    }
}

fn per_dust(slot: u32, x: i32, y: i32) -> f32 {
    let d = at0(DUST, x, y);
    if d < 1e-12 {
        return 0.0;
    }
    return at0(slot, x, y) / d;
}

fn age_of(x: i32, y: i32) -> f32 {
    let c = at0(DUST, x, y) + at0(DUST + 1u, x, y) + at0(DUST + 2u, x, y) + at0(COARSE, x, y);
    if c < 1e-12 {
        return 0.0;
    }
    return at0(AGE, x, y) / c;
}

@compute @workgroup_size(8, 8, 1)
fn carry_done(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    for (var k = 0u; k < 4u; k++) {
        f[idx(DUST + k, id.x, id.y)] = f[idx(DUST1 + k, id.x, id.y)];
    }
    f[idx(AGE, id.x, id.y)] = f[idx(AGE1, id.x, id.y)];
    f[idx(COARSE, id.x, id.y)] = f[idx(COARSE1, id.x, id.y)];
    f[idx(FUEL, id.x, id.y)] = f[idx(FUEL1, id.x, id.y)];
    f[idx(RATE, id.x, id.y)] = f[idx(RATE1, id.x, id.y)];
    for (var k = 0u; k < 4u; k++) {
        f[idx(TINT + k, id.x, id.y)] = f[idx(TINT1 + k, id.x, id.y)];
    }
}

// ---- 7. The carried texture: two phases of world coordinates carried by
// the wind, each started afresh on its own cycle (`flags`), so the grain
// rides the smoke without stretching for ever.
@compute @workgroup_size(8, 8, 1)
fn grain(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
fn grain_done(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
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
fn light(@builtin(global_invocation_id) gid: vec3<u32>) {
    let id = gid + vec3<u32>(p.rx, p.ry, 0u);
    if !inside(id) {
        return;
    }
    let q = pos(id.x, id.y);
    let up = up_at(q);
    var fx = f32(id.x) + 0.5;
    var fy = f32(id.y) + 0.5;
    var over = 0.0;
    // (32 looks two cells apart, as far up as 64 one apart: half the cost,
    // so it is worked out every frame; every fourth, the shade stepped at
    // 15 a second and the smoke pulsed: Benjamin, 12 Dec.)
    for (var k = 0; k < 32; k++) {
        fx += 2.0 * up.x;
        fy += 2.0 * up.y;
        if fx < 0.0 || fy < 0.0 || fx >= f32(p.n) || fy >= f32(p.n) {
            break;
        }
        if solid(i32(fx), i32(fy)) {
            over += 1e3;
            break;
        }
        // (By optical depth, each kind's light stopped a kilogram as the
        // drawing takes it, so a cloud too thick to see through is dark
        // underneath and lit on top: the art and cinematic critics, 12 Dec.
        // Soot absorbs what it stops, dust and steam mostly scatter it on:
        // soot's counted three times over for the light that gets through
        // (the accuracy critic, 12 Dec: a sooty cloud was lit inside like
        // steam).)
        over += shade_ext(fx, fy) * 2.0 * p.h;
    }
    // (The optical depth itself, times light_k: the drawing shades by it
    // over the whole cloud, not only its first skin: 12 Dec, a big cloud's
    // inside drawn one flat grey.)
    f[idx(LIGHT, id.x, id.y)] = p.light_k * over;
    // Fire's light up through the smoke (the art director, 18 Dec: "follow the gas ... never a
    // disc"): looking down from this cell, every metre for 40 m, the brightest burning gas below,
    // dimmed by the smoke between (half the sky light's) and by its distance, stopped by rock. So
    // the smoke over a fire glows warm in its own shape, its lobes shadowing the ones above, from
    // whatever burns: the ground's flames, the furnace's.
    {
        var fl = 0.0;
        let stride = max(1.0, 1.0 / p.h);
        let reach = 40.0;
        let steps = min(48, i32(ceil(reach / (stride * p.h))));
        var gx = f32(id.x) + 0.5;
        var gy = f32(id.y) + 0.5;
        var tau = 0.0;
        for (var k = 0; k <= steps; k++) {
            if gx < 0.0 || gy < 0.0 || gx >= f32(p.n) || gy >= f32(p.n) || solid(i32(gx), i32(gy)) {
                break;
            }
            // (What gives light: burning gas, by its fuel, and gas hot enough to glow, from about
            // 650 K: the ground's tongues burn their fuel almost at once, so the fuel alone left
            // the smoke over them nearly unlit.)
            let fu = sample(FUEL, gx, gy);
            let t_g = 288.0 / max(1.0 - clamp(sample(DUST + 3u, gx, gy), 0.0, 0.98), 0.02);
            let e = max(clamp(fu / 0.0006, 0.0, 1.0), clamp((t_g - 650.0) / 600.0, 0.0, 1.0));
            if e > 0.02 {
                let d = f32(k) * stride * p.h;
                fl = max(fl, e * exp(-0.5 * p.light_k * tau) * (1.0 - d / reach));
            }
            tau += shade_ext(gx, gy) * stride * p.h;
            gx -= stride * up.x;
            gy -= stride * up.y;
        }
        f[idx(FIRELIT, id.x, id.y)] = fl;
    }
    // Lights in the smoke (kind 3: a bolt of lightning, an ion beam's
    // shaft; smoke::light): each lights this cell by how near it is and
    // how much smoke lies between, looked at 12 times along the way, so
    // only the faces of the smoke that see it are lit, never a glow the
    // shape of the light (the art critic, 12 Dec).
    var lit = 0.0;
    let here = vec2<f32>((f32(id.x) + 0.5) * p.h, (f32(id.y) + 0.5) * p.h);
    // (They come last in the list: looked at from the end, stopping at the
    // first that isn't one.)
    for (var j = 0u; j < p.nsrc; j++) {
        let s = srcs[p.nsrc - 1u - j];
        if s.kind < 2.5 {
            break;
        }
        let a = vec2<f32>(s.x, s.y);
        let ba = vec2<f32>(s.vx, s.vy) - a;
        let t = clamp(dot(here - a, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
        let near = a + ba * t;
        let d = length(here - near);
        if d > 3.0 * s.r {
            continue;
        }
        var tau = 0.0;
        for (var k = 1; k <= 12; k++) {
            let w = mix(here, near, f32(k) / 12.0) / p.h;
            tau += shade_ext(w.x, w.y) * d / 12.0;
        }
        // (`steam` holds how freely it passes through smoke: 0 the ion beam's, near 1 a
        // fire's glow scattering on through the smoke over it.)
        lit += s.dust * exp(-d / s.r) * exp(-p.light_k * tau * (1.0 - clamp(s.steam, 0.0, 0.98)));
    }
    f[idx(NEAR, id.x, id.y)] = lit;
}

// The smoke's optical depth a metre for light passing through it (each
// kind's mass extinction, soot three times over for what it absorbs).
fn shade_ext(fx: f32, fy: f32) -> f32 {
    let dd = sample(DUST, fx, fy);
    let kd = select(800.0, sample(TINT + 3u, fx, fy) / max(dd, 1e-12), dd > 1e-9 && sample(TINT + 3u, fx, fy) > 1e-9 * dd);
    return kd * dd + COARSE_K * sample(COARSE, fx, fy) + 3.0 * 8700.0 * sample(DUST + 1u, fx, fy) + 1500.0 * sample(DUST + 2u, fx, fy);
}
