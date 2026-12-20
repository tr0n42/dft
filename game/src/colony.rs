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
//! It is a hanging network, not a rigid body (Benjamin, on the first prototype: "sacs with
//! distribution nodes on the end with procgen filaments between the sacs and other functional
//! equipment like nests and distribution centers"):
//! - **Distribution centres**: an armoured hub over the mother swarm's middle, and one over each
//!   Accumulator (the relays), more over far reaches of the swarm.
//! - **Sacs**: pods hung from the network by filaments, a machine node at the top (where it is
//!   fed) and a distribution node at its tip (where the next hangs from). Capacity is how many
//!   there are; fill is how swollen they are (plates parting into islands) or how slack. The
//!   colony grows by budding a new sac from an existing node. Each sac holds one density, its
//!   Accumulator tier's palette.
//! - **Nests**: hatcheries hung beside each centre, their pores lit in the swarm's colour, where
//!   power couriers come from.
//! - **Filaments**: generated connective strands (`filament`), sagging toward the planet and
//!   flexing slowly, knotted, now and then split in two or broken. Between centres they are the
//!   umbilicals, carrying pulses with the flow; they follow the swarm and close into a ring only
//!   when it has covered the planet.

use crate::energy_art::tier_glow;
use crate::machines::{lin, Metal, Raster, Screen};
use bevy::math::Vec2;
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::{Arc, LazyLock, Mutex};

/// Fill pictures baked per sac.
const FILL_STATES: usize = 17;
/// Clear sky between the band's top and the colony's lowest sac (m).
const CLEAR_M: f64 = 60.0;
/// Extra relays bud where the nearest centre along the arc is farther than this (m).
const RELAY_GAP_M: f64 = 4000.0;

fn unit(a: u64, b: u64) -> f64 {
    crate::energy_art::unit(a, b)
}

/// What a baked cell is; coloured when drawn (the density and fill choose its light).
#[derive(Clone, Copy, PartialEq, Debug)]
enum C {
    /// Machine metal at a light step (-1 shadow, 0, 1 lit).
    M(Metal, i8),
    /// The sac's living membrane: 0 its core, 1 its body, 2 its belly.
    Sac(u8),
    /// The black hole's crescent side of a sac.
    Rim,
    /// A lamp in the swarm's colour (nests' pores).
    Lamp,
    /// A light in the density's colour (a centre's core, a node's port).
    Glow,
}

struct Pic {
    cells: Vec<(i16, i16, C)>,
}

/// A sac at fill `f`, hanging down from (0, 0): a machine node at the top where its filament
/// holds it, the sac (slack and narrow empty, round and taut full, armour plates parting into
/// islands), a distribution node at its tip. `len` its size (m).
fn sac_pic(seed: u64, len: i32, f: f32) -> Pic {
    let mut m: HashMap<(i16, i16), C> = HashMap::new();
    let r = |s: u64| unit(seed, s) as f32;
    // The top node: a bone collar over an armoured cap.
    let nw = (len as f32 * 0.22).max(4.0) as i32;
    for y in -5..=0 {
        let w = if y >= -1 { nw / 2 + 1 } else { nw / 2 + 2 - (y + 5) / 3 };
        for x in -w..=w {
            let c = if y == 0 {
                C::M(Metal::Light, 1)
            } else if y >= -1 {
                C::M(Metal::Bone, 0)
            } else if x.abs() == w {
                C::M(Metal::Armour, -1)
            } else {
                C::M(Metal::Armour, if x < 0 { 1 } else { 0 })
            };
            m.insert((x as i16, y as i16), c);
        }
    }
    // The sac.
    let girth = 0.42 + 0.58 * f;
    let sw = (len as f32 * 0.62) * girth;
    let depth = len as f32 * (0.55 + 0.35 * f);
    let top = -5.0;
    let off = (r(3) - 0.5) * 2.0;
    let core = (off + (r(4) - 0.5) * sw * 0.3, top - depth * 0.3);
    let core_r = sw * 0.2;
    let bottom = (top - depth).floor() as i32;
    for y in bottom..top as i32 {
        let t = (top - y as f32) / depth;
        // Slack it hangs as a wrinkled drape narrowing to its tip; full, round and taut; between,
        // the one blending into the other (never a switch: the art critic, 20 Dec, "nothing pops").
        let oval = {
            let p = (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0).sqrt();
            if t < 0.12 { p.max(0.3) * (0.4 + 5.0 * t) } else { p }
        };
        let drape = (0.55 + 0.45 * (1.0 - t)) * (1.0 - 0.7 * t * t) * (0.85 + 0.15 * ((y as f32) * 1.3 + 7.0 * r(5)).sin());
        let k = ((f - 0.25) / 0.4).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let prof = drape + (oval - drape) * k;
        let hw = (sw * 0.5 * prof).max(0.0);
        if hw < 0.6 {
            continue;
        }
        let x0 = (off - hw).round() as i32;
        let x1 = (off + hw).round() as i32;
        for x in x0..=x1 {
            let edge = x == x0 || x == x1 || y == bottom;
            // Armour plates fixed on the sac (7 x 5 blocks, rows staggered, each a little off its
            // place): overlapping it empty, parting into islands with membrane between as it
            // swells (the tick's scutes, the honeypot ant's tergites; never random speckle).
            // (Each plate keeps its size, 6 x 4 blocks; the membrane they sit on stretches, so
            // their spacing grows from overlapping to apart: capacity and fill shown apart.)
            let (cw, ch) = (6.0 * (1.0 + 0.9 * f), 4.0 * (1.0 + 0.9 * f));
            let plate_at = |x: i32, y: i32| -> bool {
                let yy = (y as f32 - top) + 400.0 * ch;
                let row = (yy / ch).floor() as i64;
                let xx = (x as f32 - off) + 400.0 * cw + if row % 2 == 0 { 0.0 } else { cw * 0.5 };
                let colm = (xx / cw).floor() as i64;
                let h = seed ^ ((colm as u64) << 20) ^ row as u64;
                let jx = (unit(h, 11) as f32 - 0.5) * (cw - 6.0).max(0.0);
                let (ix, iy) = (xx - colm as f32 * cw - jx, yy - row as f32 * ch);
                (0.0..6.0).contains(&ix) && (0.0..4.0).contains(&iy) && unit(h, 12) < 0.93
            };
            let pl = plate_at(x, y);
            let lip = pl && !plate_at(x, y + 1);
            let c = if edge {
                C::M(Metal::Sinew, 0)
            } else if pl {
                C::M(if lip { Metal::Light } else { Metal::Armour }, if lip { 1 } else { 0 })
            } else {
                let dc = ((x as f32 - core.0).powi(2) + (y as f32 - core.1).powi(2)).sqrt();
                let wob = 0.8 + 0.4 * unit(seed ^ (((x + 400) as u64 / 3) << 8) ^ ((y + 400) as u64 / 3), 13) as f32;
                if dc < core_r * wob && f > 0.2 {
                    C::Sac(0)
                } else if (y as f32) < top - depth + 3.0 {
                    C::Sac(2)
                } else {
                    C::Sac(1)
                }
            };
            let c = if !edge && x <= x0 + ((x1 - x0) / 6).max(1) && matches!(c, C::Sac(_)) { C::Rim } else { c };
            m.insert((x as i16, y as i16), c);
        }
    }
    // The distribution node at its tip: a bone ring round a port in its density's light.
    let tip = bottom - 1;
    let tx = off.round() as i32;
    for y in tip - 3..=tip {
        for x in tx - 3..=tx + 3 {
            let ring = (x - tx).abs() == 3 || y == tip - 3 || y == tip;
            let c = if !ring && (x - tx).abs() <= 1 { C::Glow } else { C::M(Metal::Bone, if y == tip { 1 } else { 0 }) };
            m.insert((x as i16, y as i16), c);
        }
    }
    Pic { cells: m.into_iter().map(|((x, y), c)| (x, y, c)).collect() }
}

/// A sac's picture at fill state `fi`, baked when first needed (one at a time, and only for
/// sacs in view: the performance critic, 20 Dec), and where its tip is (blocks under its top).
fn sac(seed: u64, len: i32, fi: usize) -> (Arc<Pic>, f32) {
    static CACHE: LazyLock<Mutex<HashMap<(u64, i32, usize), (Arc<Pic>, f32)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    CACHE
        .lock()
        .unwrap()
        .entry((seed, len, fi))
        .or_insert_with(|| {
            let p = sac_pic(seed, len, fi as f32 / (FILL_STATES - 1) as f32);
            let tip = -(p.cells.iter().map(|c| c.1).min().unwrap_or(0) as f32);
            (Arc::new(p), tip)
        })
        .clone()
}

/// A distribution centre: an armoured hub, spokes and ports round a core lit in its density's
/// colour, `r` blocks across its middle.
fn centre_pic(seed: u64, r: i32) -> Pic {
    let mut cells = Vec::new();
    let spokes = 5 + (3.0 * unit(seed, 1)) as i32;
    let ph = unit(seed, 2) * TAU;
    for y in -r - 3..=r + 3 {
        for x in -r - 3..=r + 3 {
            let d = ((x * x + y * y) as f64).sqrt();
            let a = (y as f64).atan2(x as f64) + ph;
            let spoke = ((a * spokes as f64 / TAU).rem_euclid(1.0) - 0.5).abs() < 0.12;
            let c = if d < r as f64 * 0.35 {
                Some(C::Glow)
            } else if d < r as f64 * 0.5 {
                Some(C::M(Metal::Bone, 0))
            } else if d < r as f64 - 1.0 {
                Some(if spoke { C::M(Metal::Strut, 0) } else { C::M(Metal::Armour, if y > 0 { 1 } else { -1 }) })
            } else if d < r as f64 + 0.5 {
                Some(C::M(Metal::Light, if y >= 0 { 1 } else { 0 }))
            } else if spoke && d < r as f64 + 3.0 {
                // Ports standing out round its rim.
                Some(C::M(Metal::Bone, 0))
            } else {
                None
            };
            if let Some(c) = c {
                cells.push((x as i16, y as i16, c));
            }
        }
    }
    Pic { cells }
}

/// A nest: a hatchery hung from its centre, a ribbed armour hive with pores lit in the swarm's
/// colour where couriers come out.
fn nest_pic(seed: u64) -> Pic {
    let mut cells = Vec::new();
    let (w, h) = (9 + (4.0 * unit(seed, 1)) as i32, 7 + (3.0 * unit(seed, 2)) as i32);
    let pores = 3 + (3.0 * unit(seed, 3)) as i32;
    for y in -h..=0 {
        let t = -y as f32 / h as f32;
        let hw = (w as f32 * (1.0 - (2.0 * t - 1.0).powi(2) * 0.6)).round() as i32;
        for x in -hw..=hw {
            let rib = (x + 400) % 4 == 0;
            let pore = y == -h + 1 && (x + w) % ((2 * w) / pores).max(2) == 1;
            let c = if pore {
                C::Lamp
            } else if y == 0 {
                C::M(Metal::Bone, 1)
            } else if x.abs() == hw {
                C::M(Metal::Armour, -1)
            } else if rib {
                C::M(Metal::Strut, 0)
            } else {
                C::M(Metal::Armour, if x < 0 { 1 } else { 0 })
            };
            cells.push((x as i16, y as i16, c));
        }
    }
    Pic { cells }
}

fn cached(kind: u8, seed: u64, size: i32) -> Arc<Pic> {
    static CACHE: LazyLock<Mutex<HashMap<(u8, u64, i32), Arc<Pic>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    CACHE.lock().unwrap().entry((kind, seed, size)).or_insert_with(|| Arc::new(if kind == 0 { centre_pic(seed, size) } else { nest_pic(seed) })).clone()
}

/// A filament from `p0` to `p1` (world metres), generated from `seed` (Benjamin, 20 Dec: "a
/// system much like normal ships to allow us procedural generation of all connective
/// objects"). A pure function of where along it (u, 0 to 1) and game time: its path sags toward
/// the body's centre by `slack` of its length (a flexible strand only sags: the accuracy critic,
/// 20 Dec), waves and flexes slowly, pinned at its ends; knots at uneven places; now and then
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
    split: Option<(f64, f64)>,
    gap: Option<(f64, f64)>,
    seed: u64,
}

/// A point of a filament: where, its kind (0 strand, 1 knot, 2 the second strand), its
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
            split: if r(7) < 0.5 { Some((0.15 + 0.5 * r(8), 0.08 + 0.12 * r(9))) } else { None },
            gap: if broken { Some((0.35 + 0.3 * r(10), 0.04 + 0.08 * r(11))) } else { None },
            seed,
        }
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
            // Knots at uneven places along it (each gap stretched or shrunk by its own draw).
            let ki = (s / self.knot_gap).floor();
            let kat = (ki + 0.5 + 0.8 * (unit(self.seed ^ ki as u64, 14) - 0.5)) * self.knot_gap;
            let knot = (s - kat).abs() < step * 0.75 && u > 0.03 && u < 0.97 && unit(self.seed ^ ki as u64, 15) < 0.7;
            // Its thickness swelling and thinning along it, fuller at its ends where it is held.
            let th = (0.75 + 0.25 * (s / 37.0 + self.ph.2).sin() + 0.15 * (s / 11.0 + self.ph.3).sin()) as f32 + 0.5 * (1.0 - pin as f32).powi(4);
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

/// The light colour (0-1) of a density, at palette depth q (0 hottest).
fn density_rgb(tier: u8, q: f64) -> [f32; 3] {
    if tier >= 4 {
        // The black hole's contents: darker than the sky.
        return [0.03, 0.03, 0.05];
    }
    tier_glow(tier, q)
}

/// The colour of a baked cell, for density `tier` at fill `f`; `g` the block's grain.
fn colour(c: C, tier: u8, f: f32, g: f32, inp: &Inputs) -> [f32; 3] {
    match c {
        C::M(m, s) => m.lit(g, s as i32),
        C::Sac(layer) => {
            if f < 0.03 {
                // Empty: slack membrane, dim, still clear of space.
                return Metal::Sinew.lit(g, -1);
            }
            // (Three steps of its own palette, a bright core, a body a step down, a dark belly,
            // each block a little off its step by its grain; the body dimmed so saturated colour
            // stays under half the creature: the director's bunting check.)
            let (q, dim) = match layer {
                0 => (0.3, 1.0),
                1 => (0.55, 0.62),
                _ => (0.75, 0.5),
            };
            let q = q + (g as f64 - 0.5) * 0.12;
            let k = (0.6 + 0.4 * f) * dim;
            density_rgb(tier, q).map(|x| x * k)
        }
        C::Rim => {
            if tier >= 4 && f > 0.03 {
                crate::look::ION.at(0.35)
            } else {
                colour(C::Sac(1), tier, f, g, inp)
            }
        }
        C::Lamp => {
            if f > 0.05 {
                [inp.lc[0] * inp.lamp, inp.lc[1] * inp.lamp, inp.lc[2] * inp.lamp]
            } else {
                Metal::Dark.lit(g, -1)
            }
        }
        C::Glow => {
            if f > 0.03 {
                if tier >= 4 { crate::look::ION.at(0.3) } else { density_rgb(tier, 0.25) }
            } else {
                Metal::Dark.lit(g, 0)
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

/// Draw a baked picture at world point `w`, its +y along world direction `up`; `reach` its size
/// (m) for the cull.
#[allow(clippy::too_many_arguments)]
fn draw_pic(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, w: (f64, f64), up: (f64, f64), pic: &Pic, tier: u8, f: f32, seed: u64, inp: &Inputs, reach: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let p = to_screen(w.0, w.1);
    if !on_screen(scr, p, reach / scr.mpp as f32 + 4.0) {
        return 0;
    }
    let ang = (up.1.atan2(up.0) - FRAC_PI_2) as f32;
    let mut ras = Raster::new(scr, p, ang);
    // (Each block at its exact middle, nearest wins: a turning picture keeps its blocks rather
    // than flickering, the 20 Dec shimmer fix.)
    for &(x, y, c) in &pic.cells {
        ras.put_at(x as f32 + 0.5, y as f32 + 0.5, lin(colour(c, tier, f, grain(x, y, seed), inp)));
    }
    ras.flush(pos, col)
}

/// Draw a filament's points `width` m thick: an armoured sheath lit on one side over sinew,
/// knots of bone; within a bead's reach (`beads`: metres along it, plus `s_off` for this piece)
/// it swells and lights in `tier`'s colour.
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
            // Its direction here, for the sheath's width across it.
            let (a, b) = (pts[k.saturating_sub(1)].0, pts[(k + 1).min(pts.len() - 1)].0);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let dl = dx.hypot(dy).max(1e-6);
            let (nx, ny) = (-dy / dl, dx / dl);
            let bead = beads.iter().map(|&bd| ((s + s_off - bd).abs() / (width as f64 * 1.5)).min(1.0)).fold(1.0, f64::min);
            let lit = kind != 2 && bead < 1.0;
            let swell = if lit { (1.0 - bead as f32) * 0.6 } else { 0.0 };
            let w = if kind == 1 { width * th + 2.0 } else if kind == 2 { (width * 0.5).max(1.0) } else { (width * (th + swell)).max(1.0) }.max(g);
            let n = (w / g).ceil().max(1.0) as i32;
            // (Grain by metres along it, so it holds still as the filament flexes.)
            let gi = ((s / g as f64) as i64).rem_euclid(30000) as i16;
            for j in 0..n {
                let t = (j as f32 + 0.5) / n as f32 - 0.5;
                let (u, v) = ((x - o.0) + nx * t as f64 * w as f64, (y - o.1) + ny * t as f64 * w as f64);
                let gr = grain(gi, j as i16, seed);
                let c = if lit && t.abs() < 0.3 + 0.2 * (1.0 - bead as f32) {
                    let q = 0.2 + 0.4 * bead;
                    if tier >= 4 { crate::look::ION.at(q) } else { density_rgb(tier, q) }
                } else if kind == 1 {
                    Metal::Bone.lit(gr, if t > 0.2 { 1 } else { 0 })
                } else if n > 2 && t > 0.3 {
                    Metal::Armour.lit(gr, 1)
                } else if n > 2 && t < -0.3 {
                    Metal::Sinew.lit(gr, -1)
                } else {
                    Metal::Sinew.lit(gr, 0)
                };
                ras.put_at(u as f32, v as f32, lin(c));
            }
        }
        quads += ras.flush(pos, col);
        i = end;
    }
    quads
}

/// Make and draw the on-screen stretch of a filament.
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

/// One sac of a cluster: where it hangs from (local metres: x along the arc, y up), the way its
/// filament leans (radians off straight down), its filament's length, its size.
#[derive(Clone, Copy)]
struct Hang {
    from: (f64, f64),
    dir: f64,
    fil: f64,
    len: i32,
    seed: u64,
}

/// A cluster's sacs, budded one by one: each hangs by a filament from the centre or from an
/// earlier sac's tip node, leaning a little off its parent's way; fixed by `seed` and its index,
/// so a growing colony keeps its old sacs where they were.
fn cluster(seed: u64, n: usize, big: f64) -> Vec<Hang> {
    let mut out: Vec<Hang> = Vec::with_capacity(n);
    let mut tips: Vec<((f64, f64), f64)> = Vec::new();
    for k in 0..n {
        let h = dft_sim::noise::hash(seed, k as i64, 7, 0xC1A5);
        let r = |s: u64| unit(h, s);
        let len = ((big * (0.45 + 0.55 * (-(k as f64) / 12.0).exp()) * (0.85 + 0.3 * r(1))) as i32).max(18);
        // From the centre for the first few and now and then; else from an earlier sac's tip.
        let from_centre = k < 3 || tips.is_empty() || r(2) < 0.25;
        let (from, base) = if from_centre {
            ((0.0, -6.0), (k as f64 * 0.9 + r(3)).sin() * 0.6)
        } else {
            let p = (r(4) * tips.len() as f64) as usize % tips.len();
            tips[p]
        };
        let dir = (base + (r(5) - 0.5) * 0.7).clamp(-0.7, 0.7);
        let fil = 12.0 + 26.0 * r(6) + if from_centre { 8.0 } else { 0.0 };
        out.push(Hang { from, dir, fil, len, seed: h });
        // Its tip: its filament's way, then straight down its own length (a sac hangs plumb).
        let top = (from.0 + dir.sin() * fil, from.1 - dir.cos() * fil);
        tips.push(((top.0, top.1 - len as f64 * 1.05), dir));
    }
    out
}

/// A cluster's reach in local metres: its lowest point, its left and right.
fn extent(hang: &[Hang]) -> (f64, f64, f64) {
    let (mut lo, mut xl, mut xr) = (-20.0f64, -40.0f64, 40.0f64);
    for h in hang {
        let top = (h.from.0 + h.dir.sin() * h.fil, h.from.1 - h.dir.cos() * h.fil);
        lo = lo.min(top.1 - h.len as f64 * 1.05);
        xl = xl.min(top.0 - h.len as f64 * 0.4);
        xr = xr.max(top.0 + h.len as f64 * 0.4);
    }
    (lo, xl, xr)
}

/// A node of the network: a distribution centre (the mother's, an Accumulator's, one budded over
/// the swarm), or a waypoint knot an umbilical hangs from.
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
    /// Its Accumulator's burn (0 to 1), or the flow through it.
    burn: f32,
}

static FORCED_FILL: LazyLock<Option<f64>> = LazyLock::new(|| std::env::var("DFT_COLONY_FILL").ok().and_then(|v| v.parse::<f64>().ok()));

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
    // their fills together are the store. Relays hold none; they show their Accumulator's
    // output as flow.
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

    // The layout. The mother over the swarm's middle, hung so her lowest sac clears the band.
    let hang = cluster(0xC010, n, 92.0);
    let (lo, xl, xr) = extent(&hang);
    let r0 = top_at(centre, centre).max(1.0);
    let mother_r = top_at(centre + xl / r0, centre + xr / r0) + CLEAR_M - lo;
    let mut nodes = vec![Node { a: centre, r: mother_r, tier: dominant, seed: 0xC010, kind: 0, show: 1.0, burn: fill_all }];
    // A relay over each Accumulator.
    for &(id, a, tier, burn) in &inp.accs {
        let r = top_at(a - 60.0 / r0, a + 60.0 / r0) + CLEAR_M + 30.0;
        nodes.push(Node { a, r, tier, seed: 0xA000 ^ ((id as u64) << 8), kind: 1, show: inside(a).max(0.01), burn });
    }
    // Relays budded over the swarm at places fixed on the planet, only those near the view (and
    // fewer zoomed far out, where they are under a pixel).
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
        let dw = wrap(a - (w0 + w1) * 0.5).abs();
        if dw > (w1 - w0) * 0.5 || at(a).1 <= 0.0 && !whole {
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

    // The mother's sacs, oldest filling first: these full, one swelling, the rest slack. Only
    // when she is near the view.
    let mp = (centre.cos() * mother_r, centre.sin() * mother_r);
    let m_reach = ((xr - xl).max(-lo) + 40.0) as f32;
    if on_screen(scr, to_screen(mp.0, mp.1), m_reach / scr.mpp as f32 + 8.0) {
        let first = n.saturating_sub(inp.built.len());
        let (ux, uy) = (centre.cos(), centre.sin());
        let to_w = |p: (f64, f64)| -> (f64, f64) { ((mother_r + p.1) * ux - p.0 * uy, (mother_r + p.1) * uy + p.0 * ux) };
        for (k, h) in hang.iter().enumerate() {
            // A new sac unfolds over 12 s: its filament reaching out, the sac growing from a bud.
            let g = if k < first { 1.0 } else { ((now - inp.built[k - first]) / 12.0).clamp(0.0, 1.0) };
            if g <= 0.0 {
                continue;
            }
            let f = (held - k as f64).clamp(0.0, 1.0) as f32;
            // A slow sideways drift, the sac swinging on its filament.
            let sway = 2.5 * (now * 0.21 + k as f64 * 1.3).sin();
            let fil = h.fil * g.min(0.5) * 2.0;
            let top = (h.from.0 + h.dir.sin() * fil + sway, h.from.1 - h.dir.cos() * fil);
            let (p0, p1) = (to_w(h.from), to_w(top));
            let fl = Filament::new(p0, p1, h.seed, 0.06, now, false, 3.0);
            quads += filament_drawn(scr, to_screen, &fl, 2.2, 1.0, &[], 0.0, 0, pos, col);
            let gs = ((g - 0.2) / 0.8).clamp(0.0, 1.0);
            if gs <= 0.0 {
                continue;
            }
            let len = ((h.len as f64 * (0.15 + 0.85 * gs)).round() as i32).max(6);
            let fi = ((f * (FILL_STATES - 1) as f32).round() as usize).min(FILL_STATES - 1);
            let (pic, tip) = sac(h.seed, len, fi);
            let up = (p1.0 / p1.0.hypot(p1.1), p1.1 / p1.0.hypot(p1.1));
            let tier = tier_at(k, n);
            quads += draw_pic(scr, to_screen, p1, up, &pic, tier, f, h.seed, inp, tip, pos, col);
            // Its light on what is near it.
            if f > 0.2 && tier < 4 {
                let lc = density_rgb(tier, 0.3);
                crate::fx::emit(p1.0 - up.0 * len as f64 * 0.5, p1.1 - up.1 * len as f64 * 0.5, len as f64 * 1.2, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.35 * f);
            }
        }
        quads += draw_hub(scr, to_screen, &nodes[0], 1 + n / 4, fill_all, inp, pos, col);
    }

    // The umbilicals: from node to node along the arc, a ring only when the swarm is one;
    // sagging, flexing, now and then broken; hung from waypoint knots so a long span clears the
    // band (each span short enough that its chord dips no more than 40 m under its ends).
    let mut ord: Vec<(f64, usize)> = nodes.iter().enumerate().map(|(i, c)| (wrap(c.a - centre), i)).collect();
    ord.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    let mut pairs: Vec<(usize, usize)> = ord.windows(2).map(|w| (w[0].1, w[1].1)).collect();
    if whole && ord.len() > 2 {
        pairs.push((ord[ord.len() - 1].1, ord[0].1));
    }
    // (Pulses run toward the mother, carrying the Accumulators' output in; their phase is
    // summed over time so a change of pace never jumps them: the cinematic critic, 20 Dec.)
    let flow = (inp.made / (seg_e / 30.0).max(1.0)).clamp(0.0, 1.0);
    let phase = {
        static PH: LazyLock<Mutex<(f64, f64)>> = LazyLock::new(|| Mutex::new((0.0, 0.0)));
        let mut ph = PH.lock().unwrap();
        let dt = (now - ph.0).clamp(0.0, 0.25);
        ph.1 += dt * (120.0 + 180.0 * flow);
        ph.0 = now;
        ph.1
    };
    const BEAD_GAP: f64 = 420.0;
    for &(i, j) in &pairs {
        // (From the far end toward the mother.)
        let (i, j) = if ang_dist(nodes[i].a, centre) >= ang_dist(nodes[j].a, centre) { (i, j) } else { (j, i) };
        let (ni, nj) = (nodes[i], nodes[j]);
        let d = wrap(nj.a - ni.a);
        let mid = ni.a + d * 0.5;
        if !whole && at(mid).1 <= 0.0 {
            continue;
        }
        // It reaches out from the older end as the newer grows in.
        let upto = ni.show.min(nj.show);
        if upto <= 0.0 {
            continue;
        }
        let rm = (ni.r + nj.r) * 0.5;
        let lmax = (8.0 * rm * 40.0).sqrt().max(200.0);
        let k = ((d.abs() * rm / lmax).ceil() as usize).clamp(1, 64);
        let seed = dft_sim::noise::hash(ni.seed.min(nj.seed), nj.seed.max(ni.seed) as i64, 0, 0x11B);
        let width = 2.4 + 2.2 * flow as f32;
        let src = if ni.kind == 1 { ni.tier } else { dominant };
        // Each piece from waypoint to waypoint, each waypoint high enough for both its pieces.
        let piece_l = d.abs() * rm / k as f64;
        let margin = piece_l * piece_l / (8.0 * rm) + 0.012 * piece_l + 20.0 * 1.6;
        let pt = |q: usize| -> (f64, f64, f64) {
            let a = ni.a + d * q as f64 / k as f64;
            let lerp = ni.r + (nj.r - ni.r) * q as f64 / k as f64;
            let r = if q == 0 || q == k {
                lerp
            } else {
                let w = d.abs() / k as f64;
                lerp.max(top_at(a - w, a + w) + 25.0 + margin)
            };
            (a, r, 0.0)
        };
        let mut s_off = 0.0;
        let total = d.abs() * rm;
        let beads: Vec<f64> = if burning > 0.0 || inp.made > 0.0 {
            let mut b = phase.rem_euclid(BEAD_GAP);
            let mut v = Vec::new();
            while b < total {
                v.push(b);
                b += BEAD_GAP;
            }
            v
        } else {
            Vec::new()
        };
        for q in 0..k {
            let (a0, ra, _) = pt(q);
            let (a1, rb, _) = pt(q + 1);
            let p0 = (a0.cos() * ra, a0.sin() * ra);
            let p1 = (a1.cos() * rb, a1.sin() * rb);
            let broken = unit(seed ^ q as u64, 3) < 0.15;
            let fl = Filament::new(p0, p1, seed ^ ((q as u64) << 32), 0.012, now * 0.5, broken, 20.0);
            let reach = ((upto * k as f64) - q as f64).clamp(0.0, 1.0);
            if reach > 0.0 {
                quads += filament_drawn(scr, to_screen, &fl, width, reach, &beads, s_off, src, pos, col);
            }
            s_off += fl.len;
            // The waypoint knot it hangs from.
            if q + 1 < k && reach >= 1.0 {
                quads += draw_pic(scr, to_screen, p1, (a1.cos(), a1.sin()), &cached(0, seed ^ q as u64, 3), src, flow as f32, seed ^ q as u64, inp, 8.0, pos, col);
            }
        }
    }
    // The relays' hubs and nests over the umbilicals.
    for nd in nodes.iter().skip(1) {
        if nd.show >= 1.0 || nd.kind == 1 {
            quads += draw_hub(scr, to_screen, nd, if nd.kind == 1 || nd.seed % 2 == 0 { 1 } else { 0 }, if nd.kind == 1 { nd.burn } else { flow as f32 }, inp, pos, col);
        }
    }
    quads
}

/// A distribution centre at its node, with its nests hung either side on short filaments; its
/// core lit by `f` (the mother's fill, a relay's burn or the flow through it).
#[allow(clippy::too_many_arguments)]
fn draw_hub(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, nd: &Node, nests: usize, f: f32, inp: &Inputs, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let (ux, uy) = (nd.a.cos(), nd.a.sin());
    let hp = (ux * nd.r, uy * nd.r);
    if !on_screen(scr, to_screen(hp.0, hp.1), 200.0 / scr.mpp as f32 + 8.0) {
        return 0;
    }
    let to_w = |p: (f64, f64)| -> (f64, f64) { ((nd.r + p.1) * ux - p.0 * uy, (nd.r + p.1) * uy + p.0 * ux) };
    let mut quads = 0;
    let now = inp.now;
    for j in 0..nests {
        let side = if j % 2 == 0 { 1.0 } else { -1.0 };
        let dx = side * (22.0 + 14.0 * (j / 2) as f64 + 8.0 * unit(nd.seed, 40 + j as u64));
        let p = (dx, -8.0 - 6.0 * unit(nd.seed, 50 + j as u64) + 1.5 * (now * 0.4 + j as f64).sin());
        let fl = Filament::new(to_w((side * 6.0, -2.0)), to_w(p), nd.seed ^ (j as u64 + 99), 0.1, now, false, 2.0);
        quads += filament_drawn(scr, to_screen, &fl, 1.8, 1.0, &[], 0.0, 0, pos, col);
        let pic = cached(1, nd.seed ^ (j as u64 * 77), 0);
        quads += draw_pic(scr, to_screen, to_w(p), (ux, uy), &pic, nd.tier, inp.lamp.max(0.06), nd.seed ^ j as u64, inp, 14.0, pos, col);
    }
    let pic = cached(0, nd.seed, if nd.kind == 0 { 9 } else { 7 });
    quads += draw_pic(scr, to_screen, hp, (ux, uy), &pic, nd.tier, f.max(0.0), nd.seed, inp, 14.0, pos, col);
    quads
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
        assert!(f.iter().any(|p| p.2 > 1.0) && f.iter().any(|p| p.2 < 0.8), "its thickness varies");
        let broken = Filament::new(p0, p1, 5, 0.05, 0.0, true, 1e9).pts(1.0, 0.0, 1.0);
        assert!(main(&broken) < main(&f), "a broken one has a gap");
        assert!(f.iter().any(|p| p.1 == 1), "knots along it");
        // A stretch of it is the same points as the whole has there.
        let part = Filament::new(p0, p1, 5, 0.05, 0.0, false, 1e9).pts(1.0, 0.4, 0.6);
        assert!(part.len() < f.len() / 3 && f.iter().any(|p| p.0 == part[0].0), "a stretch is a slice of the whole");
    }

    #[test]
    fn a_sac_swells_as_it_fills_with_its_plates_kept_and_is_mostly_machine_empty() {
        let mem = |p: &Pic| p.cells.iter().filter(|c| matches!(c.2, C::Sac(_) | C::Rim)).count();
        let (e, f) = (sac(7, 60, 0).0, sac(7, 60, FILL_STATES - 1).0);
        assert!(mem(&f) > 3 * mem(&e).max(1), "the full sac shows far more membrane: {} against {}", mem(&f), mem(&e));
        let metal = |p: &Pic| p.cells.iter().filter(|c| matches!(c.2, C::M(..))).count() as f64 / p.cells.len() as f64;
        // (About three quarters machine at rest: a loose guide, Benjamin 20 Dec.)
        assert!(metal(&e) > 0.6, "empty, mostly machine: {:.2}", metal(&e));
        // Its outline changes a little from one fill state to the next, never a jump.
        let w = |p: &Pic| p.cells.iter().map(|c| c.0).max().unwrap() - p.cells.iter().map(|c| c.0).min().unwrap();
        for i in 1..FILL_STATES {
            let (a, b) = (w(&sac(7, 60, i - 1).0), w(&sac(7, 60, i).0));
            assert!((a - b).abs() <= 4, "fill {} to {}: width {a} to {b}", i - 1, i);
        }
    }

    #[test]
    fn a_cluster_grows_by_budding_and_keeps_its_old_sacs() {
        let a = cluster(9, 6, 90.0);
        let b = cluster(9, 12, 90.0);
        for k in 0..6 {
            assert_eq!((a[k].from, a[k].dir, a[k].len), (b[k].from, b[k].dir, b[k].len), "sac {k} moved when the colony grew");
        }
    }
}
