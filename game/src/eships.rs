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
use bevy::platform::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// A segment's budding (s), and a new ship's building (s).
const GROW_S: f64 = 14.0;
pub const BIRTH_S: f64 = 40.0;
/// Over the swarm's band (m), and the gap between the lanes the ships fly in (Benjamin, 21 Dec:
/// "Let them cruise past the swarm underneath to give them more room to roam": the swarm under
/// them, and roaming past its ends; flown under it, "the storage ships are sitting below the
/// swarm not above it").
const CLEAR_M: f64 = 80.0;
const LANE_M: f64 = 70.0;
/// How far past the swarm's ends they roam (a share of its half span).
const ROAM: f64 = 1.5;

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
    let n = crate::tune::screen("ship_kit", 11.0).round() as i64;
    // (The insect kits dropped, 21 Dec (Benjamin: "we're going to abandon the bug idea"): every
    // ship the plain one; the slider's 0 brings back the mix, 1-10 one kit.)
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
#[allow(dead_code)]
enum C {
    /// A block's colour, worked out once (sRGB): the redesign's materials.
    Raw([f32; 3]),
    /// Lit by the store (a library part's bulb or globe: the densest kind's light).
    Glow,
    /// The dorsal conduit's sight glass (the top layer's colour, flowing).
    Sight,
    /// A slit under a lap's lip (its row, 0 the lower): the top layer's light once the store
    /// passes half (row 0) and 85% (row 1), else the lap's shadow.
    Slit(u8),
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
const F_BACK: u16 = 1; // a back plate (scorch, the singularity's sag)
const F_BELLY: u16 = 2; // a belly plate (combustible's soot)
const F_RIB: u16 = 4; // a rib touching the glass (fission's seep, antimatter's flashes)
const F_WALL: u16 = 8; // glass beside a rib or an end (antimatter keeps off it)
const F_OVER: u16 = 32; // the tortoise's shield over the body
#[allow(dead_code)]
const F_SHEEN: u16 = 64; // an eye's sheen row
const F_FINE: u16 = 128; // a fine detail (a rivet, a small chip): its plate's colour from 2 m a pixel
const F_PART: u16 = 256; // a library part or its hanger (left out of the roll's cylinder)
const F_HANG: u16 = 512; // hung under the keel (swings behind accelerations: choice 11)

#[derive(Clone, Copy)]
struct Cell {
    u: i16,
    w: i16,
    c: C,
    /// 0 the front body; 1 + k the abdomen's segment k (the end plate goes
    /// with the last).
    part: u8,
    f: u16,
}

/// A ship's design, baked: its blocks, where couriers come and go, its vents, its middle and
/// its length, and what the fluid and the marks on the hull need.
struct Pic {
    cells: Vec<Cell>,
    /// Each block's colour where it never changes (metal, the kit's accents, the eyes, the
    /// membrane; linear, for the mesh): worked out once, not every frame.
    base: Vec<[f32; 4]>,
    /// A fine detail's colour from 2 m a pixel (its plate's; unused elsewhere).
    far: Vec<[f32; 4]>,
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

/// Joins every piece of `b` cut off from its largest piece with a 2-wide strut, run up or down
/// toward the row `wmid` until it meets that piece (or across, past the hull's ends).
fn weld(b: &mut Build, sm: &mut HashMap<(i32, i32), S>, raw: C, wmid: i32) {
    for _ in 0..6 {
        let mut comp: HashMap<(i16, i16), u32> = HashMap::new();
        let mut sizes = Vec::new();
        let keys: Vec<(i16, i16)> = b.m.keys().copied().collect();
        for &k0 in &keys {
            if comp.contains_key(&k0) {
                continue;
            }
            let id = sizes.len() as u32;
            let mut n = 0u32;
            let mut stack = vec![k0];
            comp.insert(k0, id);
            while let Some((u, w)) = stack.pop() {
                n += 1;
                for (du, dw) in [(1i16, 0i16), (-1, 0), (0, 1), (0, -1)] {
                    let nb = (u + du, w + dw);
                    if b.m.contains_key(&nb) && !comp.contains_key(&nb) {
                        comp.insert(nb, id);
                        stack.push(nb);
                    }
                }
            }
            sizes.push(n);
        }
        if sizes.len() <= 1 {
            return;
        }
        let main = (0..sizes.len()).max_by_key(|&i| sizes[i]).unwrap() as u32;
        // For each loose piece, its block nearest the hull's middle row.
        let mut best: HashMap<u32, (i16, i16)> = HashMap::new();
        for (&k, &id) in &comp {
            if id == main {
                continue;
            }
            let e = best.entry(id).or_insert(k);
            if ((k.1 as i32 - wmid).abs(), k.0) < ((e.1 as i32 - wmid).abs(), e.0) {
                *e = k;
            }
        }
        let mut bests: Vec<(i16, i16)> = best.values().copied().collect();
        bests.sort();
        for (u, w) in bests {
            let (u, w) = (u as i32, w as i32);
            let dw = if w < wmid { 1 } else { -1 };
            let reach = |du: i32, dw: i32| -> Option<i32> {
                (1..80).find(|&i| comp.get(&((u + du * i) as i16, (w + dw * i) as i16)) == Some(&main))
            };
            let (du, dw, len) = match reach(0, dw) {
                Some(n) => (0, dw, n),
                None => match (reach(1, 0), reach(-1, 0)) {
                    (Some(a), Some(c)) => if a < c { (1, 0, a) } else { (-1, 0, c) },
                    (Some(a), None) => (1, 0, a),
                    (None, Some(c)) => (-1, 0, c),
                    (None, None) => continue,
                },
            };
            for i in 1..len {
                for x in 0..2 {
                    let (pu, pw) = (u + du * i + if du == 0 { x } else { 0 }, w + dw * i + if du != 0 { x } else { 0 });
                    if b.get(pu, pw).is_none() {
                        b.setf(pu, pw, raw, 0, 0);
                        sm.insert((pu, pw), S::Filament);
                    }
                }
            }
        }
    }
}

struct Build {
    m: HashMap<(i16, i16), (C, u8, u16)>,
}

impl Build {
    fn setf(&mut self, u: i32, w: i32, c: C, part: u8, f: u16) {
        self.m.insert((u as i16, w as i16), (c, part, f));
    }
    fn get(&self, u: i32, w: i32) -> Option<C> {
        self.m.get(&(u as i16, w as i16)).map(|x| x.0)
    }
}

/// What a hull block is made of, before it is lit and weathered (the redesign, 20 Dec night).
#[derive(Clone, Copy, PartialEq, Debug)]
enum S {
    /// The livery's plating: the back band over the window (0), the belly band (1), the front
    /// shield (2), the tail fan (3), an underside point (4), a plate's lip lapping the next (5).
    Hull(u8),
    /// The window's brass frame; its top lip.
    Brass(bool),
    /// The sinew bellows between shells: a lit row or a dark one.
    Bellows(bool),
    /// The dorsal conduit's pipe and its knuckles.
    Pipe(bool),
    /// A library part's blocks.
    Part(crate::parts::Mat),
    /// A filament: a part's hanger.
    Filament,
}

/// A kit's livery (choice 8): its main colour, a second colour and where that goes, its front,
/// tail and back line.
struct Livery {
    main: [f32; 3],
    second: [f32; 3],
    /// 0 none; 1 spots; 2 stripes along the crown; 3 the lips; 4 the front and tail;
    /// 5 the underside points.
    second_on: u8,
    /// 0 wedge, 1 shovel, 2 cowl. (Unused since the ends are armoured walls, 21 Dec: kept for
    /// the liveries' table.)
    #[allow(dead_code)]
    front: u8,
    /// 0 fan, 1 blunt, 2 spike. (Unused since the hull is mirrored, 21 Dec: kept for the
    /// liveries' table.)
    #[allow(dead_code)]
    tail: u8,
    /// How much it rusts (1 most kits; the ironclad more).
    rust: f32,
}

fn livery(kit: Kit, fill: f32) -> Livery {
    let c = |r: u8, g: u8, b: u8| rgb([r, g, b]);
    let l = |main, second, second_on, front, tail| Livery { main, second, second_on, front, tail, rust: 1.0 };
    match kit {
        // (Green over a red belly, as a tanker's hull over its waterline: its own primer no
        // more, so new shells show: the critics, 21 Dec.)
        Kit::Replete => l(c(92, 140, 124), crate::parts::PRIMER[1], 6, 0, 0),
        Kit::Hercules => l(c(150, 138, 74), c(40, 36, 30), 1, 2, 0),
        // (The dark liveries lifted off the machines' shadow floor: the art critic, 21 Dec.)
        Kit::Goliath => l(c(58, 52, 46), c(196, 186, 160), 2, 1, 0),
        Kit::Stag => l(c(120, 58, 34), c(120, 58, 34), 0, 0, 1),
        Kit::Oil => l(c(46, 48, 72), c(96, 84, 140), 3, 2, 1),
        Kit::Honeypot => l(c(176, 120, 40), c(176, 120, 40), 0, 2, 0),
        Kit::Tortoise => {
            // (Under a third full it reddens, as the real beetle does when stressed.)
            let t = ((1.0 / 3.0 - fill) * 6.0).clamp(0.0, 1.0);
            l(if t > 0.5 { c(190, 80, 40) } else { c(190, 156, 70) }, c(230, 200, 110), 0, 0, 0)
        }
        Kit::Bombardier => l(c(46, 56, 88), c(196, 96, 40), 4, 0, 2),
        Kit::Trilobite => l(c(54, 48, 44), c(200, 110, 46), 5, 1, 2),
        Kit::Ironclad => Livery { rust: 2.2, ..l(c(70, 68, 64), c(70, 68, 64), 0, 1, 1) },
        Kit::Firefly => l(c(52, 48, 56), c(190, 80, 80), 4, 2, 0),
    }
}

/// A shell's age, by how long it has stood (choice 10): 0 bare steel, 1 primer (from 20 s),
/// 2 fresh livery (from 60 s), 3 weathered (from 900 s).
pub fn age_level(age_s: f64) -> u8 {
    if age_s < 20.0 {
        0
    } else if age_s < 60.0 {
        1
    } else if age_s < 900.0 {
        2
    } else {
        3
    }
}

/// Design a ship of `segs` tank shells (growing to `max_segs`) from its seed in kit `kit`;
/// `swell` (0-1) the store's fill (the crowns lift with it); `age` the newest shell's age level
/// and the rest's.
///
/// The Isopod Tanker (the art director, 20 Dec night, after Benjamin: "the ships don't need a
/// head and thorax. They should be almost entirely mechanical with a silhouette of an
/// insect-like shape"): a front shield, overlapping arched tank shells each with its window, a
/// sawtooth underside, a tail fan; shared library parts hung under the belly and along the
/// crown on a dorsal conduit; painted, primed, rusting, chipped and streaked.
fn design(seed: u64, segs: u32, max_segs: u32, kit: Kit, swell: f32, age: [u8; 2]) -> Pic {
    use crate::parts::{self as pt, Mat, Part};
    use crate::acc_parts::K;
    let r = |s: u64| unit(seed, s) as f32;
    let ri = |s: u64, lo: i32, hi: i32| lo + ((r(s) * (hi - lo + 1) as f32) as i32).min(hi - lo);
    let n = segs.max(1) as i32;
    let nmax = max_segs.max(segs).max(2) as i32;
    let liv = livery(kit, swell);
    // Shell lengths (choice 1): 18-32 by the seed, neighbours at least a block apart.
    // (Smaller over a small body: `size`.)
    let k_size = size();
    let sl = ((ri(1, 18, 32) as f32 * k_size).round() as i32).max(7);
    let len_of = |k: i32| -> i32 {
        let j = [0, 1, -1, 2, -2][(unit(seed ^ 0x5E1, k as u64) * 5.0) as usize % 5];
        let j = if k > 0 && j == [0, 1, -1, 2, -2][(unit(seed ^ 0x5E1, (k - 1) as u64) * 5.0) as usize % 5] { j + 1 } else { j };
        (sl + j).max((16.0 * k_size).round() as i32)
    };
    let mut hh = (1.5 * sl as f32).clamp(26.0 * k_size, 52.0 * k_size);
    if kit == Kit::Trilobite {
        hh *= 0.82;
    }
    if kit == Kit::Oil {
        hh *= 1.08;
    }
    let hh = hh.round() as i32;
    // (No crown lift with the fill: the laps' slits are the gauge, lit each frame, so the fill
    // no longer redesigns the fleet: the director's answers and the performance critic, 21 Dec.)
    let lift = 0;
    // The back line: flat, one roof end to end, as the cargo ships' boxes (Benjamin, 21 Dec: "make
    // the energy storage ships look less like blimps and more like the cargo ships"; the shells
    // were arched, the crest tapering at both ends).
    let roof = hh + lift;
    // (Each arch's crest in its shell's middle: the hull mirrored end to end, Benjamin, 21 Dec.)
    let pk = 0.5;
    let belly = ((0.12 * hh as f32).round() as i32).max(3);
    // (The window over about 60% of the shell above the belly band: the cinematic critic,
    // 21 Dec, the fluid the one focus again; the plate band above it shrinks.)
    let win_top = belly + 4 + (0.6 * hh as f32).round() as i32;
    let top_in = |_k: i32, _t: f32| -> i32 { roof.max(win_top + 4) };
    // (The windows caged in bays of struts, as the cargo ships' holds.)
    let bay = ri(15, 6, 9);
    let mut b = Build { m: HashMap::new() };
    let mut sm: HashMap<(i32, i32), S> = HashMap::new();
    let put = |b: &mut Build, sm: &mut HashMap<(i32, i32), S>, u: i32, w: i32, c: C, s: Option<S>, part: u8, f: u16| {
        b.setf(u, w, c, part, f);
        match s {
            Some(s) => {
                sm.insert((u, w), s);
            }
            None => {
                sm.remove(&(u, w));
            }
        }
    };
    let raw = C::Raw([0.0; 3]);
    let mut top_of: HashMap<i32, i32> = HashMap::new();
    let mut bounds = vec![0i16];
    let mut seams = Vec::new();
    let mut spiracles = Vec::new();
    let mut shells: Vec<(i32, i32)> = Vec::new();
    let mut ub = 0;
    for k in 0..n {
        let l = len_of(k);
        shells.push((ub - l, ub));
        ub -= l;
        bounds.push(ub as i16);
    }
    let u_end = ub;
    // The shells.
    for (k, &(ua, ubk)) in shells.iter().enumerate() {
        let k = k as i32;
        let part = 1 + k as u8;
        let l = ubk - ua;
        let jw = if k > 0 { 2 + (unit(seed ^ 0x10, k as u64) * 2.0) as i32 } else { 0 };
        for u in ua..ubk {
            let t = (ubk - 1 - u) as f32 / l as f32;
            let top = top_in(k, t);
            top_of.insert(u, top);
            let from_front = ubk - 1 - u;
            let from_back = u - ua;
            let joint = from_front < jw;
            let frame_u = !joint && (from_front < jw + 2 || from_back < 2);
            // (Each window follows its shell's arch, deeper under the crest: the art critic's
            // challenge, 21 Dec: a row of arched plates each holding a pocket of light.)
            // (The plate band above it max(5, 0.2 H), stepped with the arch: the director's
            // answer, 21 Dec.)
            let win_top = (top - (5i32).max((0.2 * hh as f32).round() as i32)).max(belly + 6);
            for w in 0..=top {
                if w >= win_top {
                    put(&mut b, &mut sm, u, w, raw, Some(S::Hull(0)), part, F_BACK);
                } else if w < belly {
                    put(&mut b, &mut sm, u, w, raw, Some(S::Hull(1)), part, F_BELLY);
                } else if joint {
                    // The bellows (choice 6): rows lit and dark at uneven heights.
                    let lit_row = (w + (unit(seed ^ 0x11, k as u64) * 3.0) as i32).rem_euclid(2 + (w / 5).rem_euclid(2)) == 0;
                    put(&mut b, &mut sm, u, w, raw, Some(S::Bellows(lit_row)), part, 0);
                } else if frame_u || w < belly + 2 || w >= win_top - 2 {
                    let lip = w == win_top - 1;
                    let next_glass = !frame_u && w >= belly + 2 && w < win_top - 2;
                    let _ = next_glass;
                    put(&mut b, &mut sm, u, w, raw, Some(S::Brass(lip)), part, if frame_u { F_RIB } else { 0 });
                } else if (from_back - 2).rem_euclid(bay) == bay - 1 && from_front > jw + 3 {
                    put(&mut b, &mut sm, u, w, raw, Some(S::Brass(false)), part, F_RIB);
                } else {
                    put(&mut b, &mut sm, u, w, C::Tank, None, part, 0);
                }
            }
            if joint && from_front == jw / 2 {
                let sw = (belly + win_top) / 2;
                put(&mut b, &mut sm, u, sw, C::Spiracle, None, part, 0);
                spiracles.push((u as i16, sw as i16));
                seams.push((u as i16, 0i16));
            }
        }
        // Vents along the keel, as the cargo ships' bellies: a dark pair every few blocks (it had a
        // rounded fairing under each shell, and the ship read as a blimp).
        let gap = 3 + (unit(seed ^ 0x20, k as u64) * 3.0) as i32;
        let mut u = ua + 2;
        while u + 1 < ubk - 2 {
            put(&mut b, &mut sm, u, -1, raw, Some(S::Part(Mat::Dark)), part, F_BELLY);
            put(&mut b, &mut sm, u + 1, -1, raw, Some(S::Part(Mat::Dark)), part, F_BELLY);
            u += gap + 2;
        }
    }
    // The ends: short armoured walls the hull's full height, their corners cut, as the cargo
    // ships' boxes (they were long rounded noses: the blimp). The front first.
    let cut = ri(6, 2, 4);
    let fl = (3 + hh / 20).max(cut + 2);
    let mut front_rows: Vec<(i32, i32, i32)> = Vec::new();
    for u in 0..fl {
        let x_out = fl - 1 - u;
        let c = (cut - x_out).max(0);
        let (bot, top) = (c, roof - c);
        top_of.insert(u, top);
        front_rows.push((u, bot, top));
        for w in bot..=top {
            put(&mut b, &mut sm, u, w, raw, Some(S::Hull(2)), 0, if w >= win_top { F_BACK } else if w < belly { F_BELLY } else { 0 });
        }
    }
    // The tail: the front shield mirrored (Benjamin, 21 Dec: "make them more or less mirrored
    // across the Y axis"; it was a fan, so the ship had to turn round to go back).
    let tl = fl;
    let last = n as u8;
    let mut vents = Vec::new();
    for &(u, bot, top) in &front_rows {
        let ut = u_end - 1 - u;
        top_of.insert(ut, top);
        for w in bot..=top {
            put(&mut b, &mut sm, ut, w, raw, Some(S::Hull(2)), last, if w >= win_top { F_BACK } else if w < belly { F_BELLY } else { 0 });
        }
    }
    let tail_end = u_end - tl;
    // The plates' trailing edges lapping the next (choice 2): over the next shell's (or the
    // tail's) front, 3-5 blocks, dropping 3 below its top, a lit lip at the bottom row.
    for (k, &(ua, _)) in shells.iter().enumerate() {
        let k = k as i32;
        if kit == Kit::Hercules && (k as f32) < 0.6 * nmax as f32 - 1.0 {
            continue;
        }
        let ov = 3 + (unit(seed ^ 0x30, k as u64) * 3.0) as i32;
        let end_top = top_in(k, 0.999);
        for j in 0..ov {
            let u = ua - 1 - j;
            let Some(&under) = top_of.get(&u) else { continue };
            let et = (end_top - (j * 2) / ov.max(1)).max(under);
            // (Full, each lip lifts off the next shell and a slit of the lit top layer shows
            // under it: the cinematic critic's challenge, 21 Dec, the laps the gauge. Empty, the
            // plates nest tight.)
            let lip0 = (under - 3).max(win_top);
            let slit = 2.min(et - lip0);
            // (The lap runs down the flank to the keel: the tergite's edge, the art critic's
            // challenge, 21 Dec; its trailing column lit.)
            for w in 0..lip0 {
                let edge = j == ov - 1;
                put(&mut b, &mut sm, u, w, raw, Some(S::Hull(5)), 1 + k as u8, if edge { F_OVER } else { 0 } | if w < belly { F_BELLY } else { 0 });
            }
            for w in lip0..=et {
                if w < lip0 + slit {
                    put(&mut b, &mut sm, u, w, C::Slit((w - lip0) as u8), None, 1 + k as u8, F_BACK);
                    continue;
                }
                let lipr = w == lip0 + slit;
                put(&mut b, &mut sm, u, w, raw, Some(S::Hull(5)), 1 + k as u8, F_BACK | if lipr { F_OVER } else { 0 });
            }
            top_of.insert(u, et.max(under));
        }
    }
    // The dorsal conduit along the crown, 3 wide, a knuckle at each joint, sight glass now and
    // then (choice 11); front to the tail.
    let crown_from = fl / 3;
    let crown_to = u_end + 2;
    let mut u = crown_from;
    while u > crown_to {
        if let Some(&t) = top_of.get(&u) {
            let knuckle = bounds.iter().any(|&bu| (bu as i32 - u).abs() <= 1);
            let hi = t + 3 + if knuckle { 1 } else { 0 };
            for w in t + 1..=hi {
                let sight = !knuckle && w == t + 2 && (u.rem_euclid(9) < 2);
                if sight {
                    put(&mut b, &mut sm, u, w, C::Sight, None, 0, 0);
                } else {
                    put(&mut b, &mut sm, u, w, raw, Some(S::Pipe(knuckle)), 0, 0);
                }
            }
        }
        u -= 1;
    }
    let pipe_top = |b: &Build, u: i32| -> i32 {
        let mut w = top_of.get(&u).copied().unwrap_or(0) + 1;
        while b.get(u, w).is_some() {
            w += 1;
        }
        w
    };
    // A library part placed with its corner at (u, w), up or hanging.
    let place = |b: &mut Build, sm: &mut HashMap<(i32, i32), S>, part_k: Part, u0: i32, w0: i32, pw: i32, ph: i32, salt: u64, down: bool, part: u8, lean: bool| {
        for (x, y, m) in pt::blocks(part_k, pw, ph, salt, down) {
            let du = if lean { -((-y).max(0) / 3) } else { 0 };
            let (u, w) = (u0 + x + du, w0 + y);
            let c = match m {
                Mat::Glow => C::Glow,
                Mat::Lamp => C::Lamp,
                Mat::Mouth => C::Valve(0),
                Mat::Flame => C::Vent,
                _ => raw,
            };
            let s = match m {
                Mat::Body | Mat::Bright | Mat::Dark => Some(S::Part(m)),
                _ => None,
            };
            put(b, sm, u, w, c, s, part, 0);
        }
    };
    // The crown's parts (choice 11): one or two a shell, standing on the conduit.
    let mut outlet = (0.0f32, 0.0f32);
    let mut crown_valves = Vec::new();
    for (k, &(ua, ubk)) in shells.iter().enumerate() {
        let k = k as i32;
        let l = ubk - ua;
        let uc = ubk - 1 - (pk * l as f32) as i32;
        let count = if unit(seed ^ 0x40, k as u64) < 0.4 { 2 } else { 1 };
        for j in 0..count {
            let u0 = uc - 3 - j * (l / 2);
            let base = pipe_top(&b, u0 + 2);
            let pick = (unit(seed ^ 0x41, (k * 2 + j) as u64) * 6.0) as usize;
            let mast_ok = k % 3 == 1 && j == 0;
            let (pkind, pw, ph) = match if mast_ok { 5 } else { pick % 5 } {
                0 => (Part::Lib(K::Globe), 8, 8),
                1 => (Part::Lib(K::Valve), 5, 5),
                2 => (Part::Lib(K::Gauges), 11, 4),
                3 => (Part::Vent, 5, 4),
                4 => (Part::Lib(K::Hatch), 4, 4),
                _ => (Part::Mast, 3, 10 + ri(50 + k as u64, 0, 8)),
            };
            if k == 0 && j == 0 {
                // The spend valve (the back valve): power leaves here.
                for x in 0..3 {
                    for y in 0..3 {
                        put(&mut b, &mut sm, u0 + x, base + y, raw, Some(S::Part(Mat::Body)), 1, 0);
                    }
                }
                put(&mut b, &mut sm, u0 + 1, base + 3, C::Valve(1), None, 1, 0);
                outlet = (u0 as f32 + 1.5, base as f32 + 4.0);
                continue;
            }
            if pkind == Part::Lib(K::Valve) {
                crown_valves.push((u0 + 2, base));
            }
            place(&mut b, &mut sm, pkind, u0, base, pw, ph, seed ^ (k as u64) << 8 ^ j as u64, false, 1 + k as u8, false);
        }
    }
    // The belly's parts (choice 11): one a shell between the points, hanging, leaning back.
    let mut dock = (0.0f32, 0.0f32);
    for (k, &(ua, ubk)) in shells.iter().enumerate() {
        let k = k as i32;
        let l = ubk - ua;
        let receiver = k % 3 == 0;
        let shrink = 1.0 - 0.4 * k as f32 / nmax as f32;
        // (Tucked 2-3 blocks under the keel on a short strut, 5-9 tall: the cinematic critic,
        // 21 Dec: hung far down on threads they read as falling debris.)
        let ph = ((5.0 + 4.0 * unit(seed ^ 0x50, k as u64) as f32) * shrink).round() as i32 + if k % 2 == 1 { 1 } else { 0 };
        let pick = (unit(seed ^ 0x51, k as u64) * 4.0) as usize;
        let (pkind, pw) = if receiver {
            (Part::Lib(K::Receiver), 9)
        } else {
            [(Part::Clamp, 6), (Part::Lib(K::PumpBulb), 7), (Part::Lib(K::Valve), 5), (Part::Lib(K::Vat), 6)][pick % 4]
        };
        let pw = pw as i32;
        let u0 = ua + l / 2 - pw / 2 + 2;
        // Its hanger: a filament from the window's floor down through the belly.
        for w in -3..0 {
            for x in 0..2 {
                put(&mut b, &mut sm, u0 + pw / 2 - 1 + x, w, raw, Some(S::Filament), 1 + k as u8, 0);
            }
        }
        let ph = ph.max(5);
        place(&mut b, &mut sm, pkind, u0, -3, pw, ph, seed ^ 0xB0 ^ k as u64, true, 1 + k as u8, true);
        // (Welded: the strut runs on down until it meets the part: the art critic, 21 Dec,
        // round parts left their top rows empty and the part hung loose.)
        for x in [pw / 2 - 1, pw / 2] {
            let u = u0 + x;
            let mut w = -4;
            while w > -16 && b.get(u, w).is_none() && b.get(u - 1, w).is_none() {
                put(&mut b, &mut sm, u, w, raw, Some(S::Filament), 1 + k as u8, 0);
                w -= 1;
            }
        }
        if k == 0 {
            dock = ((u0 + pw / 2) as f32 - (ph / 3) as f32, -3.0 - ph as f32);
        }
    }
    // The stag's two clamps folded under its front.
    if kit == Kit::Stag {
        for j in 0..2 {
            place(&mut b, &mut sm, Part::Clamp, fl / 3 + j * 7, -1, 8, 12 + 2 * j, seed ^ 0x57A ^ j as u64, true, 0, false);
        }
    }
    // Thruster pods at both ends, mirrored, as the cargo ships': an armoured block out from each
    // end wall at mid-height, a row of vents under it and a nozzle at its tip.
    let side = ri(11, 5, 8);
    let ph = ((0.3 + 0.15 * r(16)) * roof as f32).round() as i32;
    let py = (roof - ph) / 2;
    let mut pod_tops: Vec<(i32, i32)> = Vec::new();
    for (edge, dir, part) in [(tail_end, -1, last), (fl - 1, 1, 0u8)] {
        for x in 1..=side {
            let u = edge + dir * x;
            pod_tops.push((u, py + ph));
            for w in py..=py + ph {
                let c = if w == py { Some(S::Part(Mat::Dark)) } else { Some(S::Hull(2)) };
                put(&mut b, &mut sm, u, w, raw, c, part, 0);
            }
        }
        let tip = edge + dir * side;
        put(&mut b, &mut sm, tip, py + ph / 2, C::Vent, None, part, 0);
        vents.push((tip as f32, py as f32 + ph as f32 / 2.0));
    }
    // Towers on the roof by each end, as the cargo ships': blocks of armour with a dark slot
    // along the top, the front one carrying a mast. (Only where nothing stands already.)
    for (j, (u0, dir)) in [(-1i32, -1i32), (u_end, 1)].into_iter().enumerate() {
        let tw = ri(60 + j as u64, 4, 7);
        let th = ri(62 + j as u64, 3, 5);
        let base = (0..tw).map(|x| top_of.get(&(u0 + dir * x)).copied().unwrap_or(roof)).max().unwrap_or(roof) + 1;
        for x in 0..tw {
            let u = u0 + dir * x;
            for w in base..base + th {
                if b.get(u, w).is_some() {
                    continue;
                }
                let slot = w == base + th - 1 && x > 0 && x < tw - 1;
                put(&mut b, &mut sm, u, w, raw, Some(if slot { S::Part(Mat::Dark) } else { S::Hull(2) }), 0, F_BACK);
            }
        }
        if j == 0 {
            let um = u0 + dir * (tw / 2) - 1;
            place(&mut b, &mut sm, Part::Mast, um, base + th, 3, 9 + ri(64, 0, 5), seed ^ 0x3A57, false, 0, false);
        }
    }
    // (The pods' tops, for their light: after the towers, which read the roof.)
    top_of.extend(pod_tops);
    // Lights, materials and weathering, worked out once (choices 8-10).
    let solid = |b: &Build, u: i32, w: i32| b.get(u, w).is_some();
    let shell_of = |u: i32| -> Option<usize> { shells.iter().position(|&(a, z)| u >= a && u < z) };
    let level_of = |part: u8| -> u8 { if part == n as u8 && n > 1 { age[0] } else { age[1] } };
    let ph_plate = ri(13, 4, 7);
    let pw_plate = ri(14, 6, 10);
    // Chips (3-8 a shell), crest wear (30-50% of each crest, 3-5 deep), streaks.
    let mut chips: Vec<(i32, i32, i32)> = Vec::new();
    let mut wear: Vec<(i32, i32, i32, bool)> = Vec::new();
    let mut streaks: Vec<(i32, i32, i32, i32, bool, bool)> = Vec::new();
    for (k, &(ua, ubk)) in shells.iter().enumerate() {
        let k = k as i32;
        let l = ubk - ua;
        let hsk = seed ^ 0xC000 ^ (k as u64) << 4;
        let nc = 3 + ((unit(hsk, 1) as f32) * 6.0 * liv.rust.min(1.5)) as i32;
        for i in 0..nc {
            let u = ua + ((unit(hsk, 10 + i as u64) as f32) * l as f32) as i32;
            let tw = top_of.get(&u).copied().unwrap_or(win_top);
            // (In the plate band's upper half only, clear of the arched frames: the director's
            // answers, 21 Dec.)
            let band = (5i32).max((0.2 * hh as f32).round() as i32);
            let w = tw - band / 2 + ((unit(hsk, 30 + i as u64) as f32) * (band / 2).max(1) as f32) as i32;
            chips.push((u, w, 1 + ((unit(hsk, 50 + i as u64) as f32) * 3.0) as i32));
        }
        let wl = ((0.3 + 0.2 * (unit(hsk, 2) as f32) as f32) * l as f32) as i32;
        let wc = ubk - 1 - (pk * l as f32) as i32;
        wear.push((wc - wl / 2, wc + wl / 2, 3 + ((unit(hsk, 3) as f32) * 3.0) as i32, (unit(hsk, 4) as f32) < 0.5));
        // Streaks from the window's bottom corners and from seam crossings.
        let ns = 2 + ((unit(hsk, 5) as f32) * 3.0 * liv.rust) as i32;
        for i in 0..ns {
            let u = ua + 2 + ((unit(hsk, 70 + i as u64) as f32) * (l - 4).max(1) as f32) as i32;
            let from_win = i % 2 == 0;
            let w0 = if from_win { belly + 1 } else { top_of.get(&u).copied().unwrap_or(win_top) - 2 - ((unit(hsk, 90 + i as u64) as f32) * 4.0) as i32 };
            let len = 4 + ((unit(hsk, 110 + i as u64) as f32) * 12.0) as i32;
            streaks.push((u, w0, len, 1 + ((unit(hsk, 130 + i as u64) as f32) < 0.3) as i32, (unit(hsk, 150 + i as u64) as f32) < 0.3, false));
        }
    }
    for &(cu, cw) in &crown_valves {
        let len = 6 + (unit(seed ^ cu as u64, 0x011) * 8.0) as i32;
        streaks.push((cu, cw - 1, len, 1, false, true));
    }
    // (Ragged, never square: each chip's edge pushed in and out a block by the block.) Laid out
    // once into maps, not searched for every block (a design cost 3.6 ms).
    let mut chip_m: HashMap<(i32, i32), bool> = HashMap::new();
    for &(cu, cw, cr) in &chips {
        let r = cr as f32 + 0.5;
        for u in cu - cr - 2..=cu + cr + 2 {
            for w in cw - cr - 2..=cw + cr + 2 {
                let d = ((u - cu) as f32).hypot((w - cw) as f32 * 1.3) + 1.2 * hash2(u, w, seed ^ 0xC4);
                if d < r {
                    chip_m.insert((u, w), true);
                } else if d < r + 1.0 && hash2(u, w, seed ^ 0xC5) < 0.6 {
                    chip_m.entry((u, w)).or_insert(false);
                }
            }
        }
    }
    let in_chip = |u: i32, w: i32| -> Option<bool> { chip_m.get(&(u, w)).copied() };
    let mut streak_m: HashMap<(i32, i32), ([f32; 3], bool)> = HashMap::new();
    for &(su, sw, len, wide, bead, oil) in &streaks {
        for u in su..su + wide {
            for w in sw - len + 1..=sw {
                let d = (sw - w) as f32 / len as f32;
                let c = if oil {
                    if (sw - w) % 6 == 5 { pt::OIL_SHEEN } else { pt::step(&pt::OIL, 0) }
                } else {
                    pt::step(&pt::RUST, 1 + (d * 2.0) as usize)
                };
                streak_m.entry((u, w)).or_insert((c, len < 6));
            }
        }
        if bead {
            streak_m.entry((su, sw - len)).or_insert((pt::step(&pt::RUST, 0), true));
        }
    }
    let in_streak = |u: i32, w: i32| -> Option<([f32; 3], bool)> { streak_m.get(&(u, w)).copied() };
    // Welded: any piece the parts left loose gets a 2-wide strut to the hull, straight toward
    // the hull's middle (the art critic, 21 Dec: parts and fins hung loose; the test
    // every_ship_is_one_piece holds it).
    weld(&mut b, &mut sm, raw, (belly + win_top) / 2);
    let keys: Vec<(i16, i16)> = b.m.keys().copied().collect();
    // (Each column's hull from bottom to top (parts and hangers left out), for the light ramp
    // the haulers have: the art critic, 21 Dec.)
    let mut col_ext: HashMap<i32, (i32, i32)> = HashMap::new();
    for &(u16_, w16) in &keys {
        if matches!(sm.get(&(u16_ as i32, w16 as i32)), Some(S::Part(_)) | Some(S::Filament)) {
            continue;
        }
        let e = col_ext.entry(u16_ as i32).or_insert((w16 as i32, w16 as i32));
        e.0 = e.0.min(w16 as i32);
        e.1 = e.1.max(w16 as i32);
    }
    // The light step there: the haulers' rule (machines.rs: lit from above and in front) on the
    // ship's own cross-section, a patch of 3 x 3 blocks nudging it.
    // (Flat armour, as the cargo ships': a lit band along the top, a shadowed band along the
    // bottom, plain between. It was a cylinder's light down each column, the blimp's roundness.)
    let ramp = |u: i32, w: i32| -> i32 {
        let (lo, hi) = col_ext.get(&u).copied().unwrap_or((w, w + 1));
        let h = (w - lo) as f32 / (hi - lo).max(1) as f32;
        if h > 0.9 { 1 } else if h < 0.16 { -1 } else { 0 }
    };
    let mut cells = Vec::with_capacity(keys.len());
    let mut far_c: Vec<[f32; 3]> = Vec::with_capacity(keys.len());
    let gsalt = seed ^ 0x6A;
    for (u16_, w16) in keys {
        let (c, part, f) = b.m[&(u16_, w16)];
        let (u, w) = (u16_ as i32, w16 as i32);
        let above = solid(&b, u, w + 1);
        let below = solid(&b, u, w - 1);
        let light = if !above { 1.2 } else if !below { 0.75 } else { 1.0 };
        let mut fine = false;
        // (In the machines' own metal, as the first storage ships and the haulers are: Benjamin,
        // 21 Dec, "Their ship model should take on the same color scheme as the original
        // storage ships and the haulers"; `ship_metal` 0 brings back the liveries, rust and
        // brass.)
        let metal = crate::tune::screen("ship_metal", 1.0) >= 0.5;
        let gm = hash2(u, w, gsalt);
        let lstep = if !above { 1 } else if !below { -1 } else { 0 };
        let rs = ramp(u, w);
        let metal_col: Option<[f32; 3]> = if !metal { None } else {
            match (c, sm.get(&(u, w)).copied()) {
                (C::Raw(_), Some(s)) => Some(match s {
                    S::Hull(region) => {
                        let tw = top_of.get(&u).copied().unwrap_or(w);
                        let lvl = level_of(part);
                        let lap_shadow = region != 5 && (sm.get(&(u, w + 1)) == Some(&S::Hull(5)) || (w < win_top && sm.get(&(u + 1, w)) == Some(&S::Hull(5))));
                        if w >= tw && region != 4 {
                            // (A light rim along its back, as the first storage ships had.)
                            Metal::Light.lit(gm, 0)
                        } else if lap_shadow {
                            Metal::Dark.lit(gm, 0)
                        } else if region == 5 && f & F_OVER != 0 {
                            // (Only a lap's front column a lit lip; its body plate, below.)
                            Metal::Light.lit(gm, 0)
                        } else if lvl == 0 {
                            // (A shell just grown: bare bright metal for its first seconds.)
                            Metal::Bone.lit(gm, rs)
                        } else {
                            // Plates overlapping, as the first ships': a shadow row under each
                            // plate's bottom, joints on every other course, rivets on the
                            // horizontal lines only (the art critic, 21 Dec: the grid read as
                            // masonry).
                            // (Smooth plating shaded like the haulers', no plate grid: the shells'
                            // laps are its panel lines (Benjamin, 21 Dec: "I don't like the brick
                            // look of the hulls. the haulers are closer in shade and color").)
                            let _ = (pw_plate, ph_plate);
                            Metal::Armour.lit(gm, rs)
                        }
                    }
                    S::Brass(lip) => if lip { Metal::Light.lit(gm, 0) } else { Metal::Strut.lit(gm, (rs - 1).max(-1)) },
                    S::Bellows(lit_row) => Metal::Sinew.lit(gm, if lit_row { 1 } else { -1 }),
                    S::Pipe(knuckle) => if knuckle { Metal::Bone.lit(gm, rs) } else { Metal::Strut.lit(gm, rs) },
                    S::Part(m) => {
                        let hang = w < 0;
                        match m {
                            Mat::Bright => if hang { Metal::Bone.lit(gm, 0) } else { Metal::Light.lit(gm, 0) },
                            Mat::Dark => Metal::Dark.lit(gm, 0),
                            _ => if hang { Metal::Sinew.lit(gm, lstep) } else { Metal::Strut.lit(gm, lstep) },
                        }
                    }
                    S::Filament => Metal::Sinew.lit(0.5, 0),
                }),
                _ => None,
            }
        };
        let col: Option<[f32; 3]> = if metal { metal_col } else { match (c, sm.get(&(u, w)).copied()) {
            (C::Raw(_), Some(s)) => Some(match s {
                // Primer: matte and unfinished, no plate lines, no light steps (the cinematic
                // critic, 21 Dec: growth must read on the primer-red kit too).
                S::Hull(_) if level_of(part) == 1 => pt::grain(pt::times(pt::PRIMER[2], 0.95), u, w, gsalt, 0.1),
                S::Hull(region) => {
                    let lvl = level_of(part);
                    let main = match lvl {
                        0 => pt::step(&pt::STEEL, 1),
                        1 => pt::PRIMER[1],
                        _ => {
                            let second = match liv.second_on {
                                1 => region == 0 && hash2((u + 2 * w) / 6, w / 5, seed ^ 0x5B) < 0.16,
                                2 => region == 0 && (top_of.get(&u).copied().unwrap_or(0) - w).rem_euclid(6) < 2,
                                3 => region == 5,
                                4 => region == 2 || region == 3,
                                5 => region == 4,
                                6 => region == 1 || region == 4,
                                _ => false,
                            };
                            if second { liv.second } else { liv.main }
                        }
                    };
                    let tw = top_of.get(&u).copied().unwrap_or(w);
                    let pl = pt::plate(u, w, win_top, pw_plate, ph_plate);
                    // (Seams soft and plates big enough not to read as brickwork: a seam a
                    // shade step, a plate's top row a little lit, its face mottled by plate.)
                    let horiz = (w - win_top).rem_euclid(ph_plate) == 0;
                    let pid = hash2((u + if (w - win_top).div_euclid(ph_plate).rem_euclid(2) == 1 { pw_plate / 2 } else { 0 }).div_euclid(pw_plate), (w - win_top).div_euclid(ph_plate), seed ^ 0x9D);
                    let face = pt::times(main, 0.9 + 0.2 * pid);
                    let mut cc = match pl {
                        pt::Plate::Seam => pt::times(main, if horiz { 0.66 } else { 0.8 }),
                        pt::Plate::Rivet => {
                            fine = true;
                            pt::times(main, 1.15)
                        }
                        pt::Plate::Top => pt::times(face, 1.07),
                        pt::Plate::Face => face,
                    };
                    if region == 5 && f & F_OVER != 0 {
                        cc = pt::times(main, 1.25);
                    }
                    // The shadow under a lapping lip.
                    if region != 5 && (sm.get(&(u, w + 1)) == Some(&S::Hull(5)) || (w < win_top && sm.get(&(u + 1, w)) == Some(&S::Hull(5)))) {
                        cc = pt::times(main, 0.5);
                    }
                    cc = pt::times(cc, light);
                    if w >= tw && region != 4 {
                        cc = pt::step(&pt::STEEL, 1);
                    }
                    if lvl >= 3 {
                        // Big wear: the crest worn bare or rusted; the belly's tide band.
                        if let Some(si) = shell_of(u) {
                            let (a, z, d, bare) = wear[si];
                            let ragged = (hash2(u, 0, seed ^ 0x7E) * 2.0) as i32;
                            if region == 0 && u >= a && u <= z && w > tw - d - ragged {
                                cc = if bare { pt::step(&pt::STEEL, 2) } else { pt::step(&pt::RUST, 2) };
                            }
                        }
                        let tide = belly + (hash2(u, 1, seed ^ 0x7D) * 5.0) as i32 - 2;
                        if (region == 1 || region == 3 || region == 2) && w < tide && w >= 0 {
                            let q = hash2(u, w, seed ^ 0x7C);
                            cc = if q < 0.35 * liv.rust.min(2.0) { pt::step(&pt::RUST, 3) } else if q < 0.55 { pt::step(&pt::OIL, 0) } else { pt::times(main, 0.5) };
                        }
                        if let Some(steel) = in_chip(u, w) {
                            cc = if steel { pt::step(&pt::STEEL, 1) } else { pt::step(&pt::RUST, 1) };
                        }
                        if let Some((sc, f2)) = in_streak(u, w) {
                            cc = sc;
                            fine |= f2;
                        }
                        if liv.rust > 1.5 && hash2(u / 2, w / 2, seed ^ 0x7B) < 0.18 {
                            cc = pt::step(&pt::RUST, 1 + (hash2(u, w, seed) * 2.0) as usize);
                        }
                    } else if lvl == 2 {
                        if let Some((sc, f2)) = in_streak(u, w) {
                            if sc != pt::step(&pt::RUST, 3) {
                                cc = sc;
                                fine |= f2;
                            }
                        }
                    }
                    pt::grain(cc, u, w, gsalt, 0.06)
                }
                S::Brass(lip) => {
                    let mut cc = if lip { pt::step(&pt::BRASS, 0) } else { pt::step(&pt::BRASS, 2) };
                    if level_of(part) >= 3 && hash2(u, w, seed ^ 0xBB) < 0.18 {
                        cc = pt::step(&pt::VERDI, 1 + (hash2(w, u, seed) * 2.0) as usize);
                    }
                    pt::grain(cc, u, w, gsalt, 0.05)
                }
                S::Bellows(lit_row) => Metal::Sinew.lit(hash2(u, w, gsalt), if lit_row { 1 } else { -1 }),
                S::Pipe(knuckle) => {
                    if knuckle {
                        pt::times(pt::step(&pt::BRASS, 2), light)
                    } else {
                        pt::grain(pt::times(pt::step(&pt::STEEL, 2), 0.7 * light), u, w, gsalt, 0.08)
                    }
                }
                S::Part(m) => {
                    let cc = match m {
                        Mat::Bright => pt::step(&pt::BRASS, 1),
                        Mat::Dark => pt::times(pt::step(&pt::STEEL, 2), 0.4),
                        _ => {
                            let q = hash2(u, w, seed ^ 0xA1);
                            if level_of(part) >= 3 && q < 0.25 { pt::step(&pt::RUST, 2) } else { pt::times(pt::step(&pt::STEEL, 2), 0.8) }
                        }
                    };
                    pt::grain(pt::times(cc, light), u, w, gsalt, 0.06)
                }
                S::Filament => Metal::Sinew.lit(0.5, 0),
            }),
            _ => None,
        } };
        let c = match col {
            Some(rgbc) => C::Raw(rgbc),
            None => c,
        };
        let mut fl2 = if fine { f | F_FINE } else { f };
        let is_part = matches!(sm.get(&(u, w)), Some(S::Part(_)) | Some(S::Filament))
            || matches!(c, C::Glow | C::Lamp | C::Valve(0) | C::Vent);
        if is_part {
            fl2 |= F_PART;
            if w < 0 {
                fl2 |= F_HANG;
            }
        }
        // (The far colour: a fine detail takes its plate's.)
        let far = match (c, fine) {
            (C::Raw(_), true) => {
                let s = sm.get(&(u, w)).copied();
                match s {
                    Some(S::Hull(_)) if metal => Metal::Armour.lit(0.5, 0),
                    Some(S::Hull(_)) => pt::times(if level_of(part) <= 1 { pt::PRIMER[1] } else { liv.main }, 0.9),
                    _ if metal => Metal::Strut.lit(0.5, -1),
                    _ => pt::times(pt::step(&pt::STEEL, 2), 0.5),
                }
            }
            (C::Raw(x), false) => x,
            _ => [0.0; 3],
        };
        cells.push(Cell { u: u16_, w: w16, c, part, f: fl2 });
        far_c.push(far);
    }
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by_key(|&i| (cells[i].u, cells[i].w));
    let cells: Vec<Cell> = order.iter().map(|&i| cells[i]).collect();
    let far_c: Vec<[f32; 3]> = order.iter().map(|&i| far_c[i]).collect();
    // Glass beside a frame or an end; frames touching glass.
    let tank_at = |u: i16, w: i16| b.get(u as i32, w as i32) == Some(C::Tank);
    let mut cells = cells;
    for c in cells.iter_mut() {
        if c.c == C::Tank && (!tank_at(c.u - 1, c.w) || !tank_at(c.u + 1, c.w)) {
            c.f |= F_WALL;
        }
        if c.f & F_RIB != 0 && !(tank_at(c.u - 1, c.w) || tank_at(c.u + 1, c.w)) {
            c.f &= !F_RIB;
        }
    }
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
        // (The roll's cylinder is the hull's alone: the parts hanging under it made it wider
        // than the hull and left gaps in it at the hang, the cinematic critic, 21 Dec.)
        if c.f & F_PART == 0 {
            let e = &mut ext[du];
            e.0 = e.0.min(c.w);
            e.1 = e.1.max(c.w);
        }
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
        if i >= 0 && (i as usize) < top_w.len() && u <= 0 && u > u_end {
            top_w[i as usize] = t as i16;
        }
    }
    let mid = ((umin + umax) as f32 * 0.5, (wmin + wmax) as f32 * 0.5);
    let win_lo = (belly + 2) as f32;
    let win_h = (win_top - 2 - belly - 2).max(1) as f32;
    let tank_mid = (u_end as f32 * 0.5, win_lo + win_h * 0.5);
    let base = cells
        .iter()
        .map(|c| {
            let gr = unit(((c.u as i64 as u64) << 20) ^ (c.w as i64 as u64), seed ^ 0x6A) as f32;
            lin(match c.c {
                C::Raw(x) => x,
                C::Spiracle => Metal::Dark.lit(gr, -1),
                // The membrane above the fluid: dark grain a step down (choice 10).
                C::Tank => Metal::Dark.lit(gr, -1),
                _ => pt::step(&pt::OIL, 0),
            })
        })
        .collect();
    let far = far_c
        .iter()
        .zip(cells.iter())
        .map(|(&fc, c)| if c.f & F_FINE != 0 { lin(fc) } else { [0.0; 4] })
        .collect();
    let len_tanks = -u_end as f32;
    Pic {
        cells,
        base,
        far,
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
        lens_u: -(0.55 + 0.15 * r(70)) * len_tanks,
        lens_w: (1.2 + 0.8 * r(71)) * sl as f32,
        tank_mid,
        win_lo,
        win_h,
    }
}

fn parts_hash(u: i32, w: i32, salt: u64) -> f32 {
    crate::parts::hash(u, w, salt)
}

/// A number in [0, 1) for a block (for the materials' patterns).
fn hash2(u: i32, w: i32, salt: u64) -> f32 {
    crate::parts::hash(u, w, salt)
}

/// Designs, each with the call it was last used on: past 600 the least recently used half go,
/// not all at once (the performance critic, 20 Dec: clearing it all rebuilt the fleet in one frame).
/// Keyed by the fill in eighths: the hull swells with the store.
#[allow(clippy::type_complexity)]
/// How big the barges are drawn for this body (a share of their full size): a 100 m asteroid
/// (the first tutorial) gets small ones, in the same 1 m blocks; a body of a kilometre and up,
/// full size. Set each frame from the body (storage.rs).
static SIZE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3F80_0000);

pub fn set_body_radius(r: f64) {
    let k = (r / 500.0).clamp(0.35, 1.0) as f32;
    SIZE.store(k.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

fn size() -> f32 {
    f32::from_bits(SIZE.load(std::sync::atomic::Ordering::Relaxed))
}

static PICS: LazyLock<Mutex<(u64, HashMap<(u64, u32, Kit, u8, u8), (Arc<Pic>, u64)>)>> =
    LazyLock::new(|| Mutex::new((0, HashMap::new())));

/// New designs still allowed this frame (`draw` sets it).
static DESIGN_BUDGET: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

/// Allow `n` new designs this frame (for a drawer outside `draw`: the home base's beetles).
pub fn allow_designs(n: usize) {
    DESIGN_BUDGET.store(n, std::sync::atomic::Ordering::Relaxed);
}

fn pic(seed: u64, segs: u32, max_segs: u32, kit: Kit, fill: f32) -> Arc<Pic> {
    // (DFT_SHIP_AGE=0-3: the stills' age, for the viewer; weathered unless set.)
    let a = std::env::var("DFT_SHIP_AGE").ok().and_then(|v| v.parse::<u8>().ok()).unwrap_or(3).min(3);
    pic_now(seed, segs, max_segs, kit, fill, [a, a]).expect("a design")
}

/// As `pic`, or none when this frame's new designs are spent and the ship has none to show
/// (a fleet loaded from a save comes in over a few frames, not one long one).
fn pic_now(seed: u64, segs: u32, max_segs: u32, kit: Kit, fill: f32, age: [u8; 2]) -> Option<Arc<Pic>> {
    // (Only the Hercules' colour turns with the fill, at half: the rest are one design
    // whatever the fill; the performance critic, 21 Dec.)
    let sw = if kit == Kit::Hercules { 2 + 4 * (fill > 0.5) as u8 } else { 4 };
    let ak = age[0] * 4 + age[1];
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
    if !m.contains_key(&(seed, segs, kit, sw, ak)) {
        let left = DESIGN_BUDGET.load(std::sync::atomic::Ordering::Relaxed);
        if left == 0 {
            if let Some(near) = m
                .keys()
                .filter(|k| k.0 == seed && k.1 == segs && k.2 == kit)
                .min_by_key(|k| (k.3 as i32 - sw as i32).abs() + 9 * (k.4 != ak) as i32)
                .copied()
            {
                let e = m.get_mut(&near).unwrap();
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
    let e = m.entry((seed, segs, kit, sw, ak)).or_insert_with(|| {
        (
            Arc::new(design(seed, segs, max_segs, kit, sw as f32 / 8.0, age)),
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
    /// Which way its hull is drawn: fixed for its life. Mirrored end to end, it never needs to
    /// turn round: going back is going back (Benjamin, 21 Dec: "I hate the way they swing up,
    /// turn, and come back down").
    face: f64,
    turn: Option<(f64, f64)>,
    r: f64,
    rv: f64,
    acc: f64,
    /// The surface's and each interface's tilt (a share of the tank's length) and its rate.
    tilt: [f64; 5],
    tilt_v: [f64; 5],
    /// The fluid's pitch: the hull's, 0.6 s behind (choice 20).
    af: f64,
    /// The hanging parts' swing (blocks across a block down), 0.45 s behind (choice 11).
    sway: f64,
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
    /// Built and working (not still being built): only then do couriers come and go (Benjamin,
    /// 21 Dec: "the energy storage ship starts working with courier before it's built").
    pub ready: bool,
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
    ship_near(p).map(|(_, d, k)| (d, k))
}

/// The ship whose belly valve is nearest `p`: its seed, the valve, and the kind of cell the swarm
/// packs now.
pub fn ship_near(p: (f64, f64)) -> Option<(u64, (f64, f64), u8)> {
    let s = STATE.lock().unwrap();
    s.now
        .iter()
        .filter(|n| n.ready)
        .min_by(|a, b| {
            let da = (a.dock.0 - p.0).hypot(a.dock.1 - p.1);
            let db = (b.dock.0 - p.0).hypot(b.dock.1 - p.1);
            da.total_cmp(&db)
        })
        .map(|n| (n.seed, n.dock, s.level))
}

/// How far into the hull past a valve a courier flies (m): its hull, drawn over it, swallows it.
pub const INTO_HULL_M: f64 = 4.0;

/// The point INTO_HULL_M past ship `seed`'s belly valve, into its hull: where a courier bringing
/// a cell up flies to (none if the ship is gone).
pub fn intake_of(seed: u64) -> Option<(f64, f64)> {
    STATE.lock().unwrap().now.iter().find(|n| n.seed == seed).map(|n| into_hull(n.dock, n.mid))
}

/// `INTO_HULL_M` from valve `v` toward the ship's middle `mid`.
fn into_hull(v: (f64, f64), mid: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (mid.0 - v.0, mid.1 - v.1);
    let l = dx.hypot(dy).max(1e-6);
    (v.0 + dx / l * INTO_HULL_M, v.1 + dy / l * INTO_HULL_M)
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
    /// Ships being broken down as the swarm leaves: (kind, seed, since game s; dft-sim exit.rs).
    pub scrap: &'a [(u8, u64, f64)],
    /// Seconds each takes to be taken apart (dft-sim `exit.scrap_each_s`).
    pub scrap_s: f64,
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
            scrap: inp.scrap,
            scrap_s: inp.scrap_s,
        }
    } else {
        inp
    };
    let now = inp.now;
    DESIGN_BUDGET.store(1, std::sync::atomic::Ordering::Relaxed);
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
    // (Over the swarm's band, lane by lane.)
    let _ = alt;
    let lane_r = |a: f64, lane: f64| -> f64 {
        let (m, h) = at(a);
        m + h + CLEAR_M + lane * LANE_M
    };
    let mut quads = 0;
    let mut jobs: Vec<Job> = Vec::new();
    let mut now_list = Vec::with_capacity(inp.store.ships.len());
    let range = if whole {
        None
    } else {
        Some((centre - half * ROAM, centre + half * ROAM))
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
        // (Each shell's age: the newest from its growth, the rest from the ship's birth.)
        // (Each ship ages at its own pace, 0.7-1.3x, so ships born together don't all change
        // in one frame: the art critic, 21 Dec.)
        let pace = 0.7 + 0.6 * unit(seed, 0xA6E);
        let rest = age_level((now - built) * pace);
        let age = [if grown > 0.0 { age_level((now - grown) * pace) } else { rest }, rest];
        let Some(p) = pic_now(seed, segs, max_segs, kit, fill as f32, age) else {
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
            let r0 = lane_r(a0, lane);
            Fly {
                a: a0,
                v: 0.0,
                target: 0.0,
                next: now,
                facing: if unit(seed, 2) < 0.5 { 1.0 } else { -1.0 },
                face: if unit(seed, 2) < 0.5 { 1.0 } else { -1.0 },
                turn: None,
                r: r0,
                rv: 0.0,
                acc: 0.0,
                tilt: [0.0; 5],
                tilt_v: [0.0; 5],
                af: 0.0,
                sway: 0.0,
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
                // (DFT_SHIP_TURN_AT=<game s>: every ship goes back then, for filming it.)
                if let Some(t_at) = *TURN_AT {
                    if now >= t_at && now - dt < t_at {
                        f.facing = -f.facing;
                    }
                }
                if let Some((lo, hi)) = range {
                    let stop = (150.0 + p.len as f64 * 0.5) / f.r.max(1.0);
                    if (f.facing > 0.0 && f.a + stop > hi) || (f.facing < 0.0 && f.a - stop < lo) {
                        // It slows, stops and comes back, never turning round.
                        f.facing = -f.facing;
                    }
                }
                {
                    let dv = (want - f.v).clamp(-amax * dt, amax * dt);
                    f.acc = dv / dt;
                    f.v += dv;
                }
            }
            f.a += f.v * dt / f.r.max(1.0);
            let r_want = lane_r(f.a, lane) - sag_m
                + 1.5 * (now * 0.3 + unit(seed, 5) * 6.0).sin();
            f.rv += ((r_want - f.r) * 0.02 - f.rv * 0.25) * dt;
            f.r += f.rv * dt;
            // The fluid's pitch follows the hull's 0.6 s behind (choice 20).
            let pitch = f.turn.map_or(0.0, |(t0, _)| turn_at(now - t0).0);
            let af0 = f.af;
            f.af += (pitch - f.af) * (dt / 0.6).min(1.0);
            let af_rate = (f.af - af0) / dt;
            // The belly's parts swing back on accelerations and in the turn (the cinematic
            // critic, 21 Dec: the trail choice 11 asked for).
            let sway_to = ((-f.acc * f.face) / amax * 0.35).clamp(-0.5, 0.5) + (f.af - pitch) * 0.8;
            f.sway += (sway_to - f.sway) * (dt / 0.45).min(1.0);
            // The slosh: one gravity in the tank sets each mode's period (a shallow-water
            // standing wave in a tank L long and h deep) and its tilt (a / g); each interface
            // below 1.4x as large and slower by the root of its density step (the accuracy
            // critic's challenge, 20 Dec). Kicked by the hull's pitching.
            let k1 = std::f64::consts::PI / lt;
            let w0 = (k1 * G_TANK * (k1 * ht).tanh()).sqrt();
            for j in 0..5 {
                let w = w0 / std::f64::consts::SQRT_2.powi(j as i32);
                let zeta = (std::f64::consts::LN_2 / 20.0) / w;
                let eq = (-(f.acc * f.face) / G_TANK - af_rate * 0.04)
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
        let face = fl.face as f32;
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
            ready: !building,
        });
        let sp = to_screen(world.0, world.1);
        let reach = p.len / scr.mpp as f32 + crate::machines::EDGE_PX as f32;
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
        // (Being broken down as the swarm leaves, dft-sim units/exit.rs: its blocks coming off in
        // the order they went on, backwards.)
        let scrap = inp.scrap.iter().find(|x| x.0 == 0 && x.1 == seed).map(|x| x.2);
        let grow = if let Some(t0) = scrap {
            Some(((1.0 - (now - t0) / inp.scrap_s.max(0.5)).clamp(0.0, 1.0) as f32, None))
        } else if building {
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
            sway: fl.sway as f32,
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
    launch_couriers(&now_list, at, (centre, half, whole), inp, top_kind);
    let mut came = arrivals(&now_list, now);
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
        // (The couriers first, so the hulls are drawn over them going in and out of their valves.)
        quads += couriers(scr, to_screen, &now_list, at, alt, inp, pos, col);
        for (ps, cs, q) in bufs.iter().take(jobs.len()) {
            pos.extend_from_slice(ps);
            col.extend_from_slice(cs);
            quads += q;
        }
        *BUFS.lock().unwrap() = bufs;
    }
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
    /// The hanging parts' swing (blocks across a block down).
    pub sway: f32,
}

/// The ships' delivery couriers that reached a belly valve in the last 2 s: (ship, s since).
fn arrivals(ships: &[ShipNow], now: f64) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    let led = LEDGER.lock().unwrap();
    for c in led.flying.iter().filter(|c| !c.down) {
        let age = now - (c.t0 + c.dur);
        if (0.0..2.0).contains(&age) {
            if let Some(si) = ships.iter().position(|sh| sh.seed == c.ship) {
                out.push((si, age as f32));
            }
        }
    }
    out
}

/// A courier between a ship and the swarm (picture only), kept from its launch to two seconds
/// after it lands (for the valve's bloom), so nothing about it changes on the way: its ship (by
/// seed), the place on the swarm it flies to or from, when it leaves, how long it flies and the
/// cell it carries are all fixed when it is launched. (Until 21 Dec each was worked out afresh
/// every frame from the power spent at that moment and the ship's place in the list: as the
/// rate moved, couriers already in the air were counted out and in again, all of them gone
/// whenever it touched zero, and a change in the list sent every one to another ship. Benjamin:
/// "fuel couriers that start off around the fuel ships that blink in and out of existence".)
#[derive(Clone, Copy)]
struct Courier {
    id: u64,
    ship: u64,
    down: bool,
    t0: f64,
    dur: f64,
    kind: u8,
    /// The angle of its place in the swarm (`courier_swarm_a`).
    swarm_a: f64,
    /// Its ends when last drawn (flown on to the end if its ship is gone).
    ends: ((f64, f64), (f64, f64)),
}

#[derive(Default)]
struct Ledger {
    /// Couriers owed and not launched yet (out, in): the power spent and made, a courier every
    /// COURIER_E.
    owed: [f64; 2],
    prev: Option<f64>,
    seq: u64,
    flying: Vec<Courier>,
}

static LEDGER: LazyLock<Mutex<Ledger>> = LazyLock::new(|| Mutex::new(Ledger::default()));

/// The most couriers in the air at once.
const COURIERS_MOST: usize = 400;

/// Couriers launched for the power spent (out of the back valves) and made other than by the
/// Accumulators (up to the belly valves) since last frame, and those long landed let go.
fn launch_couriers(ships: &[ShipNow], at: &dyn Fn(f64) -> (f64, f64), span: (f64, f64, bool), inp: &Inputs, top_kind: u8) {
    let now = inp.now;
    let mut led = LEDGER.lock().unwrap();
    // (The clock gone back, a save loaded: none of them flew.)
    if led.prev.is_some_and(|p| now < p - 0.5) {
        *led = Ledger::default();
    }
    let dt = led.prev.map_or(0.0, |p| (now - p).clamp(0.0, 1.0));
    led.prev = Some(now);
    led.flying.retain(|c| now < c.t0 + c.dur + 2.0);
    // (Only ships built and working: none while the first is being built.)
    let ready: Vec<ShipNow> = ships.iter().copied().filter(|s| s.ready).collect();
    if ready.is_empty() {
        led.owed = [led.owed[0].min(1.0), led.owed[1].min(1.0)];
        return;
    }
    let ships = &ready[..];
    for (j, (down, rate, kind)) in [(true, inp.spent, top_kind), (false, inp.made_other, inp.store.level)].into_iter().enumerate() {
        let per_s = (rate / COURIER_E).clamp(0.0, 6.0);
        led.owed[j] = (led.owed[j] + per_s * dt).min(12.0);
        while led.owed[j] >= 1.0 {
            led.owed[j] -= 1.0;
            led.seq += 1;
            let id = led.seq.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ if down { 0xD0 } else { 0x0D };
            let ship = &ships[(unit(id, 1) * ships.len() as f64) as usize % ships.len()];
            let swarm_a = courier_swarm_a(ship, id, span);
            let ends = courier_ends(ship, swarm_a, at, down);
            let dist = (ends.1 .0 - ends.0 .0).hypot(ends.1 .1 - ends.0 .1);
            if led.flying.len() >= COURIERS_MOST {
                continue;
            }
            // (Leaving a moment apart, not on the frame the power came to a whole courier.)
            let t0 = now + unit(id, 3) * 0.6;
            led.flying.push(Courier { id, ship: ship.seed, down, t0, dur: (dist / COURIER_SPEED).max(1.0), kind, swarm_a, ends });
        }
    }
}

const COURIER_E: f64 = 400.0;
const COURIER_SPEED: f64 = 35.0;

/// The angle round the body of the place in the swarm courier `id` of `ship` flies to or from:
/// up to 300 m either side of the ship, kept inside the stretch of the band that is drawn (its
/// ragged ends left out) so none comes out of or goes into empty sky. Fixed when it is launched.
fn courier_swarm_a(ship: &ShipNow, id: u64, span: (f64, f64, bool)) -> f64 {
    let (centre, half, whole) = span;
    let a = ship.mid.1.atan2(ship.mid.0) + (unit(id, 2) - 0.5) * 600.0 / ship.mid.0.hypot(ship.mid.1).max(1.0);
    if whole {
        return a;
    }
    let mut d = a - centre;
    d = (d + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    centre + d.clamp(-0.8 * half, 0.8 * half)
}

/// Where a courier flies from and to: a ship's back valve down to the swarm at angle `a`, or the
/// swarm up to its belly valve.
fn courier_ends(
    ship: &ShipNow,
    a: f64,
    at: &dyn Fn(f64) -> (f64, f64),
    down: bool,
) -> ((f64, f64), (f64, f64)) {
    let (m, _) = at(a);
    let sw = (a.cos() * m, a.sin() * m);
    // (From inside the hull out through the back valve, or in through the belly valve and on
    // into the hull, which is drawn over them: Benjamin, 21 Dec: "docking at the ships is not
    // great".)
    if down {
        (into_hull(ship.outlet, ship.mid), sw)
    } else {
        (sw, into_hull(ship.dock, ship.mid))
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
            let mut w = p.lens_w.clamp((8.0f32).max(4.0 * g).min(extent), extent);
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
    let mut ras = Raster::new(scr, sp, ang).clipped();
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
            C::Glow => {
                // A library bulb, lit by the densest kind, breathing.
                let k = look.best_kind as usize;
                let ph = (now * 0.8 + (c.u as f64) * 0.13).sin();
                // (A step under the fluid's own light: the art critic, 21 Dec, E6.)
                if k == 4 {
                    // (The singularity's body is black: its glow is ION's.)
                    st(ION, if ph > 0.3 { 3 } else { 4 })
                } else if ph > 0.3 {
                    under(k).unwrap_or(body(k))
                } else {
                    body(k)
                }
            }
            C::Slit(r) => {
                let open = look.fill > if r == 0 { 0.5 } else { 0.85 };
                let k = look.top_kind as usize;
                if !open {
                    if crate::tune::screen("ship_metal", 1.0) >= 0.5 { Metal::Dark.lit(0.5, 0) } else { crate::parts::times(crate::parts::STEEL[2], 0.45) }
                } else if k == 4 {
                    st(ION, 3)
                } else {
                    lit(k)
                }
            }
            C::Sight => {
                // The top layer flowing forward along the conduit's glass.
                let k = look.top_kind as usize;
                let q = ((c.u as f64) * 0.25 + now * if look.outflow { 3.0 } else { 0.6 }).rem_euclid(4.0);
                if q < 1.0 { lit(k) } else { body(k) }
            }
            C::Raw(_) | C::M(_, _) | C::Acc(_, _) => {
                let s: i8 = 0;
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
                if c.f & F_BELLY != 0
                    && geo.present[0]
                    && parts_hash(c.u as i32 / 2, c.w as i32 / 2, seed ^ 0x500) < 0.3
                {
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
                if g > 1 && c.f & F_FINE != 0 {
                    return Some(p.far[ci]);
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
                // (Each half its own radius, so every sample lands inside the column: one radius
                // for both left the shorter half's samples past its last block, a hollow ship at
                // the hang: the art critic, 21 Dec.)
                let sn = th.sin();
                let half = if sn >= 0.0 { hi as f32 + 0.99 - axis } else { axis - lo as f32 };
                let w = (axis + half.max(0.0) * sn).floor().clamp(lo as f32, hi as f32) as i32;
                // The suture between the wing cases, where the back faces the eye (choice 19).
                if (th - PI * 0.5).abs() * rr < 0.5 && p.at(u, w).is_some_and(|ci| p.cells[ci].f & F_BACK != 0) {
                    ras.put_at(rx(u as f32), sc, lin(Metal::Dark.lit(0.5, -1)));
                    s += g;
                    continue;
                }
                match p.at(u, w).filter(|&ci| p.cells[ci].f & F_PART == 0) {
                    Some(ci) => {
                        if let Some(c) = shade(ci) {
                            ras.put_at(rx(u as f32), sc, c);
                        }
                    }
                    // (A gap in the profile, filled as the hull's dark side: the cross-section
                    // solid between its lowest and highest block: the art critic, 21 Dec.)
                    None if w >= lo as i32 && w <= hi as i32 => {
                        ras.put_at(rx(u as f32), sc, lin(if crate::tune::screen("ship_metal", 1.0) >= 0.5 { Metal::Dark.lit(0.5, 0) } else { crate::parts::times(crate::parts::STEEL[2], 0.4) }));
                    }
                    None => {}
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
                let du = if c.f & F_HANG != 0 { look.sway * (-(c.w as f32)).max(0.0) } else { 0.0 };
                ras.put_at(rx(c.u as f32 + du), if flipped { -w } else { w }, cc);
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
                put(u + du as f32 - 1.0, w + dw as f32, st(STEAM.0, 1));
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
    pos: &mut Vec<[f32; 3]>,
    col: &mut Vec<[f32; 4]>,
) -> usize {
    let mut quads = 0;
    let now = inp.now;
    let _ = alt;
    let mut led = LEDGER.lock().unwrap();
    for c in led.flying.iter_mut() {
        let p = (now - c.t0) / c.dur;
        if !(0.0..1.0).contains(&p) {
            continue;
        }
        let (id, down, kind) = (c.id, c.down, c.kind);
        // (Its ends follow its ship as it cruises; with its ship gone it flies on to where they were.)
        let ship = ships.iter().find(|sh| sh.seed == c.ship);
        if let Some(sh) = ship {
            c.ends = courier_ends(sh, c.swarm_a, at, down);
        }
        let (from, to) = c.ends;
        let dist = (to.0 - from.0).hypot(to.1 - from.1);
        // (Coming in, it quickens into the valve rather than slowing to a hover under it, where
        // the couriers bunched up.)
        let e = if down { p * p * (3.0 - 2.0 * p) } else { p * p };
        let up = ship.map_or_else(|| { let r = from.0.hypot(from.1).max(1.0); (from.0 / r, from.1 / r) }, |sh| sh.up);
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
        let x = from.0 + (to.0 - from.0) * e + side.0 * wig + up.0 * lift;
        let y = from.1 + (to.1 - from.1) * e + side.1 * wig + up.1 * lift;
        let sp = to_screen(x, y);
        // (The shared margin round the window: cull.rs.)
        let m = crate::machines::EDGE_PX as f32;
        if sp.x.abs() > scr.w * 0.5 + m || sp.y.abs() > scr.h * 0.5 + m {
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
        if down && p < 0.05 && kit_for(c.ship) == Kit::Bombardier {
            let mut r = Raster::new(scr, to_screen(from.0, from.1), 0.0);
            for (u, w) in [(0.0f32, 1.0f32), (1.0, 2.0), (-1.0, 2.0), (0.0, 3.0)] {
                r.put(u, w, lin(STEAM.0[0]));
            }
            quads += r.flush(pos, col);
        }
    }
    quads
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Benjamin, 21 Dec: fuel couriers round the ships "blink in and out of existence". With the
    /// power spent swinging every frame (through zero too) and the ships' list reshuffled, every
    /// courier launched stays in the air, with the same ship, from its launch to its landing.
    #[test]
    fn couriers_fly_whole_flights_whatever_the_rate_does() {
        let store = dft_sim::swarm::StoreView::default();
        let ship = |seed: u64, x: f64| ShipNow { seed, mid: (x, 3000.0), dock: (x, 2990.0), outlet: (x - 20.0, 3000.0), up: (0.0, 1.0), len: 60.0, ready: true };
        let mut ships = vec![ship(1, -100.0), ship(2, 0.0), ship(3, 100.0)];
        let at = |a: f64| (2900.0 * (1.0 + 0.0 * a), 10.0);
        *LEDGER.lock().unwrap() = Ledger::default();
        let mut seen: HashMap<u64, (u64, f64, f64)> = HashMap::new();
        let mut launched = 0usize;
        for f in 0..6000 {
            let now = 100.0 + f as f64 / 60.0;
            // (The rate: 0 to 2400 E/s, changing every frame, a run of zeros now and then.)
            let wild = unit(f as u64, 0x77);
            let spent = if (f / 90) % 5 == 4 { 0.0 } else { wild * 2400.0 };
            if f % 250 == 0 {
                ships.rotate_left(1);
            }
            let inp = Inputs { store: &store, made_other: spent * 0.5, spent, now, lc: [1.0; 3], lamp: 1.0, scrap: &[], scrap_s: 6.0 };
            launch_couriers(&ships, &at, (std::f64::consts::FRAC_PI_2, 0.5, false), &inp, 2);
            let led = LEDGER.lock().unwrap();
            let now_ids: HashMap<u64, (u64, f64, f64)> = led.flying.iter().map(|c| (c.id, (c.ship, c.t0, c.dur))).collect();
            for (id, &(ship, t0, dur)) in &seen {
                match now_ids.get(id) {
                    Some(&(s2, t2, d2)) => assert!(s2 == ship && t2 == t0 && d2 == dur, "courier {id} changed in flight"),
                    None => assert!(now >= t0 + dur, "courier {id} gone at {now:.3} s, mid-flight ({:.2} of the way)", (now - t0) / dur),
                }
            }
            launched += now_ids.keys().filter(|&&k| !seen.contains_key(&k)).count();
            seen = now_ids;
        }
        // (A courier for every 400 E spent or made: out at 1,200 E/s for four fifths of the time
        // and in at half that, some 360 over the 100 s.)
        assert!((300..420).contains(&launched), "{launched} launched");
    }

    #[test]
    fn every_kit_builds_a_ship_that_grows_without_changing_its_old_segments() {
        for (i, &kit) in ALL_KITS.iter().enumerate() {
            let seed = 0xE5 + i as u64;
            let a = design(seed, 3, 7, kit, 0.5, [3, 3]);
            let b = design(seed, 4, 7, kit, 0.5, [3, 3]);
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
                a.len >= 60.0 && design(seed, 9, 9, kit, 0.5, [3, 3]).len <= 420.0,
                "{kit:?}: {} m",
                a.len
            );
        }
    }

    /// Every design is one welded piece (4-neighbour), every kit, small and grown (the art
    /// critic, 21 Dec: belly parts and fins hung loose).
    #[test]
    fn every_ship_is_one_piece() {
        for (i, &kit) in ALL_KITS.iter().enumerate() {
            for (segs, fill) in [(2u32, 0.2f32), (5, 0.9), (9, 0.5)] {
                let p = design(0x51 + i as u64, segs, 9, kit, fill, [3, 3]);
                let n = p.cells.len();
                let mut seen = vec![false; n];
                let mut stack = vec![0usize];
                seen[0] = true;
                let mut count = 1;
                while let Some(ci) = stack.pop() {
                    let c = p.cells[ci];
                    for (du, dw) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if let Some(nb) = p.at(c.u as i32 + du, c.w as i32 + dw) {
                            if !seen[nb] {
                                seen[nb] = true;
                                count += 1;
                                stack.push(nb);
                            }
                        }
                    }
                }
                let loose: Vec<(i16, i16)> = (0..n).filter(|&j| !seen[j]).map(|j| (p.cells[j].u, p.cells[j].w)).take(6).collect();
                assert_eq!(count, n, "{kit:?} {segs} segs: {} loose blocks, e.g. {loose:?}", n - count);
            }
        }
    }

    #[test]
    #[ignore]
    fn design_time() {
        let t = std::time::Instant::now();
        let mut n = 0;
        for i in 0..40u64 {
            let p = design(0xE5 + i, 9, 9, ALL_KITS[i as usize % 11], 0.5, [3, 3]);
            n += p.cells.len();
        }
        eprintln!("design: {:.2} ms each, {} blocks each", t.elapsed().as_secs_f64() * 1000.0 / 40.0, n / 40);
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
            sway: 0.0,
            bloom: None,
            show: Show::TODAY,
        }
    }

    /// The layers drawn hold what the store holds (each kind's share of the glass within a few
    /// percent, level or pitched up on end), densest lowest, never crossing.
    #[test]
    fn the_fluid_drawn_holds_the_store_densest_lowest() {
        let p = design(0xE5, 7, 7, Kit::Replete, 0.5, [3, 3]);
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
