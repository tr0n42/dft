//! The fissure charge (Benjamin, 28 Nov): "explosives that don't need
//! oxygen and can flow". A dart is shot down into the ground. It cracks the
//! rock under it in a fan of fissures (a half circle, downward), pumps a
//! flowing explosive into them, and sets it off from the dart outward,
//! running along each fissure like detonating cord. Its energy goes into the
//! rock, not the air: the ground over it heaves up, all the rock round it is
//! loosened to rubble, and as it comes back down it slumps into the fissures
//! blown open. No crater is thrown.
//!
//! What is seen before it goes off (the dart, the cracks, the explosive
//! flowing in) is the screen's alone (game/src/fissure.rs), from the
//! fissures' shape worked out here the same way for both. From the moment it
//! goes off the simulation does the rest: the fissures blown open (the rock
//! that was in them lost as gas), the rock round them loosened, the ground
//! heaved (as a blast's spall: see `Spall`), then slumped.

use super::*;
use crate::world::Look;

/// How far its fissures reach from the dart (m): FISSURE_R_PER_CBRT_KT
/// kt^1/3, 90 m at 10 kt and 905 m at 10 Mt (three times a buried charge's
/// blast radius: its energy goes into cracking rock, not throwing it).
pub const FISSURE_R_PER_CBRT_KT: f64 = 42.0;
/// How deep the dart goes, as a share of the reach (9 m at 10 kt).
pub const FISSURE_TIP: f64 = 0.1;
/// Its timeline (s after the dart is shot): the dart falls to the ground,
/// is in at its depth, the fissures crack out from it (all of them by
/// FISSURE_CRACKED_S), the explosive flows in from the dart (from
/// FISSURE_FILL_S, full by FISSURE_FULL_S), and it goes off at
/// FISSURE_DET_S, the detonation running along the fissures a reach in
/// FISSURE_DET_RUN_S (real detonating cord runs at 7 km/s, through 90 m
/// in a hundredth of a second: slowed so it can be seen).
pub const FISSURE_FALL_S: f64 = 0.7;
pub const FISSURE_IN_S: f64 = 1.0;
pub const FISSURE_CRACKED_S: f64 = 2.4;
pub const FISSURE_FILL_S: f64 = 2.5;
pub const FISSURE_FULL_S: f64 = 4.6;
pub const FISSURE_DET_S: f64 = 5.0;
pub const FISSURE_DET_RUN_S: f64 = 0.8;
/// The ground over it slumps into the fissures from FISSURE_SLUMP_AFTER s
/// after the detonation has run its course (the heaved ground mostly back
/// down), over FISSURE_SLUMP_S, in FISSURE_SLUMP_STEPS steps.
pub const FISSURE_SLUMP_AFTER: f64 = 1.2;
/// The fissures cave in (see cave.rs) rather than the whole slumping as a
/// bowl after: Benjamin, 30 Nov, the fissures should be where the ground
/// collapses. How long after the detonation passes a stretch its rock caves
/// in (s; its gas spent; a third of a second more at random).
pub const FISSURE_CAVE: bool = true;
pub const FISSURE_CAVE_S: f64 = 0.35;
/// Once caved in, the room left in the rubble is closed, the ground over
/// the charge sinking over the cracks (see `fissure_work`), without waiting
/// for the loosening out to the edge, which goes on. Off: tried 1 Dec on a
/// 100 Mt charge, the room is half a million cells, and closed column by
/// column the ground over the charge sank 100 to 150 m into a comb of
/// spikes; spread out first (Peck's trough), it showed for seconds as
/// speckle. The gaps are broken rock's bulking: see docs/explosion-rules.md.
pub const FISSURE_CLOSE: bool = false;
/// The longest the closing waits for pouring ground to come down (s).
const FISSURE_CLOSE_WAIT_S: f64 = 6.0;
const FISSURE_SLUMP_S: f64 = 2.0;
const FISSURE_SLUMP_STEPS: u32 = 1;
/// The room blown open spreads out sideways as it works up through the
/// loosened ground, this share of its depth (one standard deviation either
/// way; real troughs over tunnels and mines: 0.2 to 0.5 of the depth in
/// broken ground, Peck 1969): see `fissure_spread`.
const FISSURE_DRAW: f64 = 0.35;
/// The ground over a fissure charge, as it was when its dart was shot: its
/// distance from the centre at this many places evenly round the body,
/// FISSURE_GROUND_SPAN reaches across, centred over the dart (so the screen
/// clips the fissures at the very ground the simulation did).
pub const FISSURE_GROUND_N: usize = 96;
pub const FISSURE_GROUND_SPAN: f64 = 2.4;
/// Explosive that comes out of a vent pools on the ground, out to
/// FISSURE_POOL_M plus FISSURE_POOL share of the reach either side (6.5 m at
/// 10 kt), and goes off as its own charge on the ground, FISSURE_POOL_KT of
/// the yield (50 t at 10 kt), when the detonation gets there.
pub const FISSURE_POOL_M: f64 = 2.0;
pub const FISSURE_POOL: f64 = 0.05;
pub const FISSURE_POOL_KT: f64 = 0.005;
/// A fracker's tentacles (`Fissures::sideways`), as its boom tells the
/// screen: the first of its `impact` numbers (no kinetic strike's is less
/// than 0).
pub const FISSURE_SIDEWAYS: f32 = -1.0;
/// How wide its fissures are blown open: this share of the reach, at least
/// a cell (1 m at 10 kt, 4 m from about 30 Mt).
const FISSURE_WIDE: f64 = 0.006;
/// ...and at most this wide (m). (11.7 m at 100 Mt until 1 Dec: caved
/// in, the room they left stayed a dark web of gaps through the rubble;
/// at most 4 m they show as fine cracks, the ground over them sinking a
/// little less.)
const FISSURE_WIDE_MAX: f64 = 4.0;
/// (Past a reach of this (m; 100 Mt), as the square root of the reach: 6 m
/// at 1 Gt, 9 m at 10 Gt, framed further out; at 4 m a 1 Gt charge's
/// ground hardly sank.)
const FISSURE_WIDE_FROM_M: f64 = 1950.0;
/// Of the fissures and their branches, this share is blown open, in runs
/// of a few metres (the rest only loosened with the rock round them; the
/// hairline cracks are never blown open): so many more of them (28 Nov)
/// open no more room for the ground to slump into than before.
const FISSURE_OPEN_SHARE: f64 = 0.65;
const FISSURE_OPEN_RUN_M: f64 = 3.0;
/// The rock is loosened out to FISSURE_LOOSE of the reach (ragged, a tenth
/// either way), and cracked FISSURE_CRACK times further.
const FISSURE_LOOSE: f64 = 0.95;
const FISSURE_CRACK: f64 = 1.12;
/// The heave: the ground right over it jumps at FISSURE_HEAVE_V per second
/// for each metre of reach (10 m/s at 10 kt, up some 5 m; 99 m/s at 10 Mt,
/// up some 60 m), less out to nothing at the reach; the top
/// FISSURE_HEAVE_DEEP of the reach (2 to 10 m) goes up with it.
const FISSURE_HEAVE_V: f64 = 0.11;
const FISSURE_HEAVE_DEEP: f64 = 0.07;
/// The most work a tick between all fissure charges (as BLAST_BUDGET: a
/// cell looked at is 1).
const FISSURE_BUDGET: u64 = 300_000;
/// The rock is loosened out from the dart in shells this thick (m).
const FISSURE_SHELL_M: f64 = 1.0;
/// The most cells its loosening goes through a tick, between all fissure
/// charges (decided on all cores, written one by one: see
/// `fissure_loosen`).
const LOOSEN_BUDGET: u64 = 300_000;

/// A fissure charge's fissures: where the dart stops, which way is up, how
/// far they reach and how wide they are blown open (m), and each fissure as
/// a line of points with how far along the fissures from the dart each is
/// (m: the drillers, the explosive and its detonation get there in that
/// order), how fine each is (0 a fissure from the dart, 1 a branch off one,
/// 2 a hairline crack off either), and where each branch splits off (and
/// how far along: the drillers pop there, like firecrackers). The screen
/// and the simulation work them out alike.
#[derive(Debug, Clone)]
pub struct Fissures {
    pub tip: (f64, f64),
    pub up: (f64, f64),
    pub reach: f64,
    pub wide: f64,
    pub paths: Vec<Vec<((f64, f64), f64)>>,
    pub levels: Vec<u8>,
    pub forks: Vec<((f64, f64), f64)>,
    /// Where a fissure comes out at the ground (Benjamin, 28 Nov: on a
    /// curved or sloping surface they bored on out into the air): which
    /// fissure, where on the ground, and how far along. It ends there, and
    /// its explosive flows out into a pool.
    pub vents: Vec<(usize, (f64, f64), f64)>,
}

impl Fissures {
    /// How far a charge of `kt` cracks the rock (m).
    pub fn reach_of(kt: f64) -> f64 {
        FISSURE_R_PER_CBRT_KT * kt.max(1e-3).cbrt()
    }

    /// The fissures of a charge whose dart stops at `tip`, reaching `reach`
    /// m, from its roll of the dice (Benjamin, 28 Nov: more of them, more
    /// random and erratic): thirteen running out from the dart over the half
    /// circle under it, each jinking at random in uneven steps and now and
    /// then kinking hard; one to three branches off each, and up to two
    /// short hairline cracks off any of those. None turns upward. One that
    /// reaches the ground (`ground`: see FISSURE_GROUND_N; empty for none)
    /// stops there, a vent.
    pub fn new(tip: (f64, f64), reach: f64, seed: u64, ground: &[f32]) -> Fissures {
        let l = tip.0.hypot(tip.1).max(1e-9);
        // Whether a point is out of the ground (above it, or within half a
        // metre of its top).
        let a0 = tip.1.atan2(tip.0);
        let n = ground.len();
        let g_mid = if n > 0 { ground[n / 2] as f64 } else { l };
        let span = FISSURE_GROUND_SPAN * reach / g_mid.max(1.0);
        let out = |p: (f64, f64)| -> bool {
            if n < 2 {
                return false;
            }
            let d = p.1.atan2(p.0) - a0;
            let d = d.sin().atan2(d.cos());
            let x = (d / span + 0.5) * (n - 1) as f64;
            if x < 0.0 || x > (n - 1) as f64 {
                return false;
            }
            let i = (x.floor() as usize).min(n - 2);
            let f = x - i as f64;
            let g = ground[i] as f64 * (1.0 - f) + ground[i + 1] as f64 * f;
            p.0.hypot(p.1) > g - 0.5
        };
        let up = (tip.0 / l, tip.1 / l);
        let (down, side) = ((-up.0, -up.1), (-up.1, up.0));
        let rnd = |k: u64| crate::noise::unit(crate::noise::hash(seed, k as i64, 7, 0xF155));
        let half = std::f64::consts::FRAC_PI_2;
        let step = reach / 26.0;
        // A fissure from `from` (`s0` m along), heading `aim` from straight
        // down, `long` m, jinking by up to `jag` a step.
        let walk = |from: (f64, f64), s0: f64, aim: f64, long: f64, jag: f64, key: u64| -> (Vec<((f64, f64), f64)>, bool) {
            let mut pts = vec![(from, s0)];
            let (mut p, mut a, mut s) = (from, aim, s0);
            let mut k = 0;
            while s - s0 < long {
                let r = |j: u64| rnd(key * 977 + k * 5 + j);
                a += (r(0) - 0.5) * jag;
                if r(1) < 0.12 {
                    a += (if r(2) < 0.5 { -1.0 } else { 1.0 }) * (0.6 + 0.5 * r(3));
                }
                a += (aim - a) * 0.12;
                a = a.clamp(-half, half);
                let len = step * (0.5 + r(4));
                let (ca, sa) = (a.cos(), a.sin());
                let q = (p.0 + (down.0 * ca + side.0 * sa) * len, p.1 + (down.1 * ca + side.1 * sa) * len);
                if (q.0 - tip.0).hypot(q.1 - tip.1) > reach * 0.95 {
                    break;
                }
                // Out at the ground: it ends where it breaks the surface.
                if out(q) {
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..12 {
                        let m = 0.5 * (lo + hi);
                        if out((p.0 + (q.0 - p.0) * m, p.1 + (q.1 - p.1) * m)) {
                            hi = m;
                        } else {
                            lo = m;
                        }
                    }
                    let e = (p.0 + (q.0 - p.0) * hi, p.1 + (q.1 - p.1) * hi);
                    pts.push((e, s + len * hi));
                    return (pts, true);
                }
                p = q;
                s += len;
                pts.push((p, s));
                k += 1;
            }
            (pts, false)
        };
        let mut paths: Vec<Vec<((f64, f64), f64)>> = Vec::new();
        let mut levels = Vec::new();
        let mut forks = Vec::new();
        let mut vents = Vec::new();
        // Each path's heading where it splits: from its own last step.
        let split = |path: &Vec<((f64, f64), f64)>, at: usize| -> f64 {
            let (a, b) = (path[at - 1].0, path[at].0);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            (dx * side.0 + dy * side.1).atan2(dx * down.0 + dy * down.1)
        };
        const MAIN: u64 = 13;
        let mut key = 10_000u64;
        for i in 0..MAIN {
            let aim = (-1.0 + 2.0 * (i as f64 + 0.5 + (rnd(i) - 0.5) * 0.8) / MAIN as f64) * 1.5;
            let (main, vent) = walk(tip, 0.0, aim, reach * (0.75 + 0.3 * rnd(100 + i)), 0.9, 1_000 + i);
            if vent {
                let e = main[main.len() - 1];
                vents.push((paths.len(), e.0, e.1));
            }
            paths.push(main);
            levels.push(0u8);
        }
        // Branches off the fissures, then hairlines off both.
        for (level, from_n) in [(1u8, paths.len()), (2u8, 0)] {
            let n = if level == 1 { from_n } else { paths.len() };
            for pi in 0..n {
                if levels[pi] >= level {
                    continue;
                }
                let count = if level == 1 { 1 + (rnd(key) * 3.0) as u64 } else { (rnd(key) * 3.0) as u64 };
                key += 1;
                for _ in 0..count {
                    let path = paths[pi].clone();
                    key += 8;
                    if path.len() < 3 {
                        continue;
                    }
                    let at = (((0.15 + 0.75 * rnd(key)) * (path.len() - 1) as f64) as usize).clamp(1, path.len() - 1);
                    let (p, s) = path[at];
                    let turn = if rnd(key + 1) < 0.5 { -1.0 } else { 1.0 };
                    let a = (split(&path, at) + turn * if level == 1 { 0.35 + 0.65 * rnd(key + 2) } else { 0.4 + 0.8 * rnd(key + 2) }).clamp(-half, half);
                    let (long, jag) = if level == 1 { (reach * (0.2 + 0.3 * rnd(key + 3)), 1.0) } else { (reach * (0.06 + 0.12 * rnd(key + 3)), 1.3) };
                    let (br, vent) = walk(p, s, a, long, jag, key);
                    if br.len() >= 2 {
                        if vent {
                            let e = br[br.len() - 1];
                            vents.push((paths.len(), e.0, e.1));
                        }
                        forks.push((p, s));
                        paths.push(br);
                        levels.push(level);
                    }
                }
            }
        }
        Fissures { tip, up, reach, wide: (FISSURE_WIDE * reach).clamp(1.0, FISSURE_WIDE_MAX * (reach / FISSURE_WIDE_FROM_M).sqrt().max(1.0)), paths, levels, forks, vents }
    }

    /// A fracker's tentacles (units/rig_fracker.rs; Benjamin, 28 Dec: "extends
    /// its tentacles acorss a field"): `n` fissures crept out sideways from
    /// `tip` (the foot of its bore), both ways along the ground, each holding
    /// near a depth of its own under the ground (0.6 to 1.4 of `depth` m,
    /// never nearer the top than 3 m), jinking and now and then kinking, the
    /// longest out to `reach`; neighbours differ in length by a quarter or
    /// more; each forks once or twice, and a branch may throw a hairline.
    /// `ground` as for `new` (one that still breaks the surface ends there, a
    /// vent). The screen builds the same from the same numbers (`of_boom`).
    pub fn sideways(tip: (f64, f64), reach: f64, seed: u64, ground: &[f32], n: usize, depth: f64) -> Fissures {
        let l = tip.0.hypot(tip.1).max(1e-9);
        let a0 = tip.1.atan2(tip.0);
        let gn = ground.len();
        let g_mid = if gn > 0 { ground[gn / 2] as f64 } else { l + depth };
        let span = FISSURE_GROUND_SPAN * reach / g_mid.max(1.0);
        // The ground's distance from the middle in the direction of `p`.
        let ground_at = |p: (f64, f64)| -> Option<f64> {
            if gn < 2 {
                return None;
            }
            let d = p.1.atan2(p.0) - a0;
            let d = d.sin().atan2(d.cos());
            let x = (d / span + 0.5) * (gn - 1) as f64;
            if x < 0.0 || x > (gn - 1) as f64 {
                return None;
            }
            let i = (x.floor() as usize).min(gn - 2);
            let f = x - i as f64;
            Some(ground[i] as f64 * (1.0 - f) + ground[i + 1] as f64 * f)
        };
        let out = |p: (f64, f64)| ground_at(p).is_some_and(|g| p.0.hypot(p.1) > g - 0.5);
        let up = (tip.0 / l, tip.1 / l);
        let rnd = |k: u64| crate::noise::unit(crate::noise::hash(seed, k as i64, 9, 0xF4AC));
        let step = reach / 26.0;
        let depth = depth.max(3.0);
        // A tentacle from `from` (`s0` m along), `way` (+1 or -1) along the
        // ground, heading `th0` over the level, `long` m, holding `want` m
        // under the ground, jinking by up to `jag` a step.
        let walk = |from: (f64, f64), s0: f64, way: f64, th0: f64, long: f64, want: f64, jag: f64, key: u64| -> (Vec<((f64, f64), f64)>, bool) {
            let mut pts = vec![(from, s0)];
            let (mut p, mut th, mut s) = (from, th0, s0);
            let mut k = 0u64;
            while s - s0 < long {
                let r = |j: u64| rnd(key * 977 + k * 5 + j);
                th += (r(0) - 0.5) * jag;
                if r(1) < 0.1 {
                    th += (if r(2) < 0.5 { -1.0 } else { 1.0 }) * (0.35 + 0.3 * r(3));
                }
                // (Back toward its depth: up when too deep, down when shallow.)
                let lp = p.0.hypot(p.1).max(1e-9);
                let deep = ground_at(p).map_or(want, |g| g - lp);
                th += ((deep - want) / want.max(3.0)).clamp(-1.0, 1.0) * 0.3;
                th = th.clamp(-0.7, 0.7);
                if deep < 3.0 {
                    th = th.min(-0.2);
                }
                // (The level here, round the body: it follows the ground's curve.)
                let u = (p.0 / lp, p.1 / lp);
                let side = (-u.1 * way, u.0 * way);
                let len = step * (0.5 + r(4));
                let (ct, st) = (th.cos(), th.sin());
                let q = (p.0 + (side.0 * ct + u.0 * st) * len, p.1 + (side.1 * ct + u.1 * st) * len);
                if (q.0 - tip.0).hypot(q.1 - tip.1) > reach * 0.95 {
                    break;
                }
                if out(q) {
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..12 {
                        let m = 0.5 * (lo + hi);
                        if out((p.0 + (q.0 - p.0) * m, p.1 + (q.1 - p.1) * m)) {
                            hi = m;
                        } else {
                            lo = m;
                        }
                    }
                    let e = (p.0 + (q.0 - p.0) * hi, p.1 + (q.1 - p.1) * hi);
                    pts.push((e, s + len * hi));
                    return (pts, true);
                }
                p = q;
                s += len;
                pts.push((p, s));
                k += 1;
            }
            (pts, false)
        };
        let mut paths: Vec<Vec<((f64, f64), f64)>> = Vec::new();
        let mut levels = Vec::new();
        let mut forks = Vec::new();
        let mut vents = Vec::new();
        // (Each tentacle's way and depth to hold, kept for its forks.)
        let mut aims: Vec<(f64, f64)> = Vec::new();
        let n = n.clamp(1, 16);
        let first = if rnd(1) < 0.5 { 1.0 } else { -1.0 };
        for way in [first, -first] {
            // This side's share, its depths spread from shallow to deep, and
            // its lengths dealt longest, shortest, next longest...: no two
            // neighbours alike.
            let m = if way == first { n.div_ceil(2) } else { n / 2 };
            let mut lens: Vec<f64> = (0..m).map(|j| if m > 1 { 0.5 + 0.5 * j as f64 / (m - 1) as f64 } else { 1.0 }).collect();
            let mut dealt = Vec::new();
            while !lens.is_empty() {
                dealt.push(lens.pop().unwrap());
                if !lens.is_empty() {
                    dealt.push(lens.remove(0));
                }
            }
            let base = if way == first { 10 } else { 40 };
            for j in 0..m {
                let key = base + j as u64;
                let want = depth * (0.6 + 0.8 * ((j as f64 + 0.5 + 0.6 * (rnd(key) - 0.5)) / m as f64));
                let long = reach * dealt[j] * (0.9 + 0.1 * rnd(100 + key));
                let th0 = 0.4 * (rnd(200 + key) - 0.5);
                let (main, vent) = walk(tip, 0.0, way, th0, long, want, 0.6, 1_000 + key);
                if main.len() < 2 {
                    continue;
                }
                if vent {
                    let e = main[main.len() - 1];
                    vents.push((paths.len(), e.0, e.1));
                }
                paths.push(main);
                levels.push(0u8);
                aims.push((way, want));
            }
        }
        // Forks off each tentacle (one or two), and now and then a hairline
        // off a fork.
        let mains = paths.len();
        let mut key = 20_000u64;
        for pi in 0..mains {
            let count = 1 + (rnd(key) < 0.5) as u64;
            key += 1;
            for _ in 0..count {
                key += 8;
                let path = paths[pi].clone();
                if path.len() < 4 {
                    continue;
                }
                let at = (((0.3 + 0.5 * rnd(key)) * (path.len() - 1) as f64) as usize).clamp(1, path.len() - 2);
                let (p, s) = path[at];
                let (way, want) = aims[pi];
                let turn = if rnd(key + 1) < 0.5 { -1.0 } else { 1.0 };
                let bwant = (want + turn * (2.0 + 3.0 * rnd(key + 2))).max(3.0);
                let long = reach * (0.2 + 0.25 * rnd(key + 3));
                let (br, vent) = walk(p, s, way, turn * (0.35 + 0.4 * rnd(key + 4)), long, bwant, 0.9, key);
                if br.len() < 2 {
                    continue;
                }
                if vent {
                    let e = br[br.len() - 1];
                    vents.push((paths.len(), e.0, e.1));
                }
                forks.push((p, s));
                if rnd(key + 5) < 0.4 && br.len() >= 3 {
                    let at = br.len() / 2;
                    let (hp, hs) = br[at];
                    let (hl, hv) = walk(hp, hs, way, -turn * 0.6, reach * (0.06 + 0.1 * rnd(key + 6)), bwant + 2.0, 1.3, key + 7);
                    paths.push(br);
                    levels.push(1);
                    if hl.len() >= 2 && !hv {
                        forks.push((hp, hs));
                        paths.push(hl);
                        levels.push(2);
                    }
                } else {
                    paths.push(br);
                    levels.push(1);
                }
            }
        }
        Fissures { tip, up, reach, wide: (FISSURE_WIDE * reach).clamp(1.0, FISSURE_WIDE_MAX), paths, levels, forks, vents }
    }

    /// A fissure charge's fissures from what the screen is told of it: a
    /// dart's fan (`new`), or a fracker's tentacles laid sideways (its
    /// `impact` [FISSURE_SIDEWAYS, tentacles, depth, 0]: see `fissure_lay`).
    pub fn of_boom(bm: &Boom) -> Fissures {
        if bm.impact[0] == FISSURE_SIDEWAYS {
            Fissures::sideways((bm.x, bm.y), bm.fissure_m, bm.seed, &bm.fissure_ground, bm.impact[1] as usize, bm.impact[2] as f64)
        } else {
            Fissures::new((bm.x, bm.y), bm.fissure_m, bm.seed, &bm.fissure_ground)
        }
    }

    /// The farthest along any fissure from the dart (m).
    pub fn longest(&self) -> f64 {
        self.paths.iter().filter_map(|p| p.last()).map(|q| q.1).fold(0.0, f64::max)
    }

    /// How fast its detonation runs along the fissures (m/s).
    pub fn det_mps(&self) -> f64 {
        self.reach / FISSURE_DET_RUN_S
    }

    /// Where the dart went in: the ground over where it stops.
    pub fn mouth(&self) -> (f64, f64) {
        let d = FISSURE_TIP * self.reach;
        (self.tip.0 + self.up.0 * d, self.tip.1 + self.up.1 * d)
    }
}

/// How fast the ground over a fissure charge reaching `reach` m jumps right
/// over the dart (m/s), and `x` m along from there.
pub(super) fn heave_v0(reach: f64) -> f64 {
    (FISSURE_HEAVE_V * reach).clamp(8.0, 100.0)
}

pub(super) fn heave_v(v0: f64, reach: f64, x: f64) -> f64 {
    v0 * (1.0 - (x / reach.max(1.0)).powi(2)).max(0.0).powf(1.5)
}

/// How deep the heaved ground goes `x` m along (m).
pub(super) fn heave_deep(reach: f64, x: f64) -> f64 {
    (FISSURE_HEAVE_DEEP * reach).clamp(2.0, 10.0) * (1.0 - (x / reach.max(1.0)).powi(2)).max(0.0) + 1.0
}

/// The heaved ground's velocity at `p`, `x` m along, jumping at `v`:
/// mostly straight up, leaning a little outward.
pub(super) fn heave_vel(p: (f64, f64), x: f64, reach: f64, v: f64) -> (f64, f64) {
    let u = unit_of(p);
    let t = (-u.1, u.0);
    let (a, b) = (0.25 * x / reach.max(1.0), 1.0);
    let l = a.hypot(b);
    let (a, b) = (a / l * v, b / l * v);
    (t.0 * a + u.0 * b, t.1 * a + u.1 * b)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// The dart in, the fissures cracking and filling (the screen's).
    Wait,
    /// Gone off: the fissures blown open as the detonation runs along
    /// them, the rock round them loosened.
    Run,
    /// The room blown open spread out sideways under the loose ground (a
    /// share a tick: see `fissure_spread_some`).
    Spread,
    /// The ground slumping into them, a step at a time.
    Slump,
}

/// A fissure charge from the moment its dart is shot.
pub(super) struct FissureJob {
    /// When the dart was shot (game s), its yield, its fissures.
    born: f64,
    kt: f64,
    f: Fissures,
    stage: Stage,
    /// For each fissure, how far along it has been blown open (m).
    carved: Vec<f64>,
    carve_done: bool,
    /// The next shell of rock out from the dart to loosen, and how many
    /// there are; the ragged edge's roll of the dice.
    shell: u32,
    shells: u32,
    edge: [f64; 2],
    cells: Vec<(i64, i64)>,
    /// The columns the ground slumps down (down the way loose rubble
    /// settles here): `up` a cell up, `perp` across, `uu` up's length
    /// squared; each column by where it is across, with the lowest and
    /// highest it was loosened or blown open (how far up) and how many
    /// cells of it were blown open.
    up: (i64, i64),
    perp: (i64, i64),
    uu: i64,
    cols: HashMap<i64, (i64, i64, i64)>,
    order: Vec<i64>,
    /// Its vents' pools that have gone off.
    pools: usize,
    /// The slump: which step, the next column, cells moved this step, and
    /// how far a cell may drop a step.
    pass: u32,
    col: usize,
    moved: u64,
    drop: i64,
    /// The spread, worked out when the rock is all loosened and done a
    /// share a tick; and when (its age, s) the slump started.
    spread: Option<Box<SpreadPlan>>,
    slump_at: f64,
    /// Cells blown open, each with when (its age, s) the rock over it caves
    /// in (see cave.rs), in order.
    caves: std::collections::VecDeque<(f64, (i64, i64))>,
    /// The age it has got to (for `fissure_carve`).
    age: f64,
    /// Time spent making the ground it loosens (s; for DFT_BLAST_LOG).
    prep_s: f64,
    loosen_s: f64,
    loosen_ticks: u32,
    /// The ground it will loosen, made from when its dart goes in (see
    /// `fissure_prep`).
    prep: Option<super::sapper::GroundPrep>,
    /// This tick's carving, loosening and caving (s; DFT_BLAST_LOG).
    parts: [f64; 3],
    /// Which of its stages DFT_BLAST_LOG has told of.
    told: u32,
    /// Whether the loose rubble in its ground is let settle: once its cracks
    /// have all caved in (see `fissure_holds`).
    let_go: bool,
    /// A fracker's (see `fissure_lay`): only the cells within its band of
    /// the fissures are loosened (None: all out to the edge), and no rock
    /// harder than `hardest` is blown open or loosened (only cracked).
    band: Option<std::collections::HashSet<(i64, i64)>>,
    hardest: u8,
}

/// A fissure charge's spread (see `fissure_spread_plan`): the rows of open
/// cells under loose ground (how far up, and each open cell's column and
/// depth), in the order they are done; how much room each column is to
/// get, band by band of depth (from column `x0`, `w` of them; bands from
/// row `kmin`); the next row to do.
pub(super) struct SpreadPlan {
    rows: Vec<(i64, Vec<(i64, i64)>)>,
    room: Vec<Vec<i64>>,
    x0: i64,
    w: usize,
    kmin: i64,
    seed: u64,
    next: usize,
}

impl FissureJob {
    fn new(born: f64, kt: f64, f: Fissures) -> FissureJob {
        let n = f.paths.len();
        let shells = (f.reach * FISSURE_LOOSE * 1.1 * FISSURE_CRACK / FISSURE_SHELL_M).ceil() as u32 + 1;
        // (Down as loose rubble settles here: the nearest of the eight
        // ways.)
        let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
        // (At the body's middle there is no up: (0, 0) divided cell_at by zero when a field was
        // laid through it (the openers agent, 30 Dec). Straight up the y axis there.)
        let up = match (step(f.up.0), step(f.up.1)) {
            (0, 0) => (0, 1),
            u => u,
        };
        let seed = crate::noise::hash(f.tip.0.to_bits(), f.tip.1 as i64, 3, 0xED6E);
        let edge = [crate::noise::unit(seed) * 6.3, crate::noise::unit(seed ^ 0x55) * 6.3];
        FissureJob {
            born,
            kt,
            f,
            stage: Stage::Wait,
            carved: vec![0.0; n],
            carve_done: false,
            shell: 0,
            shells,
            edge,
            cells: Vec::new(),
            up,
            perp: (-up.1, up.0),
            uu: up.0 * up.0 + up.1 * up.1,
            cols: HashMap::new(),
            order: Vec::new(),
            pools: 0,
            pass: 0,
            col: 0,
            moved: 0,
            drop: 1,
            spread: None,
            slump_at: 0.0,
            caves: std::collections::VecDeque::new(),
            age: 0.0,
            prep_s: 0.0,
            loosen_s: 0.0,
            loosen_ticks: 0,
            prep: None,
            parts: [0.0; 3],
            told: 0,
            let_go: false,
            band: None,
            hardest: u8::MAX,
        }
    }

    /// How far out the rock is loosened in the direction of `p` from the
    /// dart (m): ragged, a tenth either way.
    fn loose_r(&self, p: (f64, f64)) -> f64 {
        let a = (p.1 - self.f.tip.1).atan2(p.0 - self.f.tip.0);
        self.f.reach * FISSURE_LOOSE * (1.0 + 0.06 * (5.0 * a + self.edge[0]).sin() + 0.04 * (11.0 * a + self.edge[1]).sin())
    }

    /// A cell's column and how far up it is.
    fn col_of(&self, c: (i64, i64)) -> (i64, i64) {
        (c.0 * self.perp.0 + c.1 * self.perp.1, c.0 * self.up.0 + c.1 * self.up.1)
    }

    fn cell_at(&self, col: i64, k: i64) -> (i64, i64) {
        ((col * self.perp.0 + k * self.up.0) / self.uu, (col * self.perp.1 + k * self.up.1) / self.uu)
    }

    fn note(&mut self, c: (i64, i64), opened: bool) {
        let (col, k) = self.col_of(c);
        let e = self.cols.entry(col).or_insert((k, k, 0));
        e.0 = e.0.min(k);
        e.1 = e.1.max(k);
        e.2 += opened as i64;
    }

    fn done(&self) -> bool {
        self.stage == Stage::Slump && self.col == 0 && self.pass >= FISSURE_SLUMP_STEPS && self.moved == 0 && self.pass > 0
    }

    /// All of it done: slumped, and its ground loosened out to the edge
    /// (which may go on after the slump: see FISSURE_CLOSE).
    fn finished(&self) -> bool {
        self.done() && self.shell >= self.shells
    }
}

impl Sim {
    /// A fissure charge of `kt` shot into the ground at `over` (the game's
    /// test-blast panel): its dart, and what follows (see `FissureJob`).
    pub(super) fn fissure_shoot(&mut self, over: (f64, f64), kt: f64) {
        let a = over.1.atan2(over.0);
        let g = self.ground_at(a, true);
        let reach = Fissures::reach_of(kt);
        let d = FISSURE_TIP * reach;
        let tip = (a.cos() * (g - d), a.sin() * (g - d));
        let c0 = cell_of(tip);
        let seed = hash(self.tick, c0.0, c0.1, 0xF155);
        // The ground over it now, which its fissures stop at.
        let span = FISSURE_GROUND_SPAN * reach / g.max(1.0);
        let mut ground = [0.0f32; FISSURE_GROUND_N];
        let mut near = g;
        for (i, gi) in ground.iter_mut().enumerate() {
            let ai = a + (i as f64 / (FISSURE_GROUND_N - 1) as f64 - 0.5) * span;
            near = self.ground_from(ai, true, near);
            *gi = near as f32;
        }
        let f = Fissures::new(tip, reach, seed, &ground);
        self.booms.push(Boom {
            impact: [0.0; 4],
            hole_x: 0.0,
            cavity_m: 0.0,
            pull: 0.0,
            x: tip.0,
            y: tip.1,
            size_m: (2.0 * reach) as f32,
            buried: true,
            t: self.time(),
            shock_mps: f.det_mps() as f32,
            t_surface: 0.0,
            t_vent: 0.0,
            depth_m: d as f32,
            nuclear: false,
            charge: Charge::Fissure,
            glow_m: 0.0,
            fireball_m: 0.0,
            fireball_s: 0.0,
            air_x: 0.0,
            air_y: 0.0,
            air_t: 0.0,
            air_m: 0.0,
            air_front: Default::default(),
            // (Its heave's dust is drawn by its own clock: see game/src/fissure.rs.)
            spall_m: 0.0,
            dome_mps: 0.0,
            hole_m: [0.0; 2],
            fissure_m: reach,
            seed,
            fissure_ground: ground,
        });
        self.director_log_push(format!("a fissure charge's dart goes in: {} fissures, {} of them coming out at the ground", f.paths.len(), f.vents.len()));
        let job = FissureJob::new(self.time(), kt, f);
        self.fissure_jobs.push(job);
        // Its heave worked out while the dart goes in (see `prime_blast`;
        // as `fissure_work` sets it off).
        if !super::sapper::prime_off() {
            self.prime_blast(tip, kt, Charge::Fissure, d, 1);
        }
    }

    /// A fracker's tentacles going off (units/rig_fracker.rs): the fissure
    /// charge's detonation, from now, run along `f` (laid by
    /// `Fissures::sideways` from `seed`, `ground`, `n` and `depth`, the
    /// numbers the screen is given to build the same), the rock blown open
    /// and loosened only within `band` m of them and no harder than
    /// `hardest`, `kt` the charge it was given (the fracker's, a quarry's: the
    /// accuracy critic, 28 Dec). Its rock is crushed where it lies, never blown
    /// open as gas, and no vent pools go off (see `fissure_carve`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fissure_lay(&mut self, f: Fissures, seed: u64, ground: [f32; FISSURE_GROUND_N], n: usize, depth: f32, hardest: u8, band: f64, kt: f64) {
        let reach = f.reach;
        // (As if its dart had gone in FISSURE_DET_S ago: it goes off at the
        // next tick, and the screen draws it from there.)
        let born = self.time() - FISSURE_DET_S;
        // The cells round its fissures (and branches; not the hairlines).
        let mut cells = std::collections::HashSet::new();
        let r = band.max(1.0);
        let ri = r.ceil() as i64;
        for (i, path) in f.paths.iter().enumerate() {
            if f.levels[i] >= 2 {
                continue;
            }
            for w in path.windows(2) {
                let ((a, _), (b, _)) = (w[0], w[1]);
                let steps = ((b.0 - a.0).hypot(b.1 - a.1) / 0.7).ceil().max(1.0) as usize;
                for k in 0..=steps {
                    let t = k as f64 / steps as f64;
                    let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    let c = cell_of(p);
                    for dy in -ri..=ri {
                        for dx in -ri..=ri {
                            if ((dx * dx + dy * dy) as f64) <= r * r {
                                cells.insert((c.0 + dx, c.1 + dy));
                            }
                        }
                    }
                }
            }
        }
        self.booms.push(Boom {
            impact: [FISSURE_SIDEWAYS, n as f32, depth, 0.0],
            hole_x: 0.0,
            cavity_m: 0.0,
            pull: 0.0,
            x: f.tip.0,
            y: f.tip.1,
            size_m: (2.0 * reach) as f32,
            buried: true,
            t: born,
            shock_mps: f.det_mps() as f32,
            t_surface: 0.0,
            t_vent: 0.0,
            depth_m: (FISSURE_TIP * reach) as f32,
            nuclear: false,
            charge: Charge::Fissure,
            glow_m: 0.0,
            fireball_m: 0.0,
            fireball_s: 0.0,
            air_x: 0.0,
            air_y: 0.0,
            air_t: 0.0,
            air_m: 0.0,
            air_front: Default::default(),
            spall_m: 0.0,
            dome_mps: 0.0,
            hole_m: [0.0; 2],
            fissure_m: reach,
            seed,
            fissure_ground: ground,
        });
        let mut job = FissureJob::new(born, kt, f);
        job.band = Some(cells);
        job.hardest = hardest;
        self.fissure_jobs.push(job);
    }

    /// The fissure charges going on, every tick.
    pub(super) fn fissures_advance(&mut self) {
        if self.fissure_jobs.is_empty() {
            return;
        }
        let now = self.time() + self.eco.tick_s;
        let mut jobs = std::mem::take(&mut self.fissure_jobs);
        let mut budget = FISSURE_BUDGET;
        let mut loosen = LOOSEN_BUDGET;
        let mut let_go = false;
        for j in jobs.iter_mut() {
            let q = crate::swarm::clock();
            j.parts = [0.0; 3];
            self.fissure_work(j, now, &mut budget, &mut loosen);
            let took = crate::swarm::clock() - q;
            if super::sapper::blast_log() && took > 0.05 {
                eprintln!("blast log: slow fissure work at {:.1} s after it went off: {:.0} ms (carve {:.0}, loosen {:.0}, cave {:.0})", now - j.born - FISSURE_DET_S, took * 1e3, j.parts[0] * 1e3, j.parts[1] * 1e3, j.parts[2] * 1e3);
            }
            // Its cracks all caved in: the loose rubble over and round them
            // settles from now on, as the ground over them sinks (held
            // until its loosening had reached its edge, the ground over a
            // 100 Mt charge slumped some 20 s after its cracks had caved
            // in; Benjamin, 2 Dec: the tunnels collapsing and the surface
            // slumping should be one).
            if !j.let_go && j.stage != Stage::Wait && j.carve_done && j.caves.is_empty() {
                j.let_go = true;
                let_go = true;
                self.fissure_settle(j);
            }
            if super::sapper::blast_log() && j.stage != Stage::Wait {
                let t = now - j.born - FISSURE_DET_S;
                let det_end = j.f.longest() / j.f.det_mps();
                let held = self.fissure_held.len();
                let mut told = j.told;
                let mut tell = |bit: u32, on: bool, what: String| {
                    if on && told & (1 << bit) == 0 {
                        told |= 1 << bit;
                        eprintln!("blast log: fissure stage at {t:.2} s after it went off: {what}");
                    }
                };
                let (made, of) = j.prep.as_ref().map_or((0, 0), |g| g.count());
                let prepped = format!("{made} of {of} leaves of its ground made during the dart ({:.0} ms)", j.prep_s * 1e3);
                tell(0, true, format!("detonation runs {:.2} s; {prepped}", det_end));
                tell(1, j.carve_done, "cracks all blown open".into());
                tell(6, j.let_go, format!("its rubble let go: {held} held cells settle, {} settling, {} pouring", self.settling.len(), self.pour.len()));
                tell(2, j.carve_done && j.caves.is_empty(), "cracks all caved in".into());
                tell(3, j.shell >= j.shells, "rock all loosened".into());
                tell(4, j.stage == Stage::Slump, format!("slump: loose rubble let settle ({held} cells held till now)"));
                let fin = j.finished();
                tell(5, fin, "finished".into());
                j.told = told;
            }
        }
        let n = jobs.len();
        jobs.retain(|j| !j.finished());
        // The ground they are still to slump: no chunks are broken free
        // there meanwhile (see `Bodies::set_holds`).
        let holds = jobs.iter().filter(|j| j.stage != Stage::Wait).map(|j| (j.f.tip, j.f.reach * FISSURE_LOOSE * FISSURE_CRACK + 4.0)).collect();
        self.bodies.set_holds(holds);
        let finished = jobs.len() < n;
        jobs.append(&mut self.fissure_jobs);
        self.fissure_jobs = jobs;
        // Loose cells held for a slump now done settle (any still in ground
        // another charge is to slump are held again).
        if (finished || let_go) && !self.fissure_held.is_empty() {
            let held = std::mem::take(&mut self.fissure_held);
            for &c in held.iter() {
                self.settling.insert(c);
            }
        }
    }

    /// Whether cell `c` is in ground a fissure charge is still to slump
    /// (from its going off to its slump's end): out to its loosened edge,
    /// and a little past.
    pub(super) fn fissure_holds(&self, c: (i64, i64)) -> bool {
        if self.fissure_jobs.is_empty() {
            return false;
        }
        let p = mid(c);
        self.fissure_jobs.iter().any(|j| j.stage != Stage::Wait && !j.let_go && (p.0 - j.f.tip.0).hypot(p.1 - j.f.tip.1) < j.f.reach * FISSURE_LOOSE * FISSURE_CRACK + 4.0)
    }

    /// Every fissure charge finished at once (before a save: see
    /// `finish_blasts`): any still to go off goes off now.
    pub(super) fn fissures_finish(&mut self) {
        let mut jobs = std::mem::take(&mut self.fissure_jobs);
        for j in jobs.iter_mut() {
            let (mut budget, mut loosen) = (u64::MAX, u64::MAX);
            self.fissure_work(j, f64::INFINITY, &mut budget, &mut loosen);
        }
        self.fissure_jobs.clear();
    }

    /// From when its dart goes in, the ground a fissure charge will loosen is
    /// made cell by cell (`World::prepare_leaves`), nearest the dart first,
    /// a slice a tick: as long as the game's countdown work may take
    /// (`Sim::prime_time_s`; in the simulation alone, FISSURE_PREP_LEAVES
    /// leaves a tick). The world is the same, only built sooner: what was
    /// most of the loosening's cost is mostly done before it goes off, and
    /// the loosening goes no further out than the ground made (made as it was
    /// loosened, a 1 Gt charge's ground came in lumps of hundreds of leaves
    /// a tick). (Made all at once during the dart, it put the game 3 s
    /// behind: 1 Dec.)
    fn fissure_prep(&mut self, j: &mut FissureJob, all: bool) {
        let out = j.f.reach * FISSURE_LOOSE * 1.1 * FISSURE_CRACK;
        let mut g = j.prep.take().unwrap_or_else(|| super::sapper::GroundPrep::disc(&self.world, j.f.tip, out));
        // (Once it has gone off, a third of the countdown's time: its
        // loosening and the ground settling share the tick with it. At half,
        // a 1 Gt charge's loosening was done in 25 s, not 36, but the game
        // ran 10 s behind real time, not 8.)
        let most = self.prime_time_s.map(|m| if j.stage == Stage::Wait { m } else { 0.3 * m });
        let was = g.secs;
        self.ground_prep(&mut g, most, all);
        j.prep_s += g.secs - was;
        j.prep = Some(g);
    }

    /// How far out from the dart its ground has all been made (m: see
    /// `fissure_prep`).
    fn prepped_to(j: &FissureJob) -> f64 {
        j.prep.as_ref().map_or(0.0, |g| g.made_to())
    }

    /// One fissure charge's work up to `now` (game s), while `budget` lasts.
    fn fissure_work(&mut self, j: &mut FissureJob, now: f64, budget: &mut u64, loosen: &mut u64) {
        let age = now - j.born;
        if j.stage == Stage::Wait {
            if age < FISSURE_DET_S {
                self.fissure_prep(j, false);
                return;
            }
            // It goes off: a blast with no crater or rays of its own, whose
            // ground heaves (see `blast_start`).
            let (tip, kt, d) = (j.f.tip, j.kt, FISSURE_TIP * j.f.reach);
            self.blast_start(tip, kt, 0.0, Charge::Fissure, &[], 0.0, Some(d));
            j.stage = Stage::Run;
        }
        // A vent's pool goes off as the detonation gets to it: a charge of
        // its own on the ground (see FISSURE_POOL_KT), nearest the dart
        // first.
        if j.band.is_some() {
            // (A fracker's: no explosive spills out at a vent to pool.)
            j.pools = j.f.vents.len();
        } else if j.stage != Stage::Wait {
            let front = (age - FISSURE_DET_S) * j.f.det_mps();
            let mut vents: Vec<(f64, (f64, f64))> = j.f.vents.iter().map(|v| (v.2, v.1)).collect();
            vents.sort_by(|a, b| a.0.total_cmp(&b.0));
            while j.pools < vents.len() && vents[j.pools].0 <= front {
                let at = vents[j.pools].1;
                j.pools += 1;
                self.blast_start(at, j.kt * FISSURE_POOL_KT, 0.0, Charge::Conventional, &[], 0.0, Some(0.0));
            }
        }
        if j.stage == Stage::Run {
            let front = (age - FISSURE_DET_S) * j.f.det_mps();
            j.age = age;
            let q0 = crate::swarm::clock();
            self.fissure_carve(j, front, budget);
            let q1 = crate::swarm::clock();
            self.fissure_prep(j, age.is_infinite());
            let front_made = front.min(Self::prepped_to(j));
            self.fissure_loosen(j, front_made, loosen);
            let q2 = crate::swarm::clock();
            j.parts = [q1 - q0, q2 - q1, 0.0];
            // The rock over each stretch blown open caves in a moment after
            // the detonation has passed it (its gas spent): the fissures
            // are where the ground collapses, in the order they went off.
            if FISSURE_CAVE {
                let mut due = Vec::new();
                while j.caves.front().is_some_and(|c| c.0 <= age) {
                    due.push(j.caves.pop_front().unwrap().1);
                }
                if !due.is_empty() {
                    let up = j.up;
                    let q = crate::swarm::clock();
                    let n = self.cave_in(&mut due, up);
                    j.parts[2] = crate::swarm::clock() - q;
                    *budget = budget.saturating_sub(n as u64 * WORK_SHIFT_FISSURE);
                }
            }
            let settled = FISSURE_DET_S + j.f.longest() / j.f.det_mps() + FISSURE_SLUMP_AFTER;
            // (Closing the room, it needn't wait for the loosening out to the
            // edge: the slump loosens the rock it brings down itself, and
            // the loosening goes on meanwhile, below.)
            if !(j.carve_done && (j.shell >= j.shells || (FISSURE_CAVE && FISSURE_CLOSE)) && age >= settled && j.pools >= j.f.vents.len() && j.caves.is_empty()) {
                return;
            }
            // Caved in, the room left in the rubble (its pores, and under
            // the rock jammed in blocks) is closed: spread out sideways and
            // the ground over it sinking as one trough, shown falling (below)
            // once the caved rock has all come down. Left, the cracks of a
            // big charge stayed a black web of gaps in the rubble for good
            // (1 Dec). Cells only move: no matter is made or lost.
            // (Once the caved rock has come down: the pour empty, or a few
            // seconds on, whatever else is pouring.)
            if FISSURE_CAVE && FISSURE_CLOSE && !self.pour.is_empty() && age < settled + FISSURE_CLOSE_WAIT_S {
                return;
            }
            if FISSURE_CAVE && !FISSURE_CLOSE {
                // Caved in: no slump of the whole after it (the ground over
                // the fissures has sunk into them; the loose rubble round
                // them settles as any does).
                j.stage = Stage::Slump;
                j.pass = FISSURE_SLUMP_STEPS;
                j.col = 0;
                j.moved = 0;
                self.fissure_settle(j);
                return;
            }
            // Nor while a blast over it is still going on (its own heave,
            // its vents' pools going off): their craters hold the ground
            // they lift in place a while, and the ground sank out from under
            // it, left hanging in the air (29 Nov).
            if self.blasts_near(j.f.tip, j.f.reach * 1.2) {
                return;
            }
            // The room blown open is spread out sideways first, a share a
            // tick, so the ground over it sinks as a smooth bowl (see
            // `fissure_spread_plan`).
            j.stage = Stage::Spread;
            // (The room a cave-in left has moved up into the rubble over the
            // crack, as far as the rock caved: CAVE_BULK times the crack's
            // height. Each column is looked up that far; to the crack's top
            // only, the room was never found and stayed open.)
            if FISSURE_CAVE && FISSURE_CLOSE {
                let uu = j.uu;
                for e in j.cols.values_mut() {
                    e.1 += 3 * (e.1 - e.0) + 64 * uu;
                }
            }
            j.order = j.cols.keys().copied().collect();
            j.order.sort_unstable();
            // (Caved in, each column closes the room under it alone: the
            // ground sinks over the cracks, where they caved, not as one
            // bowl. Spread out first, a share a tick, it showed for seconds
            // as the room scattered into speckles along the rows.)
            j.spread = if FISSURE_CAVE && FISSURE_CLOSE { None } else { Some(Box::new(self.fissure_spread_plan(j))) };
        }
        // The loosening out to the edge goes on through the closing (on
        // its own budget).
        if j.stage != Stage::Run && j.shell < j.shells {
            self.fissure_prep(j, age.is_infinite());
            let front = ((age - FISSURE_DET_S) * j.f.det_mps()).min(Self::prepped_to(j));
            self.fissure_loosen(j, front, loosen);
        }
        if j.stage == Stage::Spread {
            if !self.fissure_spread_some(j, budget) {
                return;
            }
            j.spread = None;
            // How much room each column has now, and its lowest (where the
            // slump starts in it); columns with none are left be.
            let mut col = Vec::new();
            let mut order = Vec::new();
            for i in 0..j.order.len() {
                let id = j.order[i];
                self.fissure_column(j, id, &mut col);
                if let Some(e) = j.cols.get_mut(&id) {
                    e.2 = col.len() as i64;
                    if let Some(&(k, _)) = col.first() {
                        e.0 = k;
                        order.push(id);
                    }
                }
            }
            j.order = order;
            let most = j.cols.values().map(|c| c.2).max().unwrap_or(0);
            j.drop = ((most as f64 / FISSURE_SLUMP_STEPS as f64).ceil() as i64).max(1);
            j.stage = Stage::Slump;
            j.slump_at = age;
        }
        // The slump, a step every FISSURE_SLUMP_S / FISSURE_SLUMP_STEPS.
        while !j.done() && *budget > 0 {
            if j.col == 0 && age < j.slump_at + j.pass as f64 * FISSURE_SLUMP_S / FISSURE_SLUMP_STEPS as f64 {
                return;
            }
            if j.col == 0 {
                j.moved = 0;
            }
            self.fissure_slump(j, budget);
            if j.col >= j.order.len() {
                j.col = 0;
                j.pass += 1;
                if j.done() {
                    self.fissure_settle(j);
                } else if j.pass > FISSURE_SLUMP_STEPS + 6 {
                    // (Something kept moving: enough.)
                    self.fissure_settle(j);
                    j.moved = 0;
                    j.pass = FISSURE_SLUMP_STEPS;
                }
            }
        }
    }

    /// The fissures blown open up to `front` m along them from the dart: the
    /// rock in them is lost as gas.
    fn fissure_carve(&mut self, j: &mut FissureJob, front: f64, budget: &mut u64) {
        if j.carve_done {
            return;
        }
        // (A fracker's: a chemical charge turns next to none of its rock to gas; it is crushed
        // where it lies, in its band: the accuracy critic, 28 Dec.)
        if j.band.is_some() {
            j.carve_done = true;
            return;
        }
        let half = j.f.wide * 0.5;
        let reach = (half + 0.5).ceil() as i64;
        let mut all = true;
        for i in 0..j.f.paths.len() {
            let path = j.f.paths[i].clone();
            let (s0, s1) = (path[0].1, path[path.len() - 1].1);
            if j.f.levels[i] >= 2 {
                j.carved[i] = s1 + 1.0;
                continue;
            }
            let mut s = j.carved[i].max(s0);
            let to = front.min(s1);
            while s <= to && *budget > 0 {
                // Where along it `s` m is.
                let k = path.partition_point(|q| q.1 <= s).clamp(1, path.len() - 1);
                let ((a, sa), (b, sb)) = (path[k - 1], path[k]);
                let f = ((s - sa) / (sb - sa).max(1e-9)).clamp(0.0, 1.0);
                let p = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                let c = cell_of(p);
                let mut work = 1u64;
                let run = crate::noise::unit(crate::noise::hash(i as u64, (s / FISSURE_OPEN_RUN_M) as i64, 11, 0x0FE7));
                if run >= FISSURE_OPEN_SHARE {
                    *budget = budget.saturating_sub(work);
                    s += 0.5;
                    continue;
                }
                for dy in -reach..=reach {
                    for dx in -reach..=reach {
                        let q = (c.0 + dx, c.1 + dy);
                        let m = mid(q);
                        if (m.0 - p.0).hypot(m.1 - p.1) > half.max(0.5) && (dx, dy) != (0, 0) {
                            continue;
                        }
                        work += WORK_LOOK_FISSURE;
                        // (A fracker's tentacles leave rock harder than they take.)
                        if j.hardest < u8::MAX && self.world.planet.mats.get(self.world.material(q.0, q.1)).hardness > j.hardest {
                            continue;
                        }
                        if self.fissure_open(q) {
                            j.note(q, true);
                            let due = j.age + FISSURE_CAVE_S + 0.2 * crate::noise::unit(crate::noise::hash(q.0 as u64, q.1, i as i64, 0xCA4E));
                            j.caves.push_back((due, q));
                        }
                    }
                }
                *budget = budget.saturating_sub(work);
                s += 0.5;
            }
            j.carved[i] = s;
            if s <= s1 {
                all = false;
            }
        }
        j.carve_done = all;
    }

    /// One cell of a fissure blown open: its rock lost as gas (not water or
    /// magma, nor a plant's roots). Whether it was.
    fn fissure_open(&mut self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM || self.units.is_flora.get(m as usize).copied().unwrap_or(false) || !matches!(self.world.planet.mats.get(m).state, State::Solid | State::Powder) {
            return false;
        }
        if self.world.vent_cell(c.0, c.1).is_none() {
            return false;
        }
        self.cell_mined(c);
        self.progress.remove(&c);
        self.reserved.remove(&c);
        self.units.dope.remove(&c);
        self.open_cell(c);
        true
    }

    /// The rock round the dart loosened to rubble out to the ragged edge
    /// (and cracked a little further), a shell at a time out to as far as
    /// the detonation has got (`front`, m along the fissures: never nearer
    /// in a straight line).
    fn fissure_loosen(&mut self, j: &mut FissureJob, front: f64, budget: &mut u64) {
        let t0 = crate::swarm::clock();
        let mut cells = std::mem::take(&mut j.cells);
        let before = j.shell;
        // The shells the detonation has passed, as many as the budget
        // allows, taken together: what each cell comes to is decided on all
        // cores, then written in order (a shell at a time, every cell
        // decided and written one by one, a 100 Mt charge's loosening took
        // 23 s to reach its edge, its detonation one: 2 Dec).
        cells.clear();
        let mut shell = Vec::new();
        let mut work = 0u64;
        while j.shell < j.shells && work < *budget && (j.shell as f64) * FISSURE_SHELL_M < front {
            let lo = j.shell as f64 * FISSURE_SHELL_M;
            shell_cells(&mut shell, j.f.tip, lo, lo + FISSURE_SHELL_M, None);
            work += shell.len() as u64;
            cells.extend_from_slice(&shell);
            j.shell += 1;
        }
        *budget = budget.saturating_sub(work);
        if cells.is_empty() {
            j.cells = cells;
            return;
        }
        use rayon::prelude::*;
        // (Inside the cracked edge: the rest is left be.)
        let jr: &FissureJob = j;
        let tip = jr.f.tip;
        let near: Vec<((i64, i64), bool)> = cells
            .par_iter()
            .with_min_len(4096)
            .filter_map(|&c| {
                let p = mid(c);
                let d = (p.0 - tip.0).hypot(p.1 - tip.1);
                let edge = jr.loose_r(p);
                // (A fracker's: only round its tentacles.)
                if jr.band.as_ref().is_some_and(|b| !b.contains(&c)) {
                    return None;
                }
                (d <= edge * FISSURE_CRACK).then_some((c, d <= edge))
            })
            .collect();
        // (Its ground is made by now, ahead of it: see `fissure_prep`. Any
        // left over, made here, the same.)
        {
            let q = crate::swarm::clock();
            let only: Vec<(i64, i64)> = near.iter().map(|n| n.0).collect();
            self.world.prepare_leaves(&only);
            j.prep_s += crate::swarm::clock() - q;
        }
        // What each comes to: 0 left be, 1 cracked, 2 loosened (plants and
        // their roots too, inside the edge: torn up with the ground they
        // grew in, and coming down with it; left whole, roots held the
        // ground over them up in the air when what was under them slumped;
        // Benjamin, 29 Nov).
        let me: &Sim = self;
        let hardest = j.hardest;
        let what: Vec<u8> = near
            .par_iter()
            .with_min_len(4096)
            .map(|&(c, inside)| {
                let m = me.world.material(c.0, c.1);
                let flora = me.units.is_flora.get(m as usize).copied().unwrap_or(false);
                if m == VACUUM || (!flora && !matches!(me.world.planet.mats.get(m).state, State::Solid | State::Powder)) || (flora && !inside) {
                    0
                } else if inside && (hardest == u8::MAX || me.world.planet.mats.get(m).hardness <= hardest) {
                    2
                } else {
                    1
                }
            })
            .collect();
        // Each column's lowest and highest cell loosened (see `note`), put
        // together on all cores too.
        let (perp, upv) = (j.perp, j.up);
        let spans: HashMap<i64, (i64, i64)> = near
            .par_iter()
            .zip(what.par_iter())
            .with_min_len(4096)
            .fold(HashMap::new, |mut m: HashMap<i64, (i64, i64)>, (&(c, _), &k)| {
                if k >= 2 {
                    let (col, h) = (c.0 * perp.0 + c.1 * perp.1, c.0 * upv.0 + c.1 * upv.1);
                    let e = m.entry(col).or_insert((h, h));
                    e.0 = e.0.min(h);
                    e.1 = e.1.max(h);
                }
                m
            })
            .reduce(HashMap::new, |mut a, b| {
                for (col, (lo, hi)) in b {
                    let e = a.entry(col).or_insert((lo, hi));
                    e.0 = e.0.min(lo);
                    e.1 = e.1.max(hi);
                }
                a
            });
        for (col, (lo, hi)) in spans {
            let e = j.cols.entry(col).or_insert((lo, hi, 0));
            e.0 = e.0.min(lo);
            e.1 = e.1.max(hi);
        }
        let mut loosened = Vec::new();
        for (&(c, _), &k) in near.iter().zip(&what) {
            match k {
                1 => {
                    if !self.loose.contains(&c) && self.fractured.insert(c) {
                        self.units.cracked += 1;
                    }
                }
                2 => loosened.push(c),
                _ => {}
            }
        }
        let worked = loosened.len() as u64;
        let mut looks = Vec::new();
        self.loose.insert_all(&loosened, &mut looks);
        self.fractured.remove_all(&looks);
        self.world.set_looks(&looks, Look::RUBBLE);
        *budget = budget.saturating_sub(worked * WORK_SHIFT_FISSURE);
        j.loosen_s += crate::swarm::clock() - t0;
        j.loosen_ticks += 1;
        if before < j.shells && j.shell >= j.shells && super::sapper::blast_log() {
            eprintln!("blast log: fissure charge's rock all loosened {:.1} s after it went off ({} rings; {:.0} ms in {} ticks, {:.0} ms of it making its ground)", front / j.f.det_mps(), j.shells, j.loosen_s * 1e3, j.loosen_ticks, j.prep_s * 1e3);
        }
        j.cells = cells;
    }

    /// Whether cell `c` (holding `m`) comes down in a slump: loose rubble
    /// (not melt), sand, soil and liquid, plants (torn up, loose, by this)
    /// and rock set since the loosening. Rock that held, cracked but
    /// standing, doesn't.
    fn slumps(&mut self, j: &FissureJob, c: (i64, i64), m: MatId) -> bool {
        if m == VACUUM {
            return false;
        }
        if self.loose.contains(&c) {
            // (Melt stays, to cool where it is; glass, a crater's fused
            // lining, comes down with the rest. Looks are read only with
            // melt about: a fifth of a slump's time.)
            return self.melt.is_empty() || self.world.look(c.0, c.1) != Look::MELT;
        }
        let mat = self.world.planet.mats.get(m);
        if matches!(mat.state, State::Powder | State::Liquid) {
            return true;
        }
        if self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
            return self.loose.insert(c);
        }
        // Rock inside the loosened edge that isn't loose has set since (lava
        // that ran in and froze to a crust): it breaks up and comes down
        // with the rest (left whole, it held open room under it, and the
        // ground round it sank past it).
        let p = mid(c);
        if mat.state == State::Solid && (p.0 - j.f.tip.0).hypot(p.1 - j.f.tip.1) < j.loose_r(p) {
            self.loose.insert(c);
            self.world.set_look(c.0, c.1, Look::RUBBLE);
            return true;
        }
        false
    }

    /// A column's open cells under loose ground, bottom first: how far up
    /// each is, and how far under the top of the loose ground over it
    /// (cells). Open cells under ground that isn't loose (rock that held,
    /// cracked but standing) stay as they are. A plant met on the way up is
    /// torn up, loose, and comes down with the ground.
    fn fissure_column(&mut self, j: &FissureJob, id: i64, out: &mut Vec<(i64, i64)>) {
        out.clear();
        let (lo, hi, _) = j.cols[&id];
        let mut pend: Vec<i64> = Vec::new();
        let mut k = lo;
        let mut top = lo;
        loop {
            let c = j.cell_at(id, k);
            let m = self.world.material(c.0, c.1);
            if m == VACUUM {
                if k > hi {
                    break;
                }
                pend.push(k);
            } else if self.slumps(j, c, m) {
                top = k;
                out.extend(pend.drain(..).map(|p| (p, 0)));
            } else {
                pend.clear();
                out.clear();
                top = k;
            }
            k += j.uu;
        }
        for o in out.iter_mut() {
            o.1 = (top - o.0) / j.uu;
        }
    }

    /// The fissures' room spread out sideways before the ground slumps into
    /// it, along each row: a run of open cells across a row (a fissure
    /// crossing it) spread over a bell curve FISSURE_DRAW times its depth
    /// under the top of the loose ground either way (one standard
    /// deviation), its cells evenly over the curve (not at random: a roll
    /// of the dice per cell left columns side by side with very different
    /// room under them, and the ground craggy), the rubble between shifted a
    /// cell along to close up behind each. As real ground over a mined-out
    /// seam or a tunnel: the room works its way up, spreading out, and the
    /// ground over it sinks in a smooth trough, as wide as about a third of
    /// its depth either side (Peck 1969; Litwiniszyn's stochastic medium).
    /// Straight up, each column sank by the room under it alone, and a
    /// fissure charge left the ground craggy, its beds torn into spikes
    /// (Benjamin, 29 Nov). Underground, a cell along: unseen. Matter moves,
    /// none is made or lost.
    fn fissure_spread_plan(&mut self, j: &FissureJob) -> SpreadPlan {
        // The open cells under loose ground, by row: (column, depth).
        let mut rows: HashMap<i64, Vec<(i64, i64)>> = HashMap::new();
        let mut col = Vec::new();
        for i in 0..j.order.len() {
            let id = j.order[i];
            self.fissure_column(j, id, &mut col);
            for &(k, z) in &col {
                rows.entry(k).or_default().push((id, z));
            }
        }
        let seed = hash(j.f.tip.0.to_bits(), j.f.tip.1.to_bits() as i64, rows.len() as i64, 0x5B1D);
        let uu = j.uu;
        if rows.is_empty() {
            return SpreadPlan { rows: Vec::new(), room: Vec::new(), x0: 0, w: 0, kmin: 0, seed, next: 0 };
        }
        // How much room each column is to get, band by band of depth: the
        // room in the band spread over each cell's bell curve (and only
        // over columns of loosened ground), rounded to whole cells with the
        // remainders carried along so none is lost. Then each row's open
        // cells go to the columns with room still to fill nearest where
        // their curves put them: so columns side by side end up with as
        // much room as the curves give them (placed at random, or each row
        // on its own, they got a few cells more or less, and the ground's
        // beds came out hairy).
        let (mut xmin, mut xmax, mut zmax, mut kmin) = (i64::MAX, i64::MIN, 0i64, i64::MAX);
        for (&k, v) in &rows {
            kmin = kmin.min(k / uu);
            for &(id, z) in v {
                xmin = xmin.min(id / uu);
                xmax = xmax.max(id / uu);
                zmax = zmax.max(z);
            }
        }
        let pad = (2.5 * FISSURE_DRAW * zmax as f64).ceil() as i64 + 2;
        let x0 = xmin - pad;
        let w = (xmax - xmin + 2 * pad + 1) as usize;
        let ground: Vec<bool> = (0..w).map(|i| j.cols.contains_key(&((x0 + i as i64) * uu))).collect();
        let band_of = |k: i64| ((k / uu - kmin) / SPREAD_BAND) as usize;
        let nb = rows.keys().map(|&k| band_of(k)).max().unwrap_or(0) + 1;
        let mut room: Vec<Vec<i64>> = vec![Vec::new(); nb];
        for (b, r) in room.iter_mut().enumerate() {
            // (Curves alike in width added up first, then each sum blurred
            // once: three box blurs make a bell curve.)
            // (In order of width: summed in a hash map's order, which differs
            // from one run of the program to the next, the last bit of each
            // sum could differ and tip a rounding below: a replay hazard.)
            let mut by_sd: std::collections::BTreeMap<i64, Vec<f64>> = std::collections::BTreeMap::new();
            let mut n = 0usize;
            for (&k, v) in &rows {
                if band_of(k) != b {
                    continue;
                }
                for &(id, z) in v {
                    let sd = (FISSURE_DRAW * z as f64 / SPREAD_SD_STEP).round() as i64;
                    by_sd.entry(sd).or_insert_with(|| vec![0.0; w])[(id / uu - x0) as usize] += 1.0;
                    n += 1;
                }
            }
            let mut d = vec![0.0f64; w];
            for (sd, mut h) in by_sd {
                let sigma = sd as f64 * SPREAD_SD_STEP;
                if sigma >= 1.0 {
                    let wide = ((4.0 * sigma * sigma + 1.0).sqrt().round() as usize).max(1);
                    for _ in 0..3 {
                        box_blur(&mut h, wide);
                    }
                }
                for i in 0..w {
                    d[i] += h[i];
                }
            }
            let mut sum = 0.0;
            for i in 0..w {
                if !ground[i] {
                    d[i] = 0.0;
                }
                sum += d[i];
            }
            *r = vec![0; w];
            if sum <= 0.0 {
                continue;
            }
            let scale = n as f64 / sum;
            let mut carry = 0.0;
            let mut given = 0i64;
            for i in 0..w {
                let want = d[i] * scale + carry;
                let g = want.round().max(0.0);
                carry = want - g;
                r[i] = g as i64;
                given += g as i64;
            }
            // (Round-off: what is over or short, at the fullest column.)
            if given != n as i64 {
                if let Some((i, _)) = d.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)) {
                    r[i] = (r[i] + n as i64 - given).max(0);
                }
            }
        }
        // The rows, in an order that takes turns through each band's
        // depths (the first rows don't take all the room near them).
        let mut keys: Vec<i64> = rows.keys().copied().collect();
        keys.sort_unstable_by(|a, b| ((*a as f64) * 0.618_033_988_749_895).fract().total_cmp(&((*b as f64) * 0.618_033_988_749_895).fract()));
        let rows = keys
            .into_iter()
            .map(|k| {
                let mut v = rows.remove(&k).unwrap();
                v.sort_unstable();
                (k, v)
            })
            .collect();
        SpreadPlan { rows, room, x0, w, kmin, seed, next: 0 }
    }

    /// The spread (see `fissure_spread_plan`), a share: rows done until
    /// `budget` runs out (and at most SPREAD_PER_TICK cells moved). Whether
    /// it is all done.
    fn fissure_spread_some(&mut self, j: &mut FissureJob, budget: &mut u64) -> bool {
        let Some(mut plan) = j.spread.take() else { return true };
        let uu = j.uu;
        let (x0, w, kmin, seed) = (plan.x0, plan.w, plan.kmin, plan.seed);
        let band_of = |k: i64| ((k / uu - kmin) / SPREAD_BAND) as usize;
        let mut run = Vec::new();
        let mut moved_n = 0usize;
        let mut want: Vec<i64> = Vec::new();
        while plan.next < plan.rows.len() && *budget > 0 && moved_n < SPREAD_PER_TICK {
            let (k, v) = std::mem::take(&mut plan.rows[plan.next]);
            plan.next += 1;
            let r = &mut plan.room[band_of(k)];
            // Where each would go on its own: a run of side-by-side open
            // cells (a fissure crossing the row) over its curve at even
            // steps; then, in order, each to the nearest column with room
            // left, past the last (so none passes another on the way).
            want.clear();
            let mut i = 0;
            while i < v.len() {
                let mut e = i + 1;
                while e < v.len() && v[e].0 == v[e - 1].0 + uu {
                    e += 1;
                }
                let n = e - i;
                let u = crate::noise::unit(hash(seed, k, v[i].0, 0));
                let mid = (v[i].0 + v[e - 1].0) as f64 / (2 * uu) as f64;
                for (t, &(_, z)) in v[i..e].iter().enumerate() {
                    let q = ((t as f64 + u) / n as f64).clamp(0.01, 0.99);
                    want.push((mid + FISSURE_DRAW * z as f64 * normal_quantile(q)).round() as i64);
                }
                i = e;
            }
            want.sort_unstable();
            let mut prev = i64::MIN;
            for x in 0..want.len() {
                let t = want[x].max(prev.saturating_add(1));
                let lo = prev.saturating_add(1);
                let reach = (2.5 * FISSURE_DRAW * v[x].1 as f64) as i64 + 4;
                let mut got = None;
                for dd in 0..=reach {
                    for c in [t + dd, t - dd] {
                        if c < lo || c < x0 || c >= x0 + w as i64 {
                            continue;
                        }
                        if r[(c - x0) as usize] > 0 {
                            got = Some(c);
                            break;
                        }
                    }
                    if got.is_some() {
                        break;
                    }
                }
                let c = got.unwrap_or(t);
                if got.is_some() {
                    r[(c - x0) as usize] -= 1;
                }
                want[x] = c;
                prev = c;
            }
            // Those going one way from the far end first, the others from
            // the near end (so the way along is never through another).
            let order: Vec<usize> = (0..v.len()).rev().filter(|&x| want[x] * uu > v[x].0).chain((0..v.len()).filter(|&x| want[x] * uu < v[x].0)).collect();
            for x in order {
                let (id, _) = v[x];
                let o = want[x] - id / uu;
                let c = j.cell_at(id, k);
                if o == 0 || self.world.material(c.0, c.1) != VACUUM {
                    continue;
                }
                let s = o.signum();
                run.clear();
                for t in 1..=o.abs() {
                    let q = j.cell_at(id + s * t * uu, k);
                    let qm = self.world.material(q.0, q.1);
                    if qm == VACUUM || !self.slumps(j, q, qm) {
                        break;
                    }
                    run.push(q);
                }
                if run.is_empty() {
                    continue;
                }
                // (Each cell of the row into the one before it, toward where
                // the open cell was: it ends at the far end.)
                let down = (-s * j.perp.0, -s * j.perp.1);
                moved_n += self.shift_run(&run, down, 1, None);
                *budget = budget.saturating_sub(WORK_LOOK_FISSURE + run.len() as u64 * WORK_SHIFT_FISSURE);
                let end = run[run.len() - 1];
                j.note(end, true);
            }
        }
        let done = plan.next >= plan.rows.len();
        j.spread = Some(plan);
        done
    }

    /// One step of the slump, every column at once (a step spread over
    /// ticks, column by column, showed as a seam across the screen between
    /// ground sunk and not yet): in each, the top `drop` of the open cells
    /// under its loose ground close up, the ground over each sinking by as
    /// many as close under it. So the ground sinks into the room under it,
    /// `drop` cells a step, from the top down (the deeper room's turn comes
    /// in later steps: closed from the bottom up, every open cell moved up
    /// every step, a million cells' worth of changes to tell the swarm and
    /// the sand a step; 29 Nov).
    fn fissure_slump(&mut self, j: &mut FissureJob, budget: &mut u64) {
        let down = (-j.up.0, -j.up.1);
        let uu = j.uu;
        let mut work = 0u64;
        let mut voids: Vec<i64> = Vec::new();
        let mut cells: Vec<(i64, i64)> = Vec::new();
        let mut marks: Vec<bool> = Vec::new();
        let mut changes = Vec::new();
        // (A share of the columns a tick, SLUMP_TICK_WORK's worth: on
        // screen it is shown falling into place anyway; all of a 7 Mt
        // charge's at once was a 225 ms tick.)
        while j.col < j.order.len() && work < SLUMP_TICK_WORK {
            let id = j.order[j.col];
            j.col += 1;
            let (lo, hi, _) = j.cols[&id];
            // The column's open cells under ground that slumps, and its top.
            voids.clear();
            let mut top = None;
            let mut k = lo;
            loop {
                let c = j.cell_at(id, k);
                let m = self.world.material(c.0, c.1);
                work += WORK_LOOK_FISSURE;
                if m == VACUUM {
                    if k > hi {
                        break;
                    }
                    voids.push(k);
                } else if self.slumps(j, c, m) {
                    top = Some(k);
                } else {
                    // (Rock that held, and melt: what is over it stands on
                    // it.)
                    voids.clear();
                    top = None;
                }
                k += uu;
            }
            let Some(top) = top else { continue };
            while voids.last().is_some_and(|&v| v > top) {
                voids.pop();
            }
            if voids.is_empty() {
                continue;
            }
            let q = (j.drop as usize).min(voids.len());
            let shut = &voids[voids.len() - q..];
            // What moves: every cell from the lowest open cell shut up to
            // the top, each down by how many shut under it.
            cells.clear();
            let mut kk = shut[0] + uu;
            while kk <= top {
                cells.push(j.cell_at(id, kk));
                kk += uu;
            }
            let look0 = self.world.look(cells[0].0, cells[0].1);
            let one_look = cells.iter().all(|c| self.world.material(c.0, c.1) == VACUUM || self.world.look(c.0, c.1) == look0);
            marks.clear();
            marks.extend(cells.iter().map(|c| self.loose.contains(c)));
            let all_loose = cells.iter().zip(&marks).all(|(c, &l)| l || self.world.material(c.0, c.1) == VACUUM);
            // Filled (the shut cells under the new top) and emptied (the
            // top's last cells, those not already open), and what was there.
            let filled: Vec<i64> = shut.iter().copied().filter(|&v| v <= top - q as i64 * uu).collect();
            let emptied: Vec<(i64, MatId)> = ((top - q as i64 * uu + uu)..=top)
                .step_by(uu as usize)
                .filter(|h| !shut.contains(h))
                .map(|h| {
                    let c = j.cell_at(id, h);
                    (h, self.world.material(c.0, c.1))
                })
                .collect();
            // Bottom first, a stretch between two shut cells at a time.
            let mut n = 0usize;
            for i in 0..q {
                let from = shut[i] + uu;
                let to_k = if i + 1 < q { shut[i + 1] - uu } else { top };
                if to_k < from {
                    continue;
                }
                let a = ((from - shut[0] - uu) / uu) as usize;
                let b = ((to_k - shut[0] - uu) / uu) as usize;
                let d = (i + 1) as i64;
                let seg = &cells[a..=b];
                let moved = self.world.shift_cells(seg, (down.0 * d, down.1 * d), !one_look);
                // (Shown falling there on screen: see `Pour::show_fall`.)
                let finals: Vec<((i64, i64), MatId)> = seg[..moved]
                    .iter()
                    .map(|&p| {
                        let t = (p.0 + down.0 * d, p.1 + down.1 * d);
                        (t, self.world.material(t.0, t.1))
                    })
                    .collect();
                self.pour.show_fall(finals, down, d as f64);
                for &p in &seg[..moved] {
                    let to = (p.0 + down.0 * d, p.1 + down.1 * d);
                    if let Some(u) = self.units.dope.remove(&p) {
                        self.units.dope.insert(to, u);
                    }
                    self.progress.remove(&p);
                    self.reserved.remove(&p);
                }
                n += moved;
                if moved < seg.len() {
                    break;
                }
            }
            j.moved += n as u64;
            work += n as u64 * WORK_SHIFT_FISSURE;
            // Loose marks: all loose, only the ends change (the shut cells
            // filled, the top emptied); else each cell's goes with it.
            if all_loose {
                for &h in &filled {
                    self.loose.insert(j.cell_at(id, h));
                }
                for &(h, _) in &emptied {
                    self.loose.remove(&j.cell_at(id, h));
                }
            } else {
                // (Each cell's new place: down by how many shut under it.)
                let mut gone = Vec::new();
                let mut came = Vec::new();
                for (x, &c) in cells.iter().enumerate() {
                    if !marks[x] {
                        continue;
                    }
                    let h = shut[0] + uu + x as i64 * uu;
                    let under = shut.iter().filter(|&&v| v < h).count() as i64;
                    gone.push(c);
                    came.push(j.cell_at(id, h - under * uu));
                }
                for c in &gone {
                    self.loose.remove(c);
                }
                for c in came {
                    self.loose.insert(c);
                }
            }
            if one_look {
                for &(h, _) in &emptied {
                    let c = j.cell_at(id, h);
                    self.world.set_look(c.0, c.1, 0);
                }
                for &h in &filled {
                    let c = j.cell_at(id, h);
                    self.world.set_look(c.0, c.1, look0);
                }
            }
            // Told: the cells filled and emptied, and the cells between on
            // the swarm's dig face (they hold what was over them now).
            changes.clear();
            for &h in &filled {
                let c = j.cell_at(id, h);
                self.sandbox.wake_around_filled(&self.world, c);
                changes.push(crate::sandbox::Change { cell: c, from: VACUUM, to: self.world.material(c.0, c.1) });
            }
            let mut fell = None;
            for &(h, was) in &emptied {
                let c = j.cell_at(id, h);
                self.sandbox.wake_around_filled(&self.world, c);
                changes.push(crate::sandbox::Change { cell: c, from: was, to: VACUUM });
                let b = (c.0 >> 6, c.1 >> 6);
                if fell != Some(b) {
                    self.bodies.ground_fell(c);
                    fell = Some(b);
                }
            }
            if !self.frontier.is_empty() {
                for &c in &cells {
                    if self.frontier.contains_key(&c) {
                        let m = self.world.material(c.0, c.1);
                        if m != VACUUM {
                            changes.push(crate::sandbox::Change { cell: c, from: m, to: m });
                        }
                    }
                }
            }
            self.apply_sandbox(std::mem::take(&mut changes));
        }
        *budget = budget.saturating_sub(work);
    }

    /// The slump done: the top of each column may settle on (down a slope
    /// left at its edge, say).
    fn fissure_settle(&mut self, j: &FissureJob) {
        for (&id, &(lo, hi, _)) in &j.cols {
            let mut k = hi;
            while k >= lo {
                let c = j.cell_at(id, k);
                if self.world.material(c.0, c.1) != VACUUM {
                    if self.loose.contains(&c) {
                        self.settling.insert(c);
                    }
                    break;
                }
                k -= j.uu;
            }
        }
    }
}

/// The fissures' room is shared out between columns band by band of this
/// many cells of depth (see `fissure_spread`).
const SPREAD_BAND: i64 = 48;
/// Bell curves are worked out for widths in steps of this many cells.
const SPREAD_SD_STEP: f64 = 4.0;
/// Most cells the spread moves a tick (a 7 Mt charge's spread moves some
/// 3 million: done in one tick, a second's step).
const SPREAD_PER_TICK: usize = 400_000;

/// `h` blurred with a box `wide` cells across (its sum kept; past the ends
/// counts as empty).
fn box_blur(h: &mut [f64], wide: usize) {
    let n = h.len();
    if wide <= 1 || n == 0 {
        return;
    }
    let r = wide / 2;
    let mut pre = vec![0.0f64; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + h[i];
    }
    let span = (2 * r + 1) as f64;
    for i in 0..n {
        let a = i.saturating_sub(r);
        let b = (i + r + 1).min(n);
        h[i] = (pre[b] - pre[a]) / span;
    }
}

/// The standard normal's quantile at `p` (0 to 1): Acklam's rational
/// approximation (good to about 1e-9).
fn normal_quantile(p: f64) -> f64 {
    const A: [f64; 6] = [-3.969683028665376e1, 2.209460984245205e2, -2.759285104469687e2, 1.383577518672690e2, -3.066479806614716e1, 2.506628277459239];
    const B: [f64; 5] = [-5.447609879822406e1, 1.615858368580409e2, -1.556989798598866e2, 6.680131188771972e1, -1.328068155288572e1];
    const C: [f64; 6] = [-7.784894002430293e-3, -3.223964580411365e-1, -2.400758277161838, -2.549732539343734, 4.374664141464968, 2.938163982698783];
    const D: [f64; 4] = [7.784695709041462e-3, 3.224671290700398e-1, 2.445134137142996, 3.754408661907416];
    let p = p.clamp(1e-12, 1.0 - 1e-12);
    let lo = 0.02425;
    if p < lo {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5]) / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p > 1.0 - lo {
        -normal_quantile(1.0 - p)
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }
}

/// The most work one tick of the slump does (see `fissure_slump`).
const SLUMP_TICK_WORK: u64 = 2_000_000;

/// The work of looking at a cell (as sapper.rs's WORK_LOOK).
const WORK_LOOK_FISSURE: u64 = 4;
/// The work of moving a cell down in the slump, in a run moved together.
const WORK_SHIFT_FISSURE: u64 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    /// Its fissures: nine and their branches, all under the dart (none
    /// turning up), within the reach, the farthest along a little over the
    /// reach; the same every time from the same roll.
    #[test]
    fn fissures_fan_down() {
        let tip = (0.0, 5_000.0);
        let r = Fissures::reach_of(10.0);
        assert!((r - 90.5).abs() < 0.1, "{r}");
        let f = Fissures::new(tip, r, 42, &[]);
        let n = f.paths.len();
        assert!((40..=110).contains(&n), "{n} fissures");
        assert_eq!(f.levels.iter().filter(|&&l| l == 0).count(), 13);
        assert_eq!(f.forks.len(), n - 13);
        for p in &f.paths {
            for w in p.windows(2) {
                assert!(w[1].1 > w[0].1);
            }
            for &(q, _) in p {
                assert!(q.1 <= tip.1 + 1e-6, "{q:?}");
                assert!((q.0 - tip.0).hypot(q.1 - tip.1) <= r * 0.95 + 1e-6);
            }
        }
        assert!(f.longest() > 0.7 * r && f.longest() < 1.6 * r, "{}", f.longest());
        let g = Fissures::new(tip, r, 42, &[]);
        assert_eq!(format!("{:?}", f.paths), format!("{:?}", g.paths));
        assert_eq!(f.wide, 1.0);
        // (10 Mt: 5.43 m by the share of the reach, held to FISSURE_WIDE_MAX.)
        assert!((Fissures::new(tip, Fissures::reach_of(10_000.0), 1, &[]).wide - FISSURE_WIDE_MAX).abs() < 0.01);
        assert!(f.vents.is_empty());
        // On ground falling away either side (the top of a small round
        // body, or a ridge), the side fissures come out at the ground: each
        // ends there, a vent, and none goes on into the air.
        let g0 = tip.1 + 9.0;
        let span = FISSURE_GROUND_SPAN * r / g0;
        let ground: Vec<f32> = (0..FISSURE_GROUND_N).map(|i| {
            let x = (i as f64 / (FISSURE_GROUND_N - 1) as f64 - 0.5) * span * g0;
            (g0 - 0.004 * x * x) as f32
        }).collect();
        let h = Fissures::new(tip, r, 42, &ground);
        assert!(!h.vents.is_empty(), "no vents");
        for &(pi, e, s) in &h.vents {
            let last = h.paths[pi][h.paths[pi].len() - 1];
            assert!(last.0 == e && last.1 == s);
        }
        for p in &h.paths {
            for &(q, _) in &p[..p.len() - 1] {
                let x = (q.1.atan2(q.0) - tip.1.atan2(tip.0)) * g0;
                assert!(q.0.hypot(q.1) <= g0 - 0.004 * x * x, "{q:?} in the air");
            }
        }
    }
}
