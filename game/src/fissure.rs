//! A fissure charge on screen (docs/explosion-sequence.md, "Fissure
//! charge"), by the game's clock from the moment its dart is shot:
//!
//! 1. the dart streaks down out of the sky, strikes the ground with a puff
//!    of dust and drives in to its depth;
//! 2. with a pop it sets its drillers off: they bore out from its tip
//!    through the rock, jinking at random in a fan over the half circle
//!    under it, and each pops like a firecracker where it splits in two;
//! 3. a sickly yellow explosive is pumped in after them and seeps out along
//!    the cracks, shown only by the light it gives off (the game's lighting,
//!    as lava's), brightest where it is still flowing; full, it pulses;
//! 4. it goes off at the dart, and the detonation runs out along each
//!    crack like a fuse, white-hot where it is, cooling to orange and dark
//!    behind, the cracks blown wider, gas spurting from the dart's hole;
//! 5. dust is thrown up along the ground over it as the detonation passes
//!    under (the ground itself heaving up and slumping back is the
//!    simulation's: its cells are moved).
//!
//! Where a fissure comes out at the ground (on a slope, or over the curve of
//! a small body), its explosive flows out into a pool on the ground, lit as
//! the veins are, and the pool goes off as the detonation gets to it (the
//! simulation sets off a charge of its own there: its blast is drawn as any
//! other's), burning across its width.
//!
//! The fissures' shape is the simulation's own (`Fissures::new`), so the
//! cracks drawn are where it blows the rock open.
use crate::paint::{cell_block, dot_px, line, Col, Ground, Pos};
use std::collections::HashMap;
use std::sync::Mutex;
use crate::view::View;
use dft_sim::swarm::{Boom, Fissures, FISSURE_CRACKED_S, FISSURE_DET_S, FISSURE_FALL_S, FISSURE_FILL_S, FISSURE_FULL_S, FISSURE_IN_S};

/// The pull the fire thrown out of a fissure's hole slows under (m/s²).
const G_SHOWN: f64 = 9.81;

/// How long after it went off (from the detonation) something of it is
/// still drawn (game s).
const AFTER_S: f64 = 6.0;

/// The explosive's light: pale yellow where it is still flowing, a sickly
/// yellow-green where it has stood (sRGB 0-255), and how strong.
pub(crate) const GEL_FRONT: [f32; 3] = [235.0, 215.0, 95.0];
pub(crate) const GEL_BACK: [f32; 3] = [160.0, 160.0, 40.0];
const GEL_I: f32 = 1.0;

/// How far along each charge was last drawn (game s after its dart), by its
/// roll of the dice: what happens between then and now (a driller popping)
/// happens once.
static LAST: Mutex<Option<HashMap<u64, f64>>> = Mutex::new(None);

/// When the game's clock was last at this charge (its age then), and now
/// `age`. Not seen for a while, nothing that happened meanwhile is shown.
fn since_last(seed: u64, age: f64) -> f64 {
    let mut l = LAST.lock().unwrap();
    let m = l.get_or_insert_with(HashMap::new);
    if m.len() > 64 {
        m.clear();
    }
    let prev = m.insert(seed, age).unwrap_or(age);
    if age - prev > 0.25 || prev > age { age } else { prev }
}

/// A firecracker's pop at a point: a burst of sparks and a puff of dust
/// (the effects every blast throws); `k` how big.
fn pop(at: (f64, f64), k: f64) {
    let n = (4.0 + 10.0 * k) as usize;
    crate::fx::spark(at.0, at.1, n, [255.0, 215.0, 150.0], 8.0 + 14.0 * k);
    crate::fx::spark(at.0, at.1, n / 3 + 1, [255.0, 245.0, 220.0], 4.0 + 6.0 * k);
    for _ in 0..(1 + (2.0 * k) as usize) {
        crate::fx::blast_dust(at.0, at.1, [118.0, 104.0, 88.0], 2.0 + 3.0 * k, 3.0 + 4.0 * k, 1.6);
    }
}

/// How far the drillers have bored along the fissures at `age`, and when
/// they get `s` m along (s after the dart).
fn bored(longest: f64, age: f64) -> f64 {
    let k = ((age - FISSURE_IN_S) / (FISSURE_CRACKED_S - FISSURE_IN_S)).clamp(0.0, 1.0);
    if age < FISSURE_IN_S { 0.0 } else { longest * k.powf(0.85) }
}

fn bored_at(longest: f64, s: f64) -> f64 {
    FISSURE_IN_S + (s / longest.max(1.0)).clamp(0.0, 1.0).powf(1.0 / 0.85) * (FISSURE_CRACKED_S - FISSURE_IN_S)
}

/// How long after its dart was shot something of a fissure charge is drawn
/// (game s; 0 for anything else).
pub fn life(bm: &Boom) -> f64 {
    if bm.fissure_m > 0.0 { FISSURE_DET_S + AFTER_S } else { 0.0 }
}

thread_local! {
    /// The fissures of the charges drawn lately, by seed: worked out from it
    /// the same every time (as the simulation does), once, not every frame
    /// (a 1 Gt charge's hundred or so, kilometres long).
    static FISSURES: std::cell::RefCell<std::collections::HashMap<u64, std::rc::Rc<Fissures>>> = Default::default();
}

/// A fissure charge's fissures (see `FISSURES`): a dart's, or a fracker's
/// laid sideways (`Fissures::of_boom`).
fn fissures_of(bm: &Boom) -> std::rc::Rc<Fissures> {
    FISSURES.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 16 {
            m.clear();
        }
        m.entry(bm.seed).or_insert_with(|| std::rc::Rc::new(Fissures::of_boom(bm))).clone()
    })
}

/// A point `s` m along a fissure (None before its start or past its end).
fn at_s(path: &[((f64, f64), f64)], s: f64) -> Option<(f64, f64)> {
    if path.len() < 2 || s < path[0].1 || s > path[path.len() - 1].1 {
        return None;
    }
    let k = path.partition_point(|q| q.1 <= s).clamp(1, path.len() - 1);
    let ((a, sa), (b, sb)) = (path[k - 1], path[k]);
    let f = ((s - sa) / (sb - sa).max(1e-9)).clamp(0.0, 1.0);
    Some((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f))
}

/// A fissure charge (one with fissures), `age` game seconds after its dart
/// was shot. `frame` changes every frame (for what twinkles).
#[allow(clippy::too_many_arguments)]
pub fn draw(pos: &mut Pos, col: &mut Col, v: &View, bm: &Boom, age: f64, gr: &Ground, frame: u64) {
    if bm.fissure_m <= 0.0 || age < 0.0 || age > life(bm) {
        return;
    }
    let prev = since_last(bm.seed, age);
    let happened = |t: f64| prev < t && t <= age;
    let f = fissures_of(bm);
    let reach = f.reach;
    let kt = (reach / dft_sim::swarm::FISSURE_R_PER_CBRT_KT).powi(3);
    let sc = (kt / 10.0).cbrt();
    let longest = f.longest().max(1.0);
    let det_mps = f.det_mps();
    let cave_end = cave_end(f.wide);
    let u = |k: u64| crate::rnd::unit(bm.seed, k);
    let up = f.up;
    let side = (-up.1, up.0);
    let mouth = f.mouth();
    let px = v.mpp.max(1e-6);
    // A crack's width on screen (px): as blown open, at least a line.
    let wpx = ((f.wide / px) as f32).max(1.6);
    let a0 = mouth.1.atan2(mouth.0);
    let g0 = mouth.0.hypot(mouth.1).max(1.0);
    // A place `x` m along the ground from over the dart, `z` m up.
    let ground = |x: f64, z: f64| {
        let ga = a0 + x / g0;
        let g = (gr.at)(ga).unwrap_or(g0);
        (ga.cos() * (g + z), ga.sin() * (g + z))
    };
    let det = age - FISSURE_DET_S;
    // (A fracker's tentacles: its dust is its own, a little at a time along each line
    // (game/src/rigs/fracker.rs), and its gas comes up its bore; this charge's pours, made for a
    // dart's fan, filled the smoke's cells to a flat slab over the field; the art and cinematic
    // critics, 28 Dec.)
    let sideways = bm.impact[0] < 0.0;
    let gas_at = if sideways { ground(0.0, 0.5) } else { mouth };
    let grid = px.ceil().max(1.0);
    // Its dust's blocks (m): as big as its size calls for (a few metres at
    // 10 Mt), and a pixel or more.
    let dust_m = grid.max((0.003 * reach).round());

    // 1. The dart: streaking down, then in.
    let dart_l = (0.05 * reach).max(3.0);
    if age < FISSURE_FALL_S {
        let high = 1.5 * reach + 80.0;
        let k = age / FISSURE_FALL_S;
        let z = high * (1.0 - k * k);
        let head = (mouth.0 + up.0 * z, mouth.1 + up.1 * z);
        let tail = (mouth.0 + up.0 * (z + dart_l), mouth.1 + up.1 * (z + dart_l));
        let trail = (mouth.0 + up.0 * (z + (high - z).min(0.6 * high) + dart_l), mouth.1 + up.1 * (z + (high - z).min(0.6 * high) + dart_l));
        line(pos, col, v, trail, tail, (wpx * 1.5).max(2.0), [1.0, 0.75, 0.45, 0.0], [1.0, 0.9, 0.75, 0.7]);
        line(pos, col, v, tail, head, 3.0, [0.16, 0.17, 0.2, 1.0], [0.3, 0.32, 0.36, 1.0]);
        dot_px(pos, col, v.to_screen(head.0, head.1), 4.0, [1.0, 0.95, 0.85, 1.0]);
        crate::fx::emit(head.0, head.1, 20.0 + 0.2 * reach, [255.0, 210.0, 160.0], 1.5);
    } else if age < FISSURE_DET_S {
        // Driving in, then lying at its depth, its hole behind it (in the
        // ground's own blocks).
        let k = ((age - FISSURE_FALL_S) / (FISSURE_IN_S - FISSURE_FALL_S)).clamp(0.0, 1.0);
        let d = dft_sim::swarm::FISSURE_TIP * reach * (1.0 - (1.0 - k) * (1.0 - k));
        let head = (mouth.0 - up.0 * d, mouth.1 - up.1 * d);
        let mut z = 0.0;
        while z < d {
            cell_block(pos, col, v, mouth.0 - up.0 * z, mouth.1 - up.1 * z, grid, [0.05, 0.045, 0.04, 0.9]);
            z += grid * 0.7;
        }
        let tail = (head.0 + up.0 * dart_l.min(d.max(0.5)), head.1 + up.1 * dart_l.min(d.max(0.5)));
        line(pos, col, v, tail, head, 3.0, [0.2, 0.21, 0.24, 1.0], [0.35, 0.37, 0.4, 1.0]);
    }
    // Striking the ground: dust and sparks thrown up, a flash of light.
    if happened(FISSURE_FALL_S) {
        pop(mouth, 1.0 + 0.5 * sc);
        for _ in 0..(8.0 + 6.0 * sc) as usize {
            crate::fx::blast_dust(mouth.0, mouth.1, [125.0, 110.0, 92.0], 6.0 + 8.0 * sc, 6.0 + 10.0 * sc, 2.5);
        }
    }
    let t = age - FISSURE_FALL_S;
    if (0.0..0.25).contains(&t) {
        crate::fx::emit(mouth.0, mouth.1, 30.0 + 0.3 * reach, [255.0, 220.0, 170.0], 2.0 * (1.0 - t / 0.25) as f32);
    }
    // Setting its drillers off: a pop at its tip.
    if happened(FISSURE_IN_S) {
        pop(f.tip, 1.0 + 0.4 * sc);
        crate::fx::flash_now(0.0, 3.0);
    }
    let t = age - FISSURE_IN_S;
    if (0.0..0.2).contains(&t) {
        crate::fx::emit(f.tip.0, f.tip.1, 14.0 + 0.12 * reach, [255.0, 215.0, 150.0], 2.2 * (1.0 - t / 0.2) as f32);
    }
    // Each driller popping where it splits in two, like a firecracker.
    if det < 0.0 {
        for (k, &(p, s)) in f.forks.iter().enumerate() {
            let tf = bored_at(longest, s);
            if happened(tf) {
                pop(p, 0.35 + 0.25 * u(3_000 + k as u64));
            }
            let t = age - tf;
            if (0.0..0.12).contains(&t) {
                crate::fx::emit(p.0, p.1, 4.0 + 0.04 * reach, [255.0, 215.0, 150.0], 0.9 * (1.0 - t / 0.12) as f32);
            }
        }
    }

    // 2. The drillers' bores, and 3. the explosive seeping in after them.
    let cracked = bored(longest, age);
    let full = if age < FISSURE_FILL_S { 0.0 } else { longest * ((age - FISSURE_FILL_S) / (FISSURE_FULL_S - FISSURE_FILL_S)).clamp(0.0, 1.0).powf(0.9) };
    // (Full, it pulses, faster and stronger till it goes off.)
    let pulse = if age > FISSURE_FULL_S && det < 0.0 {
        let k = (age - FISSURE_FULL_S) / (FISSURE_DET_S - FISSURE_FULL_S);
        1.0 + 0.3 * k as f32 * (age * (10.0 + 25.0 * k)).sin() as f32
    } else {
        1.0
    };
    // (The explosive's lights: a metre or two apart, reaching a few metres,
    // wider apart and further when zoomed out or for a bigger charge.)
    let light_step = (1.5f64).max(f.wide).max(1.5 * px);
    let light_r = (3.5f64).max(1.6 * f.wide).max(2.5 * px);
    if det < 0.0 && cracked > 0.0 {
        let mut seen = std::collections::HashSet::new();
        for (i, path) in f.paths.iter().enumerate() {
            let (s_start, s_end) = (path[0].1, path[path.len() - 1].1);
            if cracked <= s_start {
                continue;
            }
            let fine = f.levels[i] >= 2;
            // How big its blocks are: the bore's own width (a hairline a
            // cell), at least a pixel's worth of ground.
            let m = if fine { grid } else { f.wide.round().max(grid) };
            let to = cracked.min(s_end);
            let mut s = s_start;
            let mut next_light = s_start;
            while s <= to {
                let Some(p) = at_s(path, s) else { break };
                let cell = ((p.0 / m).floor() as i64, (p.1 / m).floor() as i64);
                if s <= full {
                    // The explosive: its light alone, through the game's
                    // lighting (a small light every metre or two, as melt
                    // glows), paler and brighter where it is still
                    // flowing; a hairline's fainter.
                    let k = ((full - s) / (0.3 * longest)).clamp(0.0, 1.0) as f32;
                    let c = [GEL_FRONT[0] + (GEL_BACK[0] - GEL_FRONT[0]) * k, GEL_FRONT[1] + (GEL_BACK[1] - GEL_FRONT[1]) * k, GEL_FRONT[2] + (GEL_BACK[2] - GEL_FRONT[2]) * k];
                    let i = GEL_I * (1.0 - 0.4 * k) * pulse * if fine { 0.7 } else { 1.0 };
                    // The vein itself, cell by cell: a tight light on it...
                    if seen.insert((cell, 1)) {
                        crate::fx::emit((cell.0 as f64 + 0.5) * m, (cell.1 as f64 + 0.5) * m, 0.9 * m, c, 2.2 * i);
                    }
                    // ...and a faint glow round it into the rock.
                    if s >= next_light {
                        next_light = s + light_step;
                        crate::fx::emit(p.0, p.1, light_r * if fine { 0.7 } else { 1.0 }, c, 0.45 * i);
                    }
                } else if seen.insert((cell, 0)) {
                    // The bore: dark, a little uneven, in the ground's blocks.
                    let g = 0.8 + 0.4 * crate::rnd::unit(bm.seed ^ 0xB0E, (cell.0.wrapping_mul(7919) ^ cell.1) as u64) as f32;
                    cell_block(pos, col, v, p.0, p.1, m, [0.05 * g, 0.045 * g, 0.04 * g, 0.88]);
                }
                s += m * 0.7;
            }
            // Its driller at the head of it: a hot spark boring on.
            if cracked < s_end && age < FISSURE_CRACKED_S {
                if let Some(p) = at_s(path, cracked) {
                    cell_block(pos, col, v, p.0, p.1, m, [1.0, 0.82, 0.55, 1.0]);
                    crate::fx::emit(p.0, p.1, 3.0 + 0.02 * reach, [255.0, 190.0, 120.0], 0.35);
                    if crate::rnd::unit(bm.seed ^ frame, i as u64) < 0.12 {
                        crate::fx::spark(p.0, p.1, 1, [255.0, 200.0, 130.0], 6.0 + 0.04 * reach);
                    }
                }
            }
        }
    }

    // Vents: the explosive flowing out onto the ground into a pool, spreading
    // until the detonation gets there; then the pool burning across its
    // width as it goes off.
    let pool_max = dft_sim::swarm::FISSURE_POOL_M + dft_sim::swarm::FISSURE_POOL * reach;
    for (vi, &(_, e, s)) in f.vents.iter().enumerate() {
        let t_reach = FISSURE_FILL_S + (s / longest).clamp(0.0, 1.0).powf(1.0 / 0.9) * (FISSURE_FULL_S - FISSURE_FILL_S);
        let t_off = FISSURE_DET_S + s / det_mps;
        if age < t_reach {
            continue;
        }
        let va = e.1.atan2(e.0);
        let vg = e.0.hypot(e.1).max(1.0);
        let on = |x: f64, z: f64| {
            let ga = va + x / vg;
            let g = (gr.at)(ga).unwrap_or(vg);
            (ga.cos() * (g + z), ga.sin() * (g + z))
        };
        let k = ((age - t_reach) / (t_off - t_reach).max(0.1)).clamp(0.0, 1.0);
        let r = pool_max * k.sqrt();
        if age < t_off {
            // The pool: a layer of it on the ground in the ground's blocks,
            // sickly yellow-green, its light the veins' (and pulsing with
            // them).
            let mut x = -r;
            let mut n = 0u64;
            while x <= r {
                let edge = 1.0 - (x.abs() / r.max(1e-6)).powi(4);
                // (Deepest in the middle: up to three cells.)
                let deep = (1.0 + 2.0 * edge * k).round() as usize;
                let p = on(x, 0.5 * grid);
                for d in 0..deep {
                    let q = on(x, (d as f64 + 0.5) * grid);
                    let g = (0.9 + 0.2 * crate::rnd::unit(bm.seed ^ 0x9001, (vi as u64 * 4096 + n) * 4 + d as u64) as f32) * if d + 1 == deep { 1.15 } else { 1.0 };
                    cell_block(pos, col, v, q.0, q.1, grid, [(0.5 * g).min(1.0), (0.52 * g).min(1.0), 0.14 * g, (0.95 * edge) as f32]);
                }
                if n % 3 == 0 {
                    crate::fx::emit(p.0, p.1, 3.0 + 0.02 * reach, GEL_BACK, 0.6 * pulse * edge as f32);
                }
                x += grid;
                n += 1;
            }
            // Its stream welling out of the vent.
            crate::fx::emit(e.0, e.1, 3.0 + 0.02 * reach, GEL_FRONT, 0.9 * pulse);
        } else {
            // Going off: fire across the whole pool, rising and cooling,
            // sparks and light.
            let since = age - t_off;
            if happened(t_off) {
                let mut x = -pool_max;
                while x <= pool_max {
                    let p = on(x, 1.0);
                    crate::fx::spark(p.0, p.1, 2, [255.0, 210.0, 140.0], 10.0 + 0.1 * reach);
                    x += (pool_max / 4.0).max(1.0);
                }
            }
            if since < 1.4 {
                crate::fx::emit(e.0, e.1, 2.0 * pool_max + 6.0, [255.0, 200.0, 120.0], (2.0 * (1.0 - since / 1.4).powi(2)) as f32);
                let n = ((2.0 * pool_max / grid) as u64 * 3).clamp(12, 400);
                for i in 0..n {
                    let rr = |j: u64| crate::rnd::unit(bm.seed ^ 0x9002, vi as u64 * 65536 + i * 4 + j);
                    let own = 0.5 + 0.9 * rr(0);
                    if since > own {
                        continue;
                    }
                    let q = (since / own) as f32;
                    let x = (rr(1) * 2.0 - 1.0) * pool_max;
                    let z = (1.0 + (2.0 + 0.6 * pool_max) * rr(2)) * (1.0 - (-since * 3.0).exp()) + 2.0 * since * since;
                    let c = heat(0.05 + q);
                    let size = (1.0 + 1.5 * rr(3)) * (1.0 + q as f64) * grid;
                    let p = on(x, z);
                    cell_block(pos, col, v, p.0, p.1, size, [c[0], c[1], c[2], if q < 0.6 { 1.0 } else { 1.0 - (q - 0.6) / 0.4 }]);
                }
            }
        }
    }

    // 4. The detonation, running out along every fissure from the dart like
    // a fuse: drawn as the game's other blasts are (hard-edged blocks in
    // fire's colours, the shared sparks, dust and light), not as lines.
    if det >= 0.0 {
        let fired = det * det_mps;
        // Its flash at the dart as it goes off, and the screen shaking while
        // it runs.
        // (Small and at the dart: it is a line charge going off, not a
        // point blast. A flash a fifth of the reach across and the screen
        // whitened read as a blast in the middle: Benjamin, 30 Nov.)
        let fl = 1.0 - det / 0.25;
        if fl > 0.0 {
            crate::fx::emit(f.tip.0, f.tip.1, 0.05 * reach + 6.0, [255.0, 235.0, 200.0], 1.4 * fl as f32);
        }
        let running = longest / det_mps;
        if det < running + 0.6 {
            // The screen shakes while it runs, hardest as it starts.
            let k = (1.0 - (det / (running + 0.6))).max(0.0);
            crate::fx::flash_now(0.0, ((3.0 + 4.0 * (kt * 10.0 + 1.0).log10()).min(16.0) * k * k.sqrt()) as f32);
        }
        if happened(FISSURE_DET_S) {
            crate::fx::spark(f.tip.0, f.tip.1, 40, [255.0, 220.0, 150.0], 20.0 + 0.2 * reach);
        }

        // The fissures burning where it has passed: their blocks white-hot,
        // cooling through yellow, orange and red to smoke, flickering, each
        // lighting the rock round it; sparks and dust thrown out where the
        // front is; and fire blocks flung out sideways from it, slowed by
        // their own smoke, cooling, as every blast's are.
        let mut seen = std::collections::HashSet::new();
        for (pi, path) in f.paths.iter().enumerate() {
            let (s_start, s_end) = (path[0].1, path[path.len() - 1].1);
            if fired <= s_start {
                continue;
            }
            let fine = f.levels[pi] >= 2;
            let m = if fine { grid } else { f.wide.round().max(grid) };
            let to = fired.min(s_end);
            // (From where something still happens: further back it has
            // caved in, its sparks, dust and fire all past. Walked from the
            // dart every frame, a 1 Gt charge's fissures were 20 to 30 ms
            // frames. The steps counted as from the dart, for the same
            // flicker and sparks.)
            let step = m * 0.7;
            let quiet = (det - cave_end.max(1.0) - dft_sim::swarm::FISSURE_CAVE_S - 0.5).max(0.0) * det_mps;
            let skip = ((quiet - s_start) / step).floor().max(0.0);
            let mut s = s_start + skip * step;
            let mut n = skip as u64;
            while s <= to {
                let Some(p) = at_s(path, s) else { break };
                let since = det - s / det_mps;
                n += 1;
                let key = (pi as u64) << 20 | n;
                let cell = ((p.0 / m).floor() as i64, (p.1 / m).floor() as i64);
                // Burning, then its gas going to smoke, until the rock over
                // it caves in (the simulation's, FISSURE_CAVE_S on).
                if since < cave_end && seen.insert(cell) {
                    let flick = 0.85 + 0.3 * crate::rnd::unit(bm.seed ^ frame ^ 0xF11C, key) as f32;
                    // (Its gas smoke-dark until the rock caves in, fading
                    // only then: gone sooner, the cracks showed as empty
                    // black lines for half a second.)
                    let q = ((0.12 + since / 0.7) as f32 * flick).min(1.0);
                    // (Cooling to a pale grey-brown fume, rock dust in the
                    // gas: dark smoke read as the empty crack.)
                    let c = if q < 0.5 { heat(q) } else { crate::look::FUME.at(((q - 0.5) * 2.0) as f64) };
                    let a = (if since < cave_end - 0.35 { 1.0 } else { (1.0 - (since - (cave_end - 0.35)) / 0.35) as f32 }) * if fine { 0.7 } else { 1.0 };
                    cell_block(pos, col, v, p.0, p.1, m, [c[0], c[1], c[2], a.max(0.0)]);
                    if n % 5 == 0 && since < 1.0 {
                        let li = (1.0 - since).powi(2) as f32;
                        crate::fx::emit(p.0, p.1, 3.0 + 0.03 * reach, [255.0, 170.0, 80.0], 0.9 * li * if fine { 0.5 } else { 1.0 });
                    }
                }
                // Where the front passes: a crack of sparks and dust.
                let t_here = FISSURE_DET_S + s / det_mps;
                // The rock over it caving in: dust puffing out of the crack
                // along its length, a little either side.
                if !fine && !sideways && n % 3 == 0 && happened(t_here + dft_sim::swarm::FISSURE_CAVE_S + 0.15) {
                    let r = |j: u64| crate::rnd::unit(bm.seed ^ 0xCA7E, key * 4 + j);
                    let o = (r(0) - 0.5) * 2.0 * f.wide;
                    crate::fx::blast_dust_sized(p.0 + side.0 * o + up.0 * f.wide, p.1 + side.1 * o + up.1 * f.wide, [112.0, 100.0, 86.0], 2.0 + 0.012 * reach, 2.0 + 0.02 * reach, 2.2, dust_m as f32);
                }
                // Where a crack runs near the ground, the ground over it
                // throws dust up as the detonation passes under.
                if !fine && !sideways && n % 4 == 0 && happened(t_here) {
                    let rr = p.0.hypot(p.1);
                    let ga = p.1.atan2(p.0);
                    if let Some(g) = (gr.at)(ga) {
                        let d = g - rr;
                        if d > 0.0 && d < 0.3 * reach {
                            let k = 1.0 - d / (0.3 * reach);
                            let at = (ga.cos() * (g + 0.5), ga.sin() * (g + 0.5));
                            for _ in 0..2 {
                                crate::fx::blast_dust_sized(at.0, at.1, [128.0, 114.0, 96.0], (3.0 + 0.06 * reach) * k, 3.0 + 0.03 * reach, 3.5, dust_m as f32);
                            }
                        }
                    }
                }
                if happened(t_here) && n % 4 == 0 {
                    crate::fx::spark(p.0, p.1, if fine { 1 } else { 2 }, [255.0, 200.0, 120.0], 10.0 + 0.1 * reach);
                    if n % 6 == 0 && !sideways {
                        crate::fx::blast_dust(p.0, p.1, [118.0, 104.0, 88.0], 3.0 + 0.03 * reach, 4.0 + 0.04 * reach, 1.8);
                    }
                }
                // Fire flung out either side of it.
                if !fine && n % 8 == 0 && (0.0..1.0).contains(&since) {
                    let prev_p = at_s(path, (s - 1.0).max(s_start)).unwrap_or(p);
                    let (dx, dy) = (p.0 - prev_p.0, p.1 - prev_p.1);
                    let l = dx.hypot(dy).max(1e-6);
                    let nrm = (-dy / l, dx / l);
                    for side_k in [if n % 10 == 0 { -1.0 } else { 1.0 }] {
                        let r = |j: u64| crate::rnd::unit(bm.seed ^ 0xF1E, key * 8 + j + if side_k > 0.0 { 4 } else { 0 });
                        let own = 0.5 + 0.5 * r(0);
                        if since > own {
                            continue;
                        }
                        let q = (since / own) as f32;
                        let sp = (3.0 + 0.05 * reach) * (0.4 + r(1));
                        let ang = (r(2) - 0.5) * 1.2;
                        let (ca, sa) = (ang.cos(), ang.sin());
                        let dir = (nrm.0 * ca - nrm.1 * sa, nrm.1 * ca + nrm.0 * sa);
                        let dist = sp * (1.0 - (-since * 3.0).exp()) / 3.0 * 2.2;
                        let (x, y) = (p.0 + side_k * dir.0 * dist, p.1 + side_k * dir.1 * dist);
                        let c = heat(q * 1.05);
                        let size = (1.0 + 1.5 * r(3)) * (1.0 + q as f64) * grid;
                        let a = if q < 0.6 { 1.0 } else { 1.0 - (q - 0.6) / 0.4 };
                        cell_block(pos, col, v, x, y, size, [c[0], c[1], c[2], a * 0.95]);
                    }
                }
                s += m * 0.7;
            }
            // Its front: a white-hot knot racing along, lighting the rock.
            if fired > s_start && fired < s_end {
                if let Some(p) = at_s(path, fired) {
                    cell_block(pos, col, v, p.0, p.1, m * if fine { 1.0 } else { 2.0 }, [1.0, 1.0, 0.92, 1.0]);
                    if !fine {
                        crate::fx::emit(p.0, p.1, 3.0 + 0.03 * reach, [255.0, 225.0, 170.0], 0.7);
                    }
                }
            }
        }

        // The shock: every place along a fissure sends its own shock out
        // into the rock the moment the detonation reaches it. Together they
        // make a front either side of the crack, running out from it as it
        // unzips: two walls of blocks alongside each crack, wider apart the
        // longer ago the detonation passed, so they trail each front in a V
        // (white at the front, dust behind, fading as they spread). Drawn as
        // the walls, not as a ring from every place: a thin ring of single
        // blocks from each read as outline circles, and many big ones
        // together as a blast in the middle (Benjamin, 30 Nov).
        let ring_c = SHOCK_SHARE * det_mps;
        let ring_max = 0.18 * reach;
        let step = (grid * 0.9).max(reach / 400.0);
        let thick = (2.0 * grid).max(0.004 * reach);
        let (vl, vb, vr, vt) = v.bounds();
        let (gx0, gy0) = ((vl / grid).floor() as i64 - 1, (vb / grid).floor() as i64 - 1);
        let (gw, gh) = (((vr - vl) / grid).ceil() as i64 + 3, ((vt - vb) / grid).ceil() as i64 + 3);
        let mut wall_seen = vec![false; (gw * gh).max(0) as usize];
        for (pi, path) in f.paths.iter().enumerate() {
            if f.levels[pi] >= 2 {
                continue;
            }
            let (s_start, s_end) = (path[0].1, path[path.len() - 1].1);
            let mut s = s_start + step;
            while s <= fired.min(s_end) {
                let since = det - s / det_mps;
                let r = ring_c * since;
                if r > 0.0 && r < ring_max {
                    if let (Some(p), Some(pb)) = (at_s(path, s), at_s(path, (s - 1.0).max(s_start))) {
                        let (dx, dy) = (p.0 - pb.0, p.1 - pb.1);
                        let l = dx.hypot(dy).max(1e-6);
                        let nrm = (-dy / l, dx / l);
                        let q = (r / ring_max) as f32;
                        for sg in [-1.0, 1.0] {
                            for (back, c, a) in [(0.0, [1.0, 0.96, 0.88], 0.95), (thick, [0.74, 0.67, 0.58], 0.55), (2.0 * thick, [0.55, 0.5, 0.45], 0.3)] {
                                let rr = r - back;
                                if rr <= 0.0 {
                                    continue;
                                }
                                let (x, y) = (p.0 + sg * nrm.0 * rr, p.1 + sg * nrm.1 * rr);
                                let (cx, cy) = ((x / grid).floor() as i64 - gx0, (y / grid).floor() as i64 - gy0);
                                if cx < 0 || cy < 0 || cx >= gw || cy >= gh {
                                    continue;
                                }
                                let i = (cy * gw + cx) as usize;
                                if !wall_seen[i] {
                                    wall_seen[i] = true;
                                    cell_block(pos, col, v, x, y, thick, [c[0], c[1], c[2], a * (1.0 - q) * (1.0 - q)]);
                                }
                            }
                        }
                    }
                }
                s += step;
            }
        }

        // Gas and fire blowing out of the dart's hole.
        if det < 1.2 {
            let k = det / 1.2;
            let n = (20.0 + 20.0 * sc) as u64;
            for i in 0..n {
                let r = |j: u64| u(7_000 + i * 4 + j);
                let own = 0.4 + 0.8 * r(0);
                if det > own {
                    continue;
                }
                let q = (det / own) as f32;
                // (Thrown up and slowing under the pull, as a body thrown
                // does: fast enough for its height, at most a spark's
                // speed. Raised as the square root of its time, a 10 Mt
                // charge's were up 60 to 290 m in 0.2 s, some 1.4 km/s, and
                // then hung; accuracy critic, 11 Dec.)
                let h = (0.35 * reach) * (0.5 + r(1));
                // (How fast, on the lever's flung fire: three times
                // today's at its movie end, on the same arc.)
                let v0 = (2.0 * G_SHOWN * h).sqrt().min(250.0) * crate::tune::spectacle(dft_sim::spectacle::Part::FlungFire);
                let z = (v0 * det - 0.5 * G_SHOWN * det * det).max(0.0);
                let wob = (r(2) - 0.5) * (0.04 * reach + 2.0) * (1.0 + 2.0 * q as f64);
                let c = heat(0.1 + q);
                let size = (1.0 + 2.0 * r(3)) * (1.0 + 1.5 * q as f64) * grid;
                // (Only while it glows: its smoke is the smoke module's,
                // poured below.)
                if 0.1 + q >= 0.5 {
                    continue;
                }
                cell_block(pos, col, v, gas_at.0 + up.0 * z + side.0 * wob, gas_at.1 + up.1 * z + side.1 * wob, size, [c[0], c[1], c[2], 1.0 - q]);
            }
            crate::fx::emit(gas_at.0, gas_at.1, 10.0 + 0.15 * reach, [255.0, 180.0, 90.0], (1.5 * (1.0 - k)) as f32);
            {
                // Its gas as smoke, hot, into the smoke module's air at the
                // hole.
                let dtf = crate::cine::fluid_dt(bm.seed ^ 0xF155_D047, bm.t + age);
                if dtf > 0.0 && !sideways {
                    // (A dark, hot breath, faster and more of it than the
                    // ground's dust: the fan's root, where the eye goes;
                    // buried in an even bank of dust, it was not seen
                    // (cinematic critic, 10 Dec).)
                    let (rise, amt) = if sideways { (0.15 * reach / 0.8, 1.5) } else { (0.6 * reach / 0.8, 14.0) };
                    crate::smoke::pour_hot(gas_at.0, gas_at.1, rise, 0.02 * reach + 2.0, (2.0 * grid) as f32, (amt * (1.0 - k) * dtf) as f32, 0.6, 0.15);
                }
            }
            if happened(FISSURE_DET_S + 0.05) && !sideways {
                for _ in 0..(6.0 + 4.0 * sc) as usize {
                    crate::fx::blast_dust(mouth.0, mouth.1, [110.0, 98.0, 84.0], 10.0 + 0.2 * reach, 4.0 + 0.04 * reach, 3.0);
                }
            }
        }
        // Dust thrown up off the ground over it as the detonation passes
        // under each place (the ground itself heaves as the simulation has
        // it).
        let n = if sideways { 0 } else { ((reach / 4.0) as u64).clamp(20, 90) };
        for i in 0..n {
            let x = (2.0 * (i as f64 + u(1_000 + i)) / n as f64 - 1.0) * reach * 0.95;
            if happened(FISSURE_DET_S + x.abs() / det_mps) {
                let mid = 1.0 - (x / reach).powi(2);
                let at = ground(x, 0.5);
                for _ in 0..(1.0 + 3.0 * mid) as usize {
                    crate::fx::blast_dust_sized(at.0, at.1, [128.0, 114.0, 96.0], (4.0 + 0.1 * reach) * mid, 3.0 + 0.03 * reach, 3.5, dust_m as f32);
                }
            }
        }
    }
}

/// Fire's colours as it cools (0 white-hot, 1 smoke), as every blast's.
fn heat(q: f32) -> [f32; 3] {
    // (The shared fire palette, in steps: look.rs.)
    crate::look::FIRE.at(q as f64)
}

/// The shock's speed through the rock, as a share of the detonation's (so
/// its rings trail each front in a V about 37 degrees either side).
const SHOCK_SHARE: f64 = 0.6;
/// How long after the detonation passes a place its crack is drawn burning
/// and smoking: until just after the rock over it caves in and has fallen
/// in (a chimney some three times the crack's width, falling as the
/// simulation's pour pulls, POUR_G 45 m/s2), for cracks `wide` m.
fn cave_end(wide: f64) -> f64 {
    dft_sim::swarm::FISSURE_CAVE_S + 0.6 + (2.0 * 2.9 * wide.max(1.0) / 45.0).sqrt()
}
