//! The energy colony: the swarm's power store drawn as one creature (Benjamin, 20 Dec 2026: "an
//! exppandable creature that acts as the status for our current power situation, engorged when
//! storage is full and anemic when empty"; "I like the colony. let's make it about 75 percent
//! mechanical and 25 percent bio", a loose guide; docs/art-direction/2026-12-20-energy-creature/).
//!
//! A picture only: the sim keeps power as one delta and one store ("we don't need to track every
//! power cell movement"). Everything here is drawn from the store (`energy` against the cap, the
//! ship count as the colony's sacs), the grid's per-second rates and the Accumulators' views, as
//! a function of game time, so nothing freezes off screen or restarts on a zoom.
//!
//! A hanging network (Benjamin, on the first prototype: "sacs with distribution nodes on the end
//! with procgen filaments between the sacs and other functional equipment like nests and
//! distribution centers"), built to the director's answers of the build round
//! (docs/art-direction/2026-12-20-energy-colony/answers.md, "tendon sacs, with bridles"):
//! - **Yokes** (distribution centres): asymmetric cable saddles with one lit window, fairlead
//!   arms the umbilicals run from, and a keel of hang-eyes; the mother's over the swarm's middle,
//!   a relay over each Accumulator, junctions where a long umbilical needs holding up.
//! - **Sacs**: load bags on fixed tendons between a top node and a heavy tip node. Capacity is
//!   the tendon length; fill is how far the skin bulges between them: empty, a long thin spindle
//!   with its ribs showing; full, a squat pear. All the sacs drawn hold the store between them
//!   and no more (the accuracy critic). Plumb always; spread only by bridles.
//! - **Nests**: paper-wasp combs on petioles, their cells open in the swarm's light, closing as
//!   the store runs down. Power couriers come from them.
//! - **Relays** hold nothing: a pump under the yoke squeezes once per bolus its Accumulator sends.
//! - **Filaments**: generated strands (`Filament`), sagging toward the body only, flexing, taut
//!   under a full sac and slack under an empty one. Between yokes they are the umbilicals, with
//!   valve collars and boluses squeezing along them toward the mother.

use crate::energy_art::Steps;
use crate::machines::{lin, Metal, Raster, Screen, VENT_FLAME};
use bevy::math::Vec2;
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::{Arc, LazyLock, Mutex};

/// Fill states baked per sac (1/32 steps).
const FILL_STATES: usize = 33;
/// Clear sky between the band's top and the colony's lowest sac (m).
const CLEAR_M: f64 = 60.0;
/// Relays bud over the swarm this far apart along the arc (m).
const RELAY_GAP_M: f64 = 4000.0;
/// Boluses along an umbilical this far apart (m).
const BOLUS_GAP: f64 = 420.0;

fn unit(a: u64, b: u64) -> f64 {
    crate::energy_art::unit(a, b)
}

/// What a baked cell is; coloured when drawn (its density, the fill and the time choose).
#[derive(Clone, Copy, PartialEq, Debug)]
enum C {
    /// Machine metal at a light step (-1 shadow, 0, 1 lit).
    M(Metal, i8),
    /// A step of the density's palette, counted as FIRE's (0 white to 7 smoke).
    Pal(u8),
    /// Two palette steps, dithered block by block.
    Dith(u8, u8),
    /// Soot (an empty sac's shadow side).
    Soot,
    /// A nest cell's lamp in the swarm's colour.
    Lamp,
    /// A tip node's port: lit by the sac's fill, guttering nearly empty.
    Port,
    /// A yoke's window: lit by the whole store's fill.
    Window,
    /// A lift vent's lip: flame when the colony is heavy.
    VentLip,
    /// A relay pump's skin: lit while its Accumulator burns.
    Pump,
}

struct Pic {
    cells: Vec<(i16, i16, C)>,
}

/// The density's palette step `step` (FIRE's numbering) for Accumulator tier `tier`.
fn pal(tier: u8, step: u8) -> [f32; 3] {
    let (p, shift): (&Steps, u8) = match tier {
        0 => (&crate::energy_art::FIRE, 0),
        1 => (&crate::acc_devices::CRIT, 1),
        2 => (&crate::acc_devices::HALO, 1),
        3 => (&crate::energy_art::PLASMA, 1),
        _ => {
            // The black hole's contents: darker than the sky, a blue-white core.
            return if step <= 2 { crate::energy_art::ION.0[2] } else { [0.03, 0.03, 0.05] };
        }
    };
    let i = (step.saturating_sub(shift) as usize).min(p.0.len() - 1);
    p.0[i]
}

/// A sac at fill `f`, hanging down from (0, 0) (blocks; +y away from the planet): a top node,
/// an armour collar, the bag on its tendons, a tip node (director's choices 1-7).
fn sac_pic(seed: u64, len: i32, f: f32) -> Pic {
    let mut cells = Vec::new();
    let r = |s: u64| unit(seed, s) as f32;
    let l = len as f32;
    let hh = (l * (1.0 - 0.2 * f)).round().max(8.0) as i32;
    let w = l * (0.09 + 0.25 * f);
    let belly = 0.80 - 0.18 * f;
    let neck = (0.2 * l).round() as i32;
    // The top node: two rows of bone collar over an armoured cap, an inlet lit while it fills or
    // drains.
    let tw = if len < 80 { 3 } else { 4 };
    for y in -5..=-1 {
        for x in -tw..=tw {
            let c = if y >= -2 {
                C::M(Metal::Bone, if y == -1 { 1 } else { 0 })
            } else if (y == -4 || y == -5) && (x == 0 || x == -1) {
                C::Pal(if f > 0.01 && f < 0.99 { 2 } else { 5 })
            } else {
                C::M(Metal::Armour, if x < 0 { 1 } else { -1 })
            };
            cells.push((x as i16, y as i16, c));
        }
    }
    // The tendons: 4 to 6, unevenly spaced across it (u from -1, the lit edge, to 1).
    let nt = 4 + (r(1) * 3.0) as usize;
    let tu: Vec<f32> = (0..nt).map(|j| -1.0 + (2 * j + 1) as f32 / nt as f32 + (r(20 + j as u64) - 0.5) * 0.7 / nt as f32).collect();
    let sp = 5.0 + 4.0 * f;
    let top_y = -6;
    for i in 0..hh {
        let y = top_y - i;
        let t = (i as f32 + 0.5) / hh as f32;
        let mut rr = if t < belly {
            w * ((FRAC_PI_2 as f32) * t / belly).sin().max(0.0).powf(1.6 - 0.9 * f)
        } else {
            w * ((FRAC_PI_2 as f32) * (t - belly) / (1.0 - belly)).cos().max(0.0).powf(0.6)
        };
        rr *= 1.0 + 0.12 * (1.0 - f) * (0.37 * y as f32 + r(2) * 9.0).sin() * (0.11 * y as f32).sin();
        let collar = i < neck;
        let hw = if collar { (2.0 + 3.0 * i as f32 / neck.max(1) as f32).max(rr) } else { rr.max(1.0) }.round() as i32;
        let tx: Vec<i32> = tu.iter().map(|u| (u * hw as f32).round() as i32).collect();
        for x in -hw..=hw {
            let u = x as f32 / hw.max(1) as f32;
            let c = if collar && (x.abs() <= 5 || rr < 5.0) {
                // The armour collar, rings 5 tall with a lit lower lip; never changing size.
                if i % 5 == 4 { C::M(Metal::Light, 1) } else { C::M(Metal::Armour, if x < 0 { 0 } else { -1 }) }
            } else if x.abs() == hw && hw > 1 {
                C::M(Metal::Sinew, -1)
            } else {
                // Where the tendons cross this row; the scutes riding them (fixed in size, apart as
                // it swells).
                let d = (i - neck) as f32;
                let on_scute = d >= 0.0 && (d % sp) < 4.0;
                let scute_top = d >= 0.0 && (d % sp) < 1.0;
                if tx.iter().any(|&t| (x - t).abs() <= 1) && on_scute && hw >= 3 {
                    C::M(if scute_top { Metal::Light } else { Metal::Armour }, if x < 0 { 1 } else { 0 })
                } else if tx.contains(&x) {
                    C::M(Metal::Bone, if x < 0 { 1 } else { 0 })
                } else if f < 0.05 {
                    // Empty: the ribs show; dregs in its bottom.
                    if t > 0.88 && x.abs() <= 1 + (r(3) * 1.5) as i32 {
                        C::Pal(5)
                    } else if u < 0.0 {
                        C::Pal(6)
                    } else {
                        C::Soot
                    }
                } else {
                    // The core pool at the belly, toward the lit side.
                    let s = 0.4 + 0.6 * ((f - 0.2) / 0.8).clamp(0.0, 1.0);
                    let (cx, cy) = (-0.25 * w, belly * hh as f32);
                    let (ax, ay) = (0.28 * w * s, 0.13 * hh as f32 * s);
                    let e = ((x as f32 - cx) / ax.max(0.5)).powi(2) + ((i as f32 - cy) / ay.max(0.5)).powi(2);
                    let noise = unit(seed ^ (((x + 400) as u64) << 12) ^ (i as u64), 31) as f32;
                    let valley = tx.iter().any(|&t| x == t + 1);
                    if f > 0.2 && e < 0.85 + 0.3 * noise {
                        C::Pal(2)
                    } else if u > 0.4 || valley {
                        C::Pal(6)
                    } else if u > 0.05 {
                        // (Dithered toward ash: the bunting check holds saturated colour under
                        // half the sac.)
                        C::Dith(5, 6)
                    } else if u > -0.45 {
                        C::Pal(4)
                    } else {
                        C::Dith(3, 4)
                    }
                }
            };
            cells.push((x as i16, y as i16, c));
        }
    }
    // The tip node: a plumb bob, the sac's heaviest part; a port; an eye under it.
    let ty = top_y - hh;
    for k in 0..6 {
        let y = ty - k;
        let hw: i32 = if k < 4 { 4 } else { 2 };
        for x in -hw..=hw {
            let c = if k == 0 {
                C::M(Metal::Bone, 1)
            } else if (k == 2 || k == 3) && x.abs() <= 1 {
                C::Port
            } else {
                C::M(Metal::Armour, if x < 0 { 1 } else { -1 })
            };
            cells.push((x as i16, y as i16, c));
        }
    }
    cells.push((0, (ty - 6) as i16, C::M(Metal::Bone, 0)));
    Pic { cells }
}

/// A sac's picture at fill state `fi`, baked when first needed (only for sacs in view: the
/// performance critic, 20 Dec), and its height (blocks, to the tip node's eye).
fn sac(seed: u64, len: i32, fi: usize) -> (Arc<Pic>, f32) {
    static CACHE: LazyLock<Mutex<HashMap<(u64, i32, usize), (Arc<Pic>, f32)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    CACHE
        .lock()
        .unwrap()
        .entry((seed, len, fi))
        .or_insert_with(|| {
            let p = sac_pic(seed, len, fi as f32 / (FILL_STATES - 1) as f32);
            let h = -(p.cells.iter().map(|c| c.1).min().unwrap_or(0) as f32);
            (Arc::new(p), h)
        })
        .clone()
}

/// A sac's height (blocks, top to the tip's eye) at fill f.
fn sac_height(len: i32, f: f32) -> f64 {
    6.0 + (len as f32 * (1.0 - 0.2 * f)).round().max(8.0) as f64 + 7.0
}

/// A yoke (director's choice 10), `w` x `h` blocks: two shoulders of unequal height with a
/// recess and one window between, armour plates with lit lips, arms tapering to fairleads, a
/// bowed keel of hang-eyes, lift vents. With where its eyes and fairleads are (blocks).
struct Yoke {
    pic: Pic,
    eyes: Vec<(f64, f64)>,
    leads: [(f64, f64); 2],
}

fn yoke_pic(seed: u64, w: i32, h: i32) -> Yoke {
    let r = |s: u64| unit(seed, s);
    let mut m: HashMap<(i32, i32), C> = HashMap::new();
    let body = w / 2 - 6;
    let high_left = r(1) < 0.5;
    let rc = if r(2) < 0.5 { -1 } else { 1 } * (1 + (r(3) * 2.0) as i32);
    let rec = (rc - 3, rc + 3);
    let keel = |x: i32| -> i32 { -((2.0 * (1.0 - (x as f64 / body.max(1) as f64).powi(2))).round() as i32) };
    // Plate seams along each row band, 6-9 blocks apart, staggered.
    let seam = |x: i32, band: i32| -> bool {
        let mut at = -body + (r(10 + band as u64 % 7) * 5.0) as i32;
        while at < body {
            if x == at {
                return true;
            }
            at += 6 + (unit(seed ^ at as u64, 11 + band as u64) * 4.0) as i32;
        }
        false
    };
    for x in -body..=body {
        let shoulder = if (x < rc) == high_left { h } else { h - 3 };
        let top = if x >= rec.0 && x <= rec.1 { shoulder.min(h - 3) - 4 } else { shoulder };
        let bot = keel(x);
        for y in bot..top {
            let from_top = top - 1 - y;
            let band = (y - bot) / 3;
            let c = if x >= rc - 1 && x <= rc + 1 && y >= top - 4 && x >= rec.0 && x <= rec.1 {
                C::Window
            } else if from_top == 0 || (y - bot) % 3 == 2 {
                C::M(Metal::Light, 1)
            } else if seam(x, band) {
                C::M(Metal::Armour, -1)
            } else {
                C::M(Metal::Armour, if x < 0 { 1 } else { 0 })
            };
            m.insert((x, y), c);
        }
    }
    // Lift vents on the outboard shoulders, opening toward the planet.
    for s in [-1, 1] {
        let vx = s * (body - 3);
        for dx in 0..2 {
            for dy in 0..3 {
                let y = keel(vx) + dy;
                m.insert((vx + dx, y), if dy == 0 { C::VentLip } else { C::M(Metal::Dark, 0) });
            }
        }
    }
    // The arms, tapering to fairleads (5 x 5 bone rings round a dark throat), 2-4 blocks apart in
    // height.
    let lift = 2 + (r(4) * 3.0) as i32;
    let mut leads = [(0.0, 0.0); 2];
    for (k, s) in [-1i32, 1].into_iter().enumerate() {
        let ly = h / 2 + if (s < 0) == high_left { lift / 2 } else { -lift / 2 };
        for i in 0..6 {
            let x = s * (body + 1 + i);
            let th = 4 - i * 2 / 6;
            for y in ly - th / 2..ly - th / 2 + th {
                m.insert((x, y), C::M(Metal::Armour, if y > ly { 1 } else { -1 }));
            }
        }
        let cx = s * (body + 8);
        for dx in -2i32..=2 {
            for dy in -2i32..=2 {
                let c = if dx.abs() <= 1 && dy.abs() <= 1 { C::M(Metal::Dark, 0) } else { C::M(Metal::Bone, if dy > 0 { 1 } else { 0 }) };
                m.insert((cx + dx, ly + dy), c);
            }
        }
        leads[k] = (cx as f64, ly as f64);
    }
    // The keel's hang-eyes, unevenly spaced, sinew loops between.
    let ne = 3 + (r(5) * 5.0) as usize;
    let mut eyes = Vec::new();
    let mut gaps: Vec<f64> = (0..ne + 1).map(|i| 0.6 + 0.8 * unit(seed, 40 + i as u64)).collect();
    for i in 1..gaps.len() {
        if (gaps[i] - gaps[i - 1]).abs() < 0.25 * gaps[i - 1] {
            gaps[i] = gaps[i - 1] * if i % 2 == 0 { 1.4 } else { 0.7 };
        }
    }
    let tot: f64 = gaps.iter().sum();
    let mut acc = 0.0;
    for g in gaps.iter().take(ne) {
        acc += g;
        let x = (-body as f64 + 2.0 * body as f64 * acc / tot).round() as i32;
        let y = keel(x) - 2;
        for dx in -1..=1 {
            for dy in -1..=1 {
                m.insert((x + dx, y + dy), if dx == 0 && dy == 0 { C::M(Metal::Dark, 0) } else { C::M(Metal::Bone, 0) });
            }
        }
        eyes.push((x as f64, y as f64));
    }
    for i in 0..eyes.len().saturating_sub(1) {
        let (a, b) = (eyes[i].0 as i32 + 2, eyes[i + 1].0 as i32 - 2);
        for x in a..=b {
            if (x - a).min(b - x) >= 1 {
                m.entry((x, keel(x) - 1)).or_insert(C::M(Metal::Sinew, 0));
            }
        }
    }
    Yoke { pic: Pic { cells: m.into_iter().map(|((x, y), c)| (x as i16, y as i16, c)).collect() }, eyes, leads }
}

fn yoke(seed: u64, size: u8) -> Arc<Yoke> {
    static CACHE: LazyLock<Mutex<HashMap<(u64, u8), Arc<Yoke>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    let (w, h) = match size {
        0 => (34, 12),
        1 => (20, 9),
        _ => (12, 6),
    };
    CACHE.lock().unwrap().entry((seed, size)).or_insert_with(|| Arc::new(yoke_pic(seed, w, h))).clone()
}

/// A nest, a paper-wasp comb (director's choice 11): a domed top, 5-9 cells 3 blocks wide open
/// toward the planet, the middle ones deepest; `open` of them lit, the rest lidded.
fn comb_pic(seed: u64, open: usize) -> Pic {
    let r = |s: u64| unit(seed, s);
    let n = comb_cells(seed) as i32;
    let wd = 3 * n + 1;
    let x0 = -wd / 2;
    let mut cells = Vec::new();
    // Which cells close first (seeded order).
    let mut order: Vec<i32> = (0..n).collect();
    order.sort_by(|a, b| unit(seed, 50 + *a as u64).partial_cmp(&unit(seed, 50 + *b as u64)).unwrap());
    let is_open = |c: i32| order.iter().position(|&o| o == c).unwrap() < open.max(1);
    for x in x0..x0 + wd {
        let ci = ((x - x0) / 3).min(n - 1);
        let mid = (n - 1) as f64 * 0.5;
        let depth = (4.0 + 4.0 * (1.0 - (ci as f64 - mid).abs() / mid.max(1.0)) + (r(10 + ci as u64) - 0.5) * 2.0).round().clamp(4.0, 8.0) as i32;
        let wall = (x - x0) % 3 == 0 || x == x0 + wd - 1;
        // The dome.
        let dome = 1 + (2.0 * (1.0 - ((x - x0) as f64 / wd as f64 * 2.0 - 1.0).powi(2))).round() as i32;
        for y in 0..dome {
            cells.push((x as i16, y as i16, if y == dome - 1 { C::M(Metal::Light, 1) } else { C::M(Metal::Armour, if x < 0 { 1 } else { 0 }) }));
        }
        for d in 1..=depth {
            let y = -d;
            let c = if wall {
                if d == depth { C::M(Metal::Bone, 1) } else { C::M(Metal::Armour, if x < 0 { 0 } else { -1 }) }
            } else if d == depth - 1 {
                if is_open(ci) { C::Lamp } else { C::M(Metal::Armour, 0) }
            } else if d == depth {
                if is_open(ci) {
                    continue;
                } else {
                    C::M(Metal::Armour, -1)
                }
            } else {
                C::M(Metal::Dark, 0)
            };
            cells.push((x as i16, y as i16, c));
        }
    }
    Pic { cells }
}

fn comb(seed: u64, open: usize) -> Arc<Pic> {
    static CACHE: LazyLock<Mutex<HashMap<(u64, usize), Arc<Pic>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    CACHE.lock().unwrap().entry((seed, open)).or_insert_with(|| Arc::new(comb_pic(seed, open))).clone()
}

fn comb_cells(seed: u64) -> usize {
    5 + (unit(seed, 1) * 5.0) as usize
}

/// A relay's pump (director's choice 15): a bellows of 4-6 bone rings narrowing downward, skin
/// between, a port; `squeeze` blocks shorter as it sends a bolus.
fn pump_pic(seed: u64, squeeze: i32) -> Pic {
    let r = |s: u64| unit(seed, s);
    let n = 4 + (r(1) * 3.0) as i32;
    let mut w = 10 + (r(2) * 5.0) as i32;
    let mut y = 0;
    let mut cells = Vec::new();
    for i in 0..n {
        let hw = w / 2;
        for x in -hw..=hw {
            cells.push((x as i16, y as i16, C::M(Metal::Bone, if x < 0 { 1 } else { 0 })));
        }
        y -= 1;
        if i + 1 < n {
            let gap = 3 - (i < squeeze) as i32;
            for _ in 0..gap {
                for x in -(hw - 1)..=(hw - 1) {
                    cells.push((x as i16, y as i16, if x.abs() == hw - 1 { C::M(Metal::Sinew, -1) } else { C::Pump }));
                }
                y -= 1;
            }
        }
        w -= 1 + (unit(seed, 10 + i as u64) * 2.0) as i32;
        w = w.max(5);
    }
    for dy in 0..3 {
        for x in -1..=1 {
            cells.push((x as i16, (y - dy) as i16, if dy == 1 && x == 0 { C::Port } else { C::M(Metal::Armour, -1) }));
        }
    }
    Pic { cells }
}

fn pump(seed: u64, squeeze: i32) -> Arc<Pic> {
    static CACHE: LazyLock<Mutex<HashMap<(u64, i32), Arc<Pic>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    CACHE.lock().unwrap().entry((seed, squeeze)).or_insert_with(|| Arc::new(pump_pic(seed, squeeze))).clone()
}

/// A filament from `p0` to `p1` (world metres), generated from `seed` (Benjamin, 20 Dec: "a
/// system much like normal ships to allow us procedural generation of all connective
/// objects"). A pure function of where along it (u, 0 to 1) and game time: its path sags toward
/// the body's centre by `slack` of its length (a flexible strand only sags: the accuracy critic,
/// 20 Dec), waves and flexes slowly, pinned at its ends; collars at uneven places; now and then
/// two strands for a stretch; `broken` a gap in it. Only the stretch on screen is ever made into
/// points (the performance critic, 20 Dec).
pub struct Filament {
    p0: (f64, f64),
    d: (f64, f64),
    pub len: f64,
    n: (f64, f64),
    slack: f64,
    wave: f64,
    ph: (f64, f64, f64, f64),
    w: (f64, f64),
    now: f64,
    knot_gap: f64,
    knots: bool,
    split: Option<(f64, f64)>,
    gap: Option<(f64, f64)>,
    seed: u64,
}

/// A point of a filament: where, its kind (0 strand, 1 collar, 2 the second strand), its
/// thickness (times the filament's width), and how far along it (m).
pub type Pt = ((f64, f64), u8, f32, f64);

impl Filament {
    /// `wave_max` caps how far it waves (m).
    pub fn new(p0: (f64, f64), p1: (f64, f64), seed: u64, slack: f64, now: f64, broken: bool, wave_max: f64) -> Filament {
        let d = (p1.0 - p0.0, p1.1 - p0.1);
        let len = d.0.hypot(d.1).max(1e-6);
        let mid = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
        let mr = mid.0.hypot(mid.1).max(1.0);
        let down = (-mid.0 / mr, -mid.1 / mr);
        // Its normal, toward the planet.
        let n0 = (-d.1 / len, d.0 / len);
        let side = if n0.0 * down.0 + n0.1 * down.1 >= 0.0 { 1.0 } else { -1.0 };
        let r = |s: u64| unit(seed, s);
        Filament {
            p0,
            d,
            len,
            n: (n0.0 * side, n0.1 * side),
            slack: slack.max(0.0),
            wave: (len * (0.015 + 0.025 * r(5))).min(wave_max),
            ph: (r(1) * TAU, r(2) * TAU, r(12) * TAU, r(13) * TAU),
            w: (0.05 + 0.08 * r(3), 0.11 + 0.1 * r(4)),
            now,
            knot_gap: 14.0 + 30.0 * r(6),
            knots: true,
            split: if r(7) < 0.5 { Some((0.15 + 0.5 * r(8), 0.08 + 0.12 * r(9))) } else { None },
            gap: if broken { Some((0.35 + 0.3 * r(10), 0.04 + 0.08 * r(11))) } else { None },
            seed,
        }
    }

    /// An umbilical's: valve collars every 40-80 m, no second strand.
    fn umbilical(mut self) -> Filament {
        self.knot_gap = 40.0 + 40.0 * unit(self.seed, 6);
        self.split = None;
        self
    }

    /// A plain hanging strand: no collars, no second strand.
    fn plain(mut self) -> Filament {
        self.knots = false;
        self.split = None;
        self
    }

    /// Its point at u.
    pub fn at(&self, u: f64) -> (f64, f64) {
        let pin = (PI * u).sin();
        let sag = self.slack * self.len * 4.0 * u * (1.0 - u);
        let flex = self.wave * pin * ((2.0 * PI * u + self.ph.0 + self.now * self.w.0).sin() + 0.5 * (5.0 * PI * u + self.ph.1 - self.now * self.w.1).sin());
        let o = sag + flex;
        (self.p0.0 + self.d.0 * u + self.n.0 * o, self.p0.1 + self.d.1 * u + self.n.1 * o)
    }

    /// The stretch of it within `margin_px` of the screen (u0, u1), if any.
    pub fn on_screen(&self, scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, margin_px: f32) -> Option<(f64, f64)> {
        let view_m = (scr.w.max(scr.h) as f64) * scr.mpp;
        let k = ((self.len / (view_m * 0.25)).ceil() as usize).clamp(32, 4096);
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for i in 0..=k {
            let u = i as f64 / k as f64;
            let p = self.at(u);
            if on_screen(scr, to_screen(p.0, p.1), margin_px) {
                lo = lo.min(u);
                hi = hi.max(u);
            }
        }
        (lo <= hi).then(|| ((lo - 1.0 / k as f64).max(0.0), (hi + 1.0 / k as f64).min(1.0)))
    }

    /// Its points every `step` m over u0..u1.
    pub fn pts(&self, step: f64, u0: f64, u1: f64) -> Vec<Pt> {
        let n = (self.len / step).ceil().max(2.0) as usize;
        let (i0, i1) = ((u0 * n as f64).floor() as usize, ((u1 * n as f64).ceil() as usize).min(n));
        let mut out = Vec::with_capacity(i1.saturating_sub(i0) + 8);
        for i in i0..=i1 {
            let u = i as f64 / n as f64;
            if let Some((g0, gl)) = self.gap {
                if u > g0 && u < g0 + gl {
                    continue;
                }
            }
            let p = self.at(u);
            let s = u * self.len;
            let pin = (PI * u).sin();
            // Collars at uneven places along it (each gap stretched or shrunk by its own draw).
            let ki = (s / self.knot_gap).floor();
            let kat = (ki + 0.5 + 0.8 * (unit(self.seed ^ ki as u64, 14) - 0.5)) * self.knot_gap;
            let knot = self.knots && (s - kat).abs() < step.max(1.0) && u > 0.03 && u < 0.97 && unit(self.seed ^ ki as u64, 15) < 0.7;
            // Its thickness swelling and thinning along it, fuller at its ends where it is held.
            let th = (0.85 + 0.15 * (s / 37.0 + self.ph.2).sin() + 0.1 * (s / 11.0 + self.ph.3).sin()) as f32 + 0.4 * (1.0 - pin as f32).powi(4);
            out.push((p, if knot { 1 } else { 0 }, th, s));
            // A second strand for a stretch, bowing apart and back.
            if let Some((s0, sl)) = self.split {
                if u > s0 && u < s0 + sl {
                    let k = ((u - s0) / sl * PI).sin() * self.len * 0.012 + 1.5;
                    out.push(((p.0 - self.n.0 * k, p.1 - self.n.1 * k), 2, 0.6, s));
                }
            }
        }
        out
    }
}

/// What the colony is drawn from, each frame.
pub struct Inputs<'a> {
    /// The store and its cap (E), and its sacs: the count, when each was budded (game s).
    pub reserve: f64,
    pub cap: f64,
    pub segments: usize,
    pub built: &'a [f64],
    /// Made and spent (E/s) this second.
    pub made: f64,
    pub spent: f64,
    /// The Accumulators: id, angle, tier, how hard it burns (0 to 1).
    pub accs: Vec<(u32, f64, u8, f32)>,
    pub now: f64,
    /// The swarm's light colour and lamp level.
    pub lc: [f32; 3],
    pub lamp: f32,
    /// The view's middle (world m).
    pub view: (f64, f64),
}

/// What a picture's colours depend on as it is drawn.
#[derive(Clone, Copy)]
struct Ctx {
    tier: u8,
    /// This sac's fill, a relay's burn.
    f: f32,
    /// The whole store's fill.
    fill_all: f32,
    now: f64,
    /// Steps brighter (a gasp).
    boost: i8,
}

fn colour(c: C, cx: &Ctx, g: f32, x: i16, inp: &Inputs) -> [f32; 3] {
    let gutter = |rate: f64| unit((cx.now * rate) as u64 ^ (x as i64 as u64), 77) < 0.5;
    match c {
        C::M(m, s) => m.lit(g, s as i32),
        C::Pal(s) => pal(cx.tier, s),
        C::Dith(a, b) => pal(cx.tier, if g < 0.5 { a } else { b }),
        C::Soot => crate::acc_devices::SOOT.0[5],
        C::Lamp => {
            // (Nearly empty, the last cell's lamp gutters.)
            if cx.fill_all < 0.02 && gutter(0.6) {
                Metal::Dark.lit(g, -1)
            } else {
                [inp.lc[0] * inp.lamp, inp.lc[1] * inp.lamp, inp.lc[2] * inp.lamp]
            }
        }
        C::Port => {
            let b = cx.boost as i32;
            if cx.f > 0.1 {
                pal(cx.tier, (2 - b).clamp(0, 7) as u8)
            } else if cx.f > 0.02 {
                if gutter(4.0) { pal(cx.tier, 6) } else { pal(cx.tier, (5 - b).clamp(0, 7) as u8) }
            } else if b > 0 {
                pal(cx.tier, 5)
            } else {
                Metal::Dark.lit(g, 0)
            }
        }
        C::Window => {
            let fa = cx.fill_all;
            if fa > 0.5 {
                pal(cx.tier, 2)
            } else if fa >= 0.2 {
                pal(cx.tier, 4)
            } else if fa >= 0.05 || !gutter(6.0) {
                pal(cx.tier, 5)
            } else {
                Metal::Dark.lit(g, 0)
            }
        }
        C::VentLip => {
            if cx.fill_all > 0.5 {
                VENT_FLAME[0]
            } else {
                Metal::Dark.lit(g, 0)
            }
        }
        C::Pump => {
            if cx.f > 0.02 {
                pal(cx.tier, 4)
            } else {
                pal(cx.tier, 6)
            }
        }
    }
}

fn grain(x: i16, y: i16, s: u64) -> f32 {
    unit(((x as i64 + 999) as u64) << 12 ^ (y as i64 + 999) as u64, s) as f32
}

fn on_screen(scr: &Screen, p: Vec2, r_px: f32) -> bool {
    p.x.abs() <= scr.w * 0.5 + r_px && p.y.abs() <= scr.h * 0.5 + r_px
}

/// Draw a baked picture at world point `w`, its +y along world direction `up` (the local
/// plumb), each block moved by `xf` (its shear, gasp, unfurling) and placed at its exact middle,
/// nearest wins (no flicker as it moves); `reach` its size (m) for the cull.
#[allow(clippy::too_many_arguments)]
fn draw_pic(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, w: (f64, f64), up: (f64, f64), pic: &Pic, cx: &Ctx, seed: u64, inp: &Inputs, reach: f32, xf: &dyn Fn(f32, f32) -> (f32, f32), pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let p = to_screen(w.0, w.1);
    if !on_screen(scr, p, reach / scr.mpp as f32 + 4.0) {
        return 0;
    }
    let ang = (up.1.atan2(up.0) - FRAC_PI_2) as f32;
    let mut ras = Raster::new(scr, p, ang);
    for &(x, y, c) in &pic.cells {
        let (u, v) = xf(x as f32 + 0.5, y as f32 + 0.5);
        ras.put_at(u, v, lin(colour(c, cx, grain(x, y, seed), x, inp)));
    }
    ras.flush(pos, col)
}

fn same(x: f32, y: f32) -> (f32, f32) {
    (x, y)
}

/// Draw a filament's points `width` m thick: sinew with an armoured lit edge, bone collars with a
/// lit edge; a bolus (`beads`: metres along it, plus `s_off` for this piece) swells the sheath
/// +1/+2/+1 blocks over 14 m, its lumen lit at the core step and the swollen sheath at the body
/// step (director's answer to art 3).
#[allow(clippy::too_many_arguments)]
fn draw_filament(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, pts: &[Pt], width: f32, beads: &[f64], s_off: f64, tier: u8, seed: u64, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let mut quads = 0;
    let chunk = 96usize;
    let mut i = 0;
    while i < pts.len() {
        let end = (i + chunk).min(pts.len());
        let o = pts[i].0;
        let mut ras = Raster::new(scr, to_screen(o.0, o.1), 0.0);
        let g = ras.grid();
        for k in i..end {
            let ((x, y), kind, th, s) = pts[k];
            let (a, b) = (pts[k.saturating_sub(1)].0, pts[(k + 1).min(pts.len() - 1)].0);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let dl = dx.hypot(dy).max(1e-6);
            let (nx, ny) = (-dy / dl, dx / dl);
            // Distance to the nearest bolus, as a share of its half length (7 m).
            let bead = beads.iter().map(|&bd| ((s + s_off - bd).abs() / 7.0).min(1.0)).fold(1.0, f64::min) as f32;
            let lit = kind == 0 && bead < 1.0;
            let swell = if lit { (2.0 * (1.0 - bead)).round() } else { 0.0 };
            let w = if kind == 1 { width + 2.0 } else if kind == 2 { (width * 0.5).max(1.0) } else { (width * th).round() + swell }.max(g);
            let n = (w / g).ceil().max(1.0) as i32;
            // (Grain by metres along it, so it holds still as the filament flexes.)
            let gi = ((s / g as f64) as i64).rem_euclid(30000) as i16;
            for j in 0..n {
                let t = (j as f32 + 0.5) / n as f32 - 0.5;
                let (u, v) = ((x - o.0) + nx * t as f64 * w as f64, (y - o.1) + ny * t as f64 * w as f64);
                let gr = grain(gi, j as i16, seed);
                let c = if lit && t.abs() * w < 0.75 {
                    pal(tier, 2)
                } else if lit {
                    pal(tier, 4)
                } else if kind == 1 {
                    if t > 0.3 { Metal::Light.lit(gr, 1) } else { Metal::Bone.lit(gr, 0) }
                } else if n > 1 && t > 0.2 {
                    Metal::Armour.lit(gr, 1)
                } else {
                    Metal::Sinew.lit(gr, if t < -0.25 { -1 } else { 0 })
                };
                ras.put_at(u as f32, v as f32, lin(c));
            }
        }
        quads += ras.flush(pos, col);
        i = end;
    }
    quads
}

/// Make and draw the on-screen stretch of a filament, up to `upto` of its length.
#[allow(clippy::too_many_arguments)]
fn filament_drawn(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, fil: &Filament, width: f32, upto: f64, beads: &[f64], s_off: f64, tier: u8, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let margin = (fil.slack * fil.len + fil.wave * 1.6) as f32 / scr.mpp as f32 + width / scr.mpp as f32 + 4.0;
    let Some((u0, u1)) = fil.on_screen(scr, to_screen, margin.min(64.0)) else { return 0 };
    let u1 = u1.min(upto);
    if u1 <= u0 {
        return 0;
    }
    let step = (scr.mpp * 0.7).max(0.6);
    let pts = fil.pts(step, u0, u1);
    draw_filament(scr, to_screen, &pts, width, beads, s_off, tier, fil.seed, pos, col)
}

/// One sac of the mother: its column, its place down it, its size; fixed by its index, so a
/// growing colony keeps its old sacs where they were.
#[derive(Clone, Copy, Debug)]
struct Slot {
    column: usize,
    depth: usize,
    len: i32,
    seed: u64,
}

/// A column of sacs: where it hangs along the arc (local m), its top's height, how many it holds.
#[derive(Clone, Copy, Debug)]
struct Column {
    x: f64,
    top: f64,
    cap: usize,
    side: i32,
}

/// The mother's sacs, budded one by one (director's choice 12): columns alternating sides, each
/// hung from a bridle at its top, sacs hung each from the tip of the one above; a new column
/// opened while the others are under two deep. The first sacs 110 and 96 m, tapering with age to
/// 45 m.
fn layout(n: usize) -> (Vec<Slot>, Vec<Column>) {
    let mut slots = Vec::with_capacity(n);
    let mut cols: Vec<Column> = Vec::new();
    let mut depth: Vec<usize> = Vec::new();
    for k in 0..n {
        let h = dft_sim::noise::hash(0xC010, k as i64, 7, 0xC1A5);
        let len = ((45.0 + 65.0 * (-(k as f64) / 8.0).exp()) * (0.94 + 0.12 * unit(h, 1))) as i32;
        let open = (0..cols.len()).filter(|&i| depth[i] < cols[i].cap).min_by_key(|&i| depth[i]);
        let c = match open {
            Some(i) if cols.len() >= 2 && (depth[i] < 2 || cols.len() >= 12) => i,
            _ => {
                let ci = cols.len();
                let side = if ci % 2 == 0 { -1 } else { 1 };
                let rank = (ci / 2) as f64;
                let hc = dft_sim::noise::hash(0xC011, ci as i64, 3, 0xC0);
                let x = side as f64 * (45.0 + 50.0 * rank + 30.0 * unit(hc, 1));
                cols.push(Column { x, top: -(28.0 + 16.0 * unit(hc, 2) + 6.0 * rank), cap: 2 + (unit(hc, 3) * 3.0) as usize, side });
                depth.push(0);
                ci
            }
        };
        slots.push(Slot { column: c, depth: depth[c], len, seed: h });
        depth[c] += 1;
    }
    (slots, cols)
}

/// A node of the network: a yoke (the mother's, an Accumulator's relay, one budded over the
/// swarm) the umbilicals run between.
#[derive(Clone, Copy)]
struct Node {
    a: f64,
    r: f64,
    tier: u8,
    seed: u64,
    /// 0 the mother, 1 an Accumulator's relay, 2 a relay budded over the swarm.
    kind: u8,
    /// How far grown in (0 to 1): the umbilical reaching it extends as it does.
    show: f64,
    /// Its Accumulator's burn (0 to 1).
    burn: f32,
}

impl Node {
    fn size(&self) -> u8 {
        if self.kind == 0 { 0 } else { 1 }
    }

    /// A local point (m: x along the arc, y up) in the world.
    fn to_w(&self, p: (f64, f64)) -> (f64, f64) {
        let (ux, uy) = (self.a.cos(), self.a.sin());
        ((self.r + p.1) * ux - p.0 * uy, (self.r + p.1) * uy + p.0 * ux)
    }

    fn up(&self) -> (f64, f64) {
        (self.a.cos(), self.a.sin())
    }
}

static FORCED_FILL: LazyLock<Option<f64>> = LazyLock::new(|| std::env::var("DFT_COLONY_FILL").ok().and_then(|v| v.parse::<f64>().ok()));

/// A sac's gasp (director's answer to cinematic 1) at time t: 0 at rest, up to 1 as its tip lifts
/// in 0.6 s, sagging back over 2.5 s past rest and back; every 6-10 s, seeded.
fn gasp(seed: u64, t: f64) -> f64 {
    let period = 6.0 + 4.0 * unit(seed, 60);
    let tau = (t + period * unit(seed, 61)).rem_euclid(period);
    if tau < 0.6 {
        let x = tau / 0.6;
        x * x * (3.0 - 2.0 * x)
    } else if tau < 3.1 {
        let e = (tau - 0.6) / 2.5;
        (1.0 - e) * (PI * e * 1.3).cos().max(-0.35)
    } else {
        0.0
    }
}

/// Draw the colony. `at(a)` is the swarm band's middle radius and half thickness at angle `a`
/// (0 off the arc); `whole` when the swarm rings the planet. Returns the quads drawn.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, at: &dyn Fn(f64) -> (f64, f64), centre: f64, half: f64, alt: f64, thick_h: f64, whole: bool, inp: &Inputs, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    if half <= 0.0 && !whole {
        return 0;
    }
    let mut quads = 0;
    let now = inp.now;
    // (DFT_COLONY_FILL=0..1: the picture at that fill, for filming; the sim is untouched.)
    let reserve = FORCED_FILL.map_or(inp.reserve, |f| f * inp.cap);
    let fill_all = if inp.cap > 0.0 { (reserve / inp.cap).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let n = inp.segments.min(96);
    let seg_e = if n > 0 { inp.cap / n as f64 } else { 25_000.0 };
    // The one budget (the accuracy critic, 20 Dec): every sac drawn is one of the store's, and
    // their fills together are the store. Relays hold none.
    let held = reserve / seg_e.max(1.0);
    let base_r = alt + thick_h * 2.8 + 200.0;
    let top_at = |a0: f64, a1: f64| -> f64 {
        (0..=8)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f64 / 8.0;
                let (m, h) = at(a);
                m + h
            })
            .fold(alt, f64::max)
    };
    // How far inside the swarm's arc angle `a` is, as a grown-in share: relays and their
    // umbilicals reach out as the swarm spreads, never ahead of it.
    let inside = |a: f64| -> f64 { if whole { 1.0 } else { (((half - ang_dist(a, centre)) * base_r - 200.0) / 1500.0).clamp(0.0, 1.0) } };

    // The densities' shares: each Accumulator by how hard it burns (a picture of where the power
    // came from; the store is one number).
    let mut share = [0.0f64; 5];
    for &(_, _, t, b) in &inp.accs {
        share[t.min(4) as usize] += 0.15 + b as f64;
    }
    if share.iter().sum::<f64>() <= 0.0 {
        share[0] = 1.0;
    }
    let tot: f64 = share.iter().sum();
    let tier_at = |rank: usize, n: usize| -> u8 {
        let x = (rank as f64 + 0.5) / n.max(1) as f64 * tot;
        let mut acc = 0.0;
        for t in (0..5).rev() {
            acc += share[t];
            if x <= acc {
                return t as u8;
            }
        }
        0
    };
    let dominant = (0..5).max_by(|&a, &b| share[a].partial_cmp(&share[b]).unwrap()).unwrap_or(0) as u8;
    let burning: f32 = inp.accs.iter().map(|a| a.3).fold(0.0, f32::max);

    // Boluses and the flow's width, summed and eased over time so a change never jumps them (the
    // cinematic critic, 20 Dec).
    let flow_now = (inp.made / (seg_e / 30.0).max(1.0)).clamp(0.0, 1.0);
    let (phase, flow) = {
        static PH: LazyLock<Mutex<(f64, f64, f64)>> = LazyLock::new(|| Mutex::new((0.0, 0.0, 0.0)));
        let mut ph = PH.lock().unwrap();
        let dt = (now - ph.0).clamp(0.0, 0.25);
        ph.2 += (flow_now - ph.2) * (dt / 3.0).min(1.0);
        ph.1 += dt * 160.0;
        ph.0 = now;
        (ph.1, ph.2)
    };

    // The mother: her sacs' places (measured at their emptiest, longest, so her height never
    // moves with the fill), then hung so her lowest clears the band.
    let (slots, cols) = layout(n);
    let col_len = |c: usize| -> f64 { slots.iter().filter(|s| s.column == c).map(|s| sac_height(s.len, 0.0) + 18.0).sum::<f64>() };
    let mut lo = -30.0f64;
    let (mut xl, mut xr) = (-120.0f64, 120.0f64);
    for (c, cl) in cols.iter().enumerate() {
        lo = lo.min(cl.top - col_len(c));
        xl = xl.min(cl.x - 60.0);
        xr = xr.max(cl.x + 60.0);
    }
    let r0 = top_at(centre, centre).max(1.0);
    let mother_r = top_at(centre + xl / r0, centre + xr / r0) + CLEAR_M - lo;
    let mother = Node { a: centre, r: mother_r, tier: dominant, seed: 0, kind: 0, show: 1.0, burn: 0.0 };
    let mut nodes = vec![mother];
    // A relay over each Accumulator, seeded by its id.
    for &(id, a, tier, burn) in &inp.accs {
        let r = top_at(a - 60.0 / r0, a + 60.0 / r0) + CLEAR_M + 30.0;
        nodes.push(Node { a, r, tier, seed: 0xA000 ^ ((id as u64) << 8), kind: 1, show: inside(a).max(0.01), burn });
    }
    // Relays budded over the swarm at places fixed on the planet, seeded by their slot: only
    // those near the view, fewer far out where they are under a pixel.
    let step_a = RELAY_GAP_M / base_r;
    let vr = inp.view.0.hypot(inp.view.1);
    let view_m = scr.w.max(scr.h) as f64 * scr.mpp;
    let va = inp.view.1.atan2(inp.view.0);
    let (w0, w1) = if vr < view_m || whole && view_m > base_r {
        (centre - PI, centre + PI)
    } else {
        let aw = ((view_m * 0.75 + RELAY_GAP_M * 2.5) / vr).min(PI);
        (va - aw, va + aw)
    };
    let span_a = if whole { PI } else { half };
    let (j0, j1) = (((centre - span_a) / step_a).floor() as i64, ((centre + span_a) / step_a).ceil() as i64);
    let every = (((j1 - j0) as f64 / 400.0).ceil().max(1.0) as u64).next_power_of_two() as i64;
    for j in j0..=j1 {
        if j % every != 0 {
            continue;
        }
        let a = (j as f64 + 0.35 * (unit(j as u64, 0x5E1A) - 0.5)) * step_a;
        if wrap(a - (w0 + w1) * 0.5).abs() > (w1 - w0) * 0.5 || at(a).1 <= 0.0 && !whole {
            continue;
        }
        // (None where the mother hangs.)
        if ang_dist(a, centre) * base_r < RELAY_GAP_M * 0.5 + (xr - xl) * 0.5 {
            continue;
        }
        let tier = tier_at((j.unsigned_abs() as usize) % 7, 7);
        let r = top_at(a - 60.0 / r0, a + 60.0 / r0) + CLEAR_M + 30.0;
        nodes.push(Node { a, r, tier, seed: 0xB000 ^ (j as u64).wrapping_mul(0x9E37), kind: 2, show: inside(a), burn: 0.0 });
    }

    // The mother's sacs and nests, when she is near the view.
    let mp = mother.to_w((0.0, 0.0));
    let m_reach = ((xr - xl).max(-lo) + 60.0) as f32;
    if on_screen(scr, to_screen(mp.0, mp.1), m_reach / scr.mpp as f32 + 8.0) {
        let my = yoke(0, 0);
        let first = n.saturating_sub(inp.built.len());
        let fill_of = |k: usize| (held - k as f64).clamp(0.0, 1.0) as f32;
        let parent_of = |k: usize| -> Option<usize> {
            let s = slots[k];
            (s.depth > 0).then(|| (0..k).rev().find(|&p| slots[p].column == s.column && slots[p].depth == s.depth - 1)).flatten()
        };
        // Each sac's top node and tip eye (local m), down each column.
        let mut tops = vec![(0.0, 0.0); n];
        let mut tips = vec![(0.0, 0.0); n];
        let mut grows = vec![1.0f64; n];
        for (k, s) in slots.iter().enumerate() {
            let cl = cols[s.column];
            let g = if k < first { 1.0 } else { ((now - inp.built[k - first]) / 14.0).clamp(0.0, 1.0) };
            grows[k] = g;
            let f = fill_of(k);
            // Its filament, paid out as it buds (3-7 s of its 14), overshooting and settling;
            // a little longer and slack under an empty sac.
            let pay = ((g - 0.21) / 0.29).clamp(0.0, 1.0);
            let settle = if g > 0.5 { 1.0 + 0.12 * (-(g - 0.5) * 30.0).exp() * ((g - 0.5) * 60.0).cos() } else { pay * 1.12 };
            let drop = (8.0 + 6.0 * unit(s.seed, 3) + 3.0 * (1.0 - f as f64)) * settle;
            let top = match parent_of(k) {
                Some(p) => (tips[p].0, tips[p].1 - drop),
                None => (cl.x, cl.top - (1.0 - settle.min(1.0)) * 10.0),
            };
            tops[k] = top;
            tips[k] = (top.0, top.1 - sac_height(s.len, f));
        }
        let lamp_cx = Ctx { tier: dominant, f: fill_all, fill_all, now, boost: 0 };
        for (k, s) in slots.iter().enumerate() {
            let g = grows[k];
            if g <= 0.0 {
                continue;
            }
            let cl = cols[s.column];
            let f = fill_of(k);
            let slack = 0.06 * (1.0 - f as f64);
            let wave = 1.0 + 3.0 * (1.0 - f as f64);
            let pay = ((g - 0.21) / 0.29).clamp(0.0, 1.0);
            let tier = tier_at(k, n);
            // (Filling, a bolus runs down to it.)
            let beads: Vec<f64> = if f > 0.0 && f < 1.0 && inp.made > inp.spent { vec![(phase * 0.25).rem_euclid(80.0) - 10.0] } else { vec![] };
            match parent_of(k) {
                // A column's top hangs from a bridle: one leg to a keel eye (or the column inboard
                // of it), one to the yoke's fairlead on its side.
                None => {
                    let eye = my.eyes.iter().copied().min_by(|a, b| (a.0 - cl.x * 0.15).abs().partial_cmp(&(b.0 - cl.x * 0.15).abs()).unwrap()).unwrap_or((0.0, -4.0));
                    let lead = my.leads[if cl.side < 0 { 0 } else { 1 }];
                    let inboard = cols.iter().filter(|o| o.side == cl.side && o.x.abs() < cl.x.abs()).max_by(|a, b| a.x.abs().partial_cmp(&b.x.abs()).unwrap());
                    let a1 = inboard.map_or(eye, |o| (o.x, o.top));
                    for (j, anc) in [a1, lead].into_iter().enumerate() {
                        let fl = Filament::new(mother.to_w(anc), mother.to_w(tops[k]), s.seed ^ (j as u64 + 5), slack + 0.02, now, false, wave).plain();
                        quads += filament_drawn(scr, to_screen, &fl, 2.0, pay, &beads, 0.0, tier, pos, col);
                    }
                }
                Some(p) => {
                    let fl = Filament::new(mother.to_w(tips[p]), mother.to_w(tops[k]), s.seed, slack, now, false, wave).plain();
                    quads += filament_drawn(scr, to_screen, &fl, 2.0, pay, &beads, 0.0, tier, pos, col);
                }
            }
            if g < 0.21 {
                continue;
            }
            let fi = ((f * (FILL_STATES - 1) as f32).round() as usize).min(FILL_STATES - 1);
            let (pic, hgt) = sac(s.seed, s.len, fi);
            let p1 = mother.to_w(tops[k]);
            let up = (p1.0 / p1.0.hypot(p1.1), p1.1 / p1.0.hypot(p1.1));
            // The draw-time motions, all whole blocks along its rows: sway as a shear (never a
            // turn), the gasp of a hungry sac, the beat of a full one, the unfurling of a bud.
            let period = 16.0 + 8.0 * unit(s.seed, 62);
            let amp = 2.0 - f;
            let sway = (amp as f64 * (TAU * now / period + unit(s.seed, 63) * TAU).sin()) as f32;
            let gp = if f < 0.3 { gasp(s.seed, now) as f32 * (1.0 - f / 0.3) } else { 0.0 };
            let lift = 0.06 * s.len as f32 * gp;
            let w_belly = s.len as f32 * (0.09 + 0.25 * f);
            let beat = if f > 0.5 { 0.5 * ((TAU * 0.29 * now).sin() + 0.6 * (TAU * 0.25 * now + 1.0).sin()) as f32 } else { 0.0 };
            let belly = (0.80 - 0.18 * f) * (hgt - 13.0) + 6.0;
            let unfurl = ((g - 0.5) / 0.36).clamp(0.0, 1.0) as f32;
            let furled = g < 0.86;
            let xf = |x: f32, y: f32| -> (f32, f32) {
                let depth = (-y / hgt).clamp(0.0, 1.0);
                let near_belly = (-(((-y) - belly) / (0.25 * hgt)).powi(2)).exp();
                let mut xs = 1.0 - 2.0 * gp / w_belly.max(2.0) * near_belly + beat / w_belly.max(2.0) * near_belly;
                if furled {
                    // (Row by row from the top, out to the empty drape.)
                    let row = (unfurl * 1.3 - depth * 0.3).clamp(0.0, 1.0);
                    xs *= 0.12 + 0.88 * row;
                }
                let yy = if y < -6.0 { -6.0 + (y + 6.0) * (1.0 - lift / (hgt - 6.0)) } else { y };
                (x * xs + (sway * depth).round(), yy)
            };
            let cx = Ctx { tier, f, fill_all, now, boost: if gp > 0.6 { 1 } else if gp < -0.1 { -2 } else { 0 } };
            quads += draw_pic(scr, to_screen, p1, up, &pic, &cx, s.seed, inp, hgt, &xf, pos, col);
            // One light per sac, at its belly.
            if f > 0.05 && tier < 4 {
                let lc = pal(tier, 3);
                let b = mother.to_w((tops[k].0, tops[k].1 - belly as f64));
                crate::fx::emit(b.0, b.1, s.len as f64, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.3 * f);
            }
        }
        // Cross-links between neighbouring columns' tip nodes (40% of pairs).
        for (k, s) in slots.iter().enumerate() {
            if grows[k] < 1.0 || unit(s.seed, 70) >= 0.4 {
                continue;
            }
            let cl = cols[s.column];
            let next = (0..n).find(|&o| {
                let ct = cols[slots[o].column];
                ct.side == cl.side && slots[o].depth == s.depth && ct.x.abs() > cl.x.abs() + 1.0 && ct.x.abs() < cl.x.abs() + 120.0 && grows[o] >= 1.0
            });
            if let Some(o) = next {
                let fl = Filament::new(mother.to_w(tips[k]), mother.to_w(tips[o]), s.seed ^ 71, 0.08 + 0.07 * unit(s.seed, 72), now, false, 2.0).plain();
                quads += filament_drawn(scr, to_screen, &fl, 1.4, 1.0, &[], 0.0, 0, pos, col);
            }
        }
        // Her nests at +-70-110 m, on petioles leaving sideways then elbowing to plumb.
        let nests = (2 + n / 6).min(8);
        for j in 0..nests {
            let side = if j % 2 == 0 { 1.0 } else { -1.0 };
            let x = side * (70.0 + 40.0 * unit(0xC012, j as u64) + 25.0 * (j / 2) as f64);
            let drop = 8.0 + 12.0 * unit(0xC013, j as u64);
            quads += draw_nest(scr, to_screen, &mother, my.leads[if side < 0.0 { 0 } else { 1 }], (x, -drop - 6.0), 0xC100 + j as u64, &lamp_cx, inp, pos, col);
        }
        quads += draw_pic(scr, to_screen, mp, mother.up(), &my.pic, &lamp_cx, 0, inp, 40.0, &same, pos, col);
        // Lift vents' light when she is heavy.
        if fill_all > 0.5 {
            let c = VENT_FLAME[0];
            for s in [-1.0, 1.0] {
                let p = mother.to_w((s * 8.0, -3.0));
                crate::fx::emit(p.0, p.1, 10.0, [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0], 0.3 * (fill_all - 0.5));
            }
        }
    }

    // The umbilicals: fairlead to fairlead along the arc, a ring only when the swarm is one;
    // sagging only, flexing, now and then broken. Where a span's sag would dip into the band,
    // junction yokes hold it up (director's choice 14, the accuracy critic).
    let mut ord: Vec<(f64, usize)> = nodes.iter().enumerate().map(|(i, c)| (wrap(c.a - centre), i)).collect();
    ord.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    let mut pairs: Vec<(usize, usize)> = ord.windows(2).map(|w| (w[0].1, w[1].1)).collect();
    if whole && ord.len() > 2 {
        pairs.push((ord[ord.len() - 1].1, ord[0].1));
    }
    let width = 3.0 + 2.0 * flow as f32;
    let beads_on = burning > 0.0 || inp.made > 0.0;
    for &(i, j) in &pairs {
        // (From the far end toward the mother: boluses run in.)
        let (i, j) = if ang_dist(nodes[i].a, centre) >= ang_dist(nodes[j].a, centre) { (i, j) } else { (j, i) };
        let (ni, nj) = (nodes[i], nodes[j]);
        let d = wrap(nj.a - ni.a);
        let mid = ni.a + d * 0.5;
        if !whole && at(mid).1 <= 0.0 {
            continue;
        }
        let upto = ni.show.min(nj.show);
        if upto <= 0.0 {
            continue;
        }
        // Its ends: the fairleads facing each other.
        let dir = if d >= 0.0 { 1 } else { 0 };
        let li = yoke(ni.seed, ni.size()).leads[dir];
        let lj = yoke(nj.seed, nj.size()).leads[1 - dir];
        let (ea, eb) = (ni.to_w(li), nj.to_w(lj));
        let (ra, rb) = (ea.0.hypot(ea.1), eb.0.hypot(eb.1));
        let seed = dft_sim::noise::hash(ni.seed.min(nj.seed), nj.seed.max(ni.seed) as i64, 0, 0x11B);
        let slack = 0.03 + 0.03 * unit(seed, 20) + 0.02 * flow;
        let wave = 8.0;
        // The fewest pieces whose every middle clears the band by 30 m.
        let rm = (ra + rb) * 0.5;
        let total = d.abs() * rm;
        let rad_at = |k: usize, q: usize| -> f64 {
            if q == 0 {
                ra
            } else if q == k {
                rb
            } else {
                let a = ni.a + d * q as f64 / k as f64;
                let l = total / k as f64;
                let w = d.abs() / k as f64;
                (ra + (rb - ra) * q as f64 / k as f64).max(top_at(a - w, a + w) + 30.0 + l * l / (8.0 * rm) + slack * l + wave + 25.0)
            }
        };
        let clear = |k: usize| -> bool {
            (0..k).all(|q| {
                let l = total / k as f64;
                let (a0, a1) = (ni.a + d * q as f64 / k as f64, ni.a + d * (q + 1) as f64 / k as f64);
                let midr = (rad_at(k, q) + rad_at(k, q + 1)) * 0.5 - l * l / (8.0 * rm) - slack * l - wave;
                midr >= top_at(a0, a1) + 30.0
            })
        };
        let mut k = 1usize;
        while k < 64 && !clear(k) {
            k += 1;
        }
        let beads: Vec<f64> = if beads_on {
            let mut b = phase.rem_euclid(BOLUS_GAP);
            let mut v = Vec::new();
            while b < total {
                v.push(b);
                b += BOLUS_GAP;
            }
            v
        } else {
            Vec::new()
        };
        let src = if ni.kind == 1 { ni.tier } else { dominant };
        let mut s_off = 0.0;
        for q in 0..k {
            let (a0, a1) = (ni.a + d * q as f64 / k as f64, ni.a + d * (q + 1) as f64 / k as f64);
            let p0 = if q == 0 { ea } else { (a0.cos() * rad_at(k, q), a0.sin() * rad_at(k, q)) };
            let p1 = if q + 1 == k { eb } else { (a1.cos() * rad_at(k, q + 1), a1.sin() * rad_at(k, q + 1)) };
            let broken = unit(seed ^ q as u64, 3) < 0.12;
            let fl = Filament::new(p0, p1, seed ^ ((q as u64) << 32), slack, now * 0.5, broken, wave).umbilical();
            let reach = ((upto * k as f64) - q as f64).clamp(0.0, 1.0);
            if reach > 0.0 {
                quads += filament_drawn(scr, to_screen, &fl, width, reach, &beads, s_off, src, pos, col);
            }
            s_off += fl.len;
            // The junction yoke it hangs from.
            if q + 1 < k && reach >= 1.0 {
                let js = seed ^ q as u64;
                let cx = Ctx { tier: src, f: 0.0, fill_all, now, boost: 0 };
                quads += draw_pic(scr, to_screen, p1, (a1.cos(), a1.sin()), &yoke(js, 2).pic, &cx, js, inp, 14.0, &same, pos, col);
            }
        }
    }
    // The relays' yokes over the umbilicals: an Accumulator's with its pump, a budded one with a
    // nest now and then.
    for nd in nodes.iter().skip(1) {
        if nd.show < 1.0 && nd.kind != 1 {
            continue;
        }
        let hp = nd.to_w((0.0, 0.0));
        if !on_screen(scr, to_screen(hp.0, hp.1), 80.0 / scr.mpp as f32 + 8.0) {
            continue;
        }
        let y = yoke(nd.seed, nd.size());
        let cx = Ctx { tier: nd.tier, f: nd.burn, fill_all, now, boost: 0 };
        if nd.kind == 1 {
            // Its pump, squeezing once per bolus sent (0.3 s in, 0.7 s back).
            let t = phase.rem_euclid(BOLUS_GAP) / 160.0;
            let c = if nd.burn <= 0.0 { 0.0 } else if t < 0.3 { t / 0.3 } else if t < 1.0 { 1.0 - (t - 0.3) / 0.7 } else { 0.0 };
            let sq = (c * 5.0).round() as i32;
            let eye = y.eyes.get(y.eyes.len() / 2).copied().unwrap_or((0.0, -4.0));
            let hang = (eye.0, eye.1 - 6.0 - 4.0 * unit(nd.seed, 80));
            let fl = Filament::new(nd.to_w(eye), nd.to_w(hang), nd.seed ^ 81, 0.02, now, false, 0.5).plain();
            quads += filament_drawn(scr, to_screen, &fl, 1.6, 1.0, &[], 0.0, 0, pos, col);
            quads += draw_pic(scr, to_screen, nd.to_w(hang), nd.up(), &pump(nd.seed, sq), &cx, nd.seed, inp, 30.0, &same, pos, col);
            if nd.burn > 0.05 && nd.tier < 4 {
                let lc = pal(nd.tier, 3);
                let p = nd.to_w((hang.0, hang.1 - 8.0));
                crate::fx::emit(p.0, p.1, 24.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.3 * nd.burn);
            }
        } else if nd.seed % 2 == 0 {
            let side = (nd.seed / 2 % 2) as usize;
            let ncx = Ctx { tier: nd.tier, f: fill_all, fill_all, now, boost: 0 };
            quads += draw_nest(scr, to_screen, nd, y.leads[side], (if side == 0 { -28.0 } else { 28.0 }, -18.0), nd.seed ^ 0x77, &ncx, inp, pos, col);
        }
        let wcx = Ctx { f: fill_all, ..cx };
        quads += draw_pic(scr, to_screen, hp, nd.up(), &y.pic, &wcx, nd.seed, inp, 24.0, &same, pos, col);
    }
    quads
}

/// A nest hung from a yoke's point `from` (local m) by a petiole leaving sideways then elbowing
/// down to the comb at `at`; its cells open by the store's fill (all by 0.3, one at 0).
#[allow(clippy::too_many_arguments)]
fn draw_nest(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, nd: &Node, from: (f64, f64), at: (f64, f64), seed: u64, cx: &Ctx, inp: &Inputs, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let p = nd.to_w(at);
    if !on_screen(scr, to_screen(p.0, p.1), 60.0 / scr.mpp as f32 + 8.0) {
        return 0;
    }
    let now = inp.now;
    let elbow = (at.0, from.1 - 2.0);
    let sway = 0.8 * (now * 0.35 + unit(seed, 2) * TAU).sin();
    let top = (at.0 + sway, at.1 + 6.0);
    let f1 = Filament::new(nd.to_w(from), nd.to_w(elbow), seed ^ 1, 0.05, now, false, 1.0).plain();
    let f2 = Filament::new(nd.to_w(elbow), nd.to_w(top), seed ^ 2, 0.02, now, false, 1.0).plain();
    let mut q = filament_drawn(scr, to_screen, &f1, 1.6, 1.0, &[], 0.0, 0, pos, col);
    q += filament_drawn(scr, to_screen, &f2, 1.6, 1.0, &[], 0.0, 0, pos, col);
    let cells = comb_cells(seed);
    let open = ((cells as f32 * (cx.fill_all / 0.3).min(1.0)).ceil() as usize).max(1);
    q += draw_pic(scr, to_screen, nd.to_w(top), nd.up(), &comb(seed, open), cx, seed, inp, 30.0, &same, pos, col);
    q
}

fn wrap(d: f64) -> f64 {
    (d + PI).rem_euclid(TAU) - PI
}

fn ang_dist(a: f64, b: f64) -> f64 {
    wrap(a - b).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filaments_repeat_by_seed_sag_toward_the_planet_and_break_only_when_told() {
        let (p0, p1) = ((-500.0, 30_000.0), (500.0, 30_000.0));
        let f = Filament::new(p0, p1, 5, 0.05, 0.0, false, 1e9).pts(1.0, 0.0, 1.0);
        let g = Filament::new(p0, p1, 5, 0.05, 0.0, false, 1e9).pts(1.0, 0.0, 1.0);
        assert_eq!(f.len(), g.len());
        let mid = f.iter().filter(|p| p.1 != 2).min_by(|a, b| (a.0 .0).abs().partial_cmp(&(b.0 .0).abs()).unwrap()).unwrap();
        assert!(mid.0 .1 < 30_000.0 - 20.0, "it sags toward the body's centre: {:.0}", mid.0 .1);
        // (Never bowing away, whatever slack it is given.)
        let up = Filament::new(p0, p1, 5, -0.05, 0.0, false, 0.0).at(0.5);
        assert!(up.1 <= 30_000.0 + 1e-6, "a strand can't bow away from the planet: {:.1}", up.1);
        let main = |f: &[Pt]| f.iter().filter(|p| p.1 != 2).count();
        assert!(f.iter().any(|p| p.2 > 1.0) && f.iter().any(|p| p.2 < 0.9), "its thickness varies");
        let broken = Filament::new(p0, p1, 5, 0.05, 0.0, true, 1e9).pts(1.0, 0.0, 1.0);
        assert!(main(&broken) < main(&f), "a broken one has a gap");
        assert!(f.iter().any(|p| p.1 == 1), "collars along it");
        // A stretch of it is the same points as the whole has there.
        let part = Filament::new(p0, p1, 5, 0.05, 0.0, false, 1e9).pts(1.0, 0.4, 0.6);
        assert!(part.len() < f.len() / 3 && f.iter().any(|p| p.0 == part[0].0), "a stretch is a slice of the whole");
    }

    #[test]
    fn a_sac_squats_as_it_fills_its_ribs_show_empty_and_nothing_jumps() {
        let (e, he) = sac(7, 110, 0);
        let (f, hf) = sac(7, 110, FILL_STATES - 1);
        let w = |p: &Pic| p.cells.iter().map(|c| c.0).max().unwrap() - p.cells.iter().map(|c| c.0).min().unwrap();
        // Long and thin empty, shorter and far wider full (the gauge reads by shape).
        assert!(he > hf + 15.0, "the tip rises as it fills: {he} against {hf}");
        assert!(w(&f) > 2 * w(&e), "it swells: {} against {}", w(&f), w(&e));
        let metal = |p: &Pic| p.cells.iter().filter(|c| matches!(c.2, C::M(..))).count() as f64 / p.cells.len() as f64;
        // (Mostly machine at rest: a loose guide, Benjamin 20 Dec.)
        assert!(metal(&e) > 0.5, "empty, mostly machine: {:.2}", metal(&e));
        // Its outline changes a little from one fill state to the next, never a jump.
        for i in 1..FILL_STATES {
            let (a, b) = (sac(7, 110, i - 1), sac(7, 110, i));
            assert!((w(&a.0) - w(&b.0)).abs() <= 3 && (a.1 - b.1).abs() <= 2.0, "fill {} to {}", i - 1, i);
        }
        // Saturated colour stays under half of a full sac (the director's bunting check).
        // (A dithered cell counts as half of each of its two steps.)
        let is_sat = |rgb: [f32; 3]| {
            let (mx, mn) = (rgb.iter().cloned().fold(0.0, f32::max), rgb.iter().cloned().fold(1.0, f32::min));
            mx > 0.0 && (mx - mn) / mx > 0.5
        };
        let sat: f64 = f
            .cells
            .iter()
            .map(|c| match c.2 {
                C::Pal(s) => is_sat(pal(0, s)) as u8 as f64,
                C::Dith(a, b) => 0.5 * (is_sat(pal(0, a)) as u8 as f64 + is_sat(pal(0, b)) as u8 as f64),
                _ => 0.0,
            })
            .sum();
        let share = sat / f.cells.len() as f64;
        assert!(share <= 0.45, "saturated share {share:.2}");
    }

    #[test]
    fn the_mother_grows_by_budding_and_keeps_her_old_sacs() {
        let (a, _) = layout(6);
        let (b, _) = layout(30);
        for k in 0..6 {
            assert_eq!((a[k].column, a[k].depth, a[k].len), (b[k].column, b[k].depth, b[k].len), "sac {k} moved when the colony grew");
        }
        assert!(b[0].len >= 100 && b[29].len < 60, "sizes taper with age: {} .. {}", b[0].len, b[29].len);
    }
}
