//! The Accumulator's five devices, each a machine of its own (Benjamin, 17
//! Dec 2026: "the power production methods need to be way more unique and
//! entertaining along with upper level internals unique to each"), drawn
//! after the art director's Five Temperaments
//! (docs/art-direction/2026-12-17-accumulator-devices/direction.md, and its
//! answers to the build critics, answers.md): each owns its heart, the
//! core's contents, its crown or stack, the lobes' skin, a rhythm, a trace on
//! the ground and a rare event of its own; the big moments land on a
//! footfall (the cinematic critic's drum).
//!
//! - 0 the furnace: a slag ladle on trunnions, dripping (falling at the
//!   body's own pull), now and then tipping on a footfall to pour a pool that
//!   seeks its level on the ground and crusts; lumps falling down a choked
//!   flue to a grate of flame; soot streaks and glowing seams; leaning
//!   chimneys that spit flame on the cough.
//! - 1 fission: the sapper grown to 36 m and kept a breath short of
//!   meltdown: a cracked cocoon hung on its five control rods and two bone
//!   chains, an eye opening on the rods' breath, a green haze, sparks, a
//!   twitch; the rods' caps rattling; an excursion whose rods slam on a
//!   footfall and every seam venting steam; green fallout glinting on the
//!   ground.
//! - 2 fusion: a polished torus with a knot circling it, arches of plasma
//!   held at their tops by tiny drones (one escaping on a footfall and hauled
//!   back); a magnetic bottle down the core; a plasma arch over the V of sky.
//! - 3 antimatter: a binary of mini-stars in a gimbal of bone ribs welded
//!   under the cradle, a stream between them, eclipsing; annihilations round
//!   it; the simulation's ground strikes (a mote falling as the foot hangs,
//!   a filled flash on the stamp) and zaps; traps rising up the core.
//! - 4 the black hole: a naked hole and its lopsided disk gripped by four
//!   bone talons, the field shown only at their tips and in cusp arcs bowing
//!   in; slipping off centre at a footfall; smoke drawn in; what it eats
//!   streaming up into it; a meal with jets when it eats hard.
//!
//! Everything is drawn block by block through `Raster`, every block a step
//! of a named palette (CRIT and HALO, look.rs's too), dithered per block, the
//! same in the game and the machine viewer. What has to remember (drips,
//! splats, pools, fallout, meals) is kept here by the accumulator's id,
//! worked from the clock so the viewer's frames and the game's agree.

use crate::energy_art::{smooth, unit, AccGeo, Pose, Steps, FIRE, ION, PLASMA};
use crate::machines::{lin, Metal, Raster, Screen};
use bevy::math::Vec2;
use dft_sim::swarm::{AccEventKind, AccView};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// Fission's green (the sapper's, `SAP_GREEN`, as steps; the art director;
/// look.rs `CRIT` holds the same).
pub const CRIT: Steps = Steps(&[[0.92, 1.0, 0.8], [0.6, 1.0, 0.26], [0.4, 0.78, 0.18], [0.25, 0.5, 0.14], [0.16, 0.3, 0.12], [0.22, 0.26, 0.2]]);
/// Fusion's pink (hydrogen plasma's colour; look.rs `HALO` holds the same).
pub const HALO: Steps = Steps(&[[1.0, 1.0, 1.0], [1.0, 0.88, 0.95], [1.0, 0.66, 0.86], [0.92, 0.42, 0.72], [0.64, 0.24, 0.54], [0.36, 0.18, 0.34]]);
/// look.rs's SOOT, STEAM and DUST (copied, so this module stands alone for
/// the viewer, as energy_art.rs's FIRE).
pub const SOOT: Steps = Steps(&[[0.38, 0.36, 0.35], [0.36, 0.34, 0.32], [0.34, 0.31, 0.29], [0.31, 0.28, 0.26], [0.29, 0.25, 0.23], [0.27, 0.22, 0.2]]);
pub const STEAM: Steps = Steps(&[[0.97, 0.97, 0.99], [0.88, 0.88, 0.9], [0.78, 0.78, 0.8]]);
pub const DUST: Steps = Steps(&[[0.7, 0.65, 0.57], [0.63, 0.58, 0.5], [0.56, 0.51, 0.44], [0.49, 0.45, 0.39], [0.42, 0.38, 0.34], [0.34, 0.31, 0.28]]);

/// Step `k` of a palette (0 the brightest).
fn st(p: &Steps, k: usize) -> [f32; 3] {
    p.0[k.min(p.0.len() - 1)]
}

/// A palette at a fractional step, dithered by `d` (0 to 1, hashed per
/// block, so blocks change one by one as it moves).
fn stf(p: &Steps, k: f64, d: f64) -> [f32; 3] {
    let k = k.max(0.0);
    let i = k.floor() as usize + if k.fract() > d { 1 } else { 0 };
    st(p, i)
}

/// A block's own dither value at (u, w).
fn dith(u: f64, w: f64, salt: u64) -> f64 {
    h((u.round() as i64 + 4096) as u64, (w.round() as i64 + 4096) as u64, salt)
}

/// A random number for (a, b) at the seed `s`.
fn h(a: u64, b: u64, s: u64) -> f64 {
    unit(a.wrapping_mul(0x9E37_79B9) ^ b.rotate_left(21), s)
}

/// The spectacle lever's factors for the devices' parts (drips, arches,
/// annihilation, swallow, stamp: times today's), set by the game from the
/// lever each frame; 1 in the viewer.
static SPECTACLE: std::sync::Mutex<[f64; 5]> = std::sync::Mutex::new([1.0; 5]);

pub fn set_spectacle(f: [f64; 5]) {
    *SPECTACLE.lock().unwrap() = f;
}

/// The entry's lever parts (see `set_spectacle`): the glow before the air
/// (0 real .. 1 today .. 2 movie), the waking beats' size (times today's).
static ENTRY: std::sync::Mutex<[f64; 2]> = std::sync::Mutex::new([1.0, 1.0]);

pub fn set_entry(f: [f64; 2]) {
    *ENTRY.lock().unwrap() = f;
}

pub fn entry_lever() -> [f64; 2] {
    *ENTRY.lock().unwrap()
}

fn lever() -> [f64; 5] {
    *SPECTACLE.lock().unwrap()
}

/// The start of the latest of a run of events `lo`..`hi` s apart (each
/// placed by `salt`), at or before `t`, and its number. Worked from the clock
/// alone, so any frame agrees with any other.
fn last_event(t: f64, lo: f64, hi: f64, salt: u64) -> (f64, u64) {
    let mid = (lo + hi) / 2.0;
    let span = (hi - lo) / 2.0;
    let i0 = (t / mid).floor().max(0.0) as i64;
    for i in [i0 + 1, i0, i0 - 1, i0 - 2] {
        if i < 0 {
            continue;
        }
        let at = i as f64 * mid + (h(i as u64, salt, 0xE7) * 2.0 - 1.0) * span * 0.95;
        if at <= t {
            return (at, i as u64);
        }
    }
    (-1e9, 0)
}

/// The events of such a run starting in (t0, t1].
fn events_in(t0: f64, t1: f64, lo: f64, hi: f64, salt: u64) -> Vec<(f64, u64)> {
    let mid = (lo + hi) / 2.0;
    let span = (hi - lo) / 2.0;
    if t1 <= t0 {
        return Vec::new();
    }
    let (a, b) = ((t0 / mid).floor() as i64 - 1, (t1 / mid).floor() as i64 + 1);
    let mut out = Vec::new();
    for i in a.max(0)..=b {
        let at = i as f64 * mid + (h(i as u64, salt, 0xE7) * 2.0 - 1.0) * span * 0.95;
        if at > t0 && at <= t1 {
            out.push((at, i as u64));
        }
    }
    out
}

/// What the devices draw with: where it is and what it is doing.
pub struct Dev<'a> {
    pub scr: &'a Screen,
    pub to_screen: &'a dyn Fn(f64, f64) -> Vec2,
    pub a: &'a AccView,
    pub p: &'a Pose,
    pub geo: &'a AccGeo,
    pub now: f64,
    pub real_t: f64,
    pub lc: [f32; 3],
    pub lamp: f32,
    /// Its charge shown (0 to 1) and its heartbeat (0 to 1).
    pub fill: f32,
    pub beat: f32,
    /// The world's up at its middle; the heart's cradle top (world) and the
    /// heart's frame's angle (the chassis's with its swing); the heart's
    /// radius and how far its middle hangs under the cradle's top.
    pub up: (f64, f64),
    pub cradle: (f64, f64),
    pub heart_ang: f64,
    pub heart_r: f64,
    pub heart_drop: f64,
    /// The ground's radius under it (its feet's), and the ground's real top
    /// under a world point where the game can read it (the middle of the
    /// top solid cell straight down from it), None in the viewer.
    pub ground_r: f64,
    pub ground: Option<&'a dyn Fn((f64, f64)) -> (f64, f64)>,
}

/// What they draw into.
pub struct Out<'a> {
    pub pos: &'a mut Vec<[f32; 3]>,
    pub col: &'a mut Vec<[f32; 4]>,
    pub lights: &'a mut Vec<(f64, f64, f64, [f32; 3], f32)>,
    pub smoke: &'a mut Vec<(f64, f64, f64, f32, f32, bool)>,
    pub dust: &'a mut Vec<(f64, f64, f32)>,
    pub quads: usize,
}

/// What a device remembers between frames (the clock's history: drips in
/// the air and on the ground, pools, fallout; the black hole's last meal).
#[derive(Default)]
struct Mem {
    last_t: f64,
    drops: Vec<(f64, f64, f64)>,
    splats: Vec<(f64, f64, f64, f32)>,
    pools: Vec<(f64, f64, f64, f32)>,
    glints: Vec<(f64, f64, f64)>,
    meal: Option<(f64, f64)>,
}

static MEM: std::sync::LazyLock<std::sync::Mutex<HashMap<(u32, u8), Mem>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// A light's colour, 0-255, from a palette step.
fn light_of(c: [f32; 3]) -> [f32; 3] {
    [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0]
}

impl Dev<'_> {
    /// The chassis's model (x, y) in the world (mirrored facing the other
    /// way, as `draw` does).
    pub fn chassis(&self, x: f32, y: f32) -> (f64, f64) {
        let u = if self.p.facing < 0.0 { -x as f64 } else { x as f64 };
        let (ca, sa) = (self.p.angle.cos(), self.p.angle.sin());
        (self.p.mid.0 + u * ca - y as f64 * sa, self.p.mid.1 + u * sa + y as f64 * ca)
    }

    /// A raster in the chassis's frame (model x mirrored by its facing).
    fn ras_chassis(&self) -> Raster {
        Raster::new(self.scr, (self.to_screen)(self.p.mid.0, self.p.mid.1), self.p.angle as f32)
    }

    fn lx(&self, x: f32) -> f32 {
        if self.p.facing < 0.0 { -x - 1.0 } else { x }
    }

    /// A raster in the heart's frame, its origin the heart's middle offset
    /// by `off` (along, up), turned `extra` radians more.
    fn ras_heart(&self, extra: f64, off: (f64, f64)) -> Raster {
        let c = self.heart_pt(off.0, off.1);
        Raster::new(self.scr, (self.to_screen)(c.0, c.1), (self.heart_ang + extra) as f32)
    }

    /// The heart's middle in the world.
    pub fn heart_c(&self) -> (f64, f64) {
        self.heart_pt(0.0, 0.0)
    }

    /// A point (u, w) of the heart's frame in the world.
    fn heart_pt(&self, u: f64, w: f64) -> (f64, f64) {
        let (ca, sa) = (self.heart_ang.cos(), self.heart_ang.sin());
        let w = w - self.heart_drop;
        (self.cradle.0 + u * ca - w * sa, self.cradle.1 + u * sa + w * ca)
    }

    /// A raster laid along the ground (or any circle round the body's
    /// middle) at world point `at`: u along it, w up.
    fn ras_level(&self, at: (f64, f64)) -> Raster {
        let ang = at.1.atan2(at.0) - PI / 2.0;
        Raster::new(self.scr, (self.to_screen)(at.0, at.1), ang as f32)
    }

    /// A raster with no turn at world point `at`.
    fn ras_world(&self, at: (f64, f64)) -> Raster {
        Raster::new(self.scr, (self.to_screen)(at.0, at.1), 0.0)
    }

    /// The ground's top under world point `q`: the real ground where the
    /// game can read it, else the circle its feet stand on.
    fn ground_under(&self, q: (f64, f64)) -> (f64, f64) {
        if let Some(g) = self.ground {
            return g(q);
        }
        let r = q.0.hypot(q.1).max(1.0);
        (q.0 / r * (self.ground_r - 0.5), q.1 / r * (self.ground_r - 0.5))
    }

    /// Seconds since its last foot came down (large if none lately).
    fn since_footfall(&self) -> f64 {
        match self.a.stride {
            Some((_, _, _, _, _, _, t0, _)) => self.now - t0,
            None => 1e9,
        }
    }

    /// The first footfall at or after `t` while it walks (the strides
    /// keeping their length), or `t` itself standing: the drum its big
    /// moments land on.
    fn on_stamp(&self, t: f64) -> f64 {
        match self.a.stride {
            Some((_, _, _, _, _, _, t0, t1)) => {
                let l = (t1 - t0).max(1.0);
                t0 + ((t - t0) / l).ceil() * l
            }
            None => t,
        }
    }

    /// The latest of a run of events `lo`..`hi` s apart, moved onto the
    /// footfall after it: its start (and number), or the one before if that
    /// footfall is still to come.
    fn drum_event(&self, lo: f64, hi: f64, salt: u64) -> (f64, u64) {
        let (e, i) = last_event(self.now, lo, hi, salt);
        let s = self.on_stamp(e);
        if s <= self.now {
            return (s, i);
        }
        let (e0, i0) = last_event(e - 1e-6, lo, hi, salt);
        (self.on_stamp(e0).min(e), i0)
    }

    fn tier(&self) -> u8 {
        self.a.tier
    }
}

/// The mouth's and stacks' vents, coloured by the device (`q` 0 the
/// brightest, `low` whether it is the core's mouth).
pub fn vent_colour(d: &Dev, q: f64, low: bool) -> [f32; 3] {
    let q = q.clamp(0.0, 1.0);
    match d.tier() {
        0 => FIRE.at(q),
        1 => CRIT.at(q),
        2 => HALO.at(q),
        3 => PLASMA.at(q),
        _ => {
            if low {
                ION.at((0.5 + q * 0.5).min(1.0))
            } else {
                ION.at(q)
            }
        }
    }
}

/// The lobes' skin, by device: a chassis block of metal `m` at model (x, y),
/// its grain `g` and light step; Some to draw it otherwise.
pub fn skin(d: &Dev, x: i32, y: i32, m: Metal, g: f32, step: i8) -> Option<[f32; 3]> {
    let geo = d.geo;
    let t = d.real_t;
    let ax = x.abs();
    let lobe_row = |y: i32| -> Option<(i32, i32)> {
        let rows = if x >= 0 { &geo.front } else { &geo.rear };
        let i = y - rows.first().map_or(0, |r| r.0);
        if i < 0 {
            return None;
        }
        rows.get(i as usize).filter(|r| r.0 == y).map(|r| (r.1, r.2))
    };
    let on_lobe = lobe_row(y).is_some_and(|(i, o)| ax >= i && ax <= o);
    if !on_lobe {
        return None;
    }
    let bi_seam = geo.bands.binary_search(&y).ok();
    let bi_lip = geo.bands.binary_search(&(y - 1)).ok();
    match d.tier() {
        0 => {
            // Grime: soot streaks hanging under each lip, 2-5 a band; the
            // lowest two bands' seams glowing in runs that flicker.
            let above = geo.bands.partition_point(|&b| b + 1 <= y);
            if let Some(&b) = geo.bands.get(above) {
                let lip = b + 1;
                let bi = above;
                if lip - y < 11 {
                    let col = (ax / 2) as u64;
                    let k = h(bi as u64 ^ (x < 0) as u64 * 77, col, 0x50A);
                    let len = 4.0 + 6.0 * h(bi as u64, col, 0x50B);
                    if k < 0.28 && ((lip - y) as f64) < len {
                        return Some(st(&SOOT, 5 - ((lip - y) as f64 / len * 3.0) as usize));
                    }
                }
            }
            if let Some(bi) = bi_seam {
                if bi < 2 {
                    let run = (ax / 4) as u64;
                    if h(run, bi as u64, 0x5EA) < 0.55 {
                        let flick = (t / (0.2 + 0.4 * h(run, 3, 0x5EB))).floor() as u64;
                        return Some(FIRE.0[4 + (h(run, flick, 0x5EC) * 2.0) as usize]);
                    }
                }
            }
            if bi_lip.is_some() {
                // (Lips sooted dull.)
                return Some(st(&SOOT, 1));
            }
            let _ = (m, g, step);
            None
        }
        1 => {
            // Green glints in the seams, about one in 10 m, twinkling in
            // eased steps.
            if bi_seam.is_some() && h(ax as u64, y as u64, 0xC1) < 0.1 {
                let tw = 0.5 + 0.5 * (t * (1.5 + h(ax as u64, 7, 0xC2)) + h(ax as u64, 9, 0xC3) * 10.0).sin();
                return Some(stf(&CRIT, 2.0 + (1.0 - tw) * 3.0, dith(x as f64, y as f64, 0xC4)));
            }
            None
        }
        2 => {
            // Slick: lips lit pink, a running light climbing each lip.
            if bi_lip.is_some() {
                let run = ((t * 10.0 + y as f64 * 3.7) % 48.0) as i32;
                if (ax - geo.core_half - 2 - run).abs() <= 1 {
                    return Some(st(&HALO, 1));
                }
                return Some(st(&HALO, 3));
            }
            None
        }
        3 => {
            // Violet lips, 2-4 bitten out of each lobe.
            let above = geo.bands.partition_point(|&b| b + 1 < y);
            if let Some(&b) = geo.bands.get(above) {
                let lip = b + 1;
                let side = (x < 0) as u64;
                let bi = above as u64;
                if lip - y < 4 && h(bi, side, 0xB17) < 0.45 {
                    let c = (h(bi, side, 0xB18) * 0.6 + 0.2) as f32;
                    let (i, o) = lobe_row(lip).unwrap_or((0, 1));
                    let bx = i + ((o - i) as f32 * c) as i32;
                    let depth = 2 + (h(bi, side, 0xB19) * 3.0) as i32;
                    let half = 2 + (h(bi, side, 0xB1A) * 2.0) as i32;
                    let dy = lip - y;
                    let reach = half - dy * half / depth.max(1);
                    if dy < depth && (ax - bx).abs() <= reach {
                        return Some(if (ax - bx).abs() == reach || dy == depth - 1 { st(&PLASMA, 2) } else { Metal::Dark.rgb(0.0) });
                    }
                }
                if lip == y {
                    return Some(st(&PLASMA, 3));
                }
            }
            None
        }
        _ => {
            // The tidal skin: the lowest band's lower edge drawn down in
            // teeth toward the hole; ION glints in the seams.
            let lowest = geo.front.first().map(|r| r.0).unwrap_or(geo.y0);
            if y < lowest + 6 {
                let tooth = (ax / 5) as u64;
                let len = 2 + (h(tooth, (x < 0) as u64, 0x71D) * 3.0) as i32;
                if y - lowest < len && (ax % 5) == 2 {
                    return Some(Metal::Dark.rgb(0.2));
                }
            }
            if bi_seam.is_some() && h(ax as u64, y as u64, 0x10A) < 0.06 {
                return Some(st(&ION, 2));
            }
            None
        }
    }
}

/// Everything the device draws itself: its heart (held by the body), the
/// core's contents, its crown, and what it does to the world round it.
pub fn draw(d: &Dev, o: &mut Out) {
    let mut mem = MEM.lock().unwrap();
    let m = mem.entry((d.a.id, d.a.tier)).or_default();
    // (Played back, or a new run: start afresh.)
    if d.now < m.last_t - 1.0 || d.now > m.last_t + 3600.0 {
        *m = Mem { last_t: d.now, ..Default::default() };
    }
    match d.tier() {
        0 => furnace(d, o, m),
        1 => fission(d, o, m),
        2 => fusion(d, o),
        3 => antimatter(d, o),
        _ => black_hole(d, o, m),
    }
    // The stamp's dust, rolling out both ways from the plinth.
    if let Some((at, _)) = d.p.planted {
        o.dust.push((at.0, at.1, (14.0 * lever()[4]) as f32));
    }
    m.last_t = d.now;
}

/// A cradle over the heart: a bone cup and its mount.
fn cradle(ras: &mut Raster, half: i32) {
    for x in -half..=half {
        ras.put(x as f32, 0.0, lin(Metal::Bone.lit(0.5, 0)));
        if x.abs() >= half - 1 {
            ras.put(x as f32, -1.0, lin(Metal::Bone.lit(0.5, -1)));
            ras.put(x as f32, -2.0, lin(Metal::Bone.lit(0.4, -1)));
        }
    }
}

/// A thick stepped curve: `pt(k)` for k 0 to 1, sampled by its length (at
/// most half a block a step) and `w` blocks thick across it, coloured by
/// `col(k, j, d)` (j the block across, d its dither).
fn band(ras: &mut Raster, pt: &dyn Fn(f64) -> (f64, f64), w: i32, col: &dyn Fn(f64, i32, f64) -> Option<[f32; 3]>) {
    let mut len = 0.0;
    let mut prev = pt(0.0);
    for s in 1..=64 {
        let p = pt(s as f64 / 64.0);
        len += (p.0 - prev.0).hypot(p.1 - prev.1);
        prev = p;
    }
    let n = (len * 2.0).ceil().max(2.0) as i32;
    for s in 0..=n {
        let k = s as f64 / n as f64;
        let p = pt(k);
        let q = pt((k + 1.0 / n as f64).min(1.0));
        let q0 = pt((k - 1.0 / n as f64).max(0.0));
        let (dx, dy) = (q.0 - q0.0, q.1 - q0.1);
        let l = dx.hypot(dy).max(1e-6);
        let (nx, ny) = (-dy / l, dx / l);
        for j in 0..w {
            let o = j as f64 - (w - 1) as f64 / 2.0;
            let (x, y) = (p.0 + nx * o, p.1 + ny * o);
            if let Some(c) = col(k, j, dith(x, y, 0xBA7D)) {
                ras.put(x.round() as f32, y.round() as f32, lin(c));
            }
        }
    }
}

// ---- 0: the furnace ----

fn furnace(d: &Dev, o: &mut Out, m: &mut Mem) {
    let t = d.now;
    let hr = d.heart_r;
    let lev = lever();
    // The pour: every 180-300 s, starting on a footfall; it tips 25
    // degrees over 2 s, pours for 5 s, rights over 3 s; its melt drops to
    // half and refills over 20 s.
    let (p0, pi) = d.drum_event(180.0, 300.0, 0x9008);
    let k = t - p0;
    let pour_s = 4.0 + 2.0 * h(pi, 1, 0x9009);
    let tip = if k < 2.0 {
        smooth(k / 2.0)
    } else if k < 2.0 + pour_s {
        1.0
    } else if k < 5.0 + pour_s {
        1.0 - smooth((k - 2.0 - pour_s) / 3.0)
    } else {
        0.0
    };
    let tip_dir = if h(pi, 2, 0x900A) < 0.5 { -1.0 } else { 1.0 };
    let tip_a = tip * 25f64.to_radians() * tip_dir;
    let pouring = k >= 1.6 && k < 2.0 + pour_s;
    let melt = if k < 2.0 + pour_s { 1.0 } else if k < 22.0 + pour_s { 0.5 + 0.5 * smooth((k - 2.0 - pour_s) / 20.0) } else { 1.0 };
    // (The slosh as it starts to tip: the melt's level lags, 3 blocks.)
    let slosh = if k < 3.0 { 3.0 * (k * 6.0).sin() * (1.0 - k / 3.0) } else { 0.0 };
    // The ladle: 36 m at its lip, 24 at its foot, 30 tall, its open top a
    // molten surface kept level as it swings; crusted soot, drips.
    let (lip_w, foot_w, tall) = (hr as f32, hr as f32 * 0.67, hr as f32 * 1.67 / 2.0);
    let mut ras = d.ras_heart(tip_a, (0.0, 0.0));
    let rel = d.heart_ang - d.p.angle + tip_a;
    let (rs, rc) = (rel.sin() as f32, rel.cos() as f32);
    let level = tall - 0.5 - (1.0 - melt as f32) * tall * 0.9;
    let n = tall.ceil() as i32;
    for w in -n..=n {
        let q = (w as f32 + tall) / (2.0 * tall);
        let half = foot_w + (lip_w - foot_w) * q;
        let half = if w < -n + 4 { half - (4 - (w + n)) as f32 * 1.2 } else { half };
        let hn = half.ceil() as i32;
        for u in -hn..=hn {
            let edge = u.abs() >= hn - 1 || w <= -n + 1;
            let dd = dith(u as f64, w as f64, 0x1AC);
            let gg = h(u as u64 + 99, w as u64 + 99, 0x1AD);
            let hgt = u as f32 * rs + w as f32 * rc + slosh as f32 * (u as f32 / lip_w);
            let c = if !edge && w > n - 6 && hgt < level {
                // The melt: crust at its rim, soot islands, bright under.
                if hgt > level - 1.5 && (u.abs() >= hn - 3 || gg < 0.15) {
                    if gg < 0.4 { st(&SOOT, 3) } else { FIRE.0[4] }
                } else {
                    stf(&FIRE, 1.0 + gg * 1.2 + 0.3 * (t * 2.0 + u as f64 * 0.7).sin(), dd)
                }
            } else if !edge && w > n - 6 {
                // (Emptied: a crust with soot islands, never a black slot.)
                if gg < 0.3 { st(&SOOT, 4) } else { FIRE.0[5] }
            } else if [-12, -6, 0, 6, 12].iter().any(|&b| (u - b).abs() <= 1) && w > -n + 2 && w < n - 1 {
                Metal::Dark.rgb(0.2)
            } else if edge && w == n {
                FIRE.0[4]
            } else {
                // (Runs down its sides from the lip, the longest still hot.)
                let run = h(u as u64 + 500, 1, 0x1AE);
                let len = 2.0 + 14.0 * h(u as u64 + 500, 2, 0x1AF);
                if run < 0.32 && ((n - w) as f64) <= len {
                    let hot = h(u as u64 + 500, 3, 0x1B0) < 0.4;
                    let creep = ((t * 0.7 + run * 20.0) % len) as i32;
                    if hot && (n - w) == creep { FIRE.0[1] } else if hot { FIRE.0[3] } else { FIRE.0[5] }
                } else {
                    stf(&SOOT, 3.0 + gg * 2.5, dd)
                }
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    // Its hood (Benjamin, 17 Dec: fire "igniting randomly in the belly,
    // making smoke and stuff obscuring the accumulator model"; "think
    // logically about the piping ... to route exhaust into it's
    // smokestacks"): a riveted cone over the melt, a glowing slit at its
    // rim, gathering the fumes into the duct up its stalk. No open flames.
    {
        let hood_h = 7;
        for k in 0..=hood_h {
            let w = n + 1 + k;
            let q = k as f32 / hood_h as f32;
            let half = (lip_w + 1.0) * (1.0 - q) + 3.0 * q;
            let hn = half.ceil() as i32;
            for u in -hn..=hn {
                let edge = u.abs() >= hn - 1;
                let c = if k == 0 && !edge {
                    // (The slit between melt and hood: its glow.)
                    if melt > 0.3 { stf(&FIRE, 2.0 + 0.6 * (t * 3.0 + u as f64 * 0.4).sin(), dith(u as f64, 0.0, 0x40D)) } else { FIRE.0[5] }
                } else if edge || k == hood_h {
                    Metal::Dark.lit(0.4, 0)
                } else if (u + k) % 6 == 0 {
                    Metal::Bone.lit(0.35, 0)
                } else {
                    stf(&SOOT, 2.5 + h(u as u64 + 7, k as u64, 0x40E) * 2.0, dith(u as f64, k as f64, 0x40F))
                };
                ras.put(u as f32, w as f32, lin(c));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Its trunnions: two bone arms from the cradle to its sides.
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 10);
    // (The hood's pipe up to the cradle, in line with the duct beside the
    // stalk.)
    let hood_top = d.heart_drop - (n + 8) as f64;
    if hood_top > 0.0 {
        for i in 0..=(hood_top as i32) {
            for x in -8..=-5 {
                let c = if i % 4 == 0 { Metal::Dark.lit(0.4, 0) } else if x == -7 || x == -6 { if d.a.burning { stf(&FIRE, 3.0 + 0.8 * ((t * 9.0 - i as f64) / 16.0).rem_euclid(1.0), 0.5) } else { Metal::Dark.rgb(0.22) } } else { Metal::Armour.lit(0.4, -1) };
                ras.put(x as f32, -(i as f32), lin(c));
            }
        }
    }
    for s in [-1.0f32, 1.0] {
        for i in 0..(d.heart_drop as i32) {
            let x = s * (8.0 + (lip_w - 6.0) * i as f32 / d.heart_drop as f32);
            for j in -1..=2 {
                ras.put(x + j as f32 * s, -(i as f32), lin(Metal::Bone.lit(0.5, if j == 2 { -1 } else { 0 })));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Drips: one every 1.5-4 s from its lowest point (more on the lever), a
    // burst at each footfall; falling at the body's own pull, stretching;
    // where they land the ground's own top cells glow and cool to a crust.
    let low = d.heart_pt(0.0, -(tall as f64) - 1.0);
    let lo = 1.5 / lev[0].max(0.1);
    let mut new: Vec<(f64, u64)> = events_in(m.last_t, t, lo, lo * 2.7, 0xD819);
    let ff = d.since_footfall();
    if ff >= 0.0 && ff < t - m.last_t + 1e-6 && t - m.last_t < 1.0 {
        for i in 0..((5.0 + h(t.to_bits(), 1, 0xD81A) * 8.0) * lev[0]) as u64 {
            new.push((t - h(i, t.to_bits(), 0xD81B) * 0.2, 1000 + i));
        }
    }
    for (at, i) in new {
        let off = (h(i, 3, 0xD81C) - 0.5) * 16.0;
        let (ca, sa) = (d.p.angle.cos(), d.p.angle.sin());
        m.drops.push((low.0 + ca * off, low.1 + sa * off, at));
    }
    let g = d.a.g.max(1e-4);
    let mut splat_new = Vec::new();
    let mut ras = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
    m.drops.retain(|&(x, y, t0)| {
        let r = x.hypot(y).max(1.0);
        let gp = d.ground_under((x, y));
        let fall = (r - gp.0.hypot(gp.1)).max(0.0);
        let dt = t - t0;
        let fallen = 0.5 * g * dt * dt;
        if fallen >= fall {
            splat_new.push((gp.0, gp.1, t0 + (2.0 * fall / g).sqrt(), 3.0 + 2.0 * h(t0.to_bits(), 5, 0xD81D) as f32));
            return false;
        }
        // (Hung a long while on a body that hardly pulls: let go after 3
        // minutes, cooled.)
        if dt > 180.0 {
            return false;
        }
        let (px, py) = (x / r * (r - fallen), y / r * (r - fallen));
        let stretch = (1.0 + g * dt * 0.08).min(3.0) as i32;
        let (ux, uy) = (x / r, y / r);
        for kk in 0..stretch {
            let (wx, wy) = (px + ux * kk as f64 - d.p.mid.0, py + uy * kk as f64 - d.p.mid.1);
            let c = if dt > 20.0 { FIRE.0[5] } else if kk == 0 { FIRE.0[1] } else { FIRE.0[2] };
            ras.put(wx.floor() as f32, wy.floor() as f32, lin(c));
        }
        true
    });
    o.quads += ras.flush(o.pos, o.col);
    m.splats.extend(splat_new);
    // The pour's stream, and the pool it builds.
    let lip = d.heart_pt(tip_dir * lip_w as f64, tall as f64);
    if pouring {
        let foot = d.ground_under(lip);
        let fall = (lip.0.hypot(lip.1) - foot.0.hypot(foot.1)).max(1.0);
        let mut rr = d.ras_level(lip);
        let half = (2.0 * lev[0]).round().max(1.0) as i32;
        for kk in 0..(fall as i32) {
            for j in -half..=half {
                let dd = dith(j as f64, kk as f64, 0x5712);
                let gg = h(kk as u64, (t * 12.0) as u64 ^ (j + 8) as u64, 0x5713);
                rr.put(j as f32 + tip_dir as f32 * 2.0, -(kk as f32), lin(stf(&FIRE, 1.0 + gg * 2.0, dd)));
            }
        }
        o.quads += rr.flush(o.pos, o.col);
        o.lights.push((foot.0, foot.1, 40.0, light_of(FIRE.0[2]), 1.2));
        if !m.pools.iter().any(|p| (p.2 - p0).abs() < 1.0) {
            m.pools.push((foot.0, foot.1, p0, ((14.0 + 6.0 * h(pi, 4, 0x5714)) * lev[0]) as f32));
        }
        // (No smoke from the pour: the machine's fumes leave by its stacks.)
    }
    // Splats: the ground's own top cells, FIRE 2, 4, 5, then soot, holding
    // as a crust two minutes.
    m.splats.retain(|s| t - s.2 < 150.0);
    m.pools.retain(|s| t - s.2 < 240.0);
    for &(x, y, t0, w) in m.splats.iter() {
        let age = t - t0;
        if age < 0.0 {
            continue;
        }
        let c = if age < 6.0 { FIRE.0[2] } else if age < 14.0 { FIRE.0[4] } else if age < 22.0 { FIRE.0[5] } else if age < 30.0 { st(&SOOT, 2) } else { st(&SOOT, 5) };
        let mut rr = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
        let n = (w / 2.0).ceil() as i32;
        let r = x.hypot(y).max(1.0);
        let (tx, ty) = (-y / r, x / r);
        for u in -n..=n {
            let q = d.ground_under((x + tx * u as f64 + x / r * 3.0, y + ty * u as f64 + y / r * 3.0));
            rr.put((q.0 - d.p.mid.0).floor() as f32, (q.1 - d.p.mid.1).floor() as f32, lin(c));
        }
        o.quads += rr.flush(o.pos, o.col);
    }
    // The pool: it seeks its level, filling the lowest columns first up to
    // one flat top; crusting from its edge in over 40 s.
    for &(x, y, t0, w) in m.pools.iter() {
        let age = t - t0;
        let grow = (age / 6.0).clamp(0.2, 1.0) as f32;
        let n = (w * grow / 2.0).ceil() as i32;
        let crust = ((age - 8.0) / 40.0).clamp(0.0, 1.0) as f32;
        let r = x.hypot(y).max(1.0);
        let (tx, ty) = (-y / r, x / r);
        let (ux, uy) = (x / r, y / r);
        let tops: Vec<(i32, (f64, f64), f64)> = (-n..=n)
            .map(|u| {
                let q = d.ground_under((x + tx * u as f64 + ux * 4.0, y + ty * u as f64 + uy * 4.0));
                (u, q, q.0.hypot(q.1))
            })
            .collect();
        let lowest = tops.iter().map(|c| c.2).fold(f64::INFINITY, f64::min);
        let flat = lowest + 1.5;
        let mut rr = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
        for &(u, q, rq) in &tops {
            if rq > flat + 0.5 {
                continue;
            }
            let from_edge = 1.0 - u.abs() as f32 / n.max(1) as f32;
            let hot = from_edge > crust;
            let depth = ((flat - rq).round() as i32).max(1);
            for wv in 0..depth {
                let (px, py) = (q.0 + ux * wv as f64, q.1 + uy * wv as f64);
                let dd = dith(u as f64, wv as f64, 0x7000);
                let gg = h((u + 64) as u64, (t * 3.0) as u64, 0x7001);
                let c = if hot { stf(&FIRE, 1.5 + gg * 1.5 + wv as f64 * 0.5, dd) } else if age < 120.0 { FIRE.0[5] } else { st(&SOOT, 4) };
                rr.put((px - d.p.mid.0).floor() as f32, (py - d.p.mid.1).floor() as f32, lin(c));
            }
        }
        o.quads += rr.flush(o.pos, o.col);
        if crust < 1.0 {
            o.lights.push((x, y, 25.0, light_of(FIRE.0[3]), 0.8 * (1.0 - crust)));
        }
    }
    // The core: a choked flue, lumps falling from the maw to the mouth,
    // grey above, glowing below; the mouth a grate with flame tongues.
    let geo = d.geo;
    let mut ras = d.ras_chassis();
    let (top, bot) = (geo.maw_y as f64, (geo.y0 + geo.mouth_h) as f64);
    let span = (top - bot).max(1.0);
    for i in 0..9u64 {
        let ph = (t * 6.0 / span + h(i, 1, 0xF1E)) % 1.0;
        let y = top - ph * span;
        let x = (h(i, 2, 0xF1F) * 2.0 - 1.0) * (geo.core_half as f64 - 1.5);
        // (Fuel falling down the chute to the holding cell and the reactor
        // under it: unburnt, dark; it burns in the reactor, not here.)
        let c = if ph < 0.85 { Metal::Armour.lit(h(i, 3, 0xF20) as f32, -1) } else { st(&SOOT, 3) };
        for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            ras.put(d.lx((x + du) as f32), (y + dw) as f32, lin(c));
        }
    }
    let gy = geo.y0;
    for bx in [-(geo.core_half + 3), 0, geo.core_half + 3] {
        for yy in gy..gy + geo.mouth_h {
            ras.put(d.lx(bx as f32), yy as f32, lin(Metal::Dark.rgb(0.15)));
        }
    }
    // (The chute's foot: a dull glow from the cell under it, no flames.)
    for x in -(geo.core_half + 2)..=(geo.core_half + 2) {
        let q = 0.5 + 0.5 * (t * 1.3 + x as f64 * 0.5).sin();
        ras.put(d.lx(x as f32), gy as f32, lin(if q > 0.75 { FIRE.0[4] } else { FIRE.0[5] }));
    }
    // The tallest chimney spits a flame tongue on the cough.
    if let Some(&(sx, sy)) = geo.stacks.iter().max_by_key(|s| s.1) {
        if d.beat > 0.92 {
            let len = 6 + (h((t / 6.5) as u64, 1, 0xC0F) * 4.0) as i32;
            for kk in 0..len {
                let w = if kk < len / 2 { 1 } else { 0 };
                for j in -w..=w {
                    ras.put(d.lx((sx + j) as f32), (sy + 1 + kk) as f32, lin(FIRE.0[(kk as usize * 4 / len as usize).min(4)]));
                }
            }
            let (wx, wy) = d.chassis(sx as f32, sy as f32 + 4.0);
            o.lights.push((wx, wy, 30.0, light_of(FIRE.0[2]), 0.9));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Its light, on the blocks round it (60 m: the art critic's disc).
    let hc = d.heart_c();
    o.lights.push((hc.0, hc.1, 60.0, light_of(FIRE.0[3]), 0.6 + 0.5 * d.fill));
}

// ---- 1: fission ----

fn fission(d: &Dev, o: &mut Out, m: &mut Mem) {
    let t = d.now;
    let hr = d.heart_r;
    // The excursion: every 240-360 s, its rods slamming on a footfall: it
    // heats over the 4 s before, the seams vent, it greys and recovers.
    let (slam_t, _) = d.drum_event(240.0, 360.0, 0xE5C);
    let ek = t - (slam_t - 4.0);
    let heating = if (0.0..4.0).contains(&ek) { ek / 4.0 } else { 0.0 };
    let after = if (4.0..16.0).contains(&ek) { 1.0 - (ek - 4.0) / 12.0 } else { 0.0 };
    // The caps' rattle: every 60-120 s, for 2-3 s.
    let (rt, ri) = last_event(t, 60.0, 120.0, 0xCA9);
    let rattle = t - rt < 2.0 + h(ri, 1, 0xCAA);
    // The twitch: every 0.8-3 s a block aside, held 0.1-0.2 s (a move, not
    // a blink).
    let (tw, twi) = last_event(t, 0.8, 3.0, 0x7E1);
    let twitch = if t - tw < 0.1 + 0.1 * h(twi, 1, 0x7E2) { if h(twi, 2, 0x7E3) < 0.5 { -1.0 } else { 1.0 } } else { 0.0 };
    let shake = if heating > 0.0 { ((t * 8.0).floor().rem_euclid(3.0) - 1.0) * (2.0 * heating).round().min(2.0) } else { 0.0 };
    // The rods' breath (8 s): up opens the eye and brightens the heart.
    let breath = 0.5 + 0.5 * (TAU * t / 8.0).sin();
    let open = if heating > 0.0 { 1.0 } else { breath };
    let (rx, ry) = (hr * 0.83, hr);
    let jig = twitch + shake;
    let mut ras = d.ras_heart(0.0, (jig, 0.0));
    let nx = rx.ceil() as i32;
    let ny = ry.ceil() as i32;
    // Cracks: 6 branching lines from near its middle out (seeded).
    let mut crack: HashMap<(i32, i32), u8> = HashMap::new();
    for c in 0..6u64 {
        let mut a = h(c, 1, 0xC4A) * TAU;
        let (mut x, mut y) = (a.cos() * 4.0, a.sin() * 5.0);
        for s in 0..40u64 {
            a += (h(c, s, 0xC4B) - 0.5) * 0.9;
            x += a.cos();
            y += a.sin() * 1.1;
            crack.insert((x.round() as i32, y.round() as i32), if s < 12 { 1 } else { 2 });
            if s == 14 && h(c, 3, 0xC4C) < 0.7 {
                let mut b = a + 0.9;
                let (mut bx, mut by) = (x, y);
                for _ in 0..10 {
                    bx += b.cos();
                    by += b.sin();
                    b += 0.1;
                    crack.insert((bx.round() as i32, by.round() as i32), 2);
                }
            }
        }
    }
    let eye_w = 2.0 + 4.0 * open;
    for w in -ny..=ny {
        for u in -nx..=nx {
            let q = (u as f64 / rx).powi(2) + (w as f64 / ry).powi(2);
            if q > 1.0 {
                continue;
            }
            let dd = dith(u as f64, w as f64, 0xF14);
            let gg = h(u as u64 + 99, w as u64 + 99, 0xF15) as f32;
            let r_out = q.sqrt();
            let c = if (u as f64).abs() < eye_w && (w as f64).abs() < ry * 0.5 * (1.0 - (u as f64 / eye_w).powi(2)).sqrt() + 1.0 {
                // The eye: its core.
                let edge = (u as f64).abs() > eye_w - 1.5;
                if edge { st(&CRIT, 2) } else if heating > 0.5 { st(&CRIT, 0) } else { stf(&CRIT, 1.0 - open, dd) }
            } else if let Some(&lvl) = crack.get(&(u, w)) {
                if heating > 0.0 && r_out < 1.0 - heating {
                    FIRE.0[2]
                } else if after > 0.0 {
                    stf(&CRIT, lvl as f64 + after * 3.0, dd)
                } else {
                    st(&CRIT, lvl as usize)
                }
            } else {
                // Plates a step darker than the lobes; heating from the
                // cracks out.
                let seam = (u + w * 3).rem_euclid(11) == 0 || (w - u).rem_euclid(13) == 0;
                let base = if seam { Metal::Dark.rgb(0.2) } else { Metal::Armour.lit(gg, -1) };
                if heating > 0.0 && r_out < heating {
                    stf(&FIRE, 5.0 - heating * 2.0 + gg as f64 * 0.5, dd)
                } else if after > 0.5 && !seam {
                    Metal::Dark.rgb(0.5)
                } else {
                    base
                }
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    // Its grommets where the rods enter its top.
    let rods = 5;
    let geo = d.geo;
    let span = (2 * geo.core_half - 2).max(5);
    for r in 0..rods {
        let x = -span / 2 + r * span / (rods - 1);
        let top = (ry * (1.0 - (x as f64 / rx).powi(2)).max(0.0).sqrt()) as i32;
        for dx in -1..=1 {
            ras.put(x as f32 + dx as f32, (top - 1) as f32, lin(Metal::Armour.lit(0.6, 1)));
            ras.put(x as f32 + dx as f32, top as f32, lin(Metal::Bone.lit(0.6, 1)));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // The cradle, the rods down through the collar's slot into the cocoon's
    // top, and two bone chains from the cradle's corners to its shoulders:
    // it hangs on them (art-style §1: one welded piece).
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 9);
    for r in 0..rods {
        let x = -span / 2 + r * span / (rods - 1);
        let top = (ry * (1.0 - (x as f64 / rx).powi(2)).max(0.0).sqrt()) as i32;
        let slide = (breath * 2.0).round() as i32;
        for y in (-(d.heart_drop as i32) + top - 4 + slide)..=0 {
            for dx in 0..2 {
                ras.put((x + dx) as f32 + jig as f32 * ((y + d.heart_drop as i32) as f32 / d.heart_drop as f32).clamp(0.0, 1.0), y as f32, lin(Metal::Bone.lit(0.5, if dx == 1 { -1 } else { 0 })));
            }
        }
    }
    for s in [-1.0f64, 1.0] {
        let (x0, y0) = (s * 9.0, -2.0);
        let (x1, y1) = (s * rx * 0.75 + jig, -d.heart_drop + ry * 0.62);
        band(
            &mut ras,
            &|k| (x0 + (x1 - x0) * k, y0 + (y1 - y0) * k - 2.0 * (PI * k).sin()),
            2,
            &|k, j, _| Some(if ((k * 12.0) as i32 + j) % 3 == 0 { Metal::Dark.rgb(0.3) } else { Metal::Bone.lit(0.5, 0) }),
        );
    }
    o.quads += ras.flush(o.pos, o.col);
    // The haze: specks milling 4-10 m off its skin, never in a ring; sparks
    // leaking from the cracks and falling.
    let haze = if rattle { 2.0 } else { 1.0 };
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let n = (60.0 * haze) as u64;
    for i in 0..n {
        let a = h(i, 1, 0x5EE) * TAU + t * (0.15 + 0.3 * h(i, 2, 0x5EF)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let rr = 1.0 + (4.0 + 6.0 * h(i, 3, 0x5F0)) / hr + 0.15 * (t * (0.7 + h(i, 4, 0x5F1)) + i as f64).sin();
        let (x, y) = (a.cos() * rx * rr + (t * 0.9 + i as f64).sin() * 2.0, a.sin() * ry * rr);
        let glow = 0.5 + 0.5 * (t * (2.0 + 3.0 * h(i, 5, 0x5F2)) + i as f64 * 1.7).sin();
        ras.put(x.round() as f32, y.round() as f32, lin(stf(&CRIT, 1.0 + (1.0 - glow) * 3.0 + h(i, 6, 0x5F3), dith(x, y, 0x5F4))));
    }
    for i in 0..4u64 {
        let period = 1.3 + h(i, 1, 0x5A1);
        let ph = (t / period + h(i, 2, 0x5A2)) % 1.0;
        let kk = (t / period + h(i, 2, 0x5A2)).floor() as u64;
        let a = h(i, kk, 0x5A3) * TAU;
        let (x0, y0) = (a.cos() * rx * 0.9, a.sin() * ry * 0.9);
        let fall = (10.0 + 10.0 * h(i, kk ^ 3, 0x5A4)) * ph * ph;
        ras.put(x0.round() as f32, (y0 - fall).round() as f32, lin(st(&CRIT, 1)));
    }
    o.quads += ras.flush(o.pos, o.col);
    // Fallout: a speck now and then settling to the ground's own top cell
    // and glinting, fading over 20 s.
    for (at, i) in events_in(m.last_t, t, 0.4, 1.2, 0xFA11) {
        let off = (h(i, 1, 0xFA12) - 0.5) * 50.0;
        let hc = d.heart_c();
        let r = hc.0.hypot(hc.1).max(1.0);
        let (ta, tb) = (-hc.1 / r, hc.0 / r);
        let gp = d.ground_under((hc.0 + ta * off, hc.1 + tb * off));
        m.glints.push((gp.0, gp.1, at));
    }
    m.glints.retain(|g| t - g.2 < 20.0);
    let mut rr = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
    for &(x, y, t0) in m.glints.iter() {
        let age = t - t0;
        let tw = 0.5 + 0.5 * (t * 3.0 + t0 * 7.0).sin();
        rr.put((x - d.p.mid.0).floor() as f32, (y - d.p.mid.1).floor() as f32, lin(stf(&CRIT, 2.0 + age / 20.0 * 3.0 + (1.0 - tw), dith(x, y, 0xFA13))));
    }
    o.quads += rr.flush(o.pos, o.col);
    // The core: the five rods breathing in it, their tops standing out of
    // the maw, capped; the caps rattling; slammed at the excursion.
    let mut ras = d.ras_chassis();
    for r in 0..rods {
        let x = -span / 2 + r * span / (rods - 1);
        let stand = 4.0 + 10.0 * h(r as u64, 1, 0x40D);
        let slam = if ek >= 4.0 && ek < 4.0 + 0.12 * r as f64 { 0.0 } else if ek >= 4.0 && ek < 10.0 { 1.0 } else { 0.0 };
        let lift = stand * (0.4 + 0.6 * breath) * (1.0 - slam) + if heating > 0.0 { stand * 0.4 * heating } else { 0.0 };
        let top = geo.maw_y + geo.maw_h + lift as i32;
        for y in geo.y0 - 2..top {
            for dx in 0..2 {
                ras.put(d.lx((x + dx) as f32), y as f32, lin(Metal::Bone.lit(0.5, if y % 4 == 0 || dx == 1 { -1 } else { 0 })));
            }
        }
        let hop = if rattle && h(r as u64, (t * 8.0) as u64, 0xCAB) < 0.5 { 1 + (h(r as u64, (t * 8.0) as u64, 0xCAC) * 2.0) as i32 } else { 0 };
        for dx in -1..=2 {
            for dy in 0..3 {
                let c = if dy == 1 { st(&CRIT, 2) } else { Metal::Bone.lit(0.6, 1) };
                ras.put(d.lx((x + dx) as f32), (top + dy + hop) as f32, lin(c));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    if (4.4..6.0).contains(&ek) {
        // Steam jets out of every lobe seam, sideways.
        for &b in &geo.bands {
            for side in [-1i32, 1] {
                let rows = if side > 0 { &geo.front } else { &geo.rear };
                if let Some(&(_, _, outer)) = rows.iter().find(|r| r.0 == b) {
                    let (wx, wy) = d.chassis((side * (outer + 2)) as f32, b as f32);
                    o.smoke.push((wx, wy, side as f64 * d.p.facing as f64 * 8.0, 0.8, 0.0, true));
                }
            }
        }
        let mut ras = d.ras_chassis();
        for &b in &geo.bands {
            for side in [-1i32, 1] {
                let rows = if side > 0 { &geo.front } else { &geo.rear };
                if let Some(&(_, _, outer)) = rows.iter().find(|r| r.0 == b) {
                    let len = 8 + (h(b as u64, side as u64 + 3, 0x57E) * 6.0) as i32;
                    for kk in 0..len {
                        ras.put(d.lx((side * (outer + 1 + kk)) as f32), b as f32, lin(stf(&STEAM, kk as f64 / len as f64 * 2.5, dith(kk as f64, b as f64, 0x57F))));
                    }
                }
            }
        }
        o.quads += ras.flush(o.pos, o.col);
    }
    let hc = d.heart_c();
    let li = 0.5 + 0.4 * open as f32 + 0.8 * heating as f32;
    o.lights.push((hc.0, hc.1, 60.0, light_of(st(&CRIT, 1)), li));
}

// ---- 2: fusion ----

/// An arch drone: 2 by 2 blocks, a lamp in the swarm's colour (`lit` 0 to
/// 1: easing to dark as it falters).
fn drone(ras: &mut Raster, at: (f64, f64), lc: [f32; 3], lamp: f32, lit: f64) {
    for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        ras.put((at.0 + du - 0.5).round() as f32, (at.1 + dw).round() as f32, lin(Metal::Armour.lit(0.5, 0)));
    }
    let c = if lit > 0.66 { [lc[0] * lamp, lc[1] * lamp, lc[2] * lamp] } else if lit > 0.33 { Metal::Light.lit(0.5, 0) } else { Metal::Dark.rgb(0.3) };
    ras.put(at.0.round() as f32, (at.1 + 2.0).round() as f32, lin(c));
}

fn fusion(d: &Dev, o: &mut Out) {
    let t = d.now;
    let hr = d.heart_r;
    let lev = lever();
    let (rx, ry) = (hr * 1.1, hr * 0.45);
    let (hx, hy) = (rx * 0.4, ry * 0.32);
    let hole_up = 2.0;
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let nx = rx.ceil() as i32;
    let ny = ry.ceil() as i32;
    // The knot: around every 9 s, left along the front, right along the
    // back (a step dimmer).
    let th = TAU * t / 9.0;
    let knot = (th.cos() * (rx + hx) / 2.0, th.sin());
    for w in -ny..=ny {
        for u in -nx..=nx {
            let (fu, fw) = (u as f64, w as f64);
            let q = (fu / rx).powi(2) + (fw / ry).powi(2);
            if q > 1.0 {
                continue;
            }
            let qh = (fu / hx).powi(2) + ((fw - hole_up) / hy).powi(2);
            if qh < 1.0 {
                continue;
            }
            let dd = dith(fu, fw, 0x709);
            let gg = h(u as u64 + 99, w as u64 + 99, 0x70A) as f32;
            let mid_q = ((fu / ((rx + hx) / 2.0)).powi(2) + ((fw - hole_up * 0.5) / ((ry + hy) / 2.0)).powi(2)).sqrt();
            let in_slot = (mid_q - 1.0).abs() < 0.11 && fw < hole_up + 1.0;
            let c = if in_slot {
                let front = fw < hole_up * 0.5;
                let near_knot = (fu - knot.0).abs() < 3.0 && (knot.1 < 0.0) == front;
                if near_knot { st(&HALO, 0) } else { stf(&HALO, if front { 1.6 } else { 2.6 } + 0.4 * (t * 3.0 + fu * 0.3).sin(), dd) }
            } else if q > 0.86 && fw > 0.0 {
                Metal::Light.lit(0.8, 1)
            } else if fu.abs() as i32 % 17 == 0 && q < 0.86 {
                Metal::Dark.rgb(0.3)
            } else {
                let mm = if fw > 0.0 { Metal::Light } else { Metal::Bone };
                mm.lit(0.5 + 0.1 * gg, if fw > ry * 0.3 { 1 } else if fw < -ry * 0.5 { -1 } else { 0 })
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 8);
    for i in 0..(d.heart_drop - ry) as i32 {
        for dx in -1..=1 {
            ras.put(dx as f32, -(i as f32), lin(Metal::Bone.lit(0.5, if dx == 1 { -1 } else { 0 })));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Arches: 5 off its upper rim, each an upward half-ellipse held at its
    // top by a drone; one escaping on a footfall, every 2-3 min, and two
    // others hauling it back.
    let (et, ei) = d.drum_event(120.0, 180.0, 0xE5A);
    let ek = t - et;
    let n_arch = 5u64;
    let escaping = (ei % n_arch) as usize;
    let ff = d.since_footfall();
    let wob = if ff < 2.0 { 2.0 * (1.0 - ff / 2.0) * (ff * 9.0).sin() } else { 0.0 };
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let mut flash = None;
    for i in 0..n_arch as usize {
        let fu = -rx * 0.75 + rx * 1.5 * i as f64 / (n_arch - 1) as f64;
        let foot_w = (1.0 - (fu / rx).powi(2)).max(0.0).sqrt() * ry;
        let half = 3.0 + 2.0 * h(i as u64, 1, 0xA2C);
        // (Its top at least 0.4 of its span over its feet: never a sag.)
        let mut tall = (8.0 + 12.0 * h(i as u64, 2, 0xA2D)).max(0.8 * half);
        let (dt0, di) = last_event(t + i as f64 * 1.7, 3.0, 6.0, 0xA2E + i as u64);
        let drift_k = smooth((t + i as f64 * 1.7 - dt0) / 1.5);
        let drift_prev = (h(di.saturating_sub(1), i as u64, 0xA2F) - 0.5) * 4.0;
        let drift_now = (h(di, i as u64, 0xA2F) - 0.5) * 4.0;
        let mut drift = drift_prev + (drift_now - drift_prev) * drift_k + wob;
        let mut lit = 1.0;
        let whip = 30.0 * lev[1];
        if i == escaping && (-0.5..3.0).contains(&ek) {
            if ek < 0.0 {
                // (Its drone faltering as the foot hangs: easing to dark and
                // back at 4 Hz.)
                lit = 0.5 + 0.5 * (ek * TAU * 4.0).cos();
            } else if ek < 0.9 {
                let kk = smooth((ek / 0.3).min(1.0));
                tall += (whip - tall) * kk;
                drift += 6.0 * kk;
                flash = Some(d.heart_pt(fu + drift, foot_w + tall));
            } else {
                let kk = 1.0 - smooth((ek - 0.9) / 1.2);
                tall += (whip - tall) * kk;
                drift += 6.0 * kk;
            }
        }
        let bob = 0.5 * (t * 1.3 + i as f64).sin();
        let top = (fu + drift, foot_w + tall + bob);
        band(
            &mut ras,
            &|k: f64| {
                let a = PI * k;
                (fu - half * a.cos() + drift * a.sin(), foot_w + (tall + bob) * a.sin())
            },
            2,
            &|k, _, dd| {
                let foot = 1.0 - (PI * k).sin();
                Some(stf(&HALO, 3.0 - 2.0 * foot + 0.5 + 0.5 * (t * 4.0 + k * 9.0).sin(), dd))
            },
        );
        drone(&mut ras, top, d.lc, d.lamp, lit);
        if i == escaping && (0.3..2.1).contains(&ek) {
            for (j, side) in [(1.0, -1.0), (2.0, 1.0)] {
                let kk = smooth(((ek - 0.3) / 0.6).min(1.0));
                drone(&mut ras, (top.0 + side * (3.0 - 2.0 * kk) * j, top.1 + 2.0 * kk), d.lc, d.lamp, 1.0);
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    if let Some(at) = flash {
        let g = d.ground_under(at);
        o.lights.push((g.0, g.1, 60.0, light_of(st(&HALO, 2)), 1.4));
        o.lights.push((at.0, at.1, 40.0, light_of(st(&HALO, 1)), 1.2));
    }
    // The core: a magnetic bottle, coil rings every 8 m, a pinch thread down
    // its middle, a bead swelling and running down it now and then.
    let geo = d.geo;
    let mut ras = d.ras_chassis();
    let (top, bot) = (geo.maw_y, geo.y0 + geo.mouth_h);
    let ring_half = (geo.core_half + 2).min(7);
    let (bt, _) = last_event(t, 4.0, 7.0, 0xBEAD);
    let bead_y = top as f64 - (t - bt) * 20.0;
    for y in bot..top {
        for dx in -1..=0 {
            let near = (y as f64 - bead_y).abs() < 2.5;
            ras.put(d.lx(dx as f32), y as f32, lin(if near { st(&HALO, 0) } else { st(&HALO, 2) }));
            if near {
                for kk in [-2i32, -1, 1, 2] {
                    ras.put(d.lx((dx + kk) as f32), y as f32, lin(st(&HALO, 1)));
                }
            }
        }
        if (y - bot) % 8 == 0 {
            for x in -ring_half..=ring_half {
                for dy in 0..2 {
                    if x.abs() >= ring_half - 1 || dy == 0 {
                        ras.put(d.lx(x as f32), (y + dy) as f32, lin(Metal::Bone.lit(0.6, if dy == 0 { 1 } else { 0 })));
                    }
                }
            }
        }
    }
    // The crown: a plasma arch from the rear lobe's shoulder over the V of
    // sky to the front lobe's crown, its apex 10 m over the crowns, held
    // there by two drones.
    let a0 = geo.stacks.first().copied().unwrap_or(geo.shoulder);
    let a1 = geo.crown;
    let peak = a0.1.max(a1.1) as f64 + 10.0;
    let arch = |k: f64| -> (f64, f64) {
        let x = a0.0 as f64 + (a1.0 - a0.0) as f64 * k;
        let base = a0.1 as f64 + (a1.1 - a0.1) as f64 * k;
        // (Its apex half way along, over the V of sky.)
        let lift = (peak - a0.1.max(a1.1) as f64) + (a0.1.max(a1.1) as f64 - base);
        (d.lx(x as f32) as f64, base + lift * (PI * k).sin() + 0.6 * (t * 5.0 + k * 20.0).sin())
    };
    band(&mut ras, &arch, 2, &|k, _, dd| {
        let foot = 1.0 - (PI * k).sin();
        Some(stf(&HALO, 3.0 - 2.0 * foot + 0.5, dd))
    });
    let apex_x = (a0.0 + a1.0) as f64 / 2.0;
    for side in [-3.0, 3.0] {
        let at = (d.lx((apex_x + side) as f32) as f64, peak + 3.0 + 0.5 * (t * 1.7 + side).sin());
        drone(&mut ras, at, d.lc, d.lamp, 1.0);
    }
    o.quads += ras.flush(o.pos, o.col);
    let hc = d.heart_c();
    o.lights.push((hc.0, hc.1, 60.0, light_of(st(&HALO, 2)), 0.7 + 0.4 * d.fill));
    let (ax, ay) = d.chassis(apex_x as f32, peak as f32);
    o.lights.push((ax, ay, 40.0, light_of(st(&HALO, 2)), 0.6));
}

// ---- 3: antimatter ----

fn antimatter(d: &Dev, o: &mut Out) {
    let t = d.now;
    let hr = d.heart_r;
    let lev = lever();
    // A strike coming (the simulation's ground strike: decided as the foot
    // starts to hang, landing on the stamp).
    let warn = d.a.events.iter().filter(|e| e.0 == AccEventKind::Flare && t >= e.3 - 1.0 && t < e.3 + 3.0).map(|e| (e.1, e.2, e.3)).next();
    let warning = warn.is_some_and(|w| t < w.2);
    // The gimbal: three bone ribs, 2 blocks thick, through a hub welded
    // under the cradle and a second hub at the bottom, turning about that
    // axle; the half of each rib behind the stars drawn first.
    let hub_top = hr * 0.95;
    let hub_bot = -hr * 0.95;
    let ribs: Vec<(f64, f64)> = [7.0f64, 11.0, 13.0].iter().enumerate().map(|(i, per)| (hr * (0.78 + 0.08 * i as f64), (TAU * t / per + i as f64 * 1.3).cos())).collect();
    let rib_half = |ras: &mut Raster, back: bool| {
        for &(r, c) in &ribs {
            // (Its outline seen as it turns: an ellipse r*c wide, back half
            // where its depth is negative.)
            band(
                ras,
                &|k| {
                    let a = PI * (if back { 1.0 + k } else { k }) - PI / 2.0;
                    (a.cos() * r * c, a.sin() * hub_top.max(-hub_bot))
                },
                2,
                &|_, j, _| Some(Metal::Bone.lit(0.5, if back { -1 } else if j == 0 { 1 } else { 0 })),
            );
        }
    };
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    rib_half(&mut ras, true);
    o.quads += ras.flush(o.pos, o.col);
    // Two stars orbiting every 5 s, seen edge on: A 7 m, B 10 m, 16 m apart,
    // whichever is behind hidden where they overlap; a stream B to A.
    let th = TAU * t / 5.0;
    let (ra_, rb): (f64, f64) = (3.5 + if warning { 1.0 } else { 0.0 }, 5.0);
    let (xa, za) = (th.cos() * 9.4, th.sin());
    let (xb, zb) = (-th.cos() * 6.6, -th.sin());
    let mut stars = [(xa, za, ra_, 0usize), (xb, zb, rb, 1usize)];
    stars.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let thick = if warning { 4 } else { 2 };
    band(&mut ras, &|k| (xb + (xa - xb) * k, (PI * k).sin() * 3.0 * th.sin().signum()), thick, &|_, _, _| Some(st(&PLASMA, 2)));
    // (White only as a strike is let out, and on A coming out of eclipse.)
    let out_of_eclipse = ((xa - xb).abs() < ra_ + rb + 1.0) && za > zb && th.cos().abs() > 0.2;
    for &(x, _z, r, which) in &stars {
        let n = r.ceil() as i32;
        for w in -n..=n {
            for u in -n..=n {
                let q = ((u * u + w * w) as f64).sqrt() / r;
                if q > 1.0 {
                    continue;
                }
                let dd = dith(x + u as f64, w as f64, 0x57A);
                let white = which == 0 && (warning || out_of_eclipse) && q < 0.35;
                let c = if white { st(&PLASMA, 0) } else if which == 0 { stf(&PLASMA, 1.0 + q * 1.2, dd) } else { stf(&PLASMA, 2.0 + q * 1.2, dd) };
                ras.put((x + u as f64).round() as f32, w as f32, lin(c));
            }
        }
    }
    rib_half(&mut ras, false);
    // The hubs.
    for (y, w, hh) in [(hub_top, 3, 2), (hub_bot, 2, 1)] {
        for u in -w..=w {
            for k in -hh..=hh {
                ras.put(u as f32, (y + k as f64).round() as f32, lin(Metal::Bone.lit(0.6, if k > 0 { 1 } else { 0 })));
            }
        }
    }
    // (The bottom hub leaking a mote about every 2 s.)
    let (mt, _) = last_event(t, 1.5, 2.5, 0x307E);
    let mk = t - mt;
    if mk < 1.2 {
        ras.put(0.0, (hub_bot - 2.0 - mk * 10.0).round() as f32, lin(st(&PLASMA, 3)));
    }
    o.quads += ras.flush(o.pos, o.col);
    // The hub welded to the cradle by a short neck.
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 9);
    for y in -(d.heart_drop - hub_top) as i32..=0 {
        for dx in -1..=1 {
            ras.put(dx as f32, y as f32, lin(Metal::Bone.lit(0.5, if dx == 1 { -1 } else { 0 })));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // The double blink: dimmer as one star passes behind the other.
    let overlap = ((ra_ + rb - (xa - xb).abs()) / (ra_ + rb)).clamp(0.0, 1.0);
    let blink = 1.0 - overlap * if za < zb { 0.45 } else { 0.2 };
    let hc = d.heart_c();
    o.lights.push((hc.0, hc.1, 60.0, light_of(st(&PLASMA, 2)), (0.9 + 0.4 * d.fill) * blink as f32));
    // Annihilations: 1-3 a second (more on the lever), 10-60 m from the
    // heart, a white point growing to a violet ring and gone in 0.4 s.
    let rate = 5.0 * lev[2];
    for slot in 0..4u64 {
        let kk = (t * rate).floor() as u64 - slot;
        if h(kk, 1, 0xA77) > 0.4 {
            continue;
        }
        let born = kk as f64 / rate + h(kk, 2, 0xA78) / rate;
        let age = t - born;
        if !(0.0..0.4).contains(&age) {
            continue;
        }
        let a = h(kk, 3, 0xA79) * TAU;
        let r = 10.0 + 50.0 * h(kk, 4, 0xA7A);
        flash_ball(d, o, (hc.0 + a.cos() * r, hc.1 + a.sin() * r), age / 0.4, 1.5);
    }
    // The strike: a mote falling from the heart to the ground point at a
    // steady speed as the foot hangs, then on the stamp a filled flash (the
    // simulation's blast throws the ground); sparkles on the crater floor.
    if let Some((x, y, t0)) = warn {
        if t < t0 {
            let kk = (t - (t0 - 1.0)).clamp(0.0, 1.0);
            let p = (hc.0 + (x - hc.0) * kk, hc.1 + (y - hc.1) * kk);
            let mut rr = d.ras_world(p);
            for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                rr.put(du, dw, lin(st(&PLASMA, 1)));
            }
            o.quads += rr.flush(o.pos, o.col);
            o.lights.push((p.0, p.1, 20.0, light_of(st(&PLASMA, 1)), 0.8));
        } else {
            let age = t - t0;
            let size = (4.0 + 4.0 * h(t0.to_bits() >> 12, 1, 0x5B9)) * lev[2];
            if age < 0.75 {
                let k = if age < 0.15 { age / 0.15 } else { 1.0 + (age - 0.15) / 0.6 };
                flash_sphere(d, o, (x, y), k, size);
                o.lights.push((x, y, 90.0, light_of(st(&PLASMA, 0)), 2.5 * (1.0 - (age / 0.75) as f32)));
            } else {
                let mut rr = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
                for i in 0..6u64 {
                    if h(i, (t * 10.0) as u64, 0x5BA) < 0.4 {
                        let r = x.hypot(y).max(1.0);
                        let off = (h(i, 1, 0x5BB) - 0.5) * 8.0;
                        let q = d.ground_under((x - y / r * off + x / r * 6.0, y + x / r * off + y / r * 6.0));
                        rr.put((q.0 - d.p.mid.0).floor() as f32, (q.1 - d.p.mid.1).floor() as f32 + 1.0, lin(st(&PLASMA, 1)));
                    }
                }
                o.quads += rr.flush(o.pos, o.col);
            }
        }
    }
    // Zaps: an arc from the nearer star to the cutter, then a flash.
    for e in d.a.events.iter().filter(|e| e.0 == AccEventKind::Zap) {
        let age = t - e.3;
        if !(0.0..0.5).contains(&age) {
            continue;
        }
        let star = if za > zb { d.heart_pt(xa, 0.0) } else { d.heart_pt(xb, 0.0) };
        if age < 0.1 {
            let mut rr = d.ras_world(star);
            let (dx, dy) = (e.1 - star.0, e.2 - star.1);
            let n = dx.hypot(dy).ceil() as i32;
            let mut jag = 0.0;
            for s in 0..=n {
                let k = s as f64 / n.max(1) as f64;
                jag += (h(s as u64, (t * 30.0) as u64, 0x2A1) - 0.5) * 1.2;
                let (px, py) = (-dy / n.max(1) as f64, dx / n.max(1) as f64);
                rr.put((dx * k + px * jag).round() as f32, (dy * k + py * jag).round() as f32, lin(st(&PLASMA, 1)));
            }
            o.quads += rr.flush(o.pos, o.col);
        }
        flash_ball(d, o, (e.1, e.2), (age / 0.4).min(1.0), 2.5);
        o.lights.push((e.1, e.2, 30.0, light_of(st(&PLASMA, 1)), 1.5 * (1.0 - age as f32 / 0.5)));
    }
    // The core: a trap column, cages rising with a point of light in each
    // (cells being packed).
    let geo = d.geo;
    let mut ras = d.ras_chassis();
    let (top, bot) = (geo.maw_y as f64, (geo.y0 + geo.mouth_h) as f64);
    let span = top - bot;
    for i in 0..6 {
        let y = bot + ((t * 3.0 + i as f64 * span / 6.0) % span);
        for dx in -2..=1 {
            for dy in 0..4 {
                if dx == -2 || dx == 1 || dy == 0 || dy == 3 {
                    ras.put(d.lx(dx as f32), (y + dy as f64).floor() as f32, lin(Metal::Bone.lit(0.5, 0)));
                }
            }
        }
        ras.put(d.lx(-1.0), (y + 1.5).floor() as f32, lin(st(&PLASMA, 1)));
    }
    // An arc between the horns' tips now and then.
    if geo.stacks.len() >= 2 {
        let (at, _) = last_event(t, 2.0, 5.0, 0x4A2);
        if t - at < 0.2 {
            let (a, b) = (geo.stacks[0], geo.stacks[1]);
            let n = (b.0 - a.0).abs().max(1);
            for s in 0..=n {
                let k = s as f64 / n as f64;
                let x = a.0 as f64 + (b.0 - a.0) as f64 * k;
                let y = a.1 as f64 + (b.1 - a.1) as f64 * k + 2.0 * (PI * k).sin() + (h(s as u64, (t * 40.0) as u64, 0x4A3) - 0.5) * 2.0;
                ras.put(d.lx(x as f32), y.round() as f32, lin(st(&PLASMA, 1)));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
}

/// A small annihilation: a white point growing into a filled violet ball
/// `r` blocks across, its rim dimmer, fading as `k` goes 0 to 1.
fn flash_ball(d: &Dev, o: &mut Out, at: (f64, f64), k: f64, r: f64) {
    let mut rr = d.ras_world(at);
    if k < 0.15 {
        rr.put(0.0, 0.0, lin(st(&PLASMA, 0)));
    } else {
        let rad = r * (0.5 + 0.5 * k);
        let n = rad.ceil() as i32;
        for w in -n..=n {
            for u in -n..=n {
                let q = ((u * u + w * w) as f64).sqrt() / rad;
                if q > 1.0 {
                    continue;
                }
                let dd = dith(at.0 + u as f64, at.1 + w as f64, 0x919);
                let step = 1.0 + q * 1.5 + k * 2.5;
                if step < 5.0 {
                    rr.put(u as f32, w as f32, lin(stf(&PLASMA, step, dd)));
                }
            }
        }
    }
    o.quads += rr.flush(o.pos, o.col);
}

/// The strike's flash: a filled sphere `size` m across, white at its first
/// frames, then rings of PLASMA 1, 2, 3 from the middle out, dithered;
/// growing over `k` 0 to 1, fading 1 to 2.
fn flash_sphere(d: &Dev, o: &mut Out, at: (f64, f64), k: f64, size: f64) {
    let mut rr = d.ras_world(at);
    let rad = size / 2.0 * k.min(1.0).max(0.2);
    let fade = (k - 1.0).max(0.0);
    let n = rad.ceil() as i32;
    for w in -n..=n {
        for u in -n..=n {
            let q = ((u * u + w * w) as f64).sqrt() / rad.max(0.5);
            if q > 1.0 {
                continue;
            }
            let dd = dith(at.0 + u as f64, at.1 + w as f64, 0x91A);
            let step = if k < 0.35 { 0.0 } else { 1.0 + q * 2.0 + fade * 3.0 };
            if step < 5.0 {
                rr.put(u as f32, w as f32, lin(stf(&PLASMA, step, dd)));
            }
        }
    }
    o.quads += rr.flush(o.pos, o.col);
}

// ---- 4: the black hole ----

fn black_hole(d: &Dev, o: &mut Out, m: &mut Mem) {
    let t = d.now;
    let lev = lever();
    let eats = |e: &&(AccEventKind, f64, f64, f64, u32)| matches!(e.0, AccEventKind::EatCell | AccEventKind::EatRubble | AccEventKind::EatCutters) && t >= e.3;
    // Its appetite: each thing eaten counts as it arrives, easing in and
    // dying away, so the disk brightens and dims with no jump.
    let appetite: f64 = d.a.events.iter().filter(eats).map(|e| smooth((t - e.3) / 2.0) * (-(t - e.3) / 4.0).exp() / 5.0).sum::<f64>().min(1.0);
    let glow = appetite * 3.0;
    // The meal: it starts when it has eaten hard the last 2 s, never within
    // 180 s of the last; the hole lowers 10 m over 2 s, holds while it eats
    // (3 s at least), rises over 3 s; its jets fire once, 2 s in.
    let recent = d.a.events.iter().filter(eats).filter(|e| t - e.3 < 2.0).count();
    let start_now = recent >= 4 && m.meal.is_none_or(|(s, _)| t - s > 180.0);
    if start_now {
        m.meal = Some((t, t + 3.0));
    }
    if let Some((s, until)) = m.meal.as_mut() {
        if recent >= 2 && t - *s < 60.0 {
            *until = until.max(t + 0.0);
        }
        let _ = s;
    }
    let (lower, jets) = match m.meal {
        Some((s, until)) => {
            let down = smooth((t - s) / 2.0);
            let up = if t > until { smooth((t - until) / 3.0) } else { 0.0 };
            (10.0 * down * (1.0 - up), (2.0..3.5).contains(&(t - s)))
        }
        None => (0.0, false),
    };
    // On a footfall the fields stutter and the hole slips off centre (one
    // way for the whole slip, by the footfall's own number).
    let ff = d.since_footfall();
    let fall_no = d.a.stride.map_or(0, |s| (s.6 * 10.0) as u64);
    let slip = if ff < 0.6 { (1.0 - ff / 0.6) * 2.0 * if h(fall_no, 1, 0x511) < 0.5 { -1.0 } else { 1.0 } } else { 0.0 };
    let stutter = if ff < 0.3 { [1usize, 3, 5, 3][((ff / 0.075) as usize).min(3)] } else { 0 };
    let mut ras = d.ras_heart(0.0, (slip, -lower));
    // The disk: 34 m across, seen nearly edge on; its approaching side
    // bright, its receding side dull; the far side's lensed arc over the top.
    let (dr, dh) = (17.0, 3.0);
    let base = 4.0 - glow;
    for u in -(dr as i32)..=(dr as i32) {
        for w in -(dh as i32)..=(dh as i32) {
            let q = (u as f64 / dr).powi(2) + (w as f64 / dh).powi(2);
            if q > 1.0 || (u as f64).abs() < 6.0 && w <= 1 && w >= -1 {
                continue;
            }
            let side = (u as f64 / dr + 1.0) / 2.0;
            let swirl = 0.4 * (t * 3.0 - u as f64 * 0.5).sin();
            ras.put(u as f32, w as f32, lin(stf(&FIRE, (base * 0.3 + side * 4.0 + swirl).clamp(0.0, 5.0), dith(u as f64, w as f64, 0xD15))));
        }
    }
    band(&mut ras, &|k| {
        let a = PI * k;
        (a.cos() * 9.0, 2.0 + a.sin() * 7.5)
    }, 1, &|k, _, dd| Some(stf(&FIRE, (base * 0.25 + (1.0 - k) * 3.0).clamp(0.0, 5.0), dd)));
    // The hole: black, 12 m, a photon ring.
    for w in -7..=7 {
        for u in -7..=7 {
            let r = ((u * u + w * w) as f64).sqrt();
            if r <= 6.0 {
                ras.put(u as f32, w as f32, lin(Metal::Dark.rgb(0.0)));
            } else if r <= 7.0 {
                ras.put(u as f32, w as f32, lin(FIRE.0[0]));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // The grip: four bone talons from the cradle curving down round the hole
    // like a bird's foot round a ball, not mirrored (the front pair past the
    // equator, the left 4 m lower; the rear pair a step darker, above it);
    // the field only at their tips and in three cusp arcs between them,
    // bowing in toward the hole, a pulse running tip to tip every 1.5 s.
    // (Tips: x out, y; the front pair under the disk, the left lower.)
    let talons: [(f64, f64, bool); 4] = [(-1.0, -12.0, true), (1.0, -9.0, true), (-1.0, 6.0, false), (1.0, 5.0, false)];
    let catch = if (0.6..1.2).contains(&ff) { 1.0 } else { 0.0 };
    let mut tips = Vec::new();
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let cr = d.heart_drop - 2.0;
    for &(s, tip_w, front) in &talons {
        let root = (s * 6.0, cr);
        let mid = (s * 20.0, if front { 4.0 } else { 12.0 });
        let tip = (s * (if front { 10.0 } else { 18.0 } - catch * if s < 0.0 && front { 1.0 } else { 0.0 }), tip_w);
        tips.push((tip, front));
        band(
            &mut ras,
            &|k| {
                if k < 0.5 {
                    let q = k / 0.5;
                    (root.0 + (mid.0 - root.0) * q, root.1 + (mid.1 - root.1) * q)
                } else {
                    let q = (k - 0.5) / 0.5;
                    (mid.0 + (tip.0 - mid.0) * q, mid.1 + (tip.1 - mid.1) * q)
                }
            },
            4,
            &|k, j, _| {
                let w = (4.0 * (1.0 - k * 0.75)).ceil() as i32;
                if j >= w {
                    return None;
                }
                Some(Metal::Bone.lit(0.5, if !front { -1 } else if j == 0 { 1 } else { 0 }))
            },
        );
        for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, -1.0), (1.0, -1.0)] {
            ras.put((tip.0 + du).round() as f32, (tip.1 + dw).round() as f32, lin(st(&ION, if stutter > 0 { stutter } else { 1 })));
        }
    }
    // The cusp arcs: front-left to rear-left, front-left to front-right
    // (under it), front-right to rear-right.
    let pulse = (t / 1.5) % 1.0 * 3.0;
    for (ai, &(a, b)) in [(2usize, 0usize), (0, 1), (1, 3)].iter().enumerate() {
        let (pa, pb) = (tips[a].0, tips[b].0);
        band(
            &mut ras,
            &|k| {
                let (mx, my) = ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0);
                let ml = mx.hypot(my).max(1.0);
                let bow = -3.0 * (PI * k).sin();
                (pa.0 + (pb.0 - pa.0) * k + mx / ml * bow, pa.1 + (pb.1 - pa.1) * k + my / ml * bow)
            },
            2,
            &|k, _, _| {
                // (Gaps where it crosses the disk.)
                let x = pa.0 + (pb.0 - pa.0) * k;
                let y = pa.1 + (pb.1 - pa.1) * k;
                if y.abs() < 4.5 && x.abs() < 18.0 {
                    return None;
                }
                let hot = (ai as f64 + k - pulse).abs() < 0.12;
                Some(st(&ION, if stutter > 0 { stutter } else if hot { 0 } else { 3 }))
            },
        );
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 9);
    o.quads += ras.flush(o.pos, o.col);
    let hc = d.heart_pt(slip, -lower);
    // Its jets, once a meal: ION, sideways.
    if jets {
        let reach = (60.0 * lev[3].sqrt()) as i32;
        let mut ras = d.ras_heart(0.0, (slip, -lower));
        for s in [-1.0f32, 1.0] {
            for kk in 8..8 + reach {
                for j in -1..=1 {
                    ras.put(s * kk as f32, j as f32, lin(stf(&ION, (kk as f64 / (8 + reach) as f64) * 1.5, dith(kk as f64, j as f64, 0x7E7))));
                }
            }
        }
        o.quads += ras.flush(o.pos, o.col);
        o.lights.push((hc.0, hc.1, 60.0, light_of(st(&ION, 1)), 1.6));
    }
    // What it eats: each cell of ground sends some 20 specks of dust up a
    // twisting column into it (more on the lever), turning to fire near the
    // hole; rubble the same, bigger; swallowed cutters spiral in over 3 s.
    let per = (20.0 * lev[3]).round().max(1.0) as u64;
    let mut ras = d.ras_world(hc);
    for (kk, e) in d.a.events.iter().enumerate() {
        let age = t - e.3;
        let (dx, dy) = (e.1 - hc.0, e.2 - hc.1);
        let r0 = dx.hypot(dy).max(1.0);
        let a0 = dy.atan2(dx);
        match e.0 {
            AccEventKind::EatCell | AccEventKind::EatRubble => {
                for sp in 0..per {
                    let delay = h(kk as u64, sp, 0xD56) * 0.8;
                    let dur = 2.2;
                    let q = (age - delay) / dur;
                    if !(0.0..1.0).contains(&q) {
                        continue;
                    }
                    let r = r0 * (1.0 - q * q);
                    let width = 3.0 + 3.0 * (1.0 - q);
                    let a = a0 + (r0 - r) / 15.0 * TAU * 0.25 + (h(kk as u64, sp, 0xD58) - 0.5) * width / r.max(4.0);
                    let near = r < 10.0;
                    let c = if near { if r < 5.0 { FIRE.0[1] } else { FIRE.0[3] } } else { st(&DUST, 1 + (h(kk as u64, sp, 0xD57) * 4.0) as usize) };
                    let sz = if e.0 == AccEventKind::EatRubble && sp % 4 == 0 { 1 } else { 0 };
                    for du in 0..=sz {
                        for dw in 0..=sz {
                            ras.put((a.cos() * r).round() as f32 + du as f32, (a.sin() * r).round() as f32 + dw as f32, lin(c));
                        }
                    }
                }
            }
            AccEventKind::EatCutters => {
                let dur = 3.0;
                if !(0.0..dur + 0.3).contains(&age) {
                    continue;
                }
                if age >= dur {
                    // (The flash on the disk's bright side.)
                    ras.put(-10.0, 0.0, lin(FIRE.0[0]));
                    ras.put(-9.0, 0.0, lin(FIRE.0[1]));
                    continue;
                }
                let q = age / dur;
                let r = r0 * (1.0 - q).powf(1.3);
                let turns = 1.5 * lev[3].sqrt().clamp(1.0, 2.0);
                let a = a0 + q * TAU * turns;
                let lampc = if q < 0.5 { [d.lc[0] * d.lamp, d.lc[1] * d.lamp, d.lc[2] * d.lamp] } else { FIRE.0[5] };
                let len = 1 + (q * 4.0) as i32;
                for s in 0..len {
                    let rr = r + s as f64;
                    let c = if s == 0 { lampc } else { Metal::Armour.lit(0.5, 0) };
                    ras.put((a.cos() * rr).round() as f32, (a.sin() * rr).round() as f32, lin(c));
                }
            }
            _ => {}
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Each meal of a cutter a pulse of light up the stalk and the core.
    let last_meal = d.a.events.iter().filter(|e| e.0 == AccEventKind::EatCutters).map(|e| e.3 + 3.0).fold(-1e9, f64::max);
    let mk = t - last_meal;
    if (0.0..1.5).contains(&mk) {
        let geo = d.geo;
        let mut ras = d.ras_chassis();
        let y = -d.heart_drop + (geo.maw_y as f64 + d.heart_drop) * mk / 1.5;
        for dy in 0..4 {
            for dx in -1..=0 {
                ras.put(d.lx(dx as f32), (y + dy as f64).floor() as f32, lin(st(&ION, 0)));
            }
        }
        o.quads += ras.flush(o.pos, o.col);
    }
    // Smoke within 80 m drawn into it, spiralling.
    for i in 0..12 {
        let a = TAU * i as f64 / 12.0 + t * 0.2;
        for r in [25.0, 50.0, 75.0] {
            let at = (hc.0 + a.cos() * r, hc.1 + a.sin() * r);
            let inward = (-a.cos(), -a.sin());
            let swirl = (-a.sin(), a.cos());
            let sp = 6.0 * (1.0 - r / 100.0) as f32 + 2.0;
            o.smoke_movers_push(at, 14.0, ((inward.0 * 0.8 + swirl.0 * 0.5) as f32 * sp, (inward.1 * 0.8 + swirl.1 * 0.5) as f32 * sp));
        }
    }
    // Its light: dim idle, hot as it eats.
    o.lights.push((hc.0, hc.1, 60.0, light_of(FIRE.0[3]), 0.25 + 0.3 * glow as f32));
    o.lights.push((hc.0, hc.1, 40.0, light_of(st(&ION, 2)), if stutter > 0 { 0.2 } else { 0.4 }));
}

impl Out<'_> {
    /// Air pushed (the fluid smoke's movers): only in the game.
    fn smoke_movers_push(&mut self, at: (f64, f64), r: f64, vel: (f32, f32)) {
        // (The viewer never takes them: kept to a frame's worth.)
        let mut m = MOVERS.lock().unwrap();
        if m.len() < 600 {
            m.push((at, r, vel));
        }
    }
}

/// Air the devices push this frame, taken by the game's smoke (the viewer
/// throws it away).
static MOVERS: std::sync::Mutex<Vec<((f64, f64), f64, (f32, f32))>> = std::sync::Mutex::new(Vec::new());

pub fn take_movers() -> Vec<((f64, f64), f64, (f32, f32))> {
    std::mem::take(&mut *MOVERS.lock().unwrap())
}
