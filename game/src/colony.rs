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
const FILL_STATES: usize = 9;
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
        let prof = if f > 0.45 {
            let p = (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0).sqrt();
            if t < 0.12 { p.max(0.3) * (0.4 + 5.0 * t) } else { p }
        } else {
            // A drape: hanging slack, wrinkled, narrowing to its tip.
            (0.55 + 0.45 * (1.0 - t)) * (1.0 - 0.7 * t * t) * (0.85 + 0.15 * ((y as f32) * 1.3 + 7.0 * r(5)).sin())
        };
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
            let plate_at = |x: i32, y: i32| -> bool {
                let row = (y + 400).div_euclid(5);
                let sx = x + 400 + (row % 2) * 3;
                let colm = sx.div_euclid(7);
                let jx = (2.0 * unit(seed ^ ((colm as u64) << 20) ^ row as u64, 11)) as i32 - 1;
                let (ix, iy) = ((sx - jx).rem_euclid(7), (y + 400).rem_euclid(5));
                let keep = 1.0 - 0.5 * f;
                let (kw, kh) = ((7.0 * keep).round() as i32, (5.0 * keep).round() as i32);
                ix < kw.max(2) && iy < kh.max(2) && unit(seed ^ ((colm as u64) << 20) ^ row as u64, 12) < 0.93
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

/// A sac's pictures at each fill, and where its tip is (blocks under its top).
struct Sac {
    pics: Vec<Pic>,
    tip: Vec<f32>,
}

fn sac(seed: u64, len: i32) -> Arc<Sac> {
    static CACHE: LazyLock<Mutex<HashMap<(u64, i32), Arc<Sac>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    CACHE
        .lock()
        .unwrap()
        .entry((seed, len))
        .or_insert_with(|| {
            let pics: Vec<Pic> = (0..FILL_STATES).map(|i| sac_pic(seed, len, i as f32 / (FILL_STATES - 1) as f32)).collect();
            let tip = pics.iter().map(|p| -(p.cells.iter().map(|c| c.1).min().unwrap_or(0) as f32)).collect();
            Arc::new(Sac { pics, tip })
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
/// objects"): its path sagging toward the body's centre by `slack` of its length (negative:
/// bowing away), waving and flexing slowly with game time `now`, pinned at its ends; knots
/// along it; now and then two strands for a stretch; `broken` a gap in it. Points every `step`
/// m, each 0 (strand), 1 (a knot) or 2 (the second strand).
pub struct Filament {
    pub pts: Vec<((f64, f64), u8, f32)>,
}

pub fn filament(p0: (f64, f64), p1: (f64, f64), seed: u64, slack: f64, now: f64, step: f64, broken: bool) -> Filament {
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let len = dx.hypot(dy).max(1e-6);
    let (tx, ty) = (dx / len, dy / len);
    let mid = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
    let mr = mid.0.hypot(mid.1).max(1.0);
    let down = (-mid.0 / mr, -mid.1 / mr);
    // Its normal, toward the planet.
    let (nx0, ny0) = (-ty, tx);
    let side = if nx0 * down.0 + ny0 * down.1 >= 0.0 { 1.0 } else { -1.0 };
    let (nx, ny) = (nx0 * side, ny0 * side);
    let r = |s: u64| unit(seed, s);
    let (ph1, ph2) = (r(1) * TAU, r(2) * TAU);
    let (w1, w2) = (0.05 + 0.08 * r(3), 0.11 + 0.1 * r(4));
    let wave = len * (0.015 + 0.025 * r(5));
    let knot_gap = 14.0 + 30.0 * r(6);
    let (tp1, tp2) = (r(12) * TAU, r(13) * TAU);
    let split = if r(7) < 0.5 { Some((0.15 + 0.5 * r(8), 0.08 + 0.12 * r(9))) } else { None };
    let gap = if broken { Some((0.35 + 0.3 * r(10), 0.04 + 0.08 * r(11))) } else { None };
    let n = (len / step).ceil().max(2.0) as usize;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let u = i as f64 / n as f64;
        if let Some((g0, gl)) = gap {
            if u > g0 && u < g0 + gl {
                continue;
            }
        }
        let pin = (PI * u).sin();
        let sag = slack * len * 4.0 * u * (1.0 - u);
        let flex = wave * pin * ((2.0 * PI * u + ph1 + now * w1).sin() + 0.5 * (5.0 * PI * u + ph2 - now * w2).sin());
        let o = sag + flex;
        let p = (p0.0 + dx * u + nx * o, p0.1 + dy * u + ny * o);
        let s = u * len;
        // Knots at uneven places along it (each gap stretched or shrunk by its own draw).
        let ki = (s / knot_gap).floor();
        let kat = (ki + 0.5 + 0.8 * (unit(seed ^ ki as u64, 14) - 0.5)) * knot_gap;
        let knot = (s - kat).abs() < step * 0.75 && u > 0.03 && u < 0.97 && unit(seed ^ ki as u64, 15) < 0.7;
        // Its thickness swelling and thinning along it, fuller at its ends where it is held.
        let th = (0.75 + 0.25 * (s / 37.0 + tp1).sin() + 0.15 * (s / 11.0 + tp2).sin()) as f32 + 0.5 * (1.0 - pin as f32).powi(4);
        pts.push((p, if knot { 1 } else { 0 }, th));
        // A second strand for a stretch, bowing apart and back.
        if let Some((s0, sl)) = split {
            if u > s0 && u < s0 + sl {
                let k = ((u - s0) / sl * PI).sin() * len * 0.012 + 1.5;
                pts.push(((p.0 - nx * k, p.1 - ny * k), 2, 0.6));
            }
        }
    }
    Filament { pts }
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
    /// The Accumulators: angle, tier, how hard it burns (0 to 1).
    pub accs: Vec<(f64, u8, f32)>,
    pub now: f64,
    /// The swarm's light colour and lamp level.
    pub lc: [f32; 3],
    pub lamp: f32,
}

/// The light colour (0-1) of a density, at palette depth q (0 hottest).
fn density_rgb(tier: u8, q: f64) -> [f32; 3] {
    if tier >= 4 {
        // The black hole's contents: darker than the sky.
        return [0.03, 0.03, 0.05];
    }
    tier_glow(tier, q)
}

/// The colour of a baked cell, for density `tier` at fill `f`.
fn colour(c: C, tier: u8, f: f32, g: f32, inp: &Inputs) -> [f32; 3] {
    match c {
        C::M(m, s) => m.lit(g, s as i32),
        C::Sac(layer) => {
            if f < 0.03 {
                // Empty: slack membrane, dim, still clear of space.
                return Metal::Sinew.lit(g, -1);
            }
            // (Three steps of its own palette: a bright core, a body a step down, a dark belly;
            // the body dimmed so saturated colour stays under half the creature: the director's
            // bunting check.)
            let (q, dim) = match layer {
                0 => (0.3, 1.0),
                1 => (0.55, 0.72),
                _ => (0.75, 0.6),
            };
            let k = (0.55 + 0.45 * f) * dim;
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
                [0.06, 0.07, 0.07]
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

/// Draw a baked picture at world point `w`, its +y along world direction `up`.
#[allow(clippy::too_many_arguments)]
fn draw_pic(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, w: (f64, f64), up: (f64, f64), pic: &Pic, tier: u8, f: f32, seed: u64, inp: &Inputs, reach: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let p = to_screen(w.0, w.1);
    if !on_screen(scr, p, reach / scr.mpp as f32 + 4.0) {
        return 0;
    }
    let ang = (up.1.atan2(up.0) - FRAC_PI_2) as f32;
    let mut ras = Raster::new(scr, p, ang);
    for &(x, y, c) in &pic.cells {
        ras.put(x as f32, y as f32, lin(colour(c, tier, f, grain(x, y, seed), inp)));
    }
    ras.flush(pos, col)
}

/// Draw a filament `width` m thick: a sheath of armoured cable over sinew, knots of bone; pulses
/// (`beads`: metres along it) lit in `tier`'s colour.
#[allow(clippy::too_many_arguments)]
fn draw_filament(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, fil: &Filament, width: f32, beads: &[f64], step: f64, tier: u8, seed: u64, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let mut quads = 0;
    let chunk = 96usize;
    let mut along = 0.0;
    let mut i = 0;
    while i < fil.pts.len() {
        let end = (i + chunk).min(fil.pts.len());
        let o = fil.pts[i].0;
        let po = to_screen(o.0, o.1);
        let reach = (chunk as f64 * step * 1.3 / scr.mpp) as f32 + width;
        if !on_screen(scr, po, reach) {
            along += fil.pts[i..end].iter().filter(|p| p.1 != 2).count() as f64 * step;
            i = end;
            continue;
        }
        let mut ras = Raster::new(scr, po, 0.0);
        for k in i..end {
            let ((x, y), kind, th) = fil.pts[k];
            if kind != 2 {
                along += step;
            }
            // Its direction here, for the sheath's width across it.
            let (a, b) = (fil.pts[k.saturating_sub(1)].0, fil.pts[(k + 1).min(fil.pts.len() - 1)].0);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let dl = dx.hypot(dy).max(1e-6);
            let (nx, ny) = (-dy / dl, dx / dl);
            let lit = kind != 2 && beads.iter().any(|&bd| (along - bd).abs() < width as f64 * 0.9);
            let w = if kind == 1 { width * th + 2.0 } else if kind == 2 { (width * 0.5).max(1.0) } else if lit { width * th + 1.2 } else { (width * th).max(1.0) };
            let n = (w / ras.grid()).ceil().max(1.0) as i32;
            for j in 0..n {
                let t = (j as f32 + 0.5) / n as f32 - 0.5;
                let (u, v) = ((x - o.0) + nx * t as f64 * w as f64, (y - o.1) + ny * t as f64 * w as f64);
                let c = if lit && t.abs() < 0.3 {
                    if tier >= 4 { crate::look::ION.at(0.3) } else { density_rgb(tier, 0.25) }
                } else if kind == 1 {
                    Metal::Bone.lit(0.5, if t > 0.2 { 1 } else { 0 })
                } else if n > 2 && t > 0.3 {
                    // (Its lit side: armoured sheath catching the light.)
                    Metal::Armour.lit(grain(k as i16, j as i16, seed), 1)
                } else if n > 2 && t < -0.3 {
                    Metal::Sinew.lit(grain(k as i16, j as i16, seed), -1)
                } else {
                    Metal::Sinew.lit(grain(k as i16, j as i16, seed), 0)
                };
                ras.put_at(u as f32, v as f32, lin(c));
            }
        }
        quads += ras.flush(pos, col);
        i = end;
    }
    quads
}

/// One sac of a cluster: where it hangs from (local metres: x along the arc, y up), the way it
/// hangs (radians off straight down), its filament's length, its size.
#[derive(Clone, Copy)]
struct Hang {
    from: (f64, f64),
    dir: f64,
    fil: f64,
    len: i32,
    seed: u64,
}

/// A cluster's sacs, budded one by one: each hangs by a filament from the centre or from an
/// earlier sac's tip, leaning a little off its parent's way; fixed by `seed` and its index, so
/// a growing colony keeps its old sacs where they were.
fn cluster(seed: u64, n: usize, big: f64) -> Vec<Hang> {
    let mut out: Vec<Hang> = Vec::with_capacity(n);
    let mut tips: Vec<((f64, f64), f64)> = Vec::new();
    for k in 0..n {
        let h = dft_sim::noise::hash(seed, k as i64, 7, 0xC1A5);
        let r = |s: u64| unit(h, s);
        let len = (big * (0.45 + 0.55 * (-(k as f64) / 12.0).exp()) * (0.85 + 0.3 * r(1))) as i32;
        // From the centre for the first few and now and then; else from an earlier sac's tip.
        let from_centre = k < 3 || tips.is_empty() || r(2) < 0.25;
        let (from, base) = if from_centre {
            ((0.0, -6.0), (k as f64 * 0.9 + r(3)).sin() * 1.1)
        } else {
            let p = (r(4) * tips.len() as f64) as usize % tips.len();
            tips[p]
        };
        let dir = (base + (r(5) - 0.5) * 1.1).clamp(-1.3, 1.3);
        let fil = 12.0 + 26.0 * r(6) + if from_centre { 8.0 } else { 0.0 };
        out.push(Hang { from, dir, fil, len: len.max(18), seed: h });
        let (sx, sy) = (dir.sin(), -dir.cos());
        let reach = fil + len.max(18) as f64 * 1.05;
        tips.push(((from.0 + sx * reach, from.1 + sy * reach), dir));
    }
    out
}

/// A distribution centre and its sacs and nests, at angle `a`: `n` sacs, grown by `grow(k)`,
/// their tiers by `tier_of`, filled from the centre out by `held` (sacs' worth); hung so its
/// lowest sac clears the band (`top_at`). Returns its quads, its centre's radius and its half
/// width (m).
#[allow(clippy::too_many_arguments)]
fn draw_cluster(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, top_at: &dyn Fn(f64, f64) -> f64, a: f64, n: usize, held: f64, tier_of: &dyn Fn(usize) -> u8, centre_tier: u8, big: f64, nests: usize, seed: u64, inp: &Inputs, grow: &dyn Fn(usize) -> f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> (usize, f64, f64) {
    let now = inp.now;
    let hang = cluster(seed, n, big);
    // Its extent (local metres), for its height and its reach.
    let (mut lo, mut xl, mut xr) = (-20.0f64, -40.0f64, 40.0f64);
    for h in &hang {
        let (sx, sy) = (h.dir.sin(), -h.dir.cos());
        let reach = h.fil + h.len as f64 * 1.05;
        let tip = (h.from.0 + sx * reach, h.from.1 + sy * reach);
        lo = lo.min(tip.1);
        xl = xl.min(tip.0 - h.len as f64 * 0.4);
        xr = xr.max(tip.0 + h.len as f64 * 0.4);
    }
    let r0 = top_at(a, a);
    let hub_r = top_at(a + xl / r0.max(1.0), a + xr / r0.max(1.0)) + CLEAR_M - lo;
    let (ux, uy) = (a.cos(), a.sin());
    let to_w = |p: (f64, f64)| -> (f64, f64) { ((hub_r + p.1) * ux - p.0 * uy, (hub_r + p.1) * uy + p.0 * ux) };
    let up = (ux, uy);
    let mut quads = 0;
    let step = (scr.mpp * 0.7).max(0.6);
    let fill_all = (held / n.max(1) as f64).clamp(0.0, 1.0) as f32;
    // Sacs, oldest filling first: these full, one swelling, the rest slack.
    for (k, h) in hang.iter().enumerate() {
        let g = grow(k);
        if g <= 0.0 {
            continue;
        }
        let f = (held - k as f64).clamp(0.0, 1.0) as f32;
        let beat = 1.0 + 0.06 * f * ((now * 1.7 + k as f64 * 0.9).sin() as f32);
        let sway = 0.05 * (now * 0.31 + k as f64 * 1.3).sin();
        let dir = h.dir + sway;
        let (sx, sy) = (dir.sin(), -dir.cos());
        let fil = h.fil * g as f64;
        let top = (h.from.0 + sx * fil, h.from.1 + sy * fil);
        let (w0, w1) = (to_w(h.from), to_w(top));
        let fl = filament(w0, w1, h.seed, 0.06, now, step, false);
        quads += draw_filament(scr, to_screen, &fl, 1.6, &[], step, 0, h.seed, pos, col);
        if g < 0.5 {
            continue;
        }
        let s = sac(h.seed, h.len);
        let fi = (((f * beat).clamp(0.0, 1.0) * (FILL_STATES - 1) as f32).round() as usize).min(FILL_STATES - 1);
        // (Its +y up its filament: back toward where it hangs from.)
        let wd = (w0.0 - w1.0, w0.1 - w1.1);
        let dl = wd.0.hypot(wd.1).max(1e-6);
        quads += draw_pic(scr, to_screen, w1, (wd.0 / dl, wd.1 / dl), &s.pics[fi], tier_of(k), f, h.seed, inp, s.tip[fi], pos, col);
        // Its light on what is under it.
        if f > 0.2 && tier_of(k) < 4 {
            let lc = density_rgb(tier_of(k), 0.3);
            crate::fx::emit(w1.0 - wd.0 / dl * h.len as f64 * 0.5, w1.1 - wd.1 / dl * h.len as f64 * 0.5, h.len as f64 * 2.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.45 * f);
        }
    }
    // The nests, hung either side of the centre on short filaments.
    for j in 0..nests {
        let side = if j % 2 == 0 { 1.0 } else { -1.0 };
        let dx = side * (22.0 + 14.0 * (j / 2) as f64 + 8.0 * unit(seed, 40 + j as u64));
        let p = (dx, -8.0 - 6.0 * unit(seed, 50 + j as u64) + 1.5 * (now * 0.4 + j as f64).sin());
        let fl = filament(to_w((side * 6.0, -2.0)), to_w(p), seed ^ (j as u64 + 99), 0.1, now, step, false);
        quads += draw_filament(scr, to_screen, &fl, 1.4, &[], step, 0, seed ^ j as u64, pos, col);
        let pic = cached(1, seed ^ (j as u64 * 77), 0);
        quads += draw_pic(scr, to_screen, to_w(p), up, &pic, centre_tier, fill_all.max(0.06), seed ^ j as u64, inp, 14.0, pos, col);
    }
    // The centre over them all.
    let pic = cached(0, seed, 9);
    quads += draw_pic(scr, to_screen, to_w((0.0, 0.0)), up, &pic, centre_tier, fill_all.max(0.04), seed, inp, 14.0, pos, col);
    (quads, hub_r, (xr - xl).abs() * 0.5)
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
    let forced = std::env::var("DFT_COLONY_FILL").ok().and_then(|v| v.parse::<f64>().ok());
    let reserve = forced.map_or(inp.reserve, |f| f * inp.cap);
    let fill_all = if inp.cap > 0.0 { (reserve / inp.cap).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let n = inp.segments.min(96);
    let seg_e = if n > 0 { inp.cap / n as f64 } else { 25_000.0 };
    let held = reserve / seg_e.max(1.0);
    // How hard power is moving, against what a sac holds a minute: the pulses' pace and number.
    let throughput = ((inp.made + inp.spent) / (seg_e / 60.0).max(1.0)).clamp(0.0, 4.0);
    let inflow = inp.made >= inp.spent;
    let base_r = alt + thick_h * 2.8 + 200.0;
    let top_at = |a0: f64, a1: f64| -> f64 {
        (0..=8).map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / 8.0;
            let (m, h) = at(a);
            m + h
        }).fold(alt, f64::max)
    };

    // The densities' shares: each Accumulator by how hard it burns (a picture of where the power
    // came from; the store is one number).
    let mut share = [0.0f64; 5];
    for &(_, t, b) in &inp.accs {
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

    // (A centre: angle, radius, half width, tier.)
    let mut centres: Vec<(f64, f64, f64, u8)> = Vec::new();
    // The mother cluster over the swarm's middle.
    let first = n.saturating_sub(inp.built.len());
    let grow = |k: usize| -> f32 { if k < first { 1.0 } else { ((now - inp.built[k - first]) / 12.0).clamp(0.0, 1.0) as f32 } };
    let tier_of = |k: usize| tier_at(k, n);
    let (q, r, w) = draw_cluster(scr, to_screen, &top_at, centre, n, held, &tier_of, dominant, 92.0, 1 + n / 4, 0xC010, inp, &grow, pos, col);
    quads += q;
    centres.push((centre, r, w, dominant));

    // The relays: a centre over each Accumulator with a sac or two, swollen while it burns.
    for (i, &(a, tier, burn)) in inp.accs.iter().enumerate() {
        if centres.iter().any(|c| ang_dist(c.0, a) * base_r < c.2 + 150.0) {
            continue;
        }
        let f = (0.25 + 0.75 * burn as f64).min(fill_all.max(burn) as f64);
        let k_sacs = 1 + (burn > 0.5) as usize;
        let tf = move |_k: usize| tier;
        let (q, r, w) = draw_cluster(scr, to_screen, &top_at, a, k_sacs, f * k_sacs as f64, &tf, tier, 52.0, 1, 0xA000 + i as u64, inp, &|_| 1.0, pos, col);
        quads += q;
        centres.push((a, r, w, tier));
    }
    // More relays bud over the swarm where no centre is near, at places fixed on the planet.
    let step_a = RELAY_GAP_M / base_r;
    let span_a = if whole { PI } else { half };
    let j0 = ((centre - span_a) / step_a).floor() as i64;
    let j1 = ((centre + span_a) / step_a).ceil() as i64;
    for j in j0..=j1 {
        let a = (j as f64 + 0.35 * (unit(j as u64, 0x5E1A) - 0.5)) * step_a;
        if at(a).1 <= 0.0 {
            continue;
        }
        if centres.iter().any(|c| ang_dist(c.0, a) * base_r < RELAY_GAP_M * 0.6 + c.2) {
            continue;
        }
        let tier = tier_at((j.unsigned_abs() as usize) % 7, 7);
        let tf = move |_k: usize| tier;
        let (q, r, w) = draw_cluster(scr, to_screen, &top_at, a, 1, fill_all as f64, &tf, tier, 44.0, (j % 2 == 0) as usize, 0xB000 + j as u64, inp, &|_| 1.0, pos, col);
        quads += q;
        centres.push((a, r, w, tier));
    }

    // The umbilicals: filaments from centre to centre along the arc, a ring only when the swarm
    // is one; flexing, sagging, now and then broken; pulses carried along them with the flow.
    let mut ord: Vec<(f64, usize)> = centres.iter().enumerate().map(|(i, c)| (wrap(c.0 - centre), i)).collect();
    ord.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    let mut pairs: Vec<(usize, usize)> = ord.windows(2).map(|w| (w[0].1, w[1].1)).collect();
    if whole && ord.len() > 2 {
        pairs.push((ord[ord.len() - 1].1, ord[0].1));
    }
    let step = (scr.mpp * 0.7).max(0.6);
    for &(i, j) in &pairs {
        let (ci, cj) = (centres[i], centres[j]);
        let mid = ci.0 + wrap(cj.0 - ci.0) * 0.5;
        if !whole && at(mid).1 <= 0.0 {
            continue;
        }
        let p0 = (ci.0.cos() * ci.1, ci.0.sin() * ci.1);
        let p1 = (cj.0.cos() * cj.1, cj.0.sin() * cj.1);
        let seed = dft_sim::noise::hash((ci.0 * 1e4) as i64 as u64, (cj.0 * 1e4) as i64, 0, 0x11B);
        let broken = unit(seed, 3) < 0.2;
        let span = (p1.0 - p0.0).hypot(p1.1 - p0.1);
        // A chord between two points over the band dips toward the planet: bow it out instead,
        // enough to clear the band at its middle (the accuracy critic, 20 Dec).
        let mr = ((p0.0 + p1.0) * 0.5).hypot((p0.1 + p1.1) * 0.5);
        let need = top_at(mid - 0.001, mid + 0.001) + 30.0 - mr;
        let slack = if need > 0.0 { -(need / span.max(1.0)) / 1.0 } else { 0.02 };
        let fl = filament(p0, p1, seed, slack, now * 0.5, step, broken);
        let flow = ((inp.made.max(inp.spent)) / (seg_e / 30.0).max(1.0)).clamp(0.0, 1.0);
        let width = 2.0 + 2.5 * flow as f32;
        let pace = 250.0 * (0.4 + 0.6 * throughput.min(1.0));
        let gap = 500.0 / (0.25 + flow);
        let dir = if inflow { -1.0 } else { 1.0 };
        let phase = (dir * now * pace).rem_euclid(gap);
        let mut beads = Vec::new();
        let mut b = phase;
        while b < span {
            beads.push(b);
            b += gap;
        }
        let src = if inflow { ci.3.max(cj.3) } else { ci.3 };
        quads += draw_filament(scr, to_screen, &fl, width, &beads, step, src, seed, pos, col);
    }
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
        let f = filament(p0, p1, 5, 0.05, 0.0, 1.0, false);
        let g = filament(p0, p1, 5, 0.05, 0.0, 1.0, false);
        assert_eq!(f.pts.len(), g.pts.len());
        let mid = f.pts.iter().filter(|p| p.1 != 2).min_by(|a, b| (a.0 .0).abs().partial_cmp(&(b.0 .0).abs()).unwrap()).unwrap();
        assert!(mid.0 .1 < 30_000.0 - 20.0, "it sags toward the body's centre: {:.0}", mid.0 .1);
        let main = |f: &Filament| f.pts.iter().filter(|p| p.1 != 2).count();
        assert!(f.pts.iter().any(|p| p.2 > 1.0) && f.pts.iter().any(|p| p.2 < 0.8), "its thickness varies");
        let broken = filament(p0, p1, 5, 0.05, 0.0, 1.0, true);
        assert!(main(&broken) < main(&f), "a broken one has a gap");
        assert!(f.pts.iter().any(|p| p.1 == 1), "knots along it");
    }

    #[test]
    fn a_sac_swells_as_it_fills_and_is_mostly_machine_empty() {
        let s = sac(7, 60);
        let mem = |p: &Pic| p.cells.iter().filter(|c| matches!(c.2, C::Sac(_) | C::Rim)).count();
        let (e, f) = (&s.pics[0], &s.pics[FILL_STATES - 1]);
        assert!(mem(f) > 3 * mem(e).max(1), "the full sac shows far more membrane: {} against {}", mem(f), mem(e));
        let metal = |p: &Pic| p.cells.iter().filter(|c| matches!(c.2, C::M(..))).count() as f64 / p.cells.len() as f64;
        // (About three quarters machine at rest: a loose guide, Benjamin 20 Dec.)
        assert!(metal(e) > 0.6, "empty, mostly machine: {:.2}", metal(e));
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
