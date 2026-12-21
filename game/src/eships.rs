//! The energy storage ships: mechanical beetles cruising above the swarm,
//! their abdomens tanks of layered energy fluid.
//!
//! Benjamin, 20 Dec 2026: "let's go back to energy storage ships but instead
//! of being in the swarm they cruise above it. couriers come from and drop
//! off at these ships ... a procedural system for growing these ships ... the
//! energy storage ships take cells and suspend the energy in a fluid ... it
//! can just casually slosh back and forth as necessary to be pretty. density
//! layers stack on one another logically like oil and water ... I'm thinking
//! they're something like large mechanical bugs."
//!
//! The art director's Replete Gaster (docs/art-direction/2026-12-20-energy-ships/
//! direction.md): each tank segment is an abdominal segment, left exposed
//! behind short wing cases, a sight-glass between the back plates and the
//! belly plates crossed only by the joints; the ship grows the way a replete
//! swells, a segment at a time (the simulation's store, src/cells.rs). Ten
//! cosmetics from real insects change its skeleton's slots (`Kit`).
//!
//! Picture only: every ship shows the store's one fill and its layers (as
//! connected vessels: the director's choice 5); none of it is booked.
use crate::acc_devices::{CRIT, HALO, SOOT, STEAM};
use crate::machines::{lin, Metal, Raster, Screen};
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// A segment's budding (s), and a new ship's building (s).
const GROW_S: f64 = 14.0;
const BIRTH_S: f64 = 40.0;
/// Over the swarm's top (m), and the gap between the lanes the ships fly in.
const CLEAR_M: f64 = 80.0;
const LANE_M: f64 = 70.0;

fn unit(a: u64, b: u64) -> f64 {
    let mut z = a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn rgb(c: [u8; 3]) -> [f32; 3] {
    // sRGB 0-255 to the palette's 0-1 (the mesh's `lin` makes it linear).
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    ]
}


// ---- The cells and their fluids ----

/// The palettes the fluids are drawn in, step 0 the brightest (copies of look.rs's `FIRE`,
/// `PLASMA` and `ION`, for the machine viewer; a test in look.rs keeps them the same).
pub const FIRE: &[[f32; 3]] = &[
    [1.0, 1.0, 0.94],
    [1.0, 0.93, 0.62],
    [1.0, 0.8, 0.32],
    [1.0, 0.56, 0.16],
    [0.82, 0.27, 0.08],
    [0.45, 0.15, 0.08],
    [0.27, 0.22, 0.2],
    [0.38, 0.36, 0.35],
];
pub const PLASMA: &[[f32; 3]] = &[
    [1.0, 1.0, 1.0],
    [0.9, 0.86, 1.0],
    [0.74, 0.64, 1.0],
    [0.52, 0.38, 0.92],
    [0.38, 0.24, 0.66],
    [0.27, 0.19, 0.42],
    [0.3, 0.27, 0.36],
];
pub const ION: &[[f32; 3]] = &[
    [1.0, 1.0, 1.0],
    [0.85, 0.93, 1.0],
    [0.6, 0.82, 1.0],
    [0.35, 0.55, 0.85],
    [0.18, 0.28, 0.6],
    [0.32, 0.36, 0.45],
];
/// The singularity's body: near black, a touch blue.
const VOID: [f32; 3] = [8.0 / 255.0, 8.0 / 255.0, 13.0 / 255.0];

/// Step `k` of a palette (0 the brightest).
fn st(p: &[[f32; 3]], k: usize) -> [f32; 3] {
    p[k.min(p.len() - 1)]
}

/// Kind `k`'s fluid, to the director's value plan (answers.md, choices 1-2; the contrast
/// between its lit line and its body climbing with the kind): the lit line...
fn lit(k: usize) -> [f32; 3] {
    match k {
        0 => st(FIRE, 4),
        1 => st(CRIT.0, 2),
        2 => st(HALO.0, 2),
        3 => st(PLASMA, 1),
        _ => st(ION, 2),
    }
}
/// ...the step under it (only where the layer is 6 blocks thick or more)...
fn under(k: usize) -> Option<[f32; 3]> {
    match k {
        1 => Some(st(CRIT.0, 3)),
        2 => Some(st(HALO.0, 3)),
        3 => Some(st(PLASMA, 3)),
        _ => None,
    }
}
/// ...and its dark body.
fn body(k: usize) -> [f32; 3] {
    match k {
        0 => st(FIRE, 5),
        1 => st(CRIT.0, 4),
        2 => st(HALO.0, 5),
        3 => st(PLASMA, 5),
        _ => VOID,
    }
}
/// How strongly each kind lights what is round the ship.
const LIGHT: [f32; 5] = [0.15, 0.3, 0.5, 0.7, 0.6];

/// A carried cell's colours for kind `k` at time `t` (game s): its dark step, its hot step, and
/// how lit it is now (0-1): increasingly energetic up the scale.
pub fn cell_rgb(k: u8, t: f64, id: u64) -> ([f32; 3], [f32; 3], f32) {
    let k = (k as usize).min(4);
    let ph = unit(id, 0xCE11) * 6.28;
    let pulse = match k {
        0 => 0.75 + 0.15 * ((t * 3.0 + ph).sin() * (t * 7.3 + ph).sin()) as f32,
        1 => 0.9,
        2 => 0.75 + 0.25 * (t * 4.0 + ph).sin().abs() as f32,
        3 => {
            if unit(id ^ (t * 12.0) as u64, 0xF1A5) < 0.25 {
                1.0
            } else {
                0.7
            }
        }
        _ => 1.0,
    };
    let (dark, hot) = match k {
        0 => (st(FIRE, 4), st(FIRE, 3)),
        1 => (st(CRIT.0, 3), st(CRIT.0, 1)),
        2 => (st(HALO.0, 4), st(HALO.0, 2)),
        3 => (st(PLASMA, 4), st(PLASMA, 1)),
        _ => (VOID, st(ION, 2)),
    };
    (dark, hot, pulse)
}

/// The kind a carried cell of `k` is drawn with, 2 blocks wide and 3 high
/// (+w up, from (0, 0)), with what it trails: increasingly energetic.
pub fn put_cell(r: &mut Raster, k: u8, t: f64, id: u64, dir: (f32, f32)) {
    let (dark, hot, pulse) = cell_rgb(k, t, id);
    // (Lit or not, a step at a time: never a blend between steps.)
    let core = if pulse > 0.85 { hot } else { lit(k as usize) };
    let cap = Metal::Dark.lit(0.5, 0);
    for (x, y) in [
        (0.0f32, -1.0f32),
        (1.0, -1.0),
        (0.0, -2.0),
        (1.0, -2.0),
        (0.0, -3.0),
        (1.0, -3.0),
    ] {
        let c = match k {
            0 => {
                if y == -1.0 {
                    cap
                } else {
                    core
                }
            }
            4 => {
                if y == -2.0 {
                    VOID
                } else {
                    hot
                }
            }
            _ => {
                if y == -2.0 {
                    core
                } else {
                    dark
                }
            }
        };
        r.put(x - 0.5, y, lin(c));
    }
    // Trails: fusion a spark, antimatter two, the singularity its jets out both ends.
    match k {
        2 | 3 => {
            for i in 1..=(k as i32 - 1) {
                r.put(
                    -0.5 - dir.0 * 2.0 * i as f32,
                    -2.0 - dir.1 * 2.0 * i as f32,
                    lin(lit(k as usize)),
                );
            }
        }
        4 => {
            for i in 1..=3 {
                let c = lin(st(ION, 1));
                r.put(0.0, -3.0 + i as f32, c);
                r.put(0.0, -3.0 - i as f32 - 1.0, c);
            }
        }
        _ => {}
    }
}

// ---- The body plan ----

/// The cosmetics (the director's ten insects, and the plain Replete Gaster).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kit {
    Replete,
    Hercules,
    Goliath,
    Stag,
    Oil,
    Honeypot,
    Tortoise,
    Bombardier,
    Trilobite,
    Ironclad,
    Firefly,
}

pub const KIT_NAMES: [&str; 11] = [
    "replete",
    "hercules",
    "goliath",
    "stag",
    "oil",
    "honeypot",
    "tortoise",
    "bombardier",
    "trilobite",
    "ironclad",
    "firefly",
];
const ALL_KITS: [Kit; 11] = [
    Kit::Replete,
    Kit::Hercules,
    Kit::Goliath,
    Kit::Stag,
    Kit::Oil,
    Kit::Honeypot,
    Kit::Tortoise,
    Kit::Bombardier,
    Kit::Trilobite,
    Kit::Ironclad,
    Kit::Firefly,
];

/// The kit a ship wears: `ship_kit` (data/tune.toml; F1 > tuning) 0 each
/// ship its own by its seed, 1-10 that insect for all, 11 the plain one;
/// DFT_SHIP_KIT=<name> over it (for filming).
fn kit_for(seed: u64) -> Kit {
    static FORCED: LazyLock<Option<Kit>> = LazyLock::new(|| {
        std::env::var("DFT_SHIP_KIT").ok().and_then(|n| {
            KIT_NAMES
                .iter()
                .position(|k| *k == n.trim())
                .map(|i| ALL_KITS[i])
        })
    });
    if let Some(k) = *FORCED {
        return k;
    }
    let n = crate::tune::screen("ship_kit", 0.0).round() as i64;
    match n {
        1..=10 => ALL_KITS[n as usize],
        11 => Kit::Replete,
        _ => {
            let k = ALL_KITS[(unit(seed, 0x0C17) * 11.0) as usize % 11];
            // (Not the ironclad for the swarm's first two ships: it shows its fluid only
            // through slits, and they are all of the show early on: the cinematic critic, 20 Dec.)
            let first = seed == dft_sim::cells::Store::seed_for(0) || seed == dft_sim::cells::Store::seed_for(1);
            if first && k == Kit::Ironclad {
                Kit::Replete
            } else {
                k
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum C {
    /// Machine metal at a light step.
    M(Metal, i8),
    /// The kit's accent colour `n` at a light step.
    Acc(u8, i8),
    /// Sight-glass: the fluid shows here (the membrane where it doesn't).
    Tank,
    /// A compound eye: dark, never lit (the face ban, 18 Dec).
    Eye,
    /// The belly valve (0: power comes in) and the back valve (1: it leaves).
    Valve(u8),
    /// A lift vent's lip.
    Vent,
    /// A telltale in the swarm's light colour.
    Lamp,
    /// The tortoise's shield, tinted by the fluid, and its veins.
    Flange,
    Vein,
    /// A spiracle: a dark breathing hole.
    Spiracle,
}

/// What a block is besides its colour (bits).
const F_BACK: u8 = 1; // a back plate (scorch, the singularity's sag)
const F_BELLY: u8 = 2; // a belly plate (combustible's soot)
const F_RIB: u8 = 4; // a rib touching the glass (fission's seep, antimatter's flashes)
const F_WALL: u8 = 8; // glass beside a rib or an end (antimatter keeps off it)
const F_MARK: u8 = 16; // a stretch mark on the membrane
const F_OVER: u8 = 32; // the tortoise's shield over the body
const F_SHEEN: u8 = 64; // an eye's sheen row

#[derive(Clone, Copy)]
struct Cell {
    u: i16,
    w: i16,
    c: C,
    /// 0 the front body; 1 + k the abdomen's segment k (the end plate goes
    /// with the last).
    part: u8,
    f: u8,
}

/// A ship's design, baked: its blocks, where couriers come and go, its vents, its middle and
/// its length, and what the fluid and the marks on the hull need.
struct Pic {
    cells: Vec<Cell>,
    /// Each block's colour where it never changes (metal, the kit's accents, the eyes, the
    /// membrane; linear, for the mesh): worked out once, not every frame.
    base: Vec<[f32; 4]>,
    /// The glass blocks, and the ribs touching it (indices into `cells`).
    tanks: Vec<u32>,
    ribs: Vec<u32>,
    /// Which block is at (u, w): index + 1 (0 none), over the box from (u0, w0), `gw` high.
    grid: Vec<u32>,
    u0: i16,
    w0: i16,
    gw: i16,
    /// Each column's lowest and highest block (for the roll), from u0.
    ext: Vec<(i16, i16)>,
    /// The abdomen's top line by u (from u0; i16::MIN where none).
    top_w: Vec<i16>,
    dock: (f32, f32),
    outlet: (f32, f32),
    vents: Vec<(f32, f32)>,
    mid: (f32, f32),
    len: f32,
    #[allow(dead_code)]
    kit: Kit,
    /// Segments and a segment's length (blocks).
    segs: u32,
    sl: i16,
    /// The segments' ends (u: the ribs), for the antimatter's lozenges.
    bounds: Vec<i16>,
    /// The belly seams (u, w) where combustible drips.
    seams: Vec<(i16, i16)>,
    /// The spiracles (u, w).
    spiracles: Vec<(i16, i16)>,
    /// Where the singularity's lens sits (u) and how wide it is (blocks: choice 4).
    lens_u: f32,
    lens_w: f32,
    /// The window's middle, its floor and its typical height (for the light).
    #[allow(dead_code)]
    tank_mid: (f32, f32),
    win_lo: f32,
    win_h: f32,
}

impl Pic {
    /// The block at (u, w), if any.
    fn at(&self, u: i32, w: i32) -> Option<usize> {
        let (du, dw) = (u - self.u0 as i32, w - self.w0 as i32);
        if du < 0 || dw < 0 || dw >= self.gw as i32 {
            return None;
        }
        let i = du as usize * self.gw as usize + dw as usize;
        match self.grid.get(i) {
            Some(&n) if n > 0 => Some(n as usize - 1),
            _ => None,
        }
    }
    fn top_at(&self, u: i32) -> Option<i16> {
        let i = u - self.u0 as i32;
        if i < 0 {
            return None;
        }
        self.top_w.get(i as usize).copied().filter(|&t| t > i16::MIN)
    }
}

struct Build {
    m: HashMap<(i16, i16), (C, u8, u8)>,
}

impl Build {
    fn set(&mut self, u: i32, w: i32, c: C, part: u8) {
        self.m.insert((u as i16, w as i16), (c, part, 0));
    }
    fn setf(&mut self, u: i32, w: i32, c: C, part: u8, f: u8) {
        self.m.insert((u as i16, w as i16), (c, part, f));
    }
    fn get(&self, u: i32, w: i32) -> Option<C> {
        self.m.get(&(u as i16, w as i16)).map(|x| x.0)
    }
    /// A tapered stroke through `pts` (blocks), `w0` thick at the start and
    /// `w1` at the end (every horn at least 8 at the root: the director's choice 2).
    fn stroke(&mut self, pts: &[(f32, f32)], w0: f32, w1: f32, c: C, part: u8) {
        let mut total = 0.0;
        for i in 1..pts.len() {
            total += (pts[i].0 - pts[i - 1].0).hypot(pts[i].1 - pts[i - 1].1);
        }
        let mut s = 0.0;
        for i in 1..pts.len() {
            let (a, b) = (pts[i - 1], pts[i]);
            let l = (b.0 - a.0).hypot(b.1 - a.1).max(1e-3);
            let n = (l * 2.0).ceil() as i32;
            for j in 0..=n {
                let t = j as f32 / n as f32;
                let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let f = ((s + l * t) / total.max(1e-3)).clamp(0.0, 1.0);
                let r = (w0 + (w1 - w0) * f) * 0.5;
                let ri = r.ceil() as i32;
                for dy in -ri..=ri {
                    for dx in -ri..=ri {
                        let (px, py) = (x + dx as f32, y + dy as f32);
                        if (px.floor() + 0.5 - x).hypot(py.floor() + 0.5 - y) <= r {
                            self.set(px.floor() as i32, py.floor() as i32, c, part);
                        }
                    }
                }
            }
            s += l;
        }
    }
    /// A one-block line from `a` to `b`.
    fn line(&mut self, a: (f32, f32), b: (f32, f32), mut f: impl FnMut(&mut Build, i32, i32)) {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as i32).max(1);
        for j in 0..=n {
            let t = j as f32 / n as f32;
            f(
                self,
                (a.0 + (b.0 - a.0) * t).floor() as i32,
                (a.1 + (b.1 - a.1) * t).floor() as i32,
            );
        }
    }
}

/// Design a ship of `segs` tank segments (growing to `max_segs`) from its seed in kit `kit`;
/// `swell` (0-1) the store's fill: the windows bow out and the plates part as it fills (the
/// director's answers, choice 9: "engorged and anemic"), and the honeypot swells round.
fn design(seed: u64, segs: u32, max_segs: u32, kit: Kit, swell: f32) -> Pic {
    use std::f32::consts::PI;
    let r = |s: u64| unit(seed, s) as f32;
    let ri = |s: u64, lo: i32, hi: i32| lo + ((r(s) * (hi - lo + 1) as f32) as i32).min(hi - lo);
    let ms = max_segs.max(2) as f32;
    // A segment 18-32 m long; the body's height a share of its finished length
    // (0.22-0.30 up to 4 segments, 0.14-0.20 past 6: the director's choice 1).
    let sl = ri(1, 18, 32) - if max_segs > 6 { 6 } else { 0 };
    let front_share = if max_segs <= 4 {
        0.32
    } else if max_segs <= 6 {
        0.26
    } else {
        0.21
    };
    let abd_len = sl as f32 * ms;
    let full_len = abd_len / (1.0 - front_share);
    let hr = if max_segs <= 4 {
        0.22 + 0.08 * r(2)
    } else if max_segs <= 6 {
        0.18 + 0.06 * r(2)
    } else {
        0.14 + 0.06 * r(2)
    };
    let mut hgt = (full_len * hr).round().max(14.0);
    let fat = match kit {
        Kit::Oil => 1.18,
        Kit::Honeypot => 1.1 + 0.5 * swell,
        Kit::Ironclad => 0.85,
        Kit::Trilobite => 0.9,
        _ => 1.0,
    };
    hgt *= fat;
    let front = (full_len * front_share).round() as i32;
    let pl = (front as f32 * if kit == Kit::Stag { 0.45 } else { 0.6 }) as i32;
    let hl = front - pl;
    let accents: [[f32; 3]; 4] = match kit {
        Kit::Hercules => [
            rgb([110, 105, 60]),
            rgb([42, 38, 26]),
            rgb([60, 58, 52]),
            rgb([70, 66, 40]),
        ],
        Kit::Goliath => [
            rgb([46, 40, 36]),
            rgb([196, 186, 160]),
            rgb([70, 60, 50]),
            rgb([30, 26, 24]),
        ],
        Kit::Stag => [
            rgb([90, 45, 25]),
            rgb([58, 30, 18]),
            rgb([120, 62, 32]),
            rgb([40, 22, 14]),
        ],
        // (Blue-black wing cases with an ION sheen; its orange is the head and pronotum's:
        // the art critic, 20 Dec.)
        Kit::Bombardier => [
            Metal::Dark.rgb(0.5),
            rgb([200, 90, 40]),
            st(ION, 4),
            rgb([20, 22, 34]),
        ],
        Kit::Tortoise => [
            rgb([150, 120, 50]),
            rgb([115, 60, 40]),
            rgb([90, 80, 40]),
            rgb([60, 50, 30]),
        ],
        Kit::Firefly => [
            rgb([70, 64, 52]),
            rgb([180, 70, 50]),
            rgb([90, 84, 70]),
            rgb([40, 36, 30]),
        ],
        _ => [
            Metal::Armour.rgb(0.5),
            Metal::Strut.rgb(0.5),
            Metal::Light.rgb(0.5),
            Metal::Dark.rgb(0.5),
        ],
    };
    let mut b = Build { m: HashMap::new() };
    // The abdomen's outline: a full ellipse over the finished length (so a segment's shape
    // never changes as more are added), its belly curving up to the tail. (The honeypot's is
    // round: a ball swelling with the store, over the segments it has now.)
    let (pk, pw) = if kit == Kit::Honeypot {
        (0.5, 0.55)
    } else {
        (0.3, 0.75)
    };
    let prof_len = if kit == Kit::Honeypot {
        (sl * segs.max(2) as i32) as f32
    } else {
        abd_len
    };
    let ab_top = |u: i32| -> i32 {
        let t = (-u as f32 / prof_len).clamp(0.0, 1.0);
        let e = (1.0 - ((t - pk) / pw).powi(2)).max(0.12).sqrt();
        (hgt * 0.5 + hgt * 0.5 * e + hgt * 0.06 * t).round() as i32
    };
    let ab_bot = |u: i32| -> i32 {
        let t = (-u as f32 / prof_len).clamp(0.0, 1.0);
        let e = (1.0 - ((t - pk) / pw).powi(2)).max(0.12).sqrt();
        (hgt * 0.5 - hgt * 0.5 * e + hgt * 0.22 * t * t).round() as i32
    };
    // Back plates over the top 22-34% and belly plates the bottom 10-14%, parting as the store
    // fills (choice 9).
    let back_share =
        0.34 - 0.12 * swell + 0.06 * (r(3) - 0.5) + if kit == Kit::Stag { 0.06 } else { 0.0 };
    let belly_share = 0.14 - 0.04 * swell;
    let n = segs as i32;
    let cover = match kit {
        Kit::Replete => 0.35,
        Kit::Hercules => 0.6,
        Kit::Goliath | Kit::Ironclad | Kit::Tortoise => 1.0,
        Kit::Stag => 0.75,
        Kit::Oil => 1.0 / ms,
        Kit::Honeypot | Kit::Trilobite => 0.0,
        Kit::Bombardier => 0.8,
        Kit::Firefly => 0.85,
    };
    let case_end = -(cover * abd_len) as i32;
    let mut top_of: HashMap<i32, i32> = HashMap::new();
    let mut win: HashMap<i32, (i32, i32)> = HashMap::new();
    let mut bot_of: HashMap<i32, i32> = HashMap::new();
    let mut spiracles = Vec::new();
    for k in 0..n {
        let part = 1 + k as u8;
        let (u0, u1) = (-(k + 1) * sl, -k * sl);
        for u in u0..u1 {
            // Each tergite domes a block at its middle; the one in front laps over this one's
            // first 2 blocks, standing a block proud, its trailing lip lit and a shadow on the
            // plate under it (choice 6). The window bows out at mid-segment as the store fills.
            let t_seg = (u1 - 1 - u) as f32 / sl as f32;
            let lapped = k > 0 && u >= u1 - 2;
            let top = ab_top(u)
                + if (PI * t_seg).sin() > 0.5 { 1 } else { 0 }
                + if lapped { 1 } else { 0 };
            let bot = ab_bot(u) - (2.0 * swell * (PI * t_seg).sin()).round() as i32;
            let span = (top - bot).max(6);
            let back = ((span as f32 * back_share).round() as i32).max(3);
            let belly = ((span as f32 * belly_share).round() as i32).max(2);
            let lip = if lapped && u == u1 - 2 {
                1
            } else if k > 0 && u == u1 - 3 {
                -1
            } else {
                0
            };
            let case = u >= case_end && cover > 0.0;
            for w in bot..top {
                if w >= top - back {
                    // The back plate; the wing cases over it in kit colour, with striae: rows
                    // of dark pits lengthwise, broken now and then (choice 7).
                    let pit = case
                        && (top - w) % 4 == 2
                        && (u + 3 * w).rem_euclid(5 + (w.rem_euclid(5))) != 0;
                    let c = if pit {
                        C::Acc(3, 0)
                    } else if case {
                        C::Acc(0, lip)
                    } else {
                        C::M(Metal::Armour, lip)
                    };
                    b.setf(u, w, c, part, F_BACK);
                } else if w < bot + belly {
                    let c = C::M(
                        if w == bot {
                            Metal::Armour
                        } else {
                            Metal::Strut
                        },
                        0,
                    );
                    b.setf(u, w, c, part, F_BELLY);
                } else {
                    b.set(u, w, C::Tank, part);
                }
            }
            win.insert(u, (bot + belly, top - back));
            top_of.insert(u, top);
            bot_of.insert(u, bot);
            // The back plate's lit edge, and a telltale now and then.
            b.setf(
                u,
                top,
                if case {
                    C::Acc(2, 1)
                } else {
                    C::M(Metal::Light, 1)
                },
                part,
                F_BACK,
            );
            if (u - u0) % 11 == 5 && !case {
                b.set(u, top - 1, C::Lamp, part);
            }
        }
        // A spiracle above the window, its place by the seed (choice 11).
        let su = u0 + 3 + (r(80 + k as u64) * (sl - 9).max(1) as f32) as i32;
        if let Some(&(_, gt)) = win.get(&su) {
            for (du, dw) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                b.setf(su + du, gt + 1 + dw, C::Spiracle, part, F_BACK);
            }
            spiracles.push((su as i16, (gt + 2) as i16));
        }
    }
    // The ribs: 2-block sinew across the window at each segment's end, bowing toward the head
    // by 1-2 blocks at mid-window (neighbours unequal) and swelling to 3 where they meet a plate
    // (choice 8); a seam across the belly plates; stretch marks on the membrane from each rib's
    // top corner (choice 10).
    let mut bounds = Vec::new();
    let mut seams = Vec::new();
    let mut ribs_at: Vec<(i32, i32)> = Vec::new();
    for k in 1..n {
        let ub = -k * sl;
        bounds.push(ub as i16);
        let part = 1 + k as u8;
        let (gb, gt) = (ub - 2..ub + 2)
            .filter_map(|u| win.get(&u))
            .fold((i32::MAX, i32::MIN), |a, &(lo, hi)| (a.0.min(lo), a.1.max(hi)));
        if gb >= gt {
            continue;
        }
        let bow_k = 1.0 + if r(60 + k as u64) < 0.5 { 1.0 } else { 0.0 };
        for w in gb..gt {
            let tt = (w - gb) as f32 / (gt - gb).max(1) as f32;
            let bow = (bow_k * (PI * tt).sin()).round() as i32;
            let wide = if w - gb < 1 || gt - 1 - w < 1 { 3 } else { 2 };
            for du in 0..wide {
                let u = ub - 1 + bow + du - if wide == 3 { 1 } else { 0 };
                if b.get(u, w) == Some(C::Tank) {
                    b.setf(u, w, C::M(Metal::Sinew, 0), part, F_RIB);
                    ribs_at.push((u, w));
                }
            }
        }
        // The belly seam.
        if let Some(&bot) = bot_of.get(&ub) {
            if let Some(&(gb2, _)) = win.get(&ub) {
                for w in bot..gb2 {
                    b.setf(ub, w, C::M(Metal::Dark, 0), part, F_BELLY);
                }
            }
            seams.push((ub as i16, bot as i16));
        }
        // Stretch marks, 3-6 blocks at 30-60 degrees, both ways from the rib's top corner.
        for (side, salt) in [(-1.0f32, 90u64), (1.0, 91)] {
            let a = (30.0 + 30.0 * r(salt + 10 * k as u64)).to_radians();
            let l = 3.0 + 3.0 * r(salt + 20 + 10 * k as u64);
            let from = ((ub - 1) as f32 + side * 2.0, (gt - 1) as f32);
            let to = (from.0 + side * a.cos() * l, from.1 - a.sin() * l);
            b.line(from, to, |b, u, w| {
                if b.get(u, w) == Some(C::Tank) {
                    let part = b.m[&(u as i16, w as i16)].1;
                    b.setf(u, w, C::Tank, part, F_MARK);
                }
            });
        }
    }
    // The end plate (a pygidium, not a tail): rounded, 4 blocks, behind the last segment grown.
    let tail_u = -n * sl;
    let (tt, tb) = (ab_top(tail_u), ab_bot(tail_u));
    for d in 1..=4 {
        let cut = (d - 1) * (tt - tb) / 8;
        for w in (tb + cut)..(tt - cut).max(tb + cut + 1) {
            b.set(
                tail_u - d,
                w,
                C::M(if d == 4 { Metal::Strut } else { Metal::Armour }, 0),
                n as u8,
            );
        }
    }
    if let Some(&bot) = bot_of.get(&tail_u) {
        seams.push((tail_u as i16, bot as i16));
    }
    // (The ironclad: the fluid shows through its seam's dovetail gaps and a slit at each
    // segment's middle, so its level reads like every other ship's: the accuracy critic, 20 Dec.)
    if kit == Kit::Ironclad {
        for k in 0..n {
            let part = 1 + k as u8;
            let um = -k * sl - sl / 2;
            for u in (-(k + 1) * sl)..(-k * sl) {
                let (top, bot) = (ab_top(u), ab_bot(u));
                let seam = bot + (top - bot) * 45 / 100 + if (u.rem_euclid(6)) < 3 { 0 } else { 3 };
                for w in bot..top {
                    if b.get(u, w) == Some(C::Tank) && (w - seam).abs() > 1 && (u - um).abs() > 1
                    {
                        b.set(u, w, C::Acc(0, 0), part);
                    }
                }
            }
        }
        for u in (tail_u..0).step_by(4) {
            b.set(u, ab_top(u) + 1, C::M(Metal::Strut, 1), 0);
        }
    }
    // (Goliath: the flower chafer's notch behind the shoulder: the sight-glass shows through.)
    if kit == Kit::Goliath {
        for u in -sl.min(10)..-2 {
            let (top, bot) = (ab_top(u), ab_bot(u));
            for w in (bot + (top - bot) / 3)..(bot + (top - bot) * 2 / 3) {
                if b.get(u, w).is_some_and(|c| matches!(c, C::Acc(..))) {
                    b.set(u, w, C::Tank, 1);
                }
            }
        }
    }
    // (Hercules: irregular dark spots on its olive cases.)
    if kit == Kit::Hercules {
        for s in 0..(abd_len as u64 / 9) {
            let (su, sw) = (
                -(r(100 + s) * abd_len * cover) as i32,
                (r(200 + s) * 3.0) as i32,
            );
            let rad = 1 + (r(300 + s) * 2.0) as i32;
            for du in -rad..=rad {
                for dw in -rad..=rad {
                    let (u, w) = (su + du, ab_top(su) - 1 - sw + dw);
                    if du.abs() + dw.abs() <= rad
                        && b.get(u, w).is_some_and(|c| matches!(c, C::Acc(0, _)))
                    {
                        b.setf(u, w, C::Acc(1, 0), 1, F_BACK);
                    }
                }
            }
        }
    }
    // (Trilobite: a side plate flaring down from each segment, points alternating.)
    if kit == Kit::Trilobite {
        for k in 0..n {
            let u1 = -k * sl - 2;
            let depth = if k % 2 == 0 { 6 } else { 3 };
            for d in 0..depth {
                let w = ab_bot(u1) - 1 - d;
                for u in (u1 - sl / 2 + d)..(u1 - d / 2) {
                    b.set(u, w, C::M(Metal::Armour, -1), 1 + k as u8);
                }
            }
        }
    }
    // The pronotum: a step at least 4 blocks over the abdomen's top line
    // (choice 2), domed, rounded at the front.
    let p_top0 = ab_top(0) + 4 + ri(4, 0, 3) + if kit == Kit::Goliath { 3 } else { 0 };
    let p_bot = ab_bot(0) + 1;
    let waist = if kit == Kit::Honeypot { 4 } else { 0 };
    for u in 0..pl {
        let t = u as f32 / pl.max(1) as f32;
        let dome = (PI * (0.15 + 0.85 * t)).sin().max(0.0);
        let top = p_bot + ((p_top0 - p_bot) as f32 * (0.55 + 0.45 * dome)).round() as i32;
        let bot = p_bot
            + if t > 0.85 {
                ((t - 0.85) * 18.0) as i32
            } else {
                0
            };
        for w in bot..top {
            let c = match kit {
                Kit::Bombardier => C::Acc(1, 0),
                Kit::Goliath if (u + ri(5, 0, 4)) % 9 < 4 && w > (bot + top) / 2 => C::Acc(1, 0),
                Kit::Goliath => C::Acc(0, 0),
                _ => C::M(Metal::Armour, 0),
            };
            b.set(u + waist, w, c, 0);
        }
        // A seam across it now and then.
        if u % 13 == 6 && kit != Kit::Goliath {
            for w in (bot + 2)..(top - 2) {
                b.set(u + waist, w, C::M(Metal::Dark, 0), 0);
            }
        }
    }
    // (The honeypot's waist node: half the body's height.)
    if kit == Kit::Honeypot {
        let mid = (ab_top(0) + ab_bot(0)) / 2;
        b.stroke(
            &[(0.0, mid as f32), (waist as f32 + 1.0, mid as f32)],
            hgt * 0.5,
            hgt * 0.5,
            C::M(Metal::Strut, 0),
            0,
        );
    }
    let pu = pl + waist;
    // The head: lower than the pronotum, rounded; its compound eye an unlit 5x4 oval with one
    // sheen row (choice 11).
    let head_h = ((p_top0 - p_bot) as f32 * 0.6) as i32;
    let head_bot = p_bot + ((p_top0 - p_bot) as f32 * 0.12) as i32;
    let head_c = if kit == Kit::Bombardier {
        C::Acc(1, 0)
    } else {
        C::M(Metal::Armour, 0)
    };
    for u in 0..hl {
        let t = u as f32 / hl.max(1) as f32;
        let round = (1.0 - (t - 0.35).max(0.0).powi(2) * 2.5).max(0.3);
        let hh = (head_h as f32 * round) as i32;
        let lo = head_bot + (head_h - hh) / 2;
        for w in lo..lo + hh {
            b.set(pu + u, w, head_c, 0);
        }
    }
    let (eu, ew) = (pu + hl * 6 / 10 - 2, head_bot + head_h / 2 - 1);
    for du in 0..5 {
        for dw in 0..4 {
            if (du == 0 || du == 4) && (dw == 0 || dw == 3) {
                continue;
            }
            b.setf(eu + du, ew + dw, C::Eye, 0, if dw == 3 { F_SHEEN } else { 0 });
        }
    }
    let nose = (pu + hl) as f32;
    let hmid = (head_bot + head_h / 2) as f32;
    let bone = C::M(Metal::Bone, 0);
    // Antennae: from the head's top front.
    let (au, aw) = ((pu + hl * 7 / 10) as f32, (head_bot + head_h) as f32);
    let al = hgt * 0.45;
    match kit {
        Kit::Honeypot => {
            b.stroke(
                &[
                    (au, aw),
                    (au + al * 0.1, aw + al * 0.55),
                    (au + al * 0.6, aw + al * 0.75),
                ],
                2.0,
                1.0,
                bone,
                0,
            );
        }
        Kit::Oil => {
            for i in 0..6 {
                let (x, y) = (au + al * 0.12 * i as f32, aw + al * 0.13 * i as f32);
                b.stroke(&[(x, y), (x + 1.0, y + 1.0)], 2.5, 2.0, bone, 0);
            }
        }
        Kit::Tortoise => {}
        _ => {
            b.stroke(
                &[
                    (au, aw),
                    (au + al * 0.45, aw + al * 0.5),
                    (au + al * 0.9, aw + al * 0.6),
                ],
                2.0,
                1.0,
                bone,
                0,
            );
            // A club at its end (most beetles).
            b.stroke(
                &[
                    (au + al * 0.9, aw + al * 0.6),
                    (au + al * 1.05, aw + al * 0.62),
                ],
                3.0,
                3.0,
                bone,
                0,
            );
        }
    }
    // Horns and mandibles (each at least 8 blocks at the root, 3 at the tip).
    let len = full_len;
    match kit {
        Kit::Hercules => {
            let hl2 = (0.3 * len).min(90.0);
            let root = ((pu as f32) - 4.0, p_top0 as f32 - 2.0);
            let tip = (root.0 + hl2, root.1 + hgt * 0.1);
            let pts = [
                root,
                (root.0 + hl2 * 0.5, root.1 + hgt * 0.22),
                (tip.0 - 6.0, tip.1 + 2.0),
                (tip.0, tip.1 - 2.5),
            ];
            b.stroke(&pts, 10.0, 3.0, C::M(Metal::Strut, 0), 0);
            // Its tooth row underneath, unevenly spaced.
            let mut x = root.0 + 10.0;
            let mut i = 0;
            while x < tip.0 - 10.0 {
                let y = root.1 + hgt * 0.22 * ((x - root.0) / (hl2 * 0.5)).min(1.0) - 4.0;
                b.set(x as i32, y as i32, bone, 0);
                b.set(x as i32, y as i32 - 1, bone, 0);
                x += 4.0 + 5.0 * r(500 + i);
                i += 1;
            }
            // The head horn rising to meet it, with two knobs.
            let hr0 = (nose - 3.0, hmid);
            let hr1 = (nose + hl2 * 0.35, hmid + 0.12 * len);
            b.stroke(
                &[hr0, (nose + hl2 * 0.2, hmid + 0.04 * len), hr1],
                8.0,
                3.0,
                C::M(Metal::Strut, 0),
                0,
            );
            b.stroke(
                &[(hr1.0 - 8.0, hr1.1 - 2.0), (hr1.0 - 6.0, hr1.1)],
                4.0,
                4.0,
                bone,
                0,
            );
            b.stroke(
                &[(hr1.0 - 16.0, hr1.1 - 6.0), (hr1.0 - 14.0, hr1.1 - 4.0)],
                4.0,
                4.0,
                bone,
                0,
            );
        }
        Kit::Goliath => {
            let y0 = (nose - 2.0, hmid + head_h as f32 * 0.3);
            let l = 8.0 + 6.0 * r(6);
            b.stroke(
                &[y0, (y0.0 + l * 0.6, y0.1 + l * 0.5)],
                8.0,
                4.0,
                C::Acc(1, 0),
                0,
            );
            b.stroke(
                &[(y0.0 + l * 0.6, y0.1 + l * 0.5), (y0.0 + l, y0.1 + l * 0.9)],
                4.0,
                3.0,
                C::Acc(1, 0),
                0,
            );
            b.stroke(
                &[
                    (y0.0 + l * 0.6, y0.1 + l * 0.5),
                    (y0.0 + l * 1.1, y0.1 + l * 0.4),
                ],
                4.0,
                3.0,
                C::Acc(1, 0),
                0,
            );
        }
        Kit::Stag => {
            // (The far mandible 4 blocks back, so the two never merge, each with a 3-block
            // tine: the director's answers.)
            let ml = (0.25 + 0.1 * r(7)) * len;
            for (back, c) in [(4.0, C::Acc(1, -1)), (0.0, C::Acc(2, 0))] {
                let o = (nose - 4.0 - back, hmid - 1.0 + back * 0.5);
                let pts = [
                    o,
                    (o.0 + ml * 0.45, o.1 + ml * 0.12),
                    (o.0 + ml * 0.85, o.1 + ml * 0.3),
                    (o.0 + ml * 0.95, o.1 + ml * 0.48),
                ];
                b.stroke(&pts, 9.0, 3.0, c, 0);
                // The tine at 0.6 of its length.
                let t0 = (o.0 + ml * 0.55, o.1 + ml * 0.16);
                b.stroke(&[t0, (t0.0 + ml * 0.08, t0.1 + ml * 0.16)], 3.0, 3.0, c, 0);
            }
        }
        Kit::Honeypot
        | Kit::Firefly
        | Kit::Ironclad
        | Kit::Replete
        | Kit::Oil
        | Kit::Bombardier => {
            // Small mandibles.
            b.stroke(
                &[(nose - 2.0, hmid - 2.0), (nose + 3.0, hmid - 4.0)],
                3.0,
                2.0,
                bone,
                0,
            );
        }
        Kit::Trilobite => {
            // A broad, spiky head shield.
            for i in 0..5 {
                let x = nose - 2.0 - i as f32 * 3.0;
                b.stroke(
                    &[
                        (x, (head_bot + head_h) as f32),
                        (
                            x + 2.5,
                            (head_bot + head_h) as f32 + 4.0 + (i % 2) as f32 * 3.0,
                        ),
                    ],
                    3.0,
                    1.0,
                    C::M(Metal::Armour, 0),
                    0,
                );
            }
        }
        Kit::Tortoise => {}
    }
    // (Firefly: the pronotum's hood over the head.)
    if kit == Kit::Firefly {
        b.stroke(
            &[
                (pu as f32 - 4.0, p_top0 as f32 - 2.0),
                (nose + 2.0, (head_bot + head_h) as f32 + 2.0),
            ],
            6.0,
            4.0,
            C::Acc(0, 0),
            0,
        );
    }
    // Legs: three, folded under in flight; three parts each (choice 11): a femur 4 tapering to
    // 3 blocks, bowed a block; a tibia 3 to 2 with a spur; a tarsus ending in a claw; the joints
    // swelling a block.
    let leg_k = match kit {
        Kit::Oil => 0.7,
        Kit::Stag | Kit::Hercules => 1.15,
        _ => 1.0,
    };
    let fl = hgt * 0.35 * leg_k;
    for lu in [(pu as f32 * 0.85), (pu as f32 * 0.3), (-(sl as f32) * 0.5)] {
        let base = (
            lu,
            if lu >= 0.0 {
                p_bot as f32
            } else {
                ab_bot(lu as i32) as f32
            },
        );
        let part = if lu >= 0.0 { 0 } else { 1 };
        let knee = (lu - fl * 0.5, base.1 - fl * 0.5);
        let ankle = if kit == Kit::Oil {
            (knee.0 + fl * 0.1, knee.1 - fl * 0.6)
        } else {
            (knee.0 + fl * 0.6, knee.1 - fl * 0.35)
        };
        let foot = (ankle.0 + fl * 0.2, ankle.1 - fl * 0.12);
        let bowed = ((base.0 + knee.0) * 0.5 - 1.0, (base.1 + knee.1) * 0.5 - 1.0);
        b.stroke(&[base, bowed, knee], 4.0, 3.0, C::M(Metal::Strut, 0), part);
        b.stroke(&[knee, ankle], 3.0, 2.0, C::M(Metal::Sinew, 0), part);
        b.stroke(&[foot, ankle], 2.0, 2.0, bone, part);
        let spur = ((knee.0 + ankle.0) * 0.5, (knee.1 + ankle.1) * 0.5 - 2.0);
        b.set(spur.0 as i32, spur.1 as i32, bone, part);
        b.stroke(&[knee, knee], 4.5, 4.5, bone, part);
        b.stroke(&[ankle, ankle], 3.5, 3.5, C::M(Metal::Strut, 0), part);
        b.stroke(&[foot, (foot.0 + 2.0, foot.1 - 1.5)], 2.0, 1.0, bone, part);
        // (Goliath: toothed shins.)
        if kit == Kit::Goliath {
            for j in 1..3 {
                let t = j as f32 / 3.0;
                b.set(
                    (knee.0 + (ankle.0 - knee.0) * t) as i32,
                    (knee.1 + (ankle.1 - knee.1) * t) as i32 - 2,
                    bone,
                    part,
                );
            }
        }
    }
    // Lift vents under the pronotum, the belly valve in front of the first segment's belly
    // (power comes in at the floor) and the back valve on top (it leaves from there: the
    // director's choice 6).
    let mut vents = Vec::new();
    for vu in [pu / 4, pu * 3 / 5] {
        b.set(vu, p_bot - 1, C::Vent, 0);
        b.set(vu + 1, p_bot - 1, C::Vent, 0);
        vents.push((vu as f32 + 1.0, p_bot as f32 - 1.0));
    }
    let du = -sl / 3;
    let dbot = bot_of.get(&du).copied().unwrap_or(ab_bot(du));
    for d in 0..3 {
        b.set(du + d, dbot - 1, C::Valve(0), 1);
    }
    let dock = (du as f32 + 1.5, dbot as f32 - 1.0);
    let ou = -sl / 2 - 2;
    let otop = top_of.get(&ou).copied().unwrap_or(ab_top(ou));
    let mut outlet = (ou as f32 + 1.0, otop as f32 + 1.0);
    if kit != Kit::Ironclad {
        for d in 0..3 {
            b.set(ou + d, otop + 1, C::Valve(1), 1);
        }
    }
    // (Bombardier: the end plate holds two reservoir bulbs and a turret nozzle, and its
    // couriers leave from there.)
    if kit == Kit::Bombardier {
        let (x, y) = ((tail_u - 3) as f32, (tt + tb) as f32 * 0.5);
        b.stroke(
            &[(x - 2.0, y + 3.0), (x - 2.0, y + 3.0)],
            6.0,
            6.0,
            C::Acc(1, 0),
            n as u8,
        );
        b.stroke(
            &[(x - 2.0, y - 3.0), (x - 2.0, y - 3.0)],
            6.0,
            6.0,
            C::Acc(1, -1),
            n as u8,
        );
        b.stroke(
            &[(x - 4.0, y), (x - 9.0, y + 3.0)],
            4.0,
            3.0,
            C::M(Metal::Strut, 0),
            n as u8,
        );
        outlet = (x - 9.0, y + 3.0);
    }
    // (Firefly: the last two segments' bellies a lantern: three rows of bone reflector with the
    // window over them.)
    if kit == Kit::Firefly && n >= 2 {
        for u in (-n * sl)..(-(n - 2) * sl) {
            if let Some(&bot) = bot_of.get(&u) {
                for w in bot..bot + 3 {
                    b.set(u, w, C::M(Metal::Bone, if w == bot + 2 { 1 } else { 0 }), n as u8);
                }
            }
        }
    }
    // (Tortoise: a shield seen side on as a dome of half-clear cells, joined to the body along
    // its whole top line and down to the belly line at both ends, its front lobe over the head;
    // veins radiating from the body, crossed now and then, thickening where they meet the
    // edge: the director's answers, choices 22-24.)
    if kit == Kit::Tortoise {
        let front = 6 + ri(8, 0, 4);
        let rear = 4 + ri(9, 0, 4);
        let over = 3 + ri(10, 0, 2);
        let fu1 = pu + hl.max(front) + 2;
        let fu0 = tail_u - 4 - rear;
        let mut bt: HashMap<i32, i32> = HashMap::new();
        let mut bb: HashMap<i32, i32> = HashMap::new();
        for (&(u, w), _) in b.m.iter() {
            let (u, w) = (u as i32, w as i32);
            let t = bt.entry(u).or_insert(w);
            *t = (*t).max(w);
            let o = bb.entry(u).or_insert(w);
            *o = (*o).min(w);
        }
        let top_max = (fu0..=fu1).filter_map(|u| bt.get(&u)).copied().max().unwrap_or(0) + over;
        let bel_front = p_bot;
        let bel_rear = tb;
        let cu = (fu0 + fu1) as f32 * 0.5;
        let ra = (fu1 - fu0) as f32 * 0.5;
        let base_w = (bel_front.min(bel_rear)) as f32;
        let s_top = |u: i32| -> i32 {
            let x = ((u as f32 - cu) / ra).clamp(-1.0, 1.0);
            (base_w + (top_max as f32 - base_w) * (1.0 - x * x).max(0.0).sqrt()).round() as i32
        };
        let mut shield: Vec<(i32, i32)> = Vec::new();
        for u in fu0..=fu1 {
            let st_ = s_top(u);
            // Over the head (and past it) from the belly line; past the end plate from the end's
            // belly; over the body from its top line.
            let lo = if u >= pu {
                bel_front
            } else if u < tail_u - 4 {
                bel_rear
            } else {
                bt.get(&u).map_or(bel_rear, |t| t + 1)
            };
            for w in lo..=st_ {
                match b.get(u, w) {
                    None => shield.push((u, w)),
                    Some(_) if u >= pu => shield.push((u, w)),
                    _ => {}
                }
            }
        }
        let over_body: std::collections::HashSet<(i32, i32)> =
            shield.iter().copied().filter(|&(u, w)| b.get(u, w).is_some()).collect();
        let fl_set: std::collections::HashSet<(i32, i32)> = shield.iter().copied().collect();
        for &(u, w) in &shield {
            let f = if over_body.contains(&(u, w)) { F_OVER } else { 0 };
            b.setf(u, w, C::Flange, 0, f);
        }
        // Veins from points along the top line, every 6-9 blocks, outward from the body's middle.
        let midw = (bel_front + top_max) as f32 * 0.45;
        let mut u = fu0 + 3;
        let mut i = 0u64;
        let mut rays: Vec<Vec<(i32, i32)>> = Vec::new();
        while u < fu1 - 2 {
            let from = (u as f32, bt.get(&u).map_or(base_w, |&t| t as f32 + 1.0));
            let d = (u as f32 - cu, from.1 - midw);
            let l = d.0.hypot(d.1).max(1.0);
            let dir = (d.0 / l, d.1 / l);
            let mut ray = Vec::new();
            for s in 0..80 {
                let (x, y) = (
                    (from.0 + dir.0 * s as f32).floor() as i32,
                    (from.1 + dir.1 * s as f32).floor() as i32,
                );
                if !fl_set.contains(&(x, y)) {
                    if s > 2 {
                        break;
                    }
                    continue;
                }
                ray.push((x, y));
            }
            // Thickening where it meets the edge: 2 blocks, no continuous rim.
            if let Some(&(x, y)) = ray.last() {
                for (dx, dy) in [(1, 0), (0, -1), (1, -1)] {
                    if fl_set.contains(&(x + dx, y + dy)) {
                        ray.push((x + dx, y + dy));
                    }
                }
            }
            rays.push(ray);
            u += 6 + ri(400 + i, 0, 3);
            i += 1;
        }
        for (j, ray) in rays.iter().enumerate() {
            for &(x, y) in ray {
                let f = if over_body.contains(&(x, y)) { F_OVER } else { 0 };
                b.setf(x, y, C::Vein, 0, f);
            }
            // Cross-veins to the next ray, 1-2 of them at uneven distances.
            if let Some(next) = rays.get(j + 1) {
                for c in 0..(1 + (r(600 + j as u64) < 0.5) as usize) {
                    let fr = 0.35 + 0.35 * r(700 + 2 * j as u64 + c as u64);
                    let (a, bb2) = (
                        ray.get((ray.len() as f32 * fr) as usize),
                        next.get((next.len() as f32 * fr) as usize),
                    );
                    if let (Some(&a), Some(&c2)) = (a, bb2) {
                        b.line(
                            (a.0 as f32 + 0.5, a.1 as f32 + 0.5),
                            (c2.0 as f32 + 0.5, c2.1 as f32 + 0.5),
                            |b, x, y| {
                                if fl_set.contains(&(x, y)) {
                                    let f = if over_body.contains(&(x, y)) { F_OVER } else { 0 };
                                    b.setf(x, y, C::Vein, 0, f);
                                }
                            },
                        );
                    }
                }
            }
        }
    }
    // Glass beside a rib or an end, and ribs touching glass.
    let tank_at = |b: &Build, u: i32, w: i32| b.get(u, w) == Some(C::Tank);
    let keys: Vec<(i16, i16)> = b.m.keys().copied().collect();
    let mut flag_fix = Vec::new();
    for &(u, w) in &keys {
        let (c, part, f) = b.m[&(u, w)];
        let (u, w) = (u as i32, w as i32);
        if c == C::Tank && (!tank_at(&b, u - 1, w) || !tank_at(&b, u + 1, w)) {
            flag_fix.push((u, w, c, part, f | F_WALL));
        }
        if f & F_RIB != 0 && !(tank_at(&b, u - 1, w) || tank_at(&b, u + 1, w)) {
            flag_fix.push((u, w, c, part, f & !F_RIB));
        }
    }
    for (u, w, c, part, f) in flag_fix {
        b.setf(u, w, c, part, f);
    }
    // Light steps: a block with nothing over it lit, nothing under it in shadow (the shield
    // doesn't count: it is half clear).
    let solid = |b: &Build, u: i16, w: i16| {
        b.m.get(&(u, w)).is_some_and(|x| !matches!(x.0, C::Flange | C::Vein))
    };
    let mut cells = Vec::with_capacity(keys.len());
    for (u, w) in keys {
        let (c, part, f) = b.m[&(u, w)];
        let above = solid(&b, u, w + 1);
        let below = solid(&b, u, w - 1);
        let step = if !above {
            1
        } else if !below {
            -1
        } else {
            0
        };
        let c = match c {
            C::M(m, 0) => C::M(m, step),
            C::Acc(n, 0) => C::Acc(n, step),
            c => c,
        };
        cells.push(Cell { u, w, c, part, f });
    }
    cells.sort_by_key(|c| (c.u, c.w));
    let (umin, umax) = (
        cells.iter().map(|c| c.u).min().unwrap_or(0),
        cells.iter().map(|c| c.u).max().unwrap_or(0),
    );
    let (wmin, wmax) = (
        cells.iter().map(|c| c.w).min().unwrap_or(0),
        cells.iter().map(|c| c.w).max().unwrap_or(0),
    );
    let gw = wmax - wmin + 1;
    let gu = umax - umin + 1;
    let mut grid = vec![0u32; gu as usize * gw as usize];
    let mut ext = vec![(i16::MAX, i16::MIN); gu as usize];
    let mut tanks = Vec::new();
    let mut ribs = Vec::new();
    for (i, c) in cells.iter().enumerate() {
        let (du, dw) = ((c.u - umin) as usize, (c.w - wmin) as usize);
        grid[du * gw as usize + dw] = i as u32 + 1;
        let e = &mut ext[du];
        e.0 = e.0.min(c.w);
        e.1 = e.1.max(c.w);
        if c.c == C::Tank {
            tanks.push(i as u32);
        }
        if c.f & F_RIB != 0 {
            ribs.push(i as u32);
        }
    }
    let mut top_w = vec![i16::MIN; gu as usize];
    for (&u, &t) in &top_of {
        let i = u - umin as i32;
        if i >= 0 && (i as usize) < top_w.len() {
            top_w[i as usize] = t as i16;
        }
    }
    let mid = ((umin + umax) as f32 * 0.5, (wmin + wmax) as f32 * 0.5);
    let (mut lo_sum, mut h_sum, mut nw) = (0.0f32, 0.0f32, 0.0f32);
    for &(lo, hi) in win.values() {
        if hi > lo {
            lo_sum += lo as f32;
            h_sum += (hi - lo) as f32;
            nw += 1.0;
        }
    }
    let (win_lo, win_h) = if nw > 0.0 {
        (lo_sum / nw, h_sum / nw)
    } else {
        (0.0, 1.0)
    };
    let tank_mid = (-(n * sl) as f32 * 0.5, win_lo + win_h * 0.5);
    // The colours that never change; grain on the accents as on the armour (choice 7).
    let eye_lit = |c: &Cell| c.f & F_SHEEN != 0;
    let base = cells
        .iter()
        .map(|c| {
            let gr = unit(
                ((c.u as i64 as u64) << 20) ^ (c.w as i64 as u64),
                seed ^ 0x6A,
            ) as f32;
            lin(match c.c {
                C::M(m, s) => m.lit(gr, s as i32),
                C::Acc(n, s) => {
                    let g3 = [0.9, 1.0, 1.1][((gr * 3.0) as usize).min(2)];
                    accents[n as usize].map(|x| {
                        (x * g3 * crate::machines::LIGHT_STEPS[(s.clamp(-1, 1) + 1) as usize])
                            .min(1.0)
                    })
                }
                C::Eye => Metal::Dark.lit(gr, if eye_lit(c) { 1 } else { 0 }),
                C::Spiracle => Metal::Dark.lit(gr, -1),
                C::Vein => Metal::Dark.lit(gr, 0),
                // The membrane above the fluid: dark grain a step down, its stretch marks a
                // step lighter (choice 10).
                C::Tank => Metal::Dark.lit(gr, if c.f & F_MARK != 0 { 0 } else { -1 }),
                _ => Metal::Dark.lit(gr, 0),
            })
        })
        .collect();
    Pic {
        cells,
        base,
        tanks,
        ribs,
        grid,
        u0: umin,
        w0: wmin,
        gw,
        ext,
        top_w,
        dock,
        outlet,
        vents,
        mid,
        len: (umax - umin) as f32,
        kit,
        segs,
        sl: sl as i16,
        bounds,
        seams,
        spiracles,
        lens_u: -(0.55 + 0.15 * r(70)) * (n * sl) as f32,
        lens_w: (1.2 + 0.8 * r(71)) * sl as f32,
        tank_mid,
        win_lo,
        win_h,
    }
}

/// Designs, each with the call it was last used on: past 600 the least recently used half go,
/// not all at once (the performance critic, 20 Dec: clearing it all rebuilt the fleet in one frame).
/// Keyed by the fill in eighths: the hull swells with the store.
#[allow(clippy::type_complexity)]
static PICS: LazyLock<Mutex<(u64, HashMap<(u64, u32, Kit, u8), (Arc<Pic>, u64)>)>> =
    LazyLock::new(|| Mutex::new((0, HashMap::new())));

/// New designs still allowed this frame (`draw` sets it).
static DESIGN_BUDGET: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

fn pic(seed: u64, segs: u32, max_segs: u32, kit: Kit, fill: f32) -> Arc<Pic> {
    pic_now(seed, segs, max_segs, kit, fill).expect("a design")
}

/// As `pic`, or none when this frame's new designs are spent and the ship has none to show
/// (a fleet loaded from a save comes in over a few frames, not one long one).
fn pic_now(seed: u64, segs: u32, max_segs: u32, kit: Kit, fill: f32) -> Option<Arc<Pic>> {
    let sw = (fill.clamp(0.0, 1.0) * 8.0).round() as u8;
    let mut g = PICS.lock().unwrap();
    g.0 += 1;
    let tick = g.0;
    let m = &mut g.1;
    if m.len() > 600 {
        let mut uses: Vec<u64> = m.values().map(|v| v.1).collect();
        uses.sort_unstable();
        let cut = uses[uses.len() / 2];
        m.retain(|_, v| v.1 > cut);
    }
    // (At most a few new designs a frame: the hull swells with the fill in eighths, and every
    // ship crossing one at once redesigned the fleet in one frame. The rest keep the nearest
    // they have until their turn.)
    if !m.contains_key(&(seed, segs, kit, sw)) {
        let left = DESIGN_BUDGET.load(std::sync::atomic::Ordering::Relaxed);
        if left == 0 {
            if let Some(near) = (0..=8u8)
                .filter(|&s| m.contains_key(&(seed, segs, kit, s)))
                .min_by_key(|&s| (s as i32 - sw as i32).abs())
            {
                let e = m.get_mut(&(seed, segs, kit, near)).unwrap();
                e.1 = tick;
                return Some(e.0.clone());
            }
            // (Or the one before it grew a segment.)
            if let Some(e) = m.iter_mut().find(|(k, _)| k.0 == seed && k.1 + 1 == segs && k.2 == kit) {
                e.1 .1 = tick;
                return Some(e.1 .0.clone());
            }
            return None;
        } else {
            DESIGN_BUDGET.store(left - 1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let e = m.entry((seed, segs, kit, sw)).or_insert_with(|| {
        (
            Arc::new(design(seed, segs, max_segs, kit, sw as f32 / 8.0)),
            0,
        )
    });
    e.1 = tick;
    Some(e.0.clone())
}

// ---- Flight and slosh ----

static TURN_AT: std::sync::LazyLock<Option<f64>> = std::sync::LazyLock::new(|| {
    std::env::var("DFT_SHIP_TURN_AT").ok().and_then(|v| v.parse().ok())
});

/// The turn (the director's answers, choices 18-21: a stall turn with a roll for its yaw, never
/// a flattened card): pull up 3 s, hang and roll 2.5 s, tip over 3 s, pull out 1.5 s.
const TURN_S: f64 = 10.0;
/// The fluid's one gravity in its tank (m/s²; the accuracy critic, 20 Dec: one gravity sets its
/// periods and its tilt alike). Slow and heavy (Benjamin, 10 Dec, of motion in big things).
const G_TANK: f64 = 4.0;

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// At `t` s into a turn: its pitch (rad, nose up), its roll (rad) and its climb (a share of
/// its length over its lane).
fn turn_at(t: f64) -> (f64, f64, f64) {
    use std::f64::consts::{FRAC_PI_2, PI};
    const DIVE: f64 = 0.35;
    let pitch = if t < 3.0 {
        FRAC_PI_2 * ease(t / 3.0)
    } else if t < 5.5 {
        FRAC_PI_2
    } else if t < 8.5 {
        FRAC_PI_2 + (FRAC_PI_2 + DIVE) * ease((t - 5.5) / 3.0)
    } else {
        PI + DIVE * (1.0 - ease((t - 8.5) / 1.5))
    };
    let roll = PI * ease((t - 3.25) / 2.0);
    let climb = if t < 3.0 {
        0.5 * ease(t / 3.0)
    } else if t < 5.5 {
        0.5
    } else if t < 8.5 {
        0.5 - 0.65 * ease((t - 5.5) / 3.0)
    } else {
        -0.15 * (1.0 - ease((t - 8.5) / 1.5))
    };
    (pitch, roll, climb)
}

/// Its speed through a turn, a share of what it came in at: along its old heading (+), then
/// none at the hang, then along its new one (-). Always moving but at the hang.
fn turn_speed(t: f64) -> f64 {
    if t < 3.0 {
        1.0 - ease(t / 3.0)
    } else if t < 5.5 {
        0.0
    } else {
        -ease((t - 5.5) / 4.5)
    }
}

/// A ship's flight and its fluid's motion (picture only; game time).
#[derive(Clone)]
struct Fly {
    a: f64,
    v: f64,
    target: f64,
    next: f64,
    /// +1 heading toward larger angles, -1 the other way; a turn under way since (game s), and
    /// the speed it came in at.
    facing: f64,
    turn: Option<(f64, f64)>,
    r: f64,
    rv: f64,
    acc: f64,
    /// The surface's and each interface's tilt (a share of the tank's length) and its rate.
    tilt: [f64; 5],
    tilt_v: [f64; 5],
    /// The fluid's pitch: the hull's, 0.6 s behind (choice 20).
    af: f64,
    last: f64,
}

struct State {
    fly: HashMap<u64, Fly>,
    /// Where each ship is this frame, for the couriers and the camera.
    now: Vec<ShipNow>,
    level: u8,
    top_kind: u8,
    full: bool,
}

/// A ship as drawn this frame: its middle, its belly valve (couriers in),
/// its back valve (couriers out), its up, its length (m).
#[derive(Clone, Copy, Debug)]
pub struct ShipNow {
    pub seed: u64,
    pub mid: (f64, f64),
    pub dock: (f64, f64),
    pub outlet: (f64, f64),
    pub up: (f64, f64),
    #[allow(dead_code)]
    pub len: f64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        fly: HashMap::new(),
        now: Vec::new(),
        level: 0,
        top_kind: 0,
        full: false,
    })
});

/// The ships as drawn last frame.
pub fn ships_now() -> Vec<ShipNow> {
    STATE.lock().unwrap().now.clone()
}

/// The belly valve of the ship nearest `p` (world m), for a courier bringing
/// a cell up; and the kind of cell the swarm packs now.
pub fn dock_near(p: (f64, f64)) -> Option<((f64, f64), u8)> {
    let s = STATE.lock().unwrap();
    s.now
        .iter()
        .min_by(|a, b| {
            let da = (a.dock.0 - p.0).hypot(a.dock.1 - p.1);
            let db = (b.dock.0 - p.0).hypot(b.dock.1 - p.1);
            da.total_cmp(&db)
        })
        .map(|n| (n.dock, s.level))
}

/// What the screen gives it: the store (its ships and kinds), the grid's
/// rates (E/s: made by other than the Accumulators, and spent), the time
/// (game s), the swarm's light colour and lamp pulse.
pub struct Inputs<'a> {
    pub store: &'a dft_sim::swarm::StoreView,
    pub made_other: f64,
    pub spent: f64,
    pub now: f64,
    pub lc: [f32; 3],
    pub lamp: f32,
}

/// DFT_SHIP_LAYERS="a,b,c,d,e": the layers drawn (each kind's share of the
/// tanks, lightest first) over the store's, for filming every kind.
static FORCED_LAYERS: LazyLock<Option<[f64; 5]>> = LazyLock::new(|| {
    let v: Vec<f64> = std::env::var("DFT_SHIP_LAYERS")
        .ok()?
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    (v.len() == 5).then(|| [v[0], v[1], v[2], v[3], v[4]])
});

/// The spectacle lever's parts for the ships (the cinematic critic's four, 20 Dec), each
/// through `unreal`: 0 at the real end, 1 today, 2 at the movie end.
#[derive(Clone, Copy)]
pub struct Show {
    pub jet: f32,
    pub slosh: f32,
    pub containment: f32,
    pub bloom: f32,
}

impl Show {
    fn now() -> Show {
        use dft_sim::spectacle::Part;
        Show {
            jet: crate::tune::unreal(Part::StoreJet) as f32,
            slosh: crate::tune::unreal(Part::StoreSlosh) as f32,
            containment: crate::tune::unreal(Part::StoreContainment) as f32,
            bloom: crate::tune::unreal(Part::StoreBloom) as f32,
        }
    }
    #[allow(dead_code)]
    pub const TODAY: Show = Show {
        jet: 1.0,
        slosh: 1.0,
        containment: 1.0,
        bloom: 1.0,
    };
}

/// Draw the ships over the swarm (its shape: `at(a)` its middle radius and
/// half thickness; `centre`, `half` its angular middle and half extent;
/// `whole` a closed ring), and the couriers between them and the swarm.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    scr: &Screen,
    to_screen: &dyn Fn(f64, f64) -> Vec2,
    at: &dyn Fn(f64) -> (f64, f64),
    centre: f64,
    half: f64,
    alt: f64,
    whole: bool,
    inp: &Inputs,
    pos: &mut Vec<[f32; 3]>,
    col: &mut Vec<[f32; 4]>,
) -> usize {
    // (DFT_SHIP_FAKE=n: n more ships of 9 segments, drawn only, for measuring a full fleet.)
    let fake = fake_count();
    let mut faked;
    let inp = if fake > 0 {
        faked = inp.store.clone();
        for i in 0..fake {
            faked
                .ships
                .push((dft_sim::cells::Store::seed_for(1000 + i), 9, 9, 0.0, 0.0));
        }
        &Inputs {
            store: &faked,
            made_other: inp.made_other,
            spent: inp.spent,
            now: inp.now,
            lc: inp.lc,
            lamp: inp.lamp,
        }
    } else {
        inp
    };
    let now = inp.now;
    DESIGN_BUDGET.store(2, std::sync::atomic::Ordering::Relaxed);
    let show = Show::now();
    let layers = FORCED_LAYERS.unwrap_or(inp.store.layers);
    let fill: f64 = layers.iter().sum::<f64>().min(1.0);
    let top_kind = (0..5)
        .find(|&k| layers[k] > 1e-4)
        .unwrap_or(inp.store.level as usize) as u8;
    let best_kind = (0..5).rev().find(|&k| layers[k] > 1e-4).unwrap_or(0) as u8;
    let mut st = STATE.lock().unwrap();
    st.level = inp.store.level;
    st.top_kind = top_kind;
    st.full = fill > 0.985;
    let top_at = |a: f64| -> f64 {
        let (m, h) = at(a);
        m + h
    };
    let mut quads = 0;
    let mut jobs: Vec<Job> = Vec::new();
    let mut now_list = Vec::with_capacity(inp.store.ships.len());
    let range = if whole {
        None
    } else {
        Some((centre - half * 0.85, centre + half * 0.85))
    };
    let seen: std::collections::HashSet<u64> = inp.store.ships.iter().map(|s| s.0).collect();
    st.fly.retain(|k, _| seen.contains(k));
    // (Anaemic ships drift slow and ride low; engorged ones cruise high: the cinematic critic,
    // 20 Dec, after the 20 Dec creature ruling "engorged when storage is full and anemic when
    // empty".)
    let speed_k = 0.5 + 0.5 * fill;
    let sag_m = LANE_M * 0.4 * (1.0 - fill);
    let slosh_k = show.slosh as f64;
    for (i, &(seed, segs, max_segs, built, grown)) in inp.store.ships.iter().enumerate() {
        let kit = kit_for(seed);
        let Some(p) = pic_now(seed, segs, max_segs, kit, fill as f32) else {
            continue;
        };
        let lane = (i % 3) as f64;
        let size = (p.len as f64 / 150.0).max(0.4);
        // Its flight (picture only): a cruising speed picked now and then, turning short of the
        // swarm's ends; easing to its lane over the swarm's top.
        let f = st.fly.entry(seed).or_insert_with(|| {
            let a0 = centre
                + (unit(seed, 1) - 0.5)
                    * if whole {
                        std::f64::consts::TAU
                    } else {
                        half * 1.4
                    };
            let r0 = top_at(a0) + CLEAR_M + lane * LANE_M;
            Fly {
                a: a0,
                v: 0.0,
                target: 0.0,
                next: now,
                facing: if unit(seed, 2) < 0.5 { 1.0 } else { -1.0 },
                turn: None,
                r: r0,
                rv: 0.0,
                acc: 0.0,
                tilt: [0.0; 5],
                tilt_v: [0.0; 5],
                af: 0.0,
                last: now,
            }
        });
        // Stepped in quarter seconds however far game time went (the performance critic, 20 Dec:
        // a clamped step flew them slower than the game at high speed).
        let t_end = now;
        let total = (t_end - f.last).clamp(0.0, 120.0);
        let n_sub = ((total / 0.25).ceil() as usize).max(1);
        let dt = total / n_sub as f64;
        let lt = (p.len as f64 * 0.6).max(20.0);
        let ht = (p.win_h as f64).max(4.0);
        for k in 0..n_sub {
            let now = t_end - total + dt * (k + 1) as f64;
            if dt <= 0.0 {
                break;
            }
            let building = now < built + BIRTH_S && built > 1.0;
            if now >= f.next {
                f.target = if building {
                    0.0
                } else {
                    (1.5 + 5.0 * unit(seed ^ (now as u64), 3)) / size.sqrt() * speed_k
                };
                f.next = now + 20.0 + 30.0 * unit(seed ^ (now as u64), 4);
            }
            let amax = 0.08 / size.sqrt();
            if let Some((t0, vin)) = f.turn {
                let tt = now - t0;
                if tt >= TURN_S {
                    f.turn = None;
                    f.facing = -f.facing;
                    f.acc = 0.0;
                    f.v = f.facing * vin;
                    f.target = vin;
                    f.next = now + 20.0;
                } else {
                    let v_new = f.facing * vin * turn_speed(tt);
                    f.acc = (v_new - f.v) / dt;
                    f.v = v_new;
                }
            } else {
                let want = f.target * f.facing;
                let mut turning = false;
                // (DFT_SHIP_TURN_AT=<game s>: every ship starts a turn then, for filming it.)
                if let Some(t_at) = *TURN_AT {
                    if now >= t_at && now - dt < t_at {
                        f.turn = Some((now, f.v.abs().max(0.8 / size.sqrt())));
                        turning = true;
                    }
                }
                if turning {
                } else if let Some((lo, hi)) = range {
                    let stop = (150.0 + p.len as f64 * 0.5) / f.r.max(1.0);
                    if (f.facing > 0.0 && f.a + stop > hi) || (f.facing < 0.0 && f.a - stop < lo) {
                        // It turns as it goes, never stopping first.
                        f.turn = Some((now, f.v.abs().max(0.8 / size.sqrt())));
                        turning = true;
                    }
                }
                if !turning {
                    let dv = (want - f.v).clamp(-amax * dt, amax * dt);
                    f.acc = dv / dt;
                    f.v += dv;
                }
            }
            f.a += f.v * dt / f.r.max(1.0);
            let r_want = top_at(f.a) + CLEAR_M + lane * LANE_M - sag_m
                + 1.5 * (now * 0.3 + unit(seed, 5) * 6.0).sin();
            f.rv += ((r_want - f.r) * 0.02 - f.rv * 0.25) * dt;
            f.r += f.rv * dt;
            // The fluid's pitch follows the hull's 0.6 s behind (choice 20).
            let pitch = f.turn.map_or(0.0, |(t0, _)| turn_at(now - t0).0);
            let af0 = f.af;
            f.af += (pitch - f.af) * (dt / 0.6).min(1.0);
            let af_rate = (f.af - af0) / dt;
            // The slosh: one gravity in the tank sets each mode's period (a shallow-water
            // standing wave in a tank L long and h deep) and its tilt (a / g); each interface
            // below 1.4x as large and slower by the root of its density step (the accuracy
            // critic's challenge, 20 Dec). Kicked by the hull's pitching.
            let k1 = std::f64::consts::PI / lt;
            let w0 = (k1 * G_TANK * (k1 * ht).tanh()).sqrt();
            for j in 0..5 {
                let w = w0 / std::f64::consts::SQRT_2.powi(j as i32);
                let zeta = (std::f64::consts::LN_2 / 20.0) / w;
                let eq = (-(f.acc * f.facing) / G_TANK - af_rate * 0.04)
                    * slosh_k
                    * 1.4f64.powi(j as i32);
                f.tilt_v[j] += (-(w * w) * (f.tilt[j] - eq) - 2.0 * zeta * w * f.tilt_v[j]) * dt;
                f.tilt[j] += f.tilt_v[j] * dt;
            }
        }
        f.last = t_end;
        let building = now < built + BIRTH_S && built > 1.0;
        let fl = f.clone();
        let (pitch, roll, climb) = fl
            .turn
            .map_or((0.0, 0.0, 0.0), |(t0, _)| turn_at(now - t0));
        let up = (fl.a.cos(), fl.a.sin());
        let rr = fl.r + climb * p.len as f64;
        let world = (up.0 * rr, up.1 * rr);
        // Its frame: u along its heading (its front where it goes), pitched and rolled in a turn.
        let face = fl.facing as f32;
        let sx = -face;
        let pitch_ang = pitch as f32 * sx.signum();
        let cr = roll.cos() as f32;
        let (pc, ps) = (pitch_ang.cos() as f64, pitch_ang.sin() as f64);
        let to_w = |u: f32, w: f32| -> (f64, f64) {
            let (du0, dw0) = (((u - p.mid.0) * sx) as f64, ((w - p.mid.1) * cr) as f64);
            let (du, dw) = (du0 * pc - dw0 * ps, du0 * ps + dw0 * pc);
            // (+u in the raster's frame points to smaller angles.)
            let tx = (up.1, -up.0);
            (
                world.0 + tx.0 * du + up.0 * dw,
                world.1 + tx.1 * du + up.1 * dw,
            )
        };
        let dock = to_w(p.dock.0, p.dock.1);
        let outlet = to_w(p.outlet.0, p.outlet.1);
        now_list.push(ShipNow {
            seed,
            mid: world,
            dock,
            outlet,
            up,
            len: p.len as f64,
        });
        let sp = to_screen(world.0, world.1);
        let reach = p.len / scr.mpp as f32;
        if sp.x.abs() > scr.w * 0.5 + reach || sp.y.abs() > scr.h * 0.5 + reach {
            continue;
        }
        DRAWN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let lean = if fl.turn.is_some() {
            0.0
        } else {
            (-fl.acc * 0.25).clamp(-0.03, 0.03) as f32
        };
        let ang = (up.1.atan2(up.0) - std::f64::consts::FRAC_PI_2) as f32 + lean + pitch_ang;
        // Growth: the newest segment budding (its blocks going on in a scattered order, each
        // flaring in the swarm's light as it goes on), or the whole ship being built.
        let grow = if building {
            Some((((now - built) / BIRTH_S) as f32, None))
        } else if grown > built + 0.5 && now < grown + GROW_S {
            Some((((now - grown) / GROW_S) as f32, Some(segs as u8)))
        } else {
            None
        };
        // The fluid's down in the ship's own frame (u along it, w up its back).
        let grav = (-(fl.af.sin()) as f32, -(fl.af.cos() * roll.cos()) as f32);
        let look = Look {
            layers,
            fill,
            best_kind,
            top_kind,
            level: inp.store.level,
            inflow: inp.made_other > 0.0,
            outflow: inp.spent > 0.0,
            lc: inp.lc,
            lamp: inp.lamp,
            grav,
            roll: roll as f32,
            bloom: None,
            show,
        };
        jobs.push(Job {
            p: p.clone(),
            sp,
            ang,
            sx,
            look,
            tilt: fl.tilt,
            seed,
            grow,
        });
        // Its light: from the window's lower side, the densest kind's lit step, two lights on a
        // long ship (choice 17).
        if fill > 0.01 {
            let k = best_kind as usize;
            let c = lit(k).map(|x| x * 255.0);
            let i = LIGHT[k] * (0.4 + 0.6 * fill as f32) * 1.6;
            let spots: &[f32] = if segs > 6 { &[0.3, 0.7] } else { &[0.5] };
            let tank_len = p.segs as f32 * p.sl as f32;
            for &s in spots {
                let (tx, ty) = to_w(-tank_len * s, p.win_lo + 2.0);
                crate::fx::emit(tx, ty, p.len as f64 * 0.35, c, i / spots.len() as f32);
            }
        }
        for &(vu, vw) in &p.vents {
            let (x, y) = to_w(vu, vw - 2.0);
            crate::fx::emit(x, y, 18.0, [255.0, 150.0, 60.0], 0.35 * (0.3 + 0.7 * fill as f32));
        }
    }
    st.now = now_list.clone();
    drop(st);
    // Deliveries: the up-couriers' arrivals at each ship's belly valve, for its bloom (the
    // cinematic critic, 20 Dec: a delivery is the loop's most repeated moment).
    let mut came = arrivals(&now_list, at, inp);
    came.extend(acc_arrivals(&now_list, now));
    for (si, age) in came {
        if let Some(j) = jobs.iter_mut().find(|j| j.seed == now_list[si].seed) {
            if j.look.bloom.is_none_or(|b| age < b.0) {
                j.look.bloom = Some((age, inp.store.level));
            }
        }
    }
    // (Each ship painted on its own thread, laid down in order: a crowd of them close in cost
    // 18 ms on one; the performance pass, 20 Dec. On the drawing helpers, not the simulation's
    // pool; buffers kept from frame to frame: the performance critic, 20 Dec.)
    {
        use rayon::prelude::*;
        let mut bufs = std::mem::take(&mut *BUFS.lock().unwrap());
        bufs.resize_with(jobs.len().max(bufs.len()), Default::default);
        crate::sim::on_draw_pool(|| {
            jobs.par_iter()
                .zip(bufs.par_iter_mut())
                .for_each(|(j, (ps, cs, q))| {
                    ps.clear();
                    cs.clear();
                    *q = paint(
                        scr, j.sp, j.ang, j.sx, &j.p, &j.look, &j.tilt, now, j.seed, j.grow, ps, cs,
                    );
                });
        });
        for (ps, cs, q) in bufs.iter().take(jobs.len()) {
            pos.extend_from_slice(ps);
            col.extend_from_slice(cs);
            quads += q;
        }
        *BUFS.lock().unwrap() = bufs;
    }
    quads += couriers(scr, to_screen, &now_list, at, alt, inp, top_kind, pos, col);
    quads
}

/// One ship to paint this frame.
struct Job {
    p: Arc<Pic>,
    sp: Vec2,
    ang: f32,
    sx: f32,
    look: Look,
    tilt: [f64; 5],
    seed: u64,
    grow: Option<(f32, Option<u8>)>,
}

/// What every ship shows this frame: the store's layers and fill, the kinds
/// at the bottom and top and the one packed now, whether power comes in and
/// goes out, the swarm's light colour and lamp pulse; and this ship's own: its fluid's down
/// (in its own frame), its roll, a delivery's bloom (s since, the kind), the lever.
#[derive(Clone)]
pub struct Look {
    pub layers: [f64; 5],
    pub fill: f64,
    pub best_kind: u8,
    pub top_kind: u8,
    pub level: u8,
    #[allow(dead_code)]
    pub inflow: bool,
    pub outflow: bool,
    pub lc: [f32; 3],
    pub lamp: f32,
    pub grav: (f32, f32),
    pub roll: f32,
    pub bloom: Option<(f32, u8)>,
    pub show: Show,
}

/// The ships' delivery couriers that reached a belly valve in the last 2 s: (ship, s since).
fn arrivals(ships: &[ShipNow], at: &dyn Fn(f64) -> (f64, f64), inp: &Inputs) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    if ships.is_empty() {
        return out;
    }
    let per_s = (inp.made_other / COURIER_E).min(6.0);
    if per_s <= 0.0 {
        return out;
    }
    let now = inp.now;
    let s0 = ((now - 24.0) / COURIER_SLOT).floor() as i64;
    let s1 = (now / COURIER_SLOT).floor() as i64;
    for s in s0..=s1 {
        for k in 0..couriers_in(s, per_s, false) {
            let id = courier_id(s, k, false);
            let si = (unit(id, 1) * ships.len() as f64) as usize % ships.len();
            let ship = &ships[si];
            let (from, to) = courier_ends(ship, id, at, false);
            let dist = (to.0 - from.0).hypot(to.1 - from.1);
            let t0 = s as f64 * COURIER_SLOT + unit(id, 3) * COURIER_SLOT;
            let age = now - (t0 + (dist / COURIER_SPEED).max(1.0));
            if (0.0..2.0).contains(&age) {
                out.push((si, age as f32));
            }
        }
    }
    out
}

const COURIER_E: f64 = 400.0;
const COURIER_SPEED: f64 = 35.0;
const COURIER_SLOT: f64 = 1.0;

fn couriers_in(s: i64, per_s: f64, down: bool) -> i64 {
    per_s.floor() as i64
        + if unit(s as u64, if down { 11 } else { 12 }) < per_s.fract() {
            1
        } else {
            0
        }
}

fn courier_id(s: i64, k: i64, down: bool) -> u64 {
    (s as u64) << 8 ^ k as u64 ^ if down { 0xD0 } else { 0x0D }
}

/// Where courier `id` flies from and to: a ship's back valve down to the swarm, or the swarm up
/// to its belly valve.
fn courier_ends(
    ship: &ShipNow,
    id: u64,
    at: &dyn Fn(f64) -> (f64, f64),
    down: bool,
) -> ((f64, f64), (f64, f64)) {
    let a = ship.mid.1.atan2(ship.mid.0)
        + (unit(id, 2) - 0.5) * 600.0 / ship.mid.0.hypot(ship.mid.1).max(1.0);
    let (m, _) = at(a);
    let sw = (a.cos() * m, a.sin() * m);
    if down {
        (ship.outlet, sw)
    } else {
        (sw, ship.dock)
    }
}

// ---- The fluid ----

/// The fluid in one ship this frame, in its own frame (the director's answers, choices 1-5;
/// the accuracy critic, 20 Dec): its levels found by volume along the fluid's own up, so what
/// is drawn holds what the store holds; each interface moving its own way; the singularity a
/// lens on the floor that everything above bulges over.
struct Geom {
    up: (f32, f32),
    e: (f32, f32),
    x0: i32,
    floor: Vec<f32>,
    ceil: Vec<f32>,
    /// Per bin (a block across, along `e`): the lens's top (the floor where there is none), and
    /// each lighter kind's top (an absent kind's at the one under it).
    lens: Vec<f32>,
    tops: Vec<[f32; 4]>,
    /// Flares lifting fusion's top (bin x, height), for colouring them.
    flare_h: Vec<f32>,
    present: [bool; 5],
    surface: usize,
    densest: usize,
    thickest: usize,
    lens_x: f32,
    lens_hw: (f32, f32),
    /// Which way along `e` is forward (the ship's head).
    fwd: f32,
    /// The singularity's jet now: its x and half width.
    jet: Option<(f32, f32)>,
    /// A delivery's bloom: its x, s since, the kind.
    bloom: Option<(f32, f32, usize)>,
    level: bool,
}

/// A fusion flare: where along the tank (0-1), when (game s), how high (blocks).
fn flares(seed: u64, now: f64, every: f64, back: f64) -> Vec<(f32, f64, f32)> {
    let mut out = Vec::new();
    let s0 = ((now - back) / every).floor() as i64;
    let s1 = (now / every).floor() as i64;
    for s in s0..=s1 {
        let h = (seed ^ 0xF1A2E) ^ (s as u64).wrapping_mul(0x9E37);
        let t0 = (s as f64 + 0.67 * unit(h, 1)) * every;
        if t0 <= now {
            out.push((unit(h, 2) as f32, t0, 3.0 + 2.0 * unit(h, 3) as f32));
        }
    }
    out
}

impl Geom {
    fn new(p: &Pic, look: &Look, tilt: &[f64; 5], now: f64, seed: u64, g: f32) -> Geom {
        let n = (look.grav.0 * look.grav.0 + look.grav.1 * look.grav.1)
            .sqrt()
            .max(1e-3);
        let up = (-look.grav.0 / n, -look.grav.1 / n);
        let e = (up.1, -up.0);
        let level = up.1 > 0.95;
        let fwd = if e.0 >= 0.0 { 1.0 } else { -1.0 };
        let layers = look.layers;
        let present = layers.map(|l| l > 1e-4);
        let xy = |c: &Cell| {
            let (u, w) = (c.u as f32 + 0.5, c.w as f32 + 0.5);
            (u * e.0 + w * e.1, u * up.0 + w * up.1)
        };
        let (mut xmin, mut xmax) = (f32::MAX, f32::MIN);
        for &i in &p.tanks {
            let (x, _) = xy(&p.cells[i as usize]);
            xmin = xmin.min(x);
            xmax = xmax.max(x);
        }
        if p.tanks.is_empty() {
            xmin = 0.0;
            xmax = 0.0;
        }
        let x0 = xmin.floor() as i32;
        let nb = (xmax.floor() as i32 - x0 + 1).max(1) as usize;
        let mut floor = vec![f32::MAX; nb];
        let mut ceil = vec![f32::MIN; nb];
        let mut etas = Vec::with_capacity(p.tanks.len());
        for &i in &p.tanks {
            let (x, eta) = xy(&p.cells[i as usize]);
            let b = ((x.floor() as i32 - x0).max(0) as usize).min(nb - 1);
            floor[b] = floor[b].min(eta - 0.5);
            ceil[b] = ceil[b].max(eta + 0.5);
            etas.push((b, eta));
        }
        for b in 0..nb {
            if floor[b] > ceil[b] {
                // (A bin with no glass: its neighbour's.)
                let (f, c) = if b > 0 { (floor[b - 1], ceil[b - 1]) } else { (0.0, 0.0) };
                floor[b] = f;
                ceil[b] = c;
            }
        }
        // (Each bin's floor and ceiling the lowest and highest of its neighbours': a bin through
        // a rib has glass only high up, and the lens stood up there as a spike.)
        let (f0, c0) = (floor.clone(), ceil.clone());
        for b in 0..nb {
            let (lo, hi) = (b.saturating_sub(3), (b + 3).min(nb - 1));
            floor[b] = (lo..=hi).map(|i| f0[i]).fold(f32::MAX, f32::min);
            ceil[b] = (lo..=hi).map(|i| c0[i]).fold(f32::MIN, f32::max);
        }
        let total = p.tanks.len().max(1) as f32;
        let extent = (xmax - xmin).max(1.0);
        let h_mean = (0..nb).map(|b| ceil[b] - floor[b]).sum::<f32>() / nb as f32;
        // The lens (choice 4): its area the singularity's share of the window, a parabola on
        // the floor; steeper toward the heading; never under 8 by 4 blocks (4 by 2 cells far
        // off). Pitched, it slides to the middle of what is then the floor.
        let mut lens = floor.clone();
        let mut lens_x = 0.0;
        let mut lens_hw = (1.0, 1.0);
        let mut lens_n = 0usize;
        if present[4] {
            let area = layers[4] as f32 * total;
            let xl = (p.lens_u + 0.5) * e.0 + (p.win_lo + p.win_h * 0.5) * e.1;
            let lv = up.1.abs().clamp(0.0, 1.0);
            lens_x = (xmin + xmax) * 0.5 + (xl - (xmin + xmax) * 0.5) * lv;
            let mut w = p.lens_w.clamp((8.0f32).max(4.0 * g), extent);
            // (A low dome, about four times as wide as deep: 40 by 10 blocks at a 0.08 share in
            // the director's mock.)
            let mut d = 1.5 * area / w;
            if d > 0.35 * h_mean {
                w = (1.5 * area / (0.35 * h_mean)).min(extent);
                d = 1.5 * area / w;
            }
            d = d.max((4.0f32).max(2.0 * g));
            lens_hw = (0.6 * w, 0.4 * w);
            for b in 0..nb {
                let x = (x0 + b as i32) as f32 + 0.5;
                let dx = x - lens_x;
                let hw = if dx * fwd > 0.0 { lens_hw.1 } else { lens_hw.0 };
                let q = 1.0 - (dx / hw).powi(2);
                if q > 0.0 {
                    lens[b] = floor[b] + d * q;
                }
            }
        }
        // (More singularity than a lens holds lies as a level pool round it.)
        if present[4] {
            let area = layers[4] as f32 * total;
            let held = |zl: f32| {
                etas.iter()
                    .filter(|&&(b, eta)| eta < lens[b].max(zl))
                    .count() as f32
            };
            let lo0 = floor.iter().copied().fold(f32::MAX, f32::min);
            if held(lo0) < area {
                let (mut lo, mut hi) = (lo0, ceil.iter().copied().fold(f32::MIN, f32::max));
                for _ in 0..24 {
                    let m = 0.5 * (lo + hi);
                    if held(m) < area {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                for l in lens.iter_mut() {
                    *l = l.max(hi);
                }
            }
        }
        // The levels: the lighter kinds fill what the lens leaves, densest lowest, by volume.
        let emin = etas.iter().map(|e| e.1).fold(f32::MAX, f32::min);
        let emax = etas.iter().map(|e| e.1).fold(f32::MIN, f32::max);
        let nh = ((emax - emin).ceil() as usize + 2).max(1);
        let mut hist = vec![0u32; nh];
        for &(b, eta) in &etas {
            if present[4] && eta < lens[b] {
                lens_n += 1;
                continue;
            }
            let i = ((eta - emin).floor() as usize).min(nh - 1);
            hist[i] += 1;
        }
        let _ = lens_n;
        let level_at = |target: f32| -> f32 {
            let mut cum = 0.0f32;
            for (i, &c) in hist.iter().enumerate() {
                let c = c as f32;
                if cum + c >= target && c > 0.0 {
                    return emin - 0.5 + i as f32 + (target - cum) / c;
                }
                cum += c;
            }
            emax + 0.5
        };
        let mut z = [emin - 0.5; 4];
        let mut acc = 0.0f32;
        for k in (0..4).rev() {
            acc += layers[k] as f32 * total;
            z[k] = if acc > 0.0 { level_at(acc) } else { emin - 0.5 };
        }
        let surface = (0..5).find(|&k| present[k]).unwrap_or(4);
        let densest = (0..5).rev().find(|&k| present[k]).unwrap_or(0);
        let thickest = (0..5)
            .max_by(|&a, &b| layers[a].total_cmp(&layers[b]))
            .unwrap_or(0);
        // The jet (cinematic): from the lens's crest up and out of the back into space.
        let sj = look.show.jet.max(0.0);
        let m = (sj - 1.0).max(0.0);
        let (jw, jdur, jevery) = (
            2.0 + m,
            1.2 + 0.8 * m as f64,
            (32.5 - 17.5 * m as f64) / (sj as f64).clamp(0.2, 1.0),
        );
        let slot = (now / jevery).floor();
        let jt0 = slot * jevery + (jevery - jdur) * unit(seed ^ slot as u64, 0x1E8);
        let jet = (present[4] && sj > 0.0 && now >= jt0 && now - jt0 < jdur)
            .then_some((lens_x, jw * 0.5));
        let bloom = look.bloom.map(|(age, k)| {
            let (u, w) = (p.dock.0, p.dock.1 + 2.0);
            (u * e.0 + w * e.1, age, k as usize)
        });
        // Fusion's flares: every 3-6 s (with the lever), doming 3-5 blocks into the layer above.
        let every = 4.5 / look.show.containment.max(0.2) as f64;
        let fl: Vec<(f32, f32, f32)> = if present[2] {
            flares(seed, now, every, 1.5)
                .into_iter()
                .filter(|f| now - f.1 < 1.5)
                .map(|(xs, t0, h)| {
                    let ph = ((now - t0) / 1.5) as f32;
                    (xmin + xs * extent, h * (std::f32::consts::PI * ph).sin(), 0.0)
                })
                .collect()
        } else {
            Vec::new()
        };
        let mut tops = vec![[0.0f32; 4]; nb];
        let mut flare_h = vec![0.0f32; nb];
        let th = |k: usize| -> f32 {
            let lower = (k + 1..4).find(|&j| present[j]).map_or(emin - 0.5, |j| z[j]);
            (z[k] - lower).max(0.0)
        };
        let t = now;
        let c_mean = (0..nb).map(|b| ceil[b]).sum::<f32>() / nb as f32;
        // Each interface's shape here, made to average nothing over the tank so what is drawn
        // holds what the store holds (the accuracy critic, 20 Dec: shapes that add no volume).
        let mut dk = vec![[0.0f32; 4]; nb];
        for b in 0..nb {
            let x = (x0 + b as i32) as f32 + 0.5;
            let xn = (x - xmin) / extent;
            let bulge = if present[4] {
                let dx = (x - lens_x).abs();
                3.0 * (1.0 - dx / (lens_hw.0 + lens_hw.1)).max(0.0)
            } else {
                0.0
            };
            for k in 0..4 {
                if !present[k] {
                    continue;
                }
                let j = k.saturating_sub(surface).min(4);
                let slosh = tilt[j] as f32 * (xn - 0.5) * 2.0 * extent * 0.5;
                // The calm line: combustible on fission stays glassy (choice 3).
                let idle = if k == 1 && present[0] {
                    0.0
                } else {
                    let k1 = std::f64::consts::PI / extent as f64;
                    let w = (k1 * G_TANK * (k1 * h_mean as f64).tanh()).sqrt()
                        / std::f64::consts::SQRT_2.powi(j as i32);
                    0.006
                        * extent
                        * 1.4f32.powi(j as i32)
                        * (std::f32::consts::PI * xn).cos()
                        * (t * w + unit(seed, 9 + j as u64) * 6.0).cos() as f32
                };
                let above = if k == surface {
                    (h_mean * 0.25).min(c_mean - z[k]).max(0.0)
                } else {
                    let up_k = (0..k).rev().find(|&i| present[i]).unwrap_or(k);
                    0.45 * th(k).min(th(up_k))
                };
                let mut d = (slosh + idle).clamp(-above, above);
                d += bulge * if k == surface { 0.5 } else { 1.0 };
                if k == 2 && k != surface {
                    // Fusion's top domes over each convection roll.
                    let roll = (2.0 * th(2)).max(6.0);
                    d += 1.5
                        * ((x / roll * std::f32::consts::TAU + t as f32 * 0.4).sin()).max(0.0);
                }
                if k == 2 {
                    for &(fx, h, _) in &fl {
                        let lift = h * (1.0 - (x - fx).abs() / 3.0).max(0.0);
                        if lift > flare_h[b] {
                            flare_h[b] = lift;
                        }
                    }
                    d += flare_h[b];
                }
                if k == 3 && level {
                    // Antimatter: a lozenge per segment, clear of the ribs (choice 3).
                    let dist = p
                        .bounds
                        .iter()
                        .map(|&ub| (x - ub as f32).abs())
                        .fold(f32::MAX, f32::min);
                    d -= (3.0 - dist).max(0.0) * 0.8;
                }
                if let Some((jx, jhw)) = jet {
                    d += 2.0 * (1.0 - ((x - jx).abs() - jhw).max(0.0) / 2.0).max(0.0);
                }
                if let Some((bx, age, _)) = bloom {
                    let reach = 4.0 + 4.0 * (age / 2.0).min(1.0);
                    if (x - bx).abs() < reach {
                        d += look.show.bloom * (1.0 - age / 2.0).max(0.0);
                    }
                }
                dk[b][k] = d;
            }
        }
        // (Weighted by each column's glass, as volume is.)
        let wsum: f32 = (0..nb).map(|b| (ceil[b] - floor[b]).max(0.0)).sum::<f32>().max(1.0);
        for k in 0..4 {
            let mean = (0..nb).map(|b| dk[b][k] * (ceil[b] - floor[b]).max(0.0)).sum::<f32>() / wsum;
            for row in dk.iter_mut() {
                row[k] -= mean;
            }
        }
        for b in 0..nb {
            let base = if present[4] { lens[b].max(floor[b]) } else { floor[b] };
            let mut lower = base;
            for k in (0..4).rev() {
                if !present[k] {
                    tops[b][k] = lower;
                    continue;
                }
                let top = (z[k] + dk[b][k]).min(ceil[b]).max(lower + 1.0);
                tops[b][k] = top;
                lower = top;
            }
        }
        Geom {
            up,
            e,
            x0,
            floor,
            ceil,
            lens,
            tops,
            flare_h,
            present,
            surface,
            densest,
            thickest,
            lens_x,
            lens_hw,
            fwd,
            jet,
            bloom,
            level,
        }
    }

    fn xy(&self, u: f32, w: f32) -> (f32, f32) {
        (
            u * self.e.0 + w * self.e.1,
            u * self.up.0 + w * self.up.1,
        )
    }

    /// The pic point at (x, eta).
    fn uw(&self, x: f32, eta: f32) -> (f32, f32) {
        (
            x * self.e.0 + eta * self.up.0,
            x * self.e.1 + eta * self.up.1,
        )
    }

    fn bin(&self, x: f32) -> usize {
        ((x.floor() as i32 - self.x0).max(0) as usize).min(self.tops.len() - 1)
    }

    /// The fluid's top at x (the lens's if it is all there is).
    fn surface_at(&self, b: usize) -> f32 {
        if self.surface < 4 {
            self.tops[b][self.surface]
        } else {
            self.lens[b]
        }
    }

    /// What is at (x, eta): the kind, how far under its top, its thickness here and how far over
    /// the floor (blocks); none above the fluid.
    fn kind_at(&self, x: f32, eta: f32) -> Option<(usize, f32, f32, f32)> {
        let b = self.bin(x);
        let base = self.floor[b];
        if self.present[4] && eta < self.lens[b] {
            return Some((4, self.lens[b] - eta, self.lens[b] - base, eta - base));
        }
        let mut lower = if self.present[4] {
            self.lens[b].max(base)
        } else {
            base
        };
        for k in (0..4).rev() {
            if !self.present[k] {
                continue;
            }
            let top = self.tops[b][k];
            if eta < top {
                return Some((k, top - eta, top - lower, eta - base));
            }
            lower = top;
        }
        None
    }
}

/// Antimatter's wall flashes this frame and the scorches they left (cell, colour): each lands on
/// a rib in the antimatter band, PLASMA 0 for 0.4 s stepped down; one in five leaves a SOOT 4
/// scorch for 60 s (choice 15). And fusion's flares that reached the back plate: a SOOT 2
/// scorch 3-5 blocks wide for 60 s (choice 14).
fn hull_marks(p: &Pic, geo: &Geom, look: &Look, now: f64, seed: u64) -> HashMap<u32, [f32; 3]> {
    let mut out = HashMap::new();
    let c = look.show.containment.max(0.0) as f64;
    if geo.present[3] && !p.ribs.is_empty() && c > 0.0 {
        let rate = 1.5 * c;
        let (i0, i1) = (((now - 60.0) * rate).floor() as i64, (now * rate).floor() as i64);
        for i in i0..=i1 {
            let h = seed ^ 0xA71A ^ (i as u64).wrapping_mul(0x9E37_79B9);
            let t0 = (i as f64 + 0.8 * unit(h, 1)) / rate;
            let age = now - t0;
            if age < 0.0 {
                continue;
            }
            let scorch = unit(h, 2) < 0.2;
            if age >= 0.4 && !scorch {
                continue;
            }
            let ci = p.ribs[(unit(h, 3) * p.ribs.len() as f64) as usize % p.ribs.len()];
            let cell = &p.cells[ci as usize];
            let (x, eta) = geo.xy(cell.u as f32 + 0.5, cell.w as f32 + 0.5);
            if geo.kind_at(x, eta).map(|k| k.0) != Some(3) {
                continue;
            }
            let col = if age < 0.4 {
                st(PLASMA, (age / 0.1) as usize)
            } else {
                st(SOOT.0, 4)
            };
            out.insert(ci, col);
        }
    }
    if geo.present[2] && geo.level {
        let every = 4.5 / look.show.containment.max(0.2) as f64;
        let extent = geo.tops.len() as f32;
        for (xs, t0, h) in flares(seed, now, every, 60.0) {
            let x = geo.x0 as f32 + xs * extent;
            let b = geo.bin(x);
            if geo.tops[b][2] + h < geo.ceil[b] - 3.0 {
                continue;
            }
            let fresh = now - t0 < 1.5;
            let wide = 3 + (unit(seed ^ (t0 * 10.0) as u64, 5) * 3.0) as i32;
            let u_c = x.floor() as i32;
            for du in -(wide / 2)..=(wide / 2) {
                let u = u_c + du;
                let Some(top) = p.top_at(u) else { continue };
                // The first rows of plate over the window.
                for dw in 0..4 {
                    let w = geo.ceil[b].floor() as i32 + dw;
                    if w > top as i32 {
                        break;
                    }
                    if let Some(ci) = p.at(u, w) {
                        if p.cells[ci].f & F_BACK != 0 {
                            out.insert(
                                ci as u32,
                                if fresh { st(HALO.0, 4) } else { st(SOOT.0, 2) },
                            );
                        }
                    }
                }
            }
        }
    }
    out
}

/// Paint a ship's blocks with its middle at `sp` on screen, turned by `ang`, its length scaled
/// by `sx` (negative: mirrored), rolled by `look.roll` about its long axis (drawn as a
/// cylinder, so its outline never narrows: choice 19), its fluid sloshed by `tilt`; `grow` the
/// share of a build done and the part being built (none: the whole ship).
#[allow(clippy::too_many_arguments)]
fn paint(
    scr: &Screen,
    sp: Vec2,
    ang: f32,
    sx: f32,
    p: &Pic,
    look: &Look,
    tilt: &[f64; 5],
    now: f64,
    seed: u64,
    grow: Option<(f32, Option<u8>)>,
    pos: &mut Vec<[f32; 3]>,
    col: &mut Vec<[f32; 4]>,
) -> usize {
    use std::f32::consts::PI;
    let fill = look.fill;
    let lc = look.lc;
    let mut ras = Raster::new(scr, sp, ang);
    let g = ras.grid() as i32;
    let gf = g as f32;
    let grow_p = grow.map(|x| x.0);
    let growing_part = grow.and_then(|x| x.1);
    let building = grow.is_some() && growing_part.is_none();
    let geo = Geom::new(p, look, tilt, now, seed, gf);
    let marks = if g <= 3 {
        hull_marks(p, &geo, look, now, seed)
    } else {
        HashMap::new()
    };
    let roll = look.roll;
    let rolling = roll > 0.02 && roll < PI - 0.02;
    let flipped = roll >= PI - 0.02;
    // The singularity's sag in the back plate over its lens (choice 16), level only.
    let sag = |u: i32| -> i32 {
        if !(geo.present[4] && geo.level) {
            return 0;
        }
        let hw = (geo.lens_hw.0 + geo.lens_hw.1) * 0.5;
        let lu = geo.lens_x;
        (2.0 * (1.0 - (u as f32 + 0.5 - lu).abs() / hw)).round().clamp(0.0, 2.0) as i32
    };
    let membrane_k = |k: usize| k;
    let _ = membrane_k;
    // Each block's colour now (none: not drawn).
    let shade = |ci: usize| -> Option<[f32; 4]> {
        let c = &p.cells[ci];
        if let Some(gp) = grow_p {
            if building || growing_part == Some(c.part) {
                let h = unit(((c.u as i64 as u64) << 16) ^ (c.w as i64 as u64), seed) as f32;
                if h > gp {
                    return None;
                }
                if gp - h < 0.06 {
                    return Some(lin([lc[0] * 1.6, lc[1] * 1.6, lc[2] * 1.6]));
                }
            }
        }
        if let Some(m) = marks.get(&(ci as u32)) {
            return Some(lin(*m));
        }
        let rgbv: [f32; 3] = match c.c {
            C::M(_, s) | C::Acc(_, s) => {
                if c.f & F_BACK != 0 {
                    let sg = sag(c.u as i32);
                    if sg > 0 {
                        if let Some(top) = p.top_at(c.u as i32) {
                            let cut = top as i32 - sg;
                            if (c.w as i32) > cut {
                                return None;
                            }
                            if c.w as i32 == cut {
                                return Some(lin(Metal::Light.lit(0.5, 1)));
                            }
                        }
                    }
                }
                if c.f & F_BELLY != 0 && geo.present[0] {
                    // Combustible's grime (choice 12).
                    return Some(lin(st(SOOT.0, (3 - s as i32).clamp(1, 5) as usize)));
                }
                if c.f & F_RIB != 0 && geo.present[1] {
                    // Fission seeping at the ribs in its band (choice 13).
                    let (x, eta) = geo.xy(c.u as f32 + 0.5, c.w as f32 + 0.5);
                    if geo.kind_at(x, eta).map(|k| k.0) == Some(1) {
                        return Some(lin(st(CRIT.0, 3)));
                    }
                }
                return Some(p.base[ci]);
            }
            C::Eye | C::Spiracle | C::Vein => {
                if c.f & F_OVER != 0 && c.c == C::Vein {
                    return Some(p.base[ci]);
                }
                return Some(p.base[ci]);
            }
            C::Valve(k) => {
                let open = if k == 0 {
                    look.bloom.is_some_and(|b| b.0 < 0.6)
                } else {
                    look.outflow
                };
                if open {
                    lit(if k == 0 {
                        look.level as usize
                    } else {
                        look.top_kind as usize
                    })
                } else {
                    return Some(p.base[ci]);
                }
            }
            C::Vent => crate::machines::VENT_FLAME[1],
            C::Lamp => {
                // Hot when the store is full (the cinematic critic, 20 Dec).
                let k = look.lamp * (0.4 + 0.8 * fill as f32);
                [lc[0] * k, lc[1] * k, lc[2] * k]
            }
            C::Flange => {
                // The shield's cells, stepped by the fill (choice 24); half clear over the body.
                let d = look.best_kind as usize;
                // (The singularity's body is black: its shield takes ION's dark steps, or it
                // vanishes against space.)
                let cc = if fill >= 2.0 / 3.0 {
                    if d == 4 { st(ION, 4) } else { body(d) }
                } else if fill >= 1.0 / 3.0 {
                    match d {
                        0 => st(FIRE, 6),
                        1 => st(CRIT.0, 5),
                        2 => st(HALO.0, 5),
                        3 => st(PLASMA, 6),
                        _ => st(ION, 5),
                    }
                } else {
                    st(FIRE, 5)
                };
                if c.f & F_OVER != 0 {
                    let a = Metal::Armour.lit(0.5, 0);
                    [
                        (cc[0] + a[0]) * 0.5,
                        (cc[1] + a[1]) * 0.5,
                        (cc[2] + a[2]) * 0.5,
                    ]
                } else {
                    cc
                }
            }
            C::Tank => {
                if growing_part == Some(c.part) && grow_p.is_some() {
                    return Some(p.base[ci]);
                }
                return fluid_at(p, &geo, look, c, ci, now, seed, gf);
            }
        };
        Some(lin(rgbv))
    };
    let rx = |u: f32| (u + 0.5 - p.mid.0) * sx;
    if rolling {
        // The roll, as a cylinder (choice 19): each column's blocks round its axis; a screen row
        // s across it shows the surface at angle roll + asin(s / R), the far flank as the near.
        let axis = p.mid.1;
        for (iu, &(lo, hi)) in p.ext.iter().enumerate() {
            if lo > hi {
                continue;
            }
            let u = p.u0 as i32 + iu as i32;
            if g > 1 && u.rem_euclid(g) != 0 {
                continue;
            }
            let rr = ((hi as f32 + 1.0 - axis).max(axis - lo as f32)).max(1.0);
            let n = rr.ceil() as i32;
            let mut s = -n;
            while s <= n {
                let sc = s as f32 + 0.5;
                let th = roll + (sc / rr).clamp(-1.0, 1.0).asin();
                let w = (axis + rr * th.sin()).floor() as i32;
                // The suture between the wing cases, where the back faces the eye (choice 19).
                if (th - PI * 0.5).abs() * rr < 0.5 && p.at(u, w).is_some_and(|ci| p.cells[ci].f & F_BACK != 0) {
                    ras.put_at(rx(u as f32), sc, lin(Metal::Dark.lit(0.5, -1)));
                    s += g;
                    continue;
                }
                if let Some(ci) = p.at(u, w) {
                    if let Some(c) = shade(ci) {
                        ras.put_at(rx(u as f32), sc, c);
                    }
                }
                s += g;
            }
        }
    } else {
        for (ci, c) in p.cells.iter().enumerate() {
            if g > 1 && ((c.u as i32).rem_euclid(g) != 0 || (c.w as i32).rem_euclid(g) != 0) {
                continue;
            }
            if let Some(cc) = shade(ci) {
                let w = c.w as f32 + 0.5 - p.mid.1;
                ras.put_at(rx(c.u as f32), if flipped { -w } else { w }, cc);
            }
        }
    }
    // Over the hull: what moves on and round it.
    ras.next_layer();
    let cr = roll.cos();
    let mut put = |u: f32, w: f32, c: [f32; 3]| {
        ras.put_at(rx(u), (w + 0.5 - p.mid.1) * cr, lin(c));
    };
    overlays(p, &geo, look, now, seed, g, &mut put);
    ras.flush(pos, col)
}

/// A glass block's colour: the fluid there, or the membrane above it.
#[allow(clippy::too_many_arguments)]
fn fluid_at(
    p: &Pic,
    geo: &Geom,
    look: &Look,
    c: &Cell,
    ci: usize,
    now: f64,
    seed: u64,
    g: f32,
) -> Option<[f32; 4]> {
    let (x, eta) = geo.xy(c.u as f32 + 0.5, c.w as f32 + 0.5);
    let b = geo.bin(x);
    // The jet: a straight line up through every layer from the lens's crest.
    if let Some((jx, jhw)) = geo.jet {
        let dx = (x - jx).abs();
        if dx < jhw && eta >= geo.lens[b] - 1.0 {
            return Some(lin(if dx < jhw * 0.5 { st(ION, 0) } else { st(ION, 1) }));
        }
    }
    let Some((k, from_top, thick, from_floor)) = geo.kind_at(x, eta) else {
        return Some(p.base[ci]);
    };
    let t = now;
    // Far off (a cell over 12 m): the level, in the densest kind's colour.
    if g >= 12.0 {
        let d = geo.densest;
        return Some(lin(if d == 4 {
            st(ION, 2)
        } else {
            under(d).unwrap_or(lit(d))
        }));
    }
    // A cell of 4-11 m: three colours (choice 5): the level, the thickest layer's body, the
    // densest kind at the bottom (the lens black with a lit crest).
    if g >= 4.0 {
        if k == 4 {
            return Some(lin(if from_top < g { st(ION, 2) } else { VOID }));
        }
        let s = geo.surface_at(b);
        if s - eta < g {
            return Some(lin(lit(geo.surface)));
        }
        if from_floor < g && !geo.present[4] {
            return Some(lin(lit(geo.densest)));
        }
        return Some(lin(body(geo.thickest)));
    }
    // Close in: the value plan (choices 1-2): the lit line, the step under it where the layer
    // is 6 blocks thick, the dark body; in cells of g blocks, rows counted in cells.
    let row = (from_top / g).floor() as i32;
    let tk = thick / g;
    let mut c3 = if row == 0 {
        lit(k)
    } else if row == 1 && tk >= 6.0 {
        under(k).unwrap_or(body(k))
    } else {
        body(k)
    };
    // A delivery blooming along the floor in the kind it brought.
    if let Some((bx, age, kk)) = geo.bloom {
        let reach = 4.0 * look.show.bloom * (0.3 + 0.7 * (age / 1.0).min(1.0));
        if age < 2.0 && (x - bx).abs() < reach && from_floor < 2.0 * g {
            c3 = lit(kk);
        }
    }
    if g > 1.5 {
        return Some(lin(c3));
    }
    let (uu, ww) = (x as f64, eta as f64);
    match k {
        0 => {
            // Soot rafts drifting on the surface, a bubble rising now and then.
            if row == 0 && smooth_noise(uu * 0.18 - t * 0.12, 3.0, seed ^ 0x500) > 0.7 {
                c3 = st(FIRE, 6);
            }
            let slot = (t / 6.0).floor();
            let bx = geo.x0 as f32 + (unit(seed ^ slot as u64, 0xB0B) as f32) * geo.tops.len() as f32;
            let rise = ((t - slot * 6.0) / 6.0) as f32;
            if (x - bx).abs() <= 1.0 && row > 0 && ((from_floor / thick) - rise).abs() * thick < 1.0
            {
                c3 = st(FIRE, 3);
            }
        }
        1 => {
            // Motes, about one a second per segment, rising 5 blocks, fading in palette steps.
            let col = x.floor() as i64 as u64;
            let n = (t * 2.0 + unit(col, seed) * 2.0).floor();
            let chance = (p.segs as f64 / geo.tops.len().max(1) as f64 * 0.5).min(0.5);
            if unit(col ^ (n as u64) << 20, seed ^ 0x707) < chance {
                let start = (unit(col ^ (n as u64) << 21, seed) * thick as f64) as f32;
                let q = (t * 2.0 + unit(col, seed) * 2.0).fract() as f32;
                if ((thick - from_top) - (start + q * 5.0)).abs() < 0.5 && q < 0.75 {
                    c3 = st(CRIT.0, (q * 4.0) as usize);
                }
            }
        }
        2 => {
            // Flares: a core a step brighter, the tip brighter still.
            let fh = geo.flare_h[b];
            if fh > 0.5 && from_top < fh {
                c3 = if row == 0 { st(HALO.0, 0) } else { st(HALO.0, 1) };
            } else {
                // Convection rolls: plumes a step brighter, rising at half a block a second.
                let roll = (2.0 * thick).max(6.0) as f64;
                let s = (uu / roll * std::f64::consts::TAU + t * 0.07).sin();
                if s > 0.75 && row > 1 && ((ww - t * 0.5).rem_euclid(4.0)) < 2.0 {
                    c3 = st(HALO.0, 3);
                }
            }
        }
        3 => {
            // Held off the ribs and the floor by a dark gap (choice 3).
            if c.f & F_WALL != 0 || from_floor < 1.0 {
                return Some(p.base[ci]);
            }
        }
        _ => {
            // The lens: its rim lit forward, dimmer behind; hot spots running along it back to
            // front at 4 blocks a second (choice 4).
            // (Only over its crest: its sides are black, so the rim never reads as a stripe.)
            let dx = (x - geo.lens_x) * geo.fwd;
            let hw = if dx > 0.0 { geo.lens_hw.1 } else { geo.lens_hw.0 };
            c3 = VOID;
            if from_top < 1.0 && (dx / hw).abs() < 0.55 {
                c3 = if dx > 0.0 { st(ION, 1) } else { st(ION, 3) };
                let w = geo.lens_hw.0 + geo.lens_hw.1;
                let spots = 2 + (unit(seed, 0x5B07) * 3.0) as i32;
                for i in 0..spots {
                    let s = ((t as f32 * 4.0 + i as f32 * w / spots as f32) % w) - geo.lens_hw.0;
                    if (dx - s).abs() < 0.6 {
                        c3 = st(ION, 0);
                    }
                }
            }
        }
    }
    let _ = (look, ci);
    Some(lin(c3))
}

/// What moves on and round the hull (choices 11-16), in the ship's frame (`put(u, w, colour)`).
fn overlays(
    p: &Pic,
    geo: &Geom,
    look: &Look,
    now: f64,
    seed: u64,
    g: i32,
    put: &mut dyn FnMut(f32, f32, [f32; 3]),
) {
    let t = now;
    let full = look.fill > 0.985;
    let cont = look.show.containment.max(0.0) as f64;
    // Combustible drips beading at a belly seam every 5-10 s, falling 3-6 blocks and going out.
    if geo.present[0] && !p.seams.is_empty() && g <= 3 {
        let every = 7.5;
        let slot = (t / every).floor();
        let h = seed ^ 0xD419 ^ slot as u64;
        let t0 = slot * every + 2.5 * unit(h, 1);
        let age = t - t0;
        if (0.0..2.0).contains(&age) {
            let (u, w) = p.seams[(unit(h, 2) * p.seams.len() as f64) as usize % p.seams.len()];
            let fall = if age < 1.0 {
                0.0
            } else {
                ((age - 1.0) * (age - 1.0) * (3.0 + 3.0 * unit(h, 3))) as f32
            };
            put(u as f32, w as f32 - 1.0 - fall, st(FIRE, 5));
        }
    }
    // Spiracles breathing a wisp of steam when the store is full, every 6-10 s.
    if full && g <= 3 {
        for (i, &(u, w)) in p.spiracles.iter().enumerate() {
            let every = 8.0;
            let h = seed ^ 0x5717 ^ i as u64;
            let ph = (t + unit(h, 1) * every) % every;
            if ph < 1.2 {
                put(u as f32, w as f32 + 1.0 + (ph * 3.0) as f32, STEAM.0[0]);
            }
        }
    }
    // Fusion's keepers crawling on the glass at its band, crowding to the last flare, pushing
    // lines into it (choice 14).
    if geo.present[2] && g <= 3 && geo.level {
        let n = (2 + p.segs as usize / 3).min(5);
        let every = 4.5 / cont.max(0.2);
        let last = flares(seed, t, every, 3.0).into_iter().last();
        let extent = geo.tops.len() as f32;
        for i in 0..n {
            let base = geo.x0 as f32 + (i as f32 + 0.5) / n as f32 * extent;
            let mut x = base + 12.0 * (smooth_noise(t / 7.0, i as f64, seed ^ 0xCEE) as f32 - 0.5) * 2.0;
            if let Some((xs, t0, _)) = last {
                let age = (t - t0) as f32;
                if age < 3.0 {
                    let fx = geo.x0 as f32 + xs * extent;
                    x += (fx - x) * 0.6 * (1.0 - age / 3.0);
                }
            }
            let b = geo.bin(x);
            let eta = geo.tops[b][2];
            let (u, w) = geo.uw(x, eta);
            for (du, dw) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)] {
                put(u + du as f32 - 1.0, w + dw as f32, st(&[[0.86, 0.82, 0.72]], 0));
            }
            put(u, w + 1.0, look.lc.map(|c| c * look.lamp));
            // Its push line, 40% of the time.
            if unit(seed ^ (t / 2.0) as u64, 0xE3 + i as u64) < 0.4 {
                let l = 2 + (unit(seed ^ i as u64, 0xE4) * 3.0) as i32;
                for d in 1..=l {
                    let (u2, w2) = geo.uw(x, eta - d as f32);
                    put(u2, w2, st(HALO.0, 3));
                }
            }
        }
    }
    // Antimatter's burnouts: every 40-90 s a keeper falls through the swarm below.
    if geo.present[3] && g <= 3 {
        let every = 65.0 / cont.max(0.2);
        let slot = (t / every).floor();
        let h = seed ^ 0xB0E5 ^ slot as u64;
        let t0 = slot * every + 0.6 * every * unit(h, 1);
        let age = t - t0;
        if (0.0..8.0).contains(&age) {
            let x = geo.x0 as f32 + unit(h, 2) as f32 * geo.tops.len() as f32;
            let b = geo.bin(x);
            let drop = (age * age * 2.5) as f32;
            let (u, w) = geo.uw(x, geo.floor[b] - 2.0 - drop);
            put(u, w, st(FIRE, 5));
        }
    }
    if geo.present[4] {
        let lu = geo.lens_x;
        // The jet out of the dorsal spiracle into space.
        if let Some((_, jhw)) = geo.jet {
            if let Some(top) = p.top_at(lu as i32) {
                let l = (p.len * (0.6 + 0.4 * (look.show.jet - 1.0).max(0.0))) as i32;
                let mut d = 0;
                while d < l {
                    let wide = (jhw * (1.0 - d as f32 / l as f32 * 0.5)).max(0.5);
                    let mut s = -wide;
                    while s <= wide {
                        put(
                            lu + s,
                            top as f32 + 1.0 + d as f32,
                            if s.abs() < wide * 0.5 { st(ION, 0) } else { st(ION, 1) },
                        );
                        s += 1.0;
                    }
                    d += g.max(1);
                }
            }
        }
        if g <= 3 && geo.level {
            // The dorsal spiracle over the lens.
            if let Some(top) = p.top_at(lu as i32) {
                let sg = 2.0;
                for (du, dw) in [(0.0, 0.0), (1.0, 0.0)] {
                    put(lu - 0.5 + du, top as f32 - sg + dw, Metal::Dark.lit(0.5, -1));
                }
            }
            // Motes inside, in the layers above, falling into it faster and faster.
            let n = 2 + (unit(seed, 0x30E) * 4.0) as i32;
            for i in 0..n {
                let h = seed ^ 0x307 ^ i as u64;
                let life = 3.0;
                let ph = ((t + unit(h, 1) * life) % life / life) as f32;
                let x_s = lu + (unit(h, 2) as f32 - 0.5) * 2.0 * (geo.lens_hw.0 + geo.lens_hw.1);
                let b = geo.bin(x_s);
                let from = (x_s, geo.surface_at(b) - 1.0);
                let crest = geo.lens[geo.bin(lu)];
                let q = ph * ph;
                let (x, eta) = (
                    from.0 + (lu - from.0) * q,
                    from.1 + (crest - from.1) * q,
                );
                let (u, w) = geo.uw(x, eta);
                put(u, w, if ph > 0.8 { st(ION, 0) } else { st(ION, 1) });
            }
            // Dust and sparks outside curving in toward it.
            for i in 0..6 {
                let h = seed ^ 0x0D57 ^ i as u64;
                let life = 2.0 + 2.0 * unit(h, 1);
                let ph = ((t + unit(h, 2) * life) % life / life) as f32;
                let a0 = (unit(h, 3) * std::f64::consts::TAU) as f32 + ph * 2.0;
                let r0 = p.len * (0.6 + 0.4 * unit(h, 4) as f32) * (1.0 - ph * ph);
                let (cx, cy) = geo.uw(lu, geo.lens[geo.bin(lu)]);
                put(
                    cx + r0 * a0.cos(),
                    cy + r0 * a0.sin(),
                    if ph > 0.7 { st(ION, 2) } else { st(ION, 3) },
                );
            }
        }
    }
}

#[allow(dead_code)]
/// One ship standing still, for the machine viewer: kit `kit` (an index in KIT_NAMES), its fluid
/// sloshing as if it had just turned; `turn` s into a turn (DFT_SHIP_TURN), if any.
#[allow(clippy::too_many_arguments)]
pub fn draw_still(
    scr: &Screen,
    sp: Vec2,
    seed: u64,
    segs: u32,
    max_segs: u32,
    kit: usize,
    look: &Look,
    now: f64,
    grow: Option<f32>,
    pos: &mut Vec<[f32; 3]>,
    col: &mut Vec<[f32; 4]>,
) -> usize {
    let p = pic(
        seed,
        segs,
        max_segs,
        ALL_KITS[kit % ALL_KITS.len()],
        look.fill as f32,
    );
    let mut tilt = [0.0; 5];
    for (j, t) in tilt.iter_mut().enumerate() {
        let period = 20.0 * std::f64::consts::SQRT_2.powi(j as i32);
        *t = 0.03
            * 1.4f64.powi(j as i32)
            * (now * std::f64::consts::TAU / period - j as f64 * 1.57).cos()
            * (-now / 30.0).exp();
    }
    let turn: Option<f64> = std::env::var("DFT_SHIP_TURN")
        .ok()
        .and_then(|v| v.parse().ok());
    let (pitch, roll, _) = turn.map_or((0.0, 0.0, 0.0), turn_at);
    let af = turn.map_or(0.0, |t| turn_at((t - 0.6).max(0.0)).0);
    let mut look = look.clone();
    look.grav = (-(af.sin()) as f32, -(af.cos() * roll.cos()) as f32);
    look.roll = roll as f32;
    paint(
        scr,
        sp,
        -(pitch as f32),
        -1.0,
        &p,
        &look,
        &tilt,
        now,
        seed,
        grow.map(|g| (g, Some(segs as u8))),
        pos,
        col,
    )
}

/// A ship's length (m), for framing it.
#[allow(dead_code)]
pub fn length(seed: u64, segs: u32, max_segs: u32, kit: usize) -> f32 {
    pic(seed, segs, max_segs, ALL_KITS[kit % ALL_KITS.len()], 0.5).len
}

/// Each ship's painted blocks, kept from frame to frame.
#[allow(clippy::type_complexity)]
static BUFS: Mutex<Vec<(Vec<[f32; 3]>, Vec<[f32; 4]>, usize)>> = Mutex::new(Vec::new());

/// Ships drawn (in view) since the count was last taken (`drawn`).
static DRAWN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn drawn() -> usize {
    DRAWN.swap(0, std::sync::atomic::Ordering::Relaxed)
}

/// DFT_SHIP_FAKE: ships drawn beyond the store's, for measuring.
pub fn fake_count() -> usize {
    static N: LazyLock<usize> = LazyLock::new(|| {
        std::env::var("DFT_SHIP_FAKE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    });
    *N
}

/// The Accumulators' cells reaching a belly valve (energy_art.rs reports them as it draws its
/// couriers): where (world m) and when (game s). Read by the next ships' drawing.
static ACC_ARRIVALS: Mutex<Vec<((f64, f64), f64)>> = Mutex::new(Vec::new());

/// An Accumulator's courier reached a belly valve at `at` (world m) at game second `t`.
pub fn acc_arrival(at: (f64, f64), t: f64) {
    if let Ok(mut v) = ACC_ARRIVALS.lock() {
        if !v.iter().any(|&(p, t2)| (t2 - t).abs() < 1e-6 && (p.0 - at.0).abs() < 1e-6 && (p.1 - at.1).abs() < 1e-6) {
            v.push((at, t));
        }
    }
}

/// The Accumulators' arrivals at each ship in the last 2 s: (ship, s since); older ones dropped.
fn acc_arrivals(ships: &[ShipNow], now: f64) -> Vec<(usize, f32)> {
    let Ok(mut v) = ACC_ARRIVALS.lock() else {
        return Vec::new();
    };
    v.retain(|&(_, t)| now - t < 2.0 && t <= now + 1.0);
    let mut out = Vec::new();
    for &(p, t) in v.iter() {
        let age = now - t;
        if age < 0.0 {
            continue;
        }
        if let Some((si, d)) = ships
            .iter()
            .enumerate()
            .map(|(i, s)| (i, (s.dock.0 - p.0).hypot(s.dock.1 - p.1)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            if d < 80.0 {
                out.push((si, age as f32));
            }
        }
    }
    out
}

/// Smooth value noise in [0, 1] (bilinear over a hashed lattice).
fn smooth_noise(x: f64, y: f64, seed: u64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let h = |i: f64, j: f64| unit(((i as i64 as u64) << 32) ^ (j as i64 as u64), seed);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (a, b, c, d) = (
        h(x0, y0),
        h(x0 + 1.0, y0),
        h(x0, y0 + 1.0),
        h(x0 + 1.0, y0 + 1.0),
    );
    let (sx, sy) = (s(fx), s(fy));
    (a * (1.0 - sx) + b * sx) * (1.0 - sy) + (c * (1.0 - sx) + d * sx) * sy
}

/// Couriers between the ships and the swarm (picture only): down from a
/// ship's back valve with the top layer's cells as power is spent, up to a
/// ship's belly valve with the packed kind as power comes in from other than
/// the Accumulators (whose own couriers are theirs: energy_art.rs). Each
/// courier is a slot of time and a hash, so none is kept.
#[allow(clippy::too_many_arguments)]
fn couriers(
    scr: &Screen,
    to_screen: &dyn Fn(f64, f64) -> Vec2,
    ships: &[ShipNow],
    at: &dyn Fn(f64) -> (f64, f64),
    alt: f64,
    inp: &Inputs,
    top_kind: u8,
    pos: &mut Vec<[f32; 3]>,
    col: &mut Vec<[f32; 4]>,
) -> usize {
    if ships.is_empty() {
        return 0;
    }
    let mut quads = 0;
    let now = inp.now;
    let _ = alt;
    for (down, rate, kind) in [
        (true, inp.spent, top_kind),
        (false, inp.made_other, inp.store.level),
    ] {
        let per_s = (rate / COURIER_E).min(6.0);
        if per_s <= 0.0 {
            continue;
        }
        let slot_s = COURIER_SLOT;
        let back = 20.0;
        let s0 = ((now - back) / slot_s).floor() as i64;
        let s1 = (now / slot_s).floor() as i64;
        for s in s0..=s1 {
            for k in 0..couriers_in(s, per_s, down) {
                let id = courier_id(s, k, down);
                let ship = &ships[(unit(id, 1) * ships.len() as f64) as usize % ships.len()];
                let (from, to) = courier_ends(ship, id, at, down);
                let dist = (to.0 - from.0).hypot(to.1 - from.1);
                let t0 = s as f64 * slot_s + unit(id, 3) * slot_s;
                let p = (now - t0) / (dist / COURIER_SPEED).max(1.0);
                if !(0.0..1.0).contains(&p) {
                    continue;
                }
                let e = p * p * (3.0 - 2.0 * p);
                let side = (
                    -(to.1 - from.1) / dist.max(1.0),
                    (to.0 - from.0) / dist.max(1.0),
                );
                let wig = (p * std::f64::consts::PI).sin()
                    * (20.0 + 30.0 * unit(id, 4))
                    * if unit(id, 5) < 0.5 { 1.0 } else { -1.0 };
                // (Out of the back valve upward first, as from a spout.)
                let lift = if down {
                    (p * std::f64::consts::PI).sin() * 25.0
                } else {
                    0.0
                };
                let x = from.0 + (to.0 - from.0) * e + side.0 * wig + ship.up.0 * lift;
                let y = from.1 + (to.1 - from.1) * e + side.1 * wig + ship.up.1 * lift;
                let sp = to_screen(x, y);
                if sp.x.abs() > scr.w * 0.5 + 8.0 || sp.y.abs() > scr.h * 0.5 + 8.0 {
                    continue;
                }
                let d = (
                    (to.0 - from.0) / dist.max(1.0),
                    (to.1 - from.1) / dist.max(1.0),
                );
                crate::machines::draw_courier(
                    scr,
                    sp,
                    id as u32,
                    (d.0 as f32, d.1 as f32),
                    inp.lc,
                    inp.lamp,
                    pos,
                    col,
                );
                let mut r = Raster::new(scr, sp, 0.0);
                put_cell(&mut r, kind, now, id, (d.0 as f32, d.1 as f32));
                quads += r.flush(pos, col) + 1;
                // (A bombardier's couriers leave in pulses, each with a puff of steam.)
                if down && p < 0.05 && kit_for(ship.seed) == Kit::Bombardier {
                    let mut r = Raster::new(scr, to_screen(from.0, from.1), 0.0);
                    for (u, w) in [(0.0f32, 1.0f32), (1.0, 2.0), (-1.0, 2.0), (0.0, 3.0)] {
                        r.put(u, w, lin(STEAM.0[0]));
                    }
                    quads += r.flush(pos, col);
                }
            }
        }
    }
    quads
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kit_builds_a_ship_that_grows_without_changing_its_old_segments() {
        for (i, &kit) in ALL_KITS.iter().enumerate() {
            let seed = 0xE5 + i as u64;
            let a = design(seed, 3, 7, kit, 0.5);
            let b = design(seed, 4, 7, kit, 0.5);
            assert!(a.cells.len() > 500, "{kit:?}: {} blocks", a.cells.len());
            assert!(!a.tanks.is_empty(), "{kit:?} has no window");
            // The first segments' glass is the same once a segment is added behind.
            let glass = |p: &Pic| -> Vec<(i16, i16)> {
                p.tanks
                    .iter()
                    .map(|&i| p.cells[i as usize])
                    .filter(|c| c.part >= 1 && c.part <= 2)
                    .map(|c| (c.u, c.w))
                    .collect()
            };
            if kit != Kit::Honeypot {
                assert_eq!(glass(&a), glass(&b), "{kit:?}: old segments changed");
            }
            assert!(b.len > a.len, "{kit:?} didn't grow");
            assert!(
                a.len >= 60.0 && design(seed, 9, 9, kit, 0.5).len <= 420.0,
                "{kit:?}: {} m",
                a.len
            );
        }
    }

    fn look(layers: [f64; 5], grav: (f32, f32)) -> Look {
        Look {
            layers,
            fill: layers.iter().sum(),
            best_kind: (0..5).rev().find(|&k| layers[k] > 0.0).unwrap_or(0) as u8,
            top_kind: (0..5).find(|&k| layers[k] > 0.0).unwrap_or(0) as u8,
            level: 4,
            inflow: false,
            outflow: false,
            lc: [1.0; 3],
            lamp: 1.0,
            grav,
            roll: 0.0,
            bloom: None,
            show: Show::TODAY,
        }
    }

    /// The layers drawn hold what the store holds (each kind's share of the glass within a few
    /// percent, level or pitched up on end), densest lowest, never crossing.
    #[test]
    fn the_fluid_drawn_holds_the_store_densest_lowest() {
        let p = design(0xE5, 7, 7, Kit::Replete, 0.5);
        for layers in [[0.12, 0.14, 0.12, 0.1, 0.08], [0.3, 0.2, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 0.9]] {
            for grav in [(0.0f32, -1.0f32), (-1.0, 0.0), (-0.7, -0.7)] {
                let geo = Geom::new(&p, &look(layers, grav), &[0.0; 5], 0.0, 7, 1.0);
                let mut n = [0usize; 5];
                let mut empty = 0;
                for &i in &p.tanks {
                    let c = &p.cells[i as usize];
                    let (x, eta) = geo.xy(c.u as f32 + 0.5, c.w as f32 + 0.5);
                    match geo.kind_at(x, eta) {
                        Some((k, ..)) => n[k] += 1,
                        None => empty += 1,
                    }
                }
                let total = p.tanks.len() as f64;
                for k in 0..5 {
                    let share = n[k] as f64 / total;
                    // (The lens keeps its smallest size, and the calm surface bulges over it.)
                    let tol = if k == 4 || layers[4] > 0.0 { 0.06 } else { 0.03 };
                    assert!((share - layers[k]).abs() < tol, "{layers:?} {grav:?}: kind {k} {share:.3}");
                }
                let _ = empty;
                for b in 0..geo.tops.len() {
                    for k in 0..3 {
                        assert!(geo.tops[b][k] >= geo.tops[b][k + 1], "{:?}", geo.tops[b]);
                    }
                }
            }
        }
    }
}
