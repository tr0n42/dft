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
use crate::acc_devices::STEAM;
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

fn mixc(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

// ---- The cells and their fluids ----

/// The five kinds (src/cells.rs), lightest first: their fluid's body (dark,
/// lighter), its meniscus, its motion's colour, and the strength of its light
/// (the director's five fluids, sRGB from the game's palettes).
struct Fluid {
    body: [[u8; 3]; 2],
    meniscus: [u8; 3],
    under: [u8; 3],
    motion: [u8; 3],
    light: f32,
}

const FLUIDS: [Fluid; 5] = [
    // Combustible (FIRE): viscous, soot rafts, a bubble now and then.
    Fluid {
        body: [[115, 38, 20], [209, 69, 20]],
        meniscus: [255, 143, 41],
        under: [209, 69, 20],
        motion: [255, 204, 82],
        light: 0.15,
    },
    // Fission (CRIT): glassy and still, motes rising.
    Fluid {
        body: [[41, 77, 31], [64, 128, 36]],
        meniscus: [153, 255, 66],
        under: [102, 199, 46],
        motion: [235, 255, 204],
        light: 0.3,
    },
    // Fusion (HALO): convection rolls, plumes a step brighter.
    Fluid {
        body: [[163, 61, 138], [235, 107, 184]],
        meniscus: [255, 224, 242],
        under: [255, 168, 219],
        motion: [255, 168, 219],
        light: 0.5,
    },
    // Antimatter (PLASMA): held off the walls, flashing where it touches.
    Fluid {
        body: [[97, 61, 168], [133, 97, 235]],
        meniscus: [230, 219, 255],
        under: [189, 163, 255],
        motion: [255, 255, 255],
        light: 0.7,
    },
    // Singularity jet (dark, an ION rim): no structure.
    Fluid {
        body: [[8, 8, 13], [8, 8, 13]],
        meniscus: [153, 209, 255],
        under: [8, 8, 13],
        motion: [217, 237, 255],
        light: 0.6,
    },
];

/// A carried cell's colour for kind `k` at time `t` (game s), and its pulse
/// (how lit it is, 0-1): increasingly energetic up the scale.
pub fn cell_rgb(k: u8, t: f64, id: u64) -> ([f32; 3], [f32; 3], f32) {
    let f = &FLUIDS[(k as usize).min(4)];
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
    (rgb(f.body[1]), rgb(f.meniscus), pulse)
}

/// The kind a carried cell of `k` is drawn with, 2 blocks wide and 3 high
/// (+w up, from (0, 0)), with what it trails: increasingly energetic.
pub fn put_cell(r: &mut Raster, k: u8, t: f64, id: u64, dir: (f32, f32)) {
    let (body, hot, pulse) = cell_rgb(k, t, id);
    let core = mixc(body, hot, pulse);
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
                    rgb([8, 8, 13])
                } else {
                    hot
                }
            }
            _ => {
                if y == -2.0 {
                    core
                } else {
                    body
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
                    lin(mixc(body, hot, 0.5)),
                );
            }
        }
        4 => {
            for i in 1..=3 {
                let c = lin(mixc(hot, [1.0, 1.0, 1.0], 0.3));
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
        _ => ALL_KITS[(unit(seed, 0x0C17) * 11.0) as usize % 11],
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum C {
    /// Machine metal at a light step.
    M(Metal, i8),
    /// The kit's accent colour `n` at a light step.
    Acc(u8, i8),
    /// Sight-glass: the fluid shows here.
    Tank,
    /// A compound eye: dark, never lit (the face ban, 18 Dec).
    Eye,
    /// The belly valve (0: power comes in) and the back valve (1: it leaves).
    Valve(u8),
    /// A lift vent's lip.
    Vent,
    /// A telltale in the swarm's light colour.
    Lamp,
    /// The tortoise's flange, tinted by the fluid.
    Flange,
}

#[derive(Clone, Copy)]
struct Cell {
    u: i16,
    w: i16,
    c: C,
    /// 0 the front body; 1 + k the abdomen's segment k (the end plate goes
    /// with the last).
    part: u8,
}

/// A window column: its u, the glass's bottom and top (blocks).
#[derive(Clone, Copy)]
struct Col {
    u: i16,
    bot: i16,
    top: i16,
    /// Next to a wall or joint (antimatter keeps off it).
    wall: bool,
    part: u8,
}

/// A ship's design, baked: its blocks (hull and glass), its window columns,
/// where couriers come and go, its vents, its middle and its length.
struct Pic {
    cells: Vec<Cell>,
    /// Each block's colour where it never changes (metal, the kit's accents, the eyes;
    /// linear, for the mesh): worked out once, not every frame.
    base: Vec<[f32; 4]>,
    cols: Vec<Col>,
    dock: (f32, f32),
    outlet: (f32, f32),
    vents: Vec<(f32, f32)>,
    mid: (f32, f32),
    len: f32,
    #[allow(dead_code)]
    accents: [[f32; 3]; 4],
    #[allow(dead_code)]
    kit: Kit,
    /// Where the fluid's window is (for its light), and its typical height.
    tank_mid: (f32, f32),
    win_h: f32,
}

struct Build {
    m: HashMap<(i16, i16), (C, u8)>,
}

impl Build {
    fn set(&mut self, u: i32, w: i32, c: C, part: u8) {
        self.m.insert((u as i16, w as i16), (c, part));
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
}

/// Design a ship of `segs` tank segments (growing to `max_segs`) from its seed
/// in kit `kit`; `swell` (0-1) the store's fill, for the honeypot only.
fn design(seed: u64, segs: u32, max_segs: u32, kit: Kit, swell: f32) -> Pic {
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
    let h = hgt as i32;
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
        Kit::Bombardier => [
            rgb([200, 90, 40]),
            rgb([25, 30, 50]),
            rgb([140, 60, 30]),
            rgb([40, 46, 72]),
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
            rgb([200, 200, 120]),
        ],
        _ => [
            Metal::Armour.rgb(0.5),
            Metal::Strut.rgb(0.5),
            Metal::Light.rgb(0.5),
            Metal::Dark.rgb(0.5),
        ],
    };
    let mut b = Build { m: HashMap::new() };
    // The abdomen's outline: a full ellipse over the finished length (so a
    // segment's shape never changes as more are added), its belly curving up
    // to the tail.
    // (The honeypot's is round: a ball swelling with the store.)
    // (The honeypot's is round: a ball swelling with the store, over the segments it has now;
    // every other kind's outline is over its finished length, so old segments never change.)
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
    // Back plates over the top 22-30%, belly plates the bottom 10%; joints of
    // 2 or 3 blocks, neighbours unequal (choice 3).
    let back_share = 0.22 + 0.08 * r(3) + if kit == Kit::Stag { 0.06 } else { 0.0 };
    let joint_w: Vec<i32> = (0..max_segs as u64 + 1)
        .map(|k| if k % 2 == 0 { 2 } else { 3 } + if r(40 + k) < 0.3 { 1 } else { 0 })
        .collect();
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
    let mut cols = Vec::new();
    for k in 0..n {
        let part = 1 + k as u8;
        let (u0, u1) = (-(k + 1) * sl, -k * sl);
        let jw = joint_w[k as usize];
        for u in u0..u1 {
            let (top, bot) = (ab_top(u), ab_bot(u));
            let span = (top - bot).max(6);
            let back = ((span as f32 * back_share).round() as i32).max(3);
            let belly = ((span as f32 * 0.1).round() as i32).max(2);
            let joint = u >= u1 - jw;
            for w in bot..top {
                let c = if joint {
                    C::M(Metal::Sinew, if w >= top - 2 { 1 } else { 0 })
                } else if w >= top - back {
                    // The back plate; the wing cases over it in kit colour.
                    if u >= case_end && cover > 0.0 {
                        C::Acc(0, 0)
                    } else {
                        C::M(Metal::Armour, 0)
                    }
                } else if w < bot + belly {
                    C::M(
                        if w == bot {
                            Metal::Armour
                        } else {
                            Metal::Strut
                        },
                        0,
                    )
                } else {
                    C::Tank
                };
                b.set(u, w, c, part);
            }
            if !joint {
                let gb = bot + ((span as f32 * 0.1).round() as i32).max(2);
                let gt = top - ((span as f32 * back_share).round() as i32).max(3);
                if gt > gb {
                    cols.push(Col {
                        u: u as i16,
                        bot: gb as i16,
                        top: gt as i16,
                        wall: u == u1 - jw - 1 || u == u0,
                        part,
                    });
                }
            }
            // The back plate's lit edge, and a telltale now and then.
            b.set(
                u,
                top,
                if u >= case_end && cover > 0.0 {
                    C::Acc(2, 1)
                } else {
                    C::M(Metal::Light, 1)
                },
                part,
            );
            if !joint && (u - u0) % 11 == 5 && u < case_end {
                b.set(u, top - 1, C::Lamp, part);
            }
        }
    }
    // The end plate (a pygidium, not a tail): rounded, 4 blocks, behind the
    // last segment grown.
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
    // (The ironclad: the fluid shows only through its seam's dovetail gaps.)
    if kit == Kit::Ironclad {
        for k in 0..n {
            let part = 1 + k as u8;
            for u in (-(k + 1) * sl)..(-k * sl) {
                let (top, bot) = (ab_top(u), ab_bot(u));
                let seam = bot + (top - bot) * 45 / 100 + if (u.rem_euclid(6)) < 3 { 0 } else { 3 };
                for w in bot..top {
                    if b.get(u, w) == Some(C::Tank) && (w - seam).abs() > 1 {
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
                        b.set(u, w, C::Acc(1, 0), 1);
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
        let dome = (std::f32::consts::PI * (0.15 + 0.85 * t)).sin().max(0.0);
        let top = p_bot + ((p_top0 - p_bot) as f32 * (0.55 + 0.45 * dome)).round() as i32;
        let bot = p_bot
            + if t > 0.85 {
                ((t - 0.85) * 18.0) as i32
            } else {
                0
            };
        for w in bot..top {
            let c = match kit {
                Kit::Bombardier => C::Acc(0, 0),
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
    // The head: lower than the pronotum, rounded, a compound eye (dark).
    let head_h = ((p_top0 - p_bot) as f32 * 0.6) as i32;
    let head_bot = p_bot + ((p_top0 - p_bot) as f32 * 0.12) as i32;
    let head_c = if kit == Kit::Bombardier {
        C::Acc(0, 0)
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
    let (eu, ew) = (pu + hl * 6 / 10, head_bot + head_h * 6 / 10);
    for (du, dw) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 1), (1, 2)] {
        b.set(eu + du, ew + dw, C::Eye, 0);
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
            let ml = (0.25 + 0.1 * r(7)) * len;
            for (back, c) in [(2.0, C::Acc(1, -1)), (0.0, C::Acc(2, 0))] {
                let o = (nose - 4.0 - back, hmid - 1.0);
                let pts = [
                    o,
                    (o.0 + ml * 0.45, o.1 + ml * 0.12),
                    (o.0 + ml * 0.85, o.1 + ml * 0.3),
                    (o.0 + ml * 0.95, o.1 + ml * 0.48),
                ];
                b.stroke(&pts, 9.0, 3.0, c, 0);
                // The tine at 0.6 of its length.
                let t0 = (o.0 + ml * 0.55, o.1 + ml * 0.16);
                b.stroke(&[t0, (t0.0 + ml * 0.06, t0.1 + ml * 0.12)], 5.0, 3.0, c, 0);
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
    // Legs: three, folded under in flight (femur back and down, tibia forward).
    let leg_k = match kit {
        Kit::Oil => 0.7,
        Kit::Stag | Kit::Hercules => 1.15,
        _ => 1.0,
    };
    let fl = hgt * 0.35 * leg_k;
    for (i, lu) in [(pu as f32 * 0.85), (pu as f32 * 0.3), (-(sl as f32) * 0.5)]
        .iter()
        .enumerate()
    {
        let lu = *lu;
        let base = (
            lu,
            if lu >= 0.0 {
                p_bot as f32
            } else {
                ab_bot(lu as i32) as f32
            },
        );
        let knee = (lu - fl * 0.55, base.1 - fl * 0.6);
        let foot = if kit == Kit::Oil {
            (knee.0 + fl * 0.1, knee.1 - fl * 0.8)
        } else {
            (knee.0 + fl * 0.75, knee.1 - fl * 0.45)
        };
        let part = if lu >= 0.0 { 0 } else { 1 };
        b.stroke(&[base, knee], 4.0, 3.0, C::M(Metal::Strut, 0), part);
        b.stroke(&[knee, foot], 3.0, 2.0, C::M(Metal::Sinew, 0), part);
        b.set(knee.0 as i32, knee.1 as i32, bone, part);
        b.stroke(&[foot, (foot.0 + 2.0, foot.1 - 1.0)], 2.0, 1.0, bone, part);
        // (Goliath: toothed shins.)
        if kit == Kit::Goliath {
            for j in 1..3 {
                let t = j as f32 / 3.0;
                b.set(
                    (knee.0 + (foot.0 - knee.0) * t) as i32,
                    (knee.1 + (foot.1 - knee.1) * t) as i32 - 2,
                    bone,
                    part,
                );
            }
        }
        let _ = i;
    }
    // Lift vents under the pronotum, the belly valve in front of the first
    // segment's belly (power comes in at the floor) and the back valve on top
    // (it leaves from there: the director's choice 6).
    let mut vents = Vec::new();
    for vu in [pu / 4, pu * 3 / 5] {
        b.set(vu, p_bot - 1, C::Vent, 0);
        b.set(vu + 1, p_bot - 1, C::Vent, 0);
        vents.push((vu as f32 + 1.0, p_bot as f32 - 1.0));
    }
    let du = -sl / 3;
    for d in 0..3 {
        b.set(du + d, ab_bot(du) - 1, C::Valve(0), 1);
    }
    let dock = (du as f32 + 1.5, ab_bot(du) as f32 - 1.0);
    let ou = -sl / 2 - 2;
    let mut outlet = (ou as f32 + 1.0, ab_top(ou) as f32 + 1.0);
    if kit != Kit::Ironclad {
        for d in 0..3 {
            b.set(ou + d, ab_top(ou) + 1, C::Valve(1), 1);
        }
    }
    // (Bombardier: the end plate holds two reservoir bulbs and a turret
    // nozzle, and its couriers leave from there.)
    if kit == Kit::Bombardier {
        let (x, y) = ((tail_u - 3) as f32, (tt + tb) as f32 * 0.5);
        b.stroke(
            &[(x - 2.0, y + 3.0), (x - 2.0, y + 3.0)],
            6.0,
            6.0,
            C::Acc(0, 0),
            n as u8,
        );
        b.stroke(
            &[(x - 2.0, y - 3.0), (x - 2.0, y - 3.0)],
            6.0,
            6.0,
            C::Acc(2, 0),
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
    // (Firefly: the last two segments' bellies a lantern over a bone reflector.)
    if kit == Kit::Firefly && n >= 2 {
        for u in (-n * sl)..(-(n - 2) * sl) {
            let bot = ab_bot(u);
            b.set(u, bot, C::M(Metal::Bone, 1), n as u8);
        }
    }
    // (Tortoise: a shield flange 4-8 blocks past the body all round, the head under it.)
    if kit == Kit::Tortoise {
        let reach = 4 + ri(8, 0, 4);
        let (u0, u1) = (tail_u - 4 - reach, pu + hl + reach);
        let midw = hgt * 0.55;
        let (ra, rb) = ((u1 - u0) as f32 * 0.5, hgt * 0.5 + reach as f32);
        let cu = (u0 + u1) as f32 * 0.5;
        for u in u0..=u1 {
            for w in (-(reach)..(h + reach + 8)).rev() {
                let e = ((u as f32 - cu) / ra).powi(2) + ((w as f32 - midw) / rb).powi(2);
                if e <= 1.0 && e > 0.72 && b.get(u, w).is_none() {
                    b.set(u, w, C::Flange, 0);
                }
            }
        }
    }
    // Light steps: a block with nothing over it lit, nothing under it in shadow.
    let keys: Vec<(i16, i16)> = b.m.keys().copied().collect();
    let mut cells = Vec::with_capacity(keys.len());
    for (u, w) in keys {
        let (c, part) = b.m[&(u, w)];
        let above = b.m.contains_key(&(u, w + 1));
        let below = b.m.contains_key(&(u, w - 1));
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
        cells.push(Cell { u, w, c, part });
    }
    cells.sort_by_key(|c| (c.u, c.w));
    cols.sort_by_key(|c| c.u);
    let (umin, umax) = (
        cells.iter().map(|c| c.u).min().unwrap_or(0),
        cells.iter().map(|c| c.u).max().unwrap_or(0),
    );
    let (wmin, wmax) = (
        cells.iter().map(|c| c.w).min().unwrap_or(0),
        cells.iter().map(|c| c.w).max().unwrap_or(0),
    );
    let mid = ((umin + umax) as f32 * 0.5, (wmin + wmax) as f32 * 0.5);
    let win_h = if cols.is_empty() {
        1.0
    } else {
        cols.iter().map(|c| (c.top - c.bot) as f32).sum::<f32>() / cols.len() as f32
    };
    let tank_mid = (-(n * sl) as f32 * 0.5, hgt * 0.45);
    let base = cells
        .iter()
        .map(|c| {
            let gr = unit(
                ((c.u as i64 as u64) << 20) ^ (c.w as i64 as u64),
                seed ^ 0x6A,
            ) as f32;
            lin(match c.c {
                C::M(m, s) => m.lit(gr, s as i32),
                C::Acc(n, s) => accents[n as usize].map(|x| {
                    (x * crate::machines::LIGHT_STEPS[(s.clamp(-1, 1) + 1) as usize]).min(1.0)
                }),
                C::Eye => {
                    if c.w % 2 == 0 {
                        Metal::Dark.lit(gr, 0)
                    } else {
                        Metal::Dark.lit(gr, 1)
                    }
                }
                _ => Metal::Dark.lit(gr, 0),
            })
        })
        .collect();
    Pic {
        cells,
        base,
        cols,
        dock,
        outlet,
        vents,
        mid,
        len: (umax - umin) as f32,
        accents,
        kit,
        tank_mid,
        win_h,
    }
}

/// Designs, each with the call it was last used on: past 600 the least recently used half go,
/// not all at once (the performance critic, 20 Dec: clearing it all rebuilt the fleet in one frame).
#[allow(clippy::type_complexity)]
static PICS: LazyLock<Mutex<(u64, HashMap<(u64, u32, Kit, u8), (Arc<Pic>, u64)>)>> =
    LazyLock::new(|| Mutex::new((0, HashMap::new())));

fn pic(seed: u64, segs: u32, max_segs: u32, kit: Kit, fill: f32) -> Arc<Pic> {
    let sw = if kit == Kit::Honeypot {
        (fill.clamp(0.0, 1.0) * 8.0).round() as u8
    } else {
        0
    };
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
    let e = m.entry((seed, segs, kit, sw)).or_insert_with(|| {
        (
            Arc::new(design(seed, segs, max_segs, kit, sw as f32 / 8.0)),
            0,
        )
    });
    e.1 = tick;
    e.0.clone()
}

// ---- Flight and slosh ----

/// A ship's flight and its fluid's motion (picture only; game time).
#[derive(Clone)]
struct Fly {
    a: f64,
    v: f64,
    target: f64,
    next: f64,
    /// +1 heading toward larger angles, -1 the other way; a turn under way
    /// since (game s).
    facing: f64,
    turn: Option<f64>,
    r: f64,
    rv: f64,
    acc: f64,
    /// The surface's and each interface's tilt (a share of the tank's length) and its rate.
    tilt: [f64; 5],
    tilt_v: [f64; 5],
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
    let mut jobs = Vec::new();
    let mut now_list = Vec::with_capacity(inp.store.ships.len());
    let range = if whole {
        None
    } else {
        Some((centre - half * 0.85, centre + half * 0.85))
    };
    let seen: std::collections::HashSet<u64> = inp.store.ships.iter().map(|s| s.0).collect();
    st.fly.retain(|k, _| seen.contains(k));
    for (i, &(seed, segs, max_segs, built, grown)) in inp.store.ships.iter().enumerate() {
        let kit = kit_for(seed);
        let p = pic(seed, segs, max_segs, kit, fill as f32);
        let lane = (i % 3) as f64;
        let size = (p.len as f64 / 150.0).max(0.4);
        // Its flight (picture only): a cruising speed picked now and then, slowing and turning
        // short of the swarm's ends; easing to its lane over the swarm's top.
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
                last: now,
            }
        });
        // Stepped in quarter seconds however far game time went (the performance critic, 20 Dec:
        // a clamped step flew them slower than the game at high speed).
        let t_end = now;
        let total = (t_end - f.last).clamp(0.0, 120.0);
        let n_sub = ((total / 0.25).ceil() as usize).max(1);
        let dt = total / n_sub as f64;
        for k in 0..n_sub {
            let now = t_end - total + dt * (k + 1) as f64;
            let building = now < built + BIRTH_S && built > 1.0;
            if now >= f.next {
                f.target = if building {
                    0.0
                } else {
                    (1.5 + 5.0 * unit(seed ^ (now as u64), 3)) / size.sqrt()
                };
                f.next = now + 20.0 + 30.0 * unit(seed ^ (now as u64), 4);
            }
            let amax = 0.08 / size.sqrt();
            let mut want = f.target * f.facing;
            if let Some((lo, hi)) = range {
                let stop = (f.v * f.v / (2.0 * amax) + 150.0) / f.r.max(1.0);
                if (f.facing > 0.0 && f.a + stop > hi) || (f.facing < 0.0 && f.a - stop < lo) {
                    want = 0.0;
                    if f.v.abs() < 0.2 && f.turn.is_none() {
                        f.turn = Some(now);
                    }
                }
            }
            if let Some(t0) = f.turn {
                want = 0.0;
                if now - t0 >= 8.0 {
                    f.turn = None;
                    f.facing = -f.facing;
                    f.next = now;
                }
            }
            let dv = (want - f.v).clamp(-amax * dt, amax * dt);
            f.acc = if dt > 0.0 { dv / dt } else { 0.0 };
            f.v += dv;
            f.a += f.v * dt / f.r.max(1.0);
            let r_want = top_at(f.a)
                + CLEAR_M
                + lane * LANE_M
                + 1.5 * (now * 0.3 + unit(seed, 5) * 6.0).sin();
            f.rv += ((r_want - f.r) * 0.02 - f.rv * 0.25) * dt;
            f.r += f.rv * dt;
            // The slosh (the director's choice 8): the surface tilts with the lean and the
            // acceleration, decaying with a half-life of 6 s, its period 8 s x sqrt(L / 200 m); each
            // interface below 1.4x as large and 1.3x as slow. A turn kicks it.
            let lt = (p.len as f64 * 0.6).max(20.0);
            let turning = f.turn.map(|t0| ((now - t0) / 8.0).clamp(0.0, 1.0));
            let kick = turning.map_or(0.0, |s| (s * std::f64::consts::PI).sin() * 0.04 * f.facing);
            for j in 0..5 {
                let period = 8.0 * (lt / 200.0).sqrt() * 1.3f64.powi(j as i32);
                let w = std::f64::consts::TAU / period;
                let zeta = (std::f64::consts::LN_2 / 6.0) / w;
                let eq = (-f.acc * f.facing / 0.08 * 0.02 + kick) * 1.4f64.powi(j as i32);
                f.tilt_v[j] += (-(w * w) * (f.tilt[j] - eq) - 2.0 * zeta * w * f.tilt_v[j]) * dt;
                f.tilt[j] += f.tilt_v[j] * dt;
            }
        }
        f.last = t_end;
        let building = now < built + BIRTH_S && built > 1.0;
        let turning = f.turn.map(|t0| ((now - t0) / 8.0).clamp(0.0, 1.0));
        let fl = f.clone();
        let up = (fl.a.cos(), fl.a.sin());
        let world = (up.0 * fl.r, up.1 * fl.r);
        // Its frame: u along its heading (its front where it goes), squashed through a turn.
        let squash = turning.map_or(1.0, |s| (s * std::f64::consts::PI).cos()) as f32;
        let face = fl.facing as f32;
        let sx = -face
            * if squash.abs() < 0.12 {
                0.12 * squash.signum().max(0.0) * 2.0 - 0.12
            } else {
                squash
            };
        let to_w = |u: f32, w: f32| -> (f64, f64) {
            let (du, dw) = (((u - p.mid.0) * sx) as f64, (w - p.mid.1) as f64);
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
        let lean = (-fl.acc * 0.25).clamp(-0.03, 0.03) as f32;
        let ang = (up.1.atan2(up.0) - std::f64::consts::FRAC_PI_2) as f32 + lean;
        // Growth: the newest segment budding (its blocks going on in a scattered order, each
        // flaring in the swarm's light as it goes on), or the whole ship being built.
        let grow = if building {
            Some((((now - built) / BIRTH_S) as f32, None))
        } else if grown > built + 0.5 && now < grown + GROW_S {
            Some((((now - grown) / GROW_S) as f32, Some(segs as u8)))
        } else {
            None
        };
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
        };
        jobs.push((p.clone(), sp, ang, sx, look, fl.tilt, seed, grow));
        // Its light: the fluid's, from its window, the most energetic kind present the
        // strongest; its lift vents.
        if fill > 0.01 {
            let (tx, ty) = to_w(p.tank_mid.0, p.tank_mid.1);
            let mut c = [0.0f32; 3];
            let mut i_sum = 0.0;
            for k in 0..5 {
                if layers[k] > 1e-4 {
                    let w = FLUIDS[k].light * (layers[k] as f32 / fill as f32).sqrt();
                    let m = FLUIDS[k].meniscus;
                    for j in 0..3 {
                        c[j] += m[j] as f32 * w;
                    }
                    i_sum += w;
                }
            }
            if i_sum > 0.0 {
                crate::fx::emit(
                    tx,
                    ty,
                    p.len as f64 * 0.6,
                    c.map(|x| x / i_sum),
                    i_sum.min(1.0) * (0.4 + 0.6 * fill as f32),
                );
            }
        }
        for &(vu, vw) in &p.vents {
            let (x, y) = to_w(vu, vw - 2.0);
            crate::fx::emit(x, y, 18.0, [255.0, 150.0, 60.0], 0.35);
        }
    }
    st.now = now_list.clone();
    drop(st);
    // (Each ship painted on its own thread, laid down in order: a crowd of them close in cost
    // 18 ms on one; the performance pass, 20 Dec.)
    {
        use rayon::prelude::*;
        // (On the drawing helpers, not the simulation's pool; buffers kept from frame to frame:
        // the performance critic, 20 Dec.)
        let mut bufs = std::mem::take(&mut *BUFS.lock().unwrap());
        bufs.resize_with(jobs.len().max(bufs.len()), Default::default);
        crate::sim::on_draw_pool(|| {
            jobs.par_iter().zip(bufs.par_iter_mut()).for_each(
                |((p, sp, ang, sx, look, tilt, seed, grow), (ps, cs, q))| {
                    ps.clear();
                    cs.clear();
                    *q = paint(
                        scr, *sp, *ang, *sx, p, look, tilt, now, *seed, *grow, ps, cs,
                    );
                },
            );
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

/// What every ship shows this frame: the store's layers and fill, the kinds
/// at the bottom and top and the one packed now, whether power comes in and
/// goes out, the swarm's light colour and lamp pulse.
#[derive(Clone)]
pub struct Look {
    pub layers: [f64; 5],
    pub fill: f64,
    pub best_kind: u8,
    pub top_kind: u8,
    pub level: u8,
    pub inflow: bool,
    pub outflow: bool,
    pub lc: [f32; 3],
    pub lamp: f32,
}

/// Paint a ship's blocks with its middle at `sp` on screen, turned by `ang`,
/// its length scaled by `sx` (a turn's squash; negative: mirrored), its fluid
/// sloshed by `tilt`; `grow` the share of a build done and the part being
/// built (none: the whole ship).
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
    let (layers, fill, best_kind, top_kind) =
        (look.layers, look.fill, look.best_kind, look.top_kind);
    let lc = look.lc;
    let mut ras = Raster::new(scr, sp, ang);
    let g = ras.grid() as i32;
    let far = g >= 12;
    let grow_p = grow.map(|x| x.0);
    let growing_part = grow.and_then(|x| x.1);
    let building = grow.is_some() && growing_part.is_none();
    let fluid = FluidNow::new(&layers, fill, tilt, now, seed, g as f32 / p.win_h.max(1.0));
    let mut col_i = 0usize;
    let mut cur = ColNow::default();
    for (ci, c) in p.cells.iter().enumerate() {
        if g > 1 && ((c.u as i32).rem_euclid(g) != 0 || (c.w as i32).rem_euclid(g) != 0) {
            continue;
        }
        let fresh = match grow_p {
            Some(gp) if building || growing_part == Some(c.part) => {
                let h = unit(((c.u as i64 as u64) << 16) ^ (c.w as i64 as u64), seed) as f32;
                if h > gp {
                    continue;
                }
                gp - h < 0.06
            }
            _ => false,
        };
        let (u, w) = (
            (c.u as f32 + 0.5 - p.mid.0) * sx,
            c.w as f32 + 0.5 - p.mid.1,
        );
        if fresh {
            ras.put_at(u, w, lin([lc[0] * 1.6, lc[1] * 1.6, lc[2] * 1.6]));
            continue;
        }
        let rgbv: [f32; 3] = match c.c {
            C::M(..) | C::Acc(..) | C::Eye => {
                ras.put_at(u, w, p.base[ci]);
                continue;
            }
            C::Valve(k) => {
                let open = if k == 0 {
                    look.inflow || st_level_flow(now, seed)
                } else {
                    look.outflow
                };
                if open {
                    rgb(FLUIDS[if k == 0 {
                        look.level as usize
                    } else {
                        top_kind as usize
                    }]
                    .meniscus)
                } else {
                    ras.put_at(u, w, p.base[ci]);
                    continue;
                }
            }
            C::Vent => crate::machines::VENT_FLAME[1],
            C::Lamp => [lc[0] * look.lamp, lc[1] * look.lamp, lc[2] * look.lamp],
            C::Flange => {
                let tint = rgb(FLUIDS[best_kind as usize].under);
                let c0 = mixc(rgb([115, 60, 40]), tint, fill as f32);
                if (c.u as i32).rem_euclid(3) == 0 {
                    mixc(c0, [0.05, 0.05, 0.06], 0.5)
                } else {
                    c0
                }
            }
            C::Tank => {
                // The fluid: the window's column found (cells and columns both in u order).
                while col_i < p.cols.len() && p.cols[col_i].u < c.u {
                    col_i += 1;
                }
                if col_i < p.cols.len() && p.cols[col_i].u == c.u {
                    if cur.u != Some(c.u) {
                        let cc = p.cols[col_i];
                        let budding = growing_part == Some(cc.part) && grow_p.is_some();
                        cur = fluid.column(cc, p.len, budding);
                    }
                    if far {
                        fluid.far(c.w, &cur)
                    } else {
                        fluid.at(c.u, c.w, &cur, now, seed)
                    }
                } else {
                    ras.put_at(u, w, p.base[ci]);
                    continue;
                }
            }
        };
        ras.put_at(u, w, lin(rgbv));
    }
    ras.flush(pos, col)
}

#[allow(dead_code)]
/// One ship standing still, for the machine viewer: kit `kit` (an index in
/// KIT_NAMES), its fluid sloshing as if it had just turned.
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
        let period = 8.0 * 1.3f64.powi(j as i32);
        *t = 0.03
            * 1.4f64.powi(j as i32)
            * (now * std::f64::consts::TAU / period - j as f64 * 1.57).cos()
            * (-now / 12.0).exp();
    }
    paint(
        scr,
        sp,
        0.0,
        -1.0,
        &p,
        look,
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

/// Whether the belly valve shows power coming in (Accumulator cells arrive
/// at random): a flicker held a second at a time.
fn st_level_flow(now: f64, seed: u64) -> bool {
    unit(seed ^ now as u64, 0xD0C) < 0.4
}

/// The fluid this frame: the layers' heights (as shares of a column, lightest
/// last from the bottom), the tilts, the time.
struct FluidNow {
    /// Each kind's base top (share of the window from its floor), densest
    /// first: kind 4 at the bottom.
    tops: [f64; 5],
    present: [bool; 5],
    tilt: [f64; 5],
    now: f64,
    seed: u64,
    /// The singularity's jet: the column share it rises at, if it is now.
    jet: Option<f64>,
}

#[derive(Default, Clone, Copy)]
struct ColNow {
    u: Option<i16>,
    bot: i16,
    /// Each kind's top in this column (blocks, whole), kind 4 lowest; and
    /// whether the column is beside a wall.
    top: [i16; 5],
    wall: bool,
    empty: bool,
    /// The singularity's jet rises up this column now.
    jet: bool,
}

impl FluidNow {
    fn new(
        layers: &[f64; 5],
        fill: f64,
        tilt: &[f64; 5],
        now: f64,
        seed: u64,
        min_share: f32,
    ) -> FluidNow {
        // Each present layer at least one drawn cell thick (the director's choice 7), the
        // extra taken from the thickest.
        let mut th = *layers;
        let min = (min_share as f64).min(0.25);
        let mut extra = 0.0;
        for t in th.iter_mut() {
            if *t > 1e-4 && *t < min {
                extra += min - *t;
                *t = min;
            }
        }
        if extra > 0.0 {
            let k = (0..5).max_by(|&a, &b| th[a].total_cmp(&th[b])).unwrap_or(0);
            th[k] = (th[k] - extra).max(min);
        }
        let mut tops = [0.0; 5];
        let mut acc = 0.0;
        for k in (0..5).rev() {
            acc += th[k];
            tops[k] = acc.min(1.0);
        }
        let _ = fill;
        let slot = (now / 30.0).floor();
        let jet = (layers[4] > 1e-4 && unit(seed ^ slot as u64, 0x1E7) < 0.6)
            .then(|| {
                let t0 = slot * 30.0 + 30.0 * unit(seed ^ slot as u64, 0x1E8);
                ((now - t0) >= 0.0 && (now - t0) < 0.6).then(|| unit(seed ^ slot as u64, 0x1E9))
            })
            .flatten();
        FluidNow {
            tops,
            present: layers.map(|l| l > 1e-4),
            tilt: *tilt,
            now,
            seed,
            jet,
        }
    }

    /// A column's layer tops (whole blocks), sloshing: the surface (the top
    /// kind's top) tilted and waving, each interface below larger and slower,
    /// lagging; the singularity's top dished, the layers above bowing with it.
    fn column(&self, c: Col, len: f32, budding: bool) -> ColNow {
        let h = (c.top - c.bot) as f64;
        let x = c.u as f64 / len.max(1.0) as f64 + 0.5;
        let mut top = [c.bot; 5];
        let dish = if self.present[4] {
            -2.0 * (x * std::f64::consts::PI).sin().max(0.0)
        } else {
            0.0
        };
        let top_k = (0..5).find(|&k| self.present[k]);
        // Each layer's thickness here (blocks).
        let th: Vec<f64> = (0..5)
            .map(|k| (self.tops[k] - if k == 4 { 0.0 } else { self.tops[k + 1] }) * h)
            .collect();
        for k in 0..5usize {
            // Interface j counts down from the surface (0) to the deepest.
            let j = top_k.map_or(0usize, |t: usize| k.saturating_sub(t)).min(4);
            let period = 8.0 * 1.3f64.powi(j as i32);
            let ph = self.now * std::f64::consts::TAU / period
                - j as f64 * std::f64::consts::FRAC_PI_2
                + unit(self.seed, 9) * 6.0;
            let idle = 0.01 * 1.4f64.powi(j as i32) * (std::f64::consts::PI * x).cos() * ph.cos();
            let tilt = self.tilt[j] * (x - 0.5) * 2.0;
            let mut d = (tilt + idle) * len as f64 * 0.5;
            // (An interface swings no further than the layers it parts can take: under half
            // the thinner one's thickness; the free surface up to a quarter of the window.)
            // (The surface swings no further than the room above it: a full tank sloshes only at
            // its interfaces, the accuracy critic, 20 Dec.)
            let room = if Some(k) == top_k {
                (0.25 * h).min((1.0 - self.tops[k]) * h).max(0.0)
            } else {
                0.45 * th[k].min(if k < 4 { th[k + 1] } else { th[k] }).max(0.0)
            };
            d = d.clamp(-room, room);
            if k < 4 && Some(k) != top_k {
                d += dish * if self.present[4] { 1.0 } else { 0.0 };
            }
            if let Some(jx) = self.jet {
                d += 2.0 * (1.0 - ((x - jx).abs() * 8.0).min(1.0));
            }
            let z = self.tops[k] * h + d;
            let zz = if self.tops[k] <= 0.0 {
                0.0
            } else {
                z.clamp(0.0, h)
            };
            top[k] = c.bot + zz.round() as i16;
        }
        // (Tops never cross: a present layer at least a block over the one under it.)
        for k in (0..4).rev() {
            let min = top[k + 1] + if self.present[k] { 1 } else { 0 };
            top[k] = top[k].max(min);
        }
        let jet = self
            .jet
            .is_some_and(|jx| (x - jx).abs() * (len as f64) < 0.75);
        ColNow {
            u: Some(c.u),
            bot: c.bot,
            top,
            wall: c.wall,
            empty: budding,
            jet,
        }
    }

    /// A glass block at (u, w): which kind is there and how it looks.
    fn at(&self, u: i16, w: i16, c: &ColNow, now: f64, seed: u64) -> [f32; 3] {
        let glass = || mixc(Metal::Dark.lit(0.3, -1), [0.10, 0.12, 0.15], 0.3);
        if c.empty || w >= c.top[0] {
            return glass();
        }
        let k = (0..5)
            .find(|&k| w >= if k == 4 { c.bot } else { c.top[k + 1] } && w < c.top[k])
            .unwrap_or(4);
        let f = &FLUIDS[k];
        let from_top = (c.top[k] - 1 - w) as i32;
        let lo = if k == 4 { c.bot } else { c.top[k + 1] };
        let depth = (w - lo) as f32;
        let thick = (c.top[k] - lo).max(1) as f32;
        let (uu, ww) = (u as f64, w as f64);
        // The singularity's jet: a straight line up through every layer.
        if c.jet {
            return rgb(FLUIDS[4].motion);
        }
        let body = |t: f32| mixc(rgb(f.body[0]), rgb(f.body[1]), t);
        // The value plan: light only at each layer's top (1 block at the meniscus' step, then 2
        // a step under it) and in its motion.
        let mut c3 = if from_top == 0 {
            rgb(f.meniscus)
        } else if from_top <= 2 && k != 4 {
            rgb(f.under)
        } else {
            let n = smooth_noise(uu * 0.12 - now * 0.05, ww * 0.25, seed ^ k as u64);
            body(if n > 0.55 { 1.0 } else { 0.0 })
        };
        match k {
            0 => {
                // Soot rafts drifting on the surface, a bubble rising now and then.
                if from_top == 0 && smooth_noise(uu * 0.18 - now * 0.12, 3.0, seed ^ 0x500) > 0.7 {
                    c3 = rgb([97, 92, 89]);
                }
                let slot = (now / 6.0).floor();
                let bx = (unit(seed ^ slot as u64, 0xB0B) * 600.0) as i16 - 300;
                let rise = ((now - slot * 6.0) / 6.0) as f32;
                if (u - bx).abs() <= 1
                    && from_top > 0
                    && ((depth / thick) - rise).abs() * thick < 1.0
                {
                    c3 = rgb(f.motion);
                }
            }
            1 => {
                // Motes rising 3-6 blocks and fading over half a second.
                let n = (now * 2.0 + unit(u as i64 as u64, seed) * 2.0).floor();
                if unit((u as i64 as u64) ^ (n as u64) << 20, seed ^ 0x707) < 0.08 {
                    let start =
                        (unit((u as i64 as u64) ^ (n as u64) << 21, seed) * thick as f64) as f32;
                    let p = (now * 2.0 + unit(u as i64 as u64, seed) * 2.0).fract() as f32;
                    if (depth - (start + p * 5.0)).abs() < 0.5 && p < 0.8 {
                        c3 = mixc(rgb(f.motion), body(1.0), p);
                    }
                }
            }
            2 => {
                // Convection rolls: plumes a step brighter, rising at half a block a second.
                let roll = (2.0 * thick).max(6.0) as f64;
                let s = (uu / roll * std::f64::consts::TAU + now * 0.07).sin();
                if s > 0.75 && from_top > 2 && ((ww - now * 0.5).rem_euclid(4.0)) < 2.0 {
                    c3 = rgb(f.motion);
                }
            }
            3 => {
                // Held off the walls by a dark gap, flashing where it touches.
                if c.wall {
                    let slot = (now / 0.4).floor();
                    let hit = unit((u as i64 as u64) ^ (slot as u64) << 18, seed ^ 0xA71) < 0.15;
                    let row = (unit((u as i64 as u64) ^ (slot as u64) << 19, seed) * thick as f64)
                        as i16
                        + lo;
                    if hit && (w - row).abs() <= 0 {
                        let p = ((now / 0.4).fract()) as f32;
                        c3 = mixc([1.0, 1.0, 1.0], rgb([14, 15, 18]), p);
                    } else {
                        c3 = rgb([14, 15, 18]);
                    }
                }
            }
            _ => {
                // The singularity: no structure; its rim ION with hot spots drifting.
                if from_top == 0 {
                    c3 = if smooth_noise(uu * 0.3 + now * 0.4, 1.0, seed ^ 0x51) > 0.68 {
                        rgb(f.motion)
                    } else {
                        rgb(f.meniscus)
                    };
                }
            }
        }
        c3
    }

    /// Far off (a cell over 12 m): the level, in the most energetic kind's colour.
    fn far(&self, w: i16, c: &ColNow) -> [f32; 3] {
        if c.empty || w >= c.top[0] {
            return mixc(Metal::Dark.lit(0.3, -1), [0.10, 0.12, 0.15], 0.3);
        }
        let k = (0..5).rev().find(|&k| self.present[k]).unwrap_or(0);
        if k == 4 {
            // (The singularity keeps its lit rim: dark on dark reads empty.)
            return rgb(FLUIDS[4].meniscus);
        }
        rgb(FLUIDS[k].under)
    }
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
    const E_EACH: f64 = 400.0;
    const SPEED: f64 = 35.0;
    let mut quads = 0;
    let now = inp.now;
    let _ = alt;
    for (down, rate, kind) in [
        (true, inp.spent, top_kind),
        (false, inp.made_other, inp.store.level),
    ] {
        let per_s = (rate / E_EACH).min(6.0);
        if per_s <= 0.0 {
            continue;
        }
        let slot_s = 1.0;
        let back = 20.0;
        let s0 = ((now - back) / slot_s).floor() as i64;
        let s1 = (now / slot_s).floor() as i64;
        for s in s0..=s1 {
            let n = per_s.floor() as i64
                + if unit(s as u64, if down { 11 } else { 12 }) < per_s.fract() {
                    1
                } else {
                    0
                };
            for k in 0..n {
                let id = (s as u64) << 8 ^ k as u64 ^ if down { 0xD0 } else { 0x0D };
                let ship = &ships[(unit(id, 1) * ships.len() as f64) as usize % ships.len()];
                let a = ship.mid.1.atan2(ship.mid.0)
                    + (unit(id, 2) - 0.5) * 600.0 / ship.mid.0.hypot(ship.mid.1).max(1.0);
                let (m, _) = at(a);
                let sw = (a.cos() * m, a.sin() * m);
                let (from, to) = if down {
                    (ship.outlet, sw)
                } else {
                    (sw, ship.dock)
                };
                let dist = (to.0 - from.0).hypot(to.1 - from.1);
                let t0 = s as f64 * slot_s + unit(id, 3) * slot_s;
                let p = (now - t0) / (dist / SPEED).max(1.0);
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
            assert!(!a.cols.is_empty(), "{kit:?} has no window");
            // The first segments' glass is the same once a segment is added behind.
            let ga: Vec<(i16, i16)> = a
                .cols
                .iter()
                .filter(|c| c.part <= 2)
                .map(|c| (c.u, c.top))
                .collect();
            let gb: Vec<(i16, i16)> = b
                .cols
                .iter()
                .filter(|c| c.part <= 2)
                .map(|c| (c.u, c.top))
                .collect();
            if kit != Kit::Honeypot {
                assert_eq!(ga, gb, "{kit:?}: old segments changed");
            }
            assert!(b.len > a.len, "{kit:?} didn't grow");
            assert!(
                a.len >= 60.0 && design(seed, 9, 9, kit, 0.5).len <= 420.0,
                "{kit:?}: {} m",
                a.len
            );
        }
    }

    #[test]
    fn layers_stack_densest_at_the_bottom_and_never_cross() {
        let layers = [0.1, 0.1, 0.1, 0.1, 0.1];
        let f = FluidNow::new(&layers, 0.5, &[0.03, -0.02, 0.04, 0.0, 0.01], 12.3, 7, 0.05);
        let c = f.column(
            Col {
                u: 10,
                bot: 0,
                top: 40,
                wall: false,
                part: 1,
            },
            200.0,
            false,
        );
        for k in 0..4 {
            assert!(c.top[k] >= c.top[k + 1], "{:?}", c.top);
        }
        assert!(c.top[4] > 0 && c.top[0] <= 40);
    }
}
