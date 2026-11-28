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
//! The fissures' shape is the simulation's own (`Fissures::new`), so the
//! cracks drawn are where it blows the rock open.
use crate::paint::{cell_block, dot_px, line, puff, ramp, Col, Ground, Pos};
use std::collections::HashMap;
use std::sync::Mutex;
use crate::view::View;
use dft_sim::swarm::{Boom, Fissures, FISSURE_CRACKED_S, FISSURE_DET_S, FISSURE_FALL_S, FISSURE_FILL_S, FISSURE_FULL_S, FISSURE_IN_S};

/// How long after it went off (from the detonation) something of it is
/// still drawn (game s).
const AFTER_S: f64 = 6.0;

/// The explosive's light: pale yellow where it is still flowing, a sickly
/// yellow-green where it has stood (sRGB 0-255), and how strong.
const GEL_FRONT: [f32; 3] = [235.0, 215.0, 95.0];
const GEL_BACK: [f32; 3] = [160.0, 160.0, 40.0];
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
        crate::fx::dust(at.0, at.1, [118.0, 104.0, 88.0], 2.0 + 3.0 * k, 3.0 + 4.0 * k, 1.6);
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

/// The detonation as it cools behind its front: white-hot, yellow, orange,
/// dull red, near black.
fn burn(q: f32) -> [f32; 3] {
    ramp(&[(0.0, [1.0, 1.0, 0.95]), (0.1, [1.0, 0.9, 0.55]), (0.3, [1.0, 0.55, 0.18]), (0.6, [0.6, 0.18, 0.06]), (1.0, [0.12, 0.08, 0.06])], q)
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

/// A fissure drawn from `s0` to `s1` m along it, its colour and width (px)
/// at each place along it by `look(s)`, in pieces of about `piece` m.
#[allow(clippy::too_many_arguments)]
fn stroke(pos: &mut Pos, col: &mut Col, v: &View, path: &[((f64, f64), f64)], s0: f64, s1: f64, piece: f64, look: &dyn Fn(f64) -> ([f32; 4], f32)) {
    if path.len() < 2 {
        return;
    }
    let s0 = s0.max(path[0].1);
    let s1 = s1.min(path[path.len() - 1].1);
    if s1 <= s0 {
        return;
    }
    let n = ((s1 - s0) / piece).ceil().max(1.0) as usize;
    let mut prev = at_s(path, s0).unwrap();
    for i in 1..=n {
        let (sa, sb) = (s0 + (s1 - s0) * (i - 1) as f64 / n as f64, s0 + (s1 - s0) * i as f64 / n as f64);
        let Some(p) = at_s(path, sb) else { break };
        let (ca, wa) = look(sa);
        let (cb, wb) = look(sb);
        line(pos, col, v, prev, p, 0.5 * (wa + wb), ca, cb);
        prev = p;
    }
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
    let f = Fissures::new((bm.x, bm.y), bm.fissure_m, bm.seed);
    let reach = f.reach;
    let kt = (reach / dft_sim::swarm::FISSURE_R_PER_CBRT_KT).powi(3);
    let sc = (kt / 10.0).cbrt();
    let longest = f.longest().max(1.0);
    let det_mps = f.det_mps();
    let u = |k: u64| crate::rnd::unit(bm.seed, k);
    let up = f.up;
    let side = (-up.1, up.0);
    let mouth = f.mouth();
    let px = v.mpp.max(1e-6);
    // A crack's width on screen (px): as blown open, at least a line.
    let wpx = ((f.wide / px) as f32).max(1.6);
    let piece = (reach / 40.0).max(1.0);
    let a0 = mouth.1.atan2(mouth.0);
    let g0 = mouth.0.hypot(mouth.1).max(1.0);
    // A place `x` m along the ground from over the dart, `z` m up.
    let ground = |x: f64, z: f64| {
        let ga = a0 + x / g0;
        let g = (gr.at)(ga).unwrap_or(g0);
        (ga.cos() * (g + z), ga.sin() * (g + z))
    };
    let det = age - FISSURE_DET_S;
    // The ground's cells as drawn at this zoom (m): a block a pixel or more.
    let grid = px.ceil().max(1.0);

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
            crate::fx::dust(mouth.0, mouth.1, [125.0, 110.0, 92.0], 6.0 + 8.0 * sc, 6.0 + 10.0 * sc, 2.5);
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

    // 4. The detonation (as before for now: it is being reworked).
    if det >= 0.0 {
        let fired = det * det_mps;
        for path in f.paths.iter() {
            let (s_start, s_end) = (path[0].1, path[path.len() - 1].1);
        {
            let to = fired.min(s_end);
            if to > s_start {
                let look = |s: f64| {
                    let since = det - s / det_mps;
                    let q = (since / 1.0).clamp(0.0, 1.0) as f32;
                    let c = burn(q);
                    let al = (1.0 - ((since - 0.4) / 1.2).clamp(0.0, 1.0)) as f32;
                    let w = wpx * (1.0 + 2.5 * (since / 0.3).clamp(0.0, 1.0) as f32);
                    ([c[0], c[1], c[2], al], w)
                };
                stroke(pos, col, v, path, s_start, to, piece, &look);
                // Its glow round it, while hot.
                stroke(pos, col, v, path, (to - 0.15 * reach).max(s_start), to, piece, &|s| {
                    let since = det - s / det_mps;
                    let al = (0.35 * (1.0 - since / 0.25).clamp(0.0, 1.0)) as f32;
                    ([1.0, 0.85, 0.5, al], wpx * 6.0 + 8.0)
                });
            }
            // The front: a flare racing along.
            if fired > s_start && fired < s_end {
                if let Some(p) = at_s(path, fired) {
                    dot_px(pos, col, v.to_screen(p.0, p.1), 7.0, [1.0, 1.0, 0.95, 1.0]);
                    crate::fx::emit(p.0, p.1, 12.0 + 0.12 * reach, [255.0, 220.0, 170.0], 1.6);
                }
            }
        }
        }
    }

    // 4. Going off: a flash at the dart, and gas spurting from its hole.
    if det >= 0.0 {
        let fl = 1.0 - det / 0.4;
        if fl > 0.0 {
            crate::fx::emit(f.tip.0, f.tip.1, 0.6 * reach + 30.0, [255.0, 235.0, 200.0], 3.0 * fl as f32);
            crate::fx::flash_now((0.35 * fl) as f32, ((4.0 + 6.0 * (kt * 10.0 + 1.0).log10()).min(20.0) * fl) as f32);
        }
        if det < 1.2 {
            let k = det / 1.2;
            let n = 14u64;
            for i in 0..n {
                let z = 0.35 * reach * (i as f64 / n as f64) * (0.4 + 0.6 * k).min(1.0) * (det / 0.25).min(1.0);
                let w = (1.5 + 0.03 * reach) * (1.0 + 2.0 * i as f64 / n as f64);
                let c = burn((0.15 + 0.6 * k + 0.25 * i as f64 / n as f64) as f32);
                let al = (0.8 * (1.0 - k) * (1.0 - 0.5 * i as f64 / n as f64)) as f32;
                let wob = (u(60 + i) - 0.5) * w;
                puff(pos, col, v, gr, (mouth.0 + up.0 * z + side.0 * wob, mouth.1 + up.1 * z + side.1 * wob), w, [c[0], c[1], c[2], al], bm.seed ^ (70 + i));
            }
        }
        // 5. Dust thrown up along the ground over it as the detonation
        // passes under each place.
        let n = ((reach / 6.0) as u64).clamp(16, 60);
        for i in 0..n {
            let x = (2.0 * (i as f64 + u(1_000 + i)) / n as f64 - 1.0) * reach * 0.95;
            let t = det - x.abs() / det_mps;
            if !(0.0..4.5).contains(&t) {
                continue;
            }
            let mid = 1.0 - (x / reach).powi(2);
            let z = (2.0 + 0.12 * reach * mid) * (t / 0.8).min(1.0).sqrt() + 3.0 * sc * t;
            let r = (2.0 + 0.05 * reach) * (0.5 + 0.5 * t) * (0.6 + 0.6 * u(1_100 + i));
            let al = (0.55 * mid.sqrt() * (1.0 - t / 4.5) * (t / 0.2).min(1.0)) as f32;
            puff(pos, col, v, gr, ground(x, z), r, [0.46, 0.4, 0.33, al], bm.seed ^ (1_200 + i));
        }
    }
}
