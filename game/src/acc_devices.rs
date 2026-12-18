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
static SPECTACLE: std::sync::Mutex<[f64; 8]> = std::sync::Mutex::new([1.0; 8]);

pub fn set_spectacle(f: [f64; 8]) {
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

/// The parts engine's lever factors: flow, cascade, token (1 where nobody set them: the
/// machine viewer).
static PARTS_LEVER: std::sync::Mutex<[f64; 4]> = std::sync::Mutex::new([1.0, 1.0, 1.0, 0.5]);

pub fn set_parts_lever(f: [f64; 4]) {
    *PARTS_LEVER.lock().unwrap() = f;
}

pub fn parts_lever() -> [f64; 4] {
    *PARTS_LEVER.lock().unwrap()
}

fn lever() -> [f64; 8] {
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
    /// Its fire's level (0 to 1, banked down over 3 s when it goes out).
    pub heat: f64,
    /// Seconds since it was drawn going out (negative while it burns).
    pub since_out: f64,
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
    /// Fire and hot gas for the fluid (the black hole's lower jet where it strikes).
    pub fire: &'a mut Vec<crate::energy_art::FirePuff>,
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
    #[allow(dead_code)]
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
    pub fn since_footfall(&self) -> f64 {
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
            // (No lit lips: the plates rest; its colour shows only where its medium does,
            // through glass: the director's habit 25, "Tron trim", 17 Dec.)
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
                        return Some(if (ax - bx).abs() == reach || dy == depth - 1 { Metal::Dark.rgb(0.25) } else { Metal::Dark.rgb(0.0) });
                    }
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
    // The reactor (Benjamin, 17 Dec: "make the furnace reactor more
    // technologically appropriate"; the molten ladle's lava "accidentally
    // falls from it and it's ugly"): a banded pressure vessel. Its firebox
    // door low on its face with a grate glowing through it, cooling fins
    // down its flanks, two gauges, inspection ports pulsing with the beat,
    // an ash hopper under it with a grate (sparks fall from it now and
    // then), a hood over it gathering its fumes into the duct up the stalk.
    // (Banked down over 3 s as it goes out: the fire line sinks, the glow steps darker.)
    let burning = d.heat > 0.02;
    let dim = 2.5 * (1.0 - d.heat);
    let beat = d.beat as f64;
    let (half_w, half_h) = ((hr * 0.78) as i32, (hr * 0.82) as i32);
    let hood_h = 6;
    let hop_h = 6;
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    // The hopper under it, narrowing to its grate.
    for k in 0..hop_h {
        let w = -half_h - 1 - k;
        let hw = half_w - 2 - k * (half_w - 4) / hop_h;
        for u in -hw..=hw {
            // (The grate's glow in a few uneven blocks, each on its own clock: never a row of teeth.)
            let glint = burning && h((u + 64) as u64, ((t + h((u + 64) as u64, 1, 0x6A7) * 2.0) / 1.3) as u64, 0x6A8) < 0.25;
            let c = if u.abs() == hw { Metal::Dark.lit(0.35, 0) } else if k == hop_h - 1 { if glint { FIRE.0[4] } else { Metal::Dark.rgb(0.12) } } else { Metal::Armour.lit(0.4, -1) };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    // The vessel.
    for w in -half_h..=half_h {
        // (Rounded shoulders top and bottom.)
        let edge_in = ((w.abs() - (half_h - 4)).max(0)) as i32;
        let hw = half_w - edge_in;
        for u in -hw..=hw {
            let gg = h((u + 99) as u64, (w + 99) as u64, 0x1AD);
            let band = (w + half_h) % 7 == 0;
            let rim = u.abs() >= hw - 1;
            let c = if rim {
                Metal::Dark.lit(0.4, 0)
            } else if band {
                if u % 4 == 0 { Metal::Bone.lit(0.5, 1) } else { Metal::Dark.lit(0.35, 0) }
            } else {
                stf(&SOOT, 1.0 + gg * 1.2 + 0.8 * ((w + half_h) as f64 / (2 * half_h) as f64), dith(u as f64, w as f64, 0x1AC))
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    // Cooling fins down its flanks.
    for w in (-half_h + 5..half_h - 4).step_by(3) {
        for s in [-1i32, 1] {
            for k in 1..=3 {
                ras.put((s * (half_w + k)) as f32, w as f32, lin(if k == 3 { Metal::Light.lit(0.4, 0) } else { Metal::Armour.lit(0.45, 0) }));
            }
        }
    }
    // The firebox door, low on its face and off to one side: a frame, horizontal slats, the fire
    // behind. (Benjamin, 18 Dec: "it looks like a face and it's terrifying": the centred barred
    // door was a grin and the paired ports above it eyes; now nothing on it pairs or centres.)
    let (dw, dh, dy) = (half_w / 3, half_h / 3, -half_h + 4);
    let du0 = half_w / 3;
    for w in dy..=dy + dh {
        for uu in -dw..=dw {
            let u = uu + du0;
            let frame = uu.abs() == dw || w == dy || w == dy + dh;
            let bar = (w - dy) % 3 == 0;
            let c = if frame {
                Metal::Light.lit(0.5, 0)
            } else if bar {
                Metal::Dark.rgb(0.15)
            } else if !burning && (0.0..40.0).contains(&d.since_out) && {
                // (8-15 embers stay in the grate for 20-40 s, each stepping FIRE 4, 5, then soot,
                // one at a time: the director, round 2.)
                let e = dith(u as f64, w as f64, 0xE3B);
                e < 0.12 && w - dy < 3
            } {
                let life = 20.0 + 20.0 * dith(w as f64, u as f64, 0xE3C);
                let k = d.since_out / life;
                if k < 0.6 { FIRE.0[4] } else if k < 1.0 { FIRE.0[5] } else { SOOT.0[1] }
            } else if burning {
                let f = 1.4 + 1.6 * ((w - dy) as f64 / dh as f64) - 0.5 * beat + 0.3 * (t * 7.0 + u as f64).sin() + dim;
                if (w - dy) as f64 > dh as f64 * d.heat.sqrt() + 1.0 { Metal::Dark.rgb(0.1) } else { stf(&FIRE, f, dith(u as f64, w as f64, 0x40C)) }
            } else {
                Metal::Dark.rgb(0.1)
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    // One inspection slot, a block wide and three tall, on the door's far side, pulsing with the
    // beat; two gauges at different heights (never a pair of eyes).
    for dv in 0..3 {
        let c = if burning { stf(&FIRE, 2.6 - 1.2 * beat + dim, 0.5) } else { Metal::Dark.rgb(0.1) };
        ras.put((-half_w / 2) as f32, (dy + dv) as f32, lin(c));
    }
    for (gu, gw) in [(-half_w + 5, half_h - 6), (half_w - 7, half_h - 13)] {
        for du in -1..=1 {
            for dv in -1..=1 {
                let c = if du == 0 && dv == 0 { Metal::Dark.rgb(0.05) } else { Metal::Light.lit(0.55, 1) };
                ras.put((gu + du) as f32, (gw + dv) as f32, lin(c));
            }
        }
        // (Its needle, swinging with the beat.)
        let nu = if beat > 0.5 { 1 } else { 0 };
        ras.put((gu + nu) as f32, (gw + 1) as f32, lin(FIRE.0[3]));
    }
    // The hood: a cone to its exhaust collar, under the duct.
    for k in 0..hood_h {
        let w = half_h + 1 + k;
        let hw = (half_w - 3) - k * (half_w - 7) / hood_h;
        for u in -hw..=hw {
            let c = if u.abs() == hw || k == hood_h - 1 { Metal::Dark.lit(0.4, 0) } else if (u + k) % 5 == 0 { Metal::Bone.lit(0.35, 0) } else { Metal::Armour.lit(0.45, -1) };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    let top_w = half_h + 1 + hood_h;
    // Its trunnions, and the hood's pipe up to the cradle, in line with the
    // duct beside the stalk.
    let lip_w = half_w as f32;
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 10);
    let hood_top = d.heart_drop - top_w as f64;
    if hood_top > 0.0 {
        for i in 0..=(hood_top as i32) {
            for x in -8..=-5 {
                let c = if i % 4 == 0 { Metal::Dark.lit(0.4, 0) } else if x == -7 || x == -6 { if burning { stf(&FIRE, 3.0 + 0.8 * ((t * 9.0 - i as f64) / 16.0).rem_euclid(1.0), 0.5) } else { Metal::Dark.rgb(0.22) } } else { Metal::Armour.lit(0.4, -1) };
                ras.put(x as f32, -(i as f32), lin(c));
            }
        }
    }
    for s in [-1.0f32, 1.0] {
        for i in 0..(d.heart_drop as i32) {
            let x = s * (8.0 + (lip_w - 6.0) * i as f32 / d.heart_drop.max(1.0) as f32);
            for j in -1..=2 {
                ras.put(x + j as f32 * s, -(i as f32), lin(Metal::Bone.lit(0.5, if j == 2 { -1 } else { 0 })));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Sparks from its ash grate now and then (every 4-10 s; a few at a
    // footfall), falling at the body's pull, fading from FIRE 1 to 4;
    // where they land the ground's own top cell scorches: a glow, then
    // soot, kept two minutes.
    let low = d.heart_pt(0.0, -(half_h + hop_h) as f64 - 1.0);
    if burning {
        let lo = 4.0 / lev[0].max(0.1);
        let mut new: Vec<(f64, u64)> = events_in(m.last_t, t, lo, lo * 2.5, 0xD819);
        let ff = d.since_footfall();
        if ff >= 0.0 && ff < t - m.last_t + 1e-6 && t - m.last_t < 1.0 {
            for i in 0..((2.0 + h(t.to_bits(), 1, 0xD81A) * 3.0) * lev[0]) as u64 {
                new.push((t - h(i, t.to_bits(), 0xD81B) * 0.2, 1000 + i));
            }
        }
        for (at, i) in new {
            let off = (h(i, 3, 0xD81C) - 0.5) * 10.0;
            let (ca, sa) = (d.p.angle.cos(), d.p.angle.sin());
            m.drops.push((low.0 + ca * off, low.1 + sa * off, at));
        }
    }
    let g = d.a.g.max(1e-4);
    let mut splat_new = Vec::new();
    let mut ras = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
    m.drops.retain(|&(x, y, t0)| {
        let r = x.hypot(y).max(1.0);
        let gp = d.ground_under((x, y));
        let fall = (r - gp.0.hypot(gp.1)).max(0.0);
        let dt = t - t0;
        // (A spark falls a little faster than the pull alone at first: thrown
        // down off the grate.)
        let fallen = 3.0 * dt + 0.5 * g * dt * dt;
        if fallen >= fall {
            splat_new.push((gp.0, gp.1, t, 1.0 + h(t0.to_bits(), 5, 0xD81D) as f32));
            return false;
        }
        if dt > 60.0 {
            return false;
        }
        let (px, py) = (x / r * (r - fallen), y / r * (r - fallen));
        let c = if dt < 1.0 { FIRE.0[1] } else if dt < 3.0 { FIRE.0[2] } else if dt < 8.0 { FIRE.0[3] } else { FIRE.0[4] };
        ras.put((px - d.p.mid.0).floor() as f32, (py - d.p.mid.1).floor() as f32, lin(c));
        true
    });
    o.quads += ras.flush(o.pos, o.col);
    m.splats.extend(splat_new);
    m.pools.clear();
    // Scorches: the ground's own top cells where a spark landed: a glow for
    // a few seconds, then soot, two minutes.
    m.splats.retain(|s| t - s.2 < 120.0);
    for &(x, y, t0, w) in m.splats.iter() {
        let age = t - t0;
        if age < 0.0 {
            continue;
        }
        let c = if age < 1.5 { FIRE.0[3] } else if age < 4.0 { FIRE.0[5] } else { st(&SOOT, 5) };
        let mut rr = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
        let n = w.round() as i32;
        let r = x.hypot(y).max(1.0);
        let (tx, ty) = (-y / r, x / r);
        for u in -n..=n {
            let q = d.ground_under((x + tx * u as f64 + x / r * 2.0, y + ty * u as f64 + y / r * 2.0));
            rr.put((q.0 - d.p.mid.0).floor() as f32, (q.1 - d.p.mid.1).floor() as f32, lin(c));
        }
        o.quads += rr.flush(o.pos, o.col);
        if age < 1.5 {
            o.lights.push((x, y, 8.0, light_of(FIRE.0[2]), 0.6 * (1.0 - age / 1.5) as f32));
        }
    }
    // Its fire's light through the door, on the ground under it.
    if burning {
        let door = d.heart_pt(0.0, dy as f64);
        o.lights.push((door.0, door.1, 40.0, light_of(FIRE.0[2]), ((0.8 + 0.5 * beat) * d.heat) as f32));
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
    // (Startup (Benjamin, 18 Dec: "The fission reactor should have a startup complete with
    // chernokov radiation"): as it wakes, its rods are drawn in three steps and each one lights
    // the eye and the cracks Cherenkov blue (ION), stronger each step; then the blue gives way
    // to its working green, block by block.)
    let mech = (d.p.boot.mech as f64).clamp(0.0, 1.0);
    let waking = d.p.boot.t < 1e8 && mech < 1.0;
    let rod_step = (mech / 0.22).floor().min(3.0);
    // (Each rod step a jump and then a further rise, never a dip (the accuracy critic, 18 Dec).)
    let in_step = (mech / 0.22).fract();
    let blue_k = if !waking { 0.0 } else if mech < 0.66 { (0.35 + 0.65 * (rod_step + in_step.min(1.0) * 0.5) / 3.5).min(1.0) } else { 1.0 - (mech - 0.66) / 0.34 };
    let step_flash = waking && mech < 0.66 && in_step < 0.12;
    let open = if waking { 0.2 + 0.8 * rod_step / 3.0 } else { open };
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
            // (Cherenkov blue over the lit blocks while it wakes: each CRIT step its ION step.)
            let c = if blue_k > 0.0 && dd < blue_k {
                // (Truly blue: ION 2-3 for its body; white only in each rod step's flash (the
                // cinematic critic, 18 Dec: ION 0-1 read pale mint-white).)
                match CRIT.0.iter().position(|x| *x == c) {
                    Some(k) => st(&ION, if step_flash && k <= 1 { 0 } else { (k + 2).min(3) }),
                    None => c,
                }
            } else {
                c
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    if blue_k > 0.0 {
        let hc = d.heart_c();
        o.lights.push((hc.0, hc.1, 50.0 * lever()[6].clamp(0.5, 2.5), light_of(st(&ION, 2)), (1.2 * blue_k) as f32));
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
#[allow(dead_code)]
fn drone(ras: &mut Raster, at: (f64, f64), lc: [f32; 3], lamp: f32, lit: f64) {
    for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        ras.put((at.0 + du - 0.5).round() as f32, (at.1 + dw).round() as f32, lin(Metal::Armour.lit(0.5, 0)));
    }
    let c = if lit > 0.66 { [lc[0] * lamp, lc[1] * lamp, lc[2] * lamp] } else if lit > 0.33 { Metal::Light.lit(0.5, 0) } else { Metal::Dark.rgb(0.3) };
    ras.put(at.0.round() as f32, (at.1 + 2.0).round() as f32, lin(c));
}

// ---- The exotic family's shared parts (docs/art-direction/2026-12-18-exotic-devices/: the
// leash; style choices E1-E9, approved by Benjamin 18 Dec): naked energy, held by a crowd of
// keeper drones that push, strain and burn out, and iron bristles under the cradle showing the
// field. Worked from the clock alone, like the rest of this module.

/// A keeper: 3 x 2 blocks of bone, a 1-block lamp in the swarm's colour (`lit` 1 lit, 0 dark;
/// `burn` 0-1 its lamp stepping FIRE 3, 4, 5 as it burns out), turned `turn` quarter turns.
fn keeper(ras: &mut Raster, at: (f64, f64), lc: [f32; 3], lamp: f32, pressed: bool, burn: f64, turn: i32) {
    keeper_lit(ras, at, lc, lamp, pressed, burn, turn, None);
}

/// A keeper with its block facing the energy (at `to`) taking the energy's colour as a rim light
/// (the director's E30: so they read on grey smoke and on space alike).
#[allow(clippy::too_many_arguments)]
fn keeper_lit(ras: &mut Raster, at: (f64, f64), lc: [f32; 3], lamp: f32, pressed: bool, burn: f64, turn: i32, rim: Option<((f64, f64), [f32; 3])>) {
    let body = if pressed { Metal::Strut.lit(0.45, 0) } else { Metal::Bone.lit(0.55, 0) };
    let rot = |u: f64, w: f64| -> (f64, f64) {
        match turn.rem_euclid(4) {
            0 => (u, w),
            1 => (-w, u),
            2 => (-u, -w),
            _ => (w, -u),
        }
    };
    let facing = rim.map(|(to, _)| {
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let l = dx.hypot(dy).max(1e-6);
        (dx / l, dy / l)
    });
    let mut best = (f64::MIN, (0.0, 0.0));
    for (u, w) in [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
        let (a, b) = rot(u, w);
        ras.put((at.0 + a).round() as f32, (at.1 + b).round() as f32, lin(body));
        if let Some(f) = facing {
            let dd = a * f.0 + b * f.1;
            if dd > best.0 {
                best = (dd, (a, b));
            }
        }
    }
    if let Some((_, c)) = rim {
        ras.put((at.0 + best.1 .0).round() as f32, (at.1 + best.1 .1).round() as f32, lin(c));
    }
    let c = if burn > 0.0 { st(&FIRE, 3 + ((burn * 3.0) as usize).min(2)) } else { [lc[0] * lamp, lc[1] * lamp, lc[2] * lamp] };
    let (a, b) = rot(0.0, 2.0);
    ras.put((at.0 + a).round() as f32, (at.1 + b).round() as f32, lin(c));
}

/// Where keeper `i` of `n` is (heart frame, round the energy's middle `c`): its own orbit (radius
/// re-drawn every 5-10 s, eased), its own speed and way round, crowding toward `side` (radians;
/// `pull` 0-1) after a flare.
fn keeper_at(t: f64, i: usize, c: (f64, f64), r_lo: f64, r_hi: f64, pulls: &[(f64, f64)], salt: u64) -> (f64, f64) {
    let k = i as u64;
    let w = (0.2 + 0.3 * h(k, salt, 0xC01)) * if h(k, salt, 0xC02) < 0.5 { -1.0 } else { 1.0 };
    let mut a = TAU * h(k, salt, 0xC03) + w * t;
    let (e0, ei) = last_event(t + i as f64 * 2.3, 5.0, 10.0, salt ^ (0xC04 + k));
    let r_now = r_lo + (r_hi - r_lo) * h(ei, k ^ salt, 0xC05);
    let r_was = r_lo + (r_hi - r_lo) * h(ei.saturating_sub(1), k ^ salt, 0xC05);
    let r = r_was + (r_now - r_was) * smooth(((t + i as f64 * 2.3 - e0) / 2.0).clamp(0.0, 1.0));
    // (Crowding toward a flare's side: drawn round toward it, the nearest most; each pull eased
    // in and out by its caller, so none jumps (the art critic, 18 Dec: keepers teleported).)
    let a0 = a;
    for &(side, pull) in pulls {
        let da = (side - a0 + PI).rem_euclid(TAU) - PI;
        a += da * pull * 0.6;
    }
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

/// Iron bristles under the cradle (heart frame: the cradle's underside at w = `top`), leaning
/// toward the energy's middle `c`; `strain` 0-1 stretches them (2-3 blocks calm, 4-6 strained),
/// stepped every 0.2 s; tips lit at `tip`. 9-15 of them by `salt`, every 2-3 blocks.
fn bristles(ras: &mut Raster, t: f64, top: f64, half: i32, c: (f64, f64), strain: f64, tip: [f32; 3], salt: u64) {
    // (Every 3 blocks (the director's E4r, Benjamin 18 Dec: "just go with whatever you think"):
    // about 6 under a 16-18 m cradle.)
    let n = ((2 * half) as f64 / 3.0).round().max(3.0) as i32;
    let step = (2 * half) as f64 / n as f64;
    let q = (t / 0.2).floor();
    for k in 0..n {
        let x = -half as f64 + step * (k as f64 + 0.5) + (h(k as u64, salt, 0xB72) - 0.5);
        // (Irregular, neighbours differing: no comb.)
        let base = 2.0 + ((h(k as u64, salt, 0xB73) * 2.0).floor() + (k % 2) as f64) % 2.0;
        let st_k = (strain * 3.0 + 0.4 * (h(k as u64, q as u64, 0xB74) - 0.5)).round().clamp(0.0, 3.0);
        let len = (base + st_k).min(6.0) as i32;
        let (dx, dy) = (c.0 - x, c.1 - top);
        let l = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / l, dy / l);
        for s in 0..len {
            let (px, py) = (x + ux * s as f64, top - 1.0 + uy * s as f64);
            let col = if s == len - 1 { tip } else { Metal::Dark.lit(0.5, if s == 0 { 1 } else { 0 }) };
            ras.put(px.round() as f32, py.round() as f32, lin(col));
        }
    }
}

/// Smooth value noise on a lattice (0-1), for the family's cloud painter.
fn vnoise(seed: u64, x: f64, y: f64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - x0), smooth(y - y0));
    let g = |i: f64, j: f64| h(((i as i64) + 65536) as u64 ^ seed.rotate_left(7), ((j as i64) + 65536) as u64, 0x5E11);
    let (a, b, c, d2) = (g(x0, y0), g(x0 + 1.0, y0), g(x0, y0 + 1.0), g(x0 + 1.0, y0 + 1.0));
    a + (b - a) * fx + (c - a) * fy + (a - b - c + d2) * fx * fy
}

/// The exotic family's one cloud painter (the director's E27, after look::Cloud's rules, here so
/// the machine viewer draws it too): a body of `r` blocks round `c` (the raster's frame, up its
/// +w), leaning `lean` blocks toward `toward` (a teardrop), churning slowly in lumps a few blocks
/// across, its edge ragged with no outline, hottest at its heart (`heat` 0 white-hot through, 1
/// its palette's end), lit from above in steps, breaking into holes from its edge as `holes` goes
/// 0 to 1. Never a flat disc (the art critic, 18 Dec).
#[allow(clippy::too_many_arguments)]
fn ex_cloud(ras: &mut Raster, c: (f64, f64), r: f64, lean: f64, toward: (f64, f64), pal: &Steps, heat: f64, holes: f64, seed: u64, t: f64) {
    if r < 0.5 {
        return;
    }
    let tl = toward.0.hypot(toward.1).max(1e-6);
    let (tx, ty) = (toward.0 / tl, toward.1 / tl);
    let reach = (r + lean) * 1.35;
    let n = reach.ceil() as i32;
    let sc = 1.0 / (r * 0.3).clamp(1.6, 6.0);
    let drift = t * 0.35;
    let steps = (pal.0.len() - 1) as f64;
    for w in -n..=n {
        for u in -n..=n {
            let (du, dw) = (u as f64, w as f64);
            let along = du * tx + dw * ty;
            let rr = if along > 0.0 { r + lean * (along / (r + lean)).clamp(0.0, 1.0) } else { r };
            let d = du.hypot(dw) / rr.max(1e-6);
            if d > 1.4 {
                continue;
            }
            let nn = vnoise(seed, du * sc, dw * sc - drift);
            let n2 = vnoise(seed ^ 0x51DE, du * sc * 2.3 + 7.0, dw * sc * 2.3 - drift * 1.7);
            let edge = 1.0 + 0.35 * (nn - 0.5) + 0.2 * (n2 - 0.5);
            if d > edge || (holes > 0.0 && n2 < holes * (0.35 + 0.9 * d)) {
                continue;
            }
            let q = (heat * 0.7 + d * 0.45 + (nn - 0.5) * 0.5 + (n2 - 0.5) * 0.3).clamp(0.0, 1.0);
            // (Lit from above: its top a step up, its underside a step or two down.)
            let hs = dw / rr + (n2 - 0.5) * 0.3;
            let lit = if hs > 0.45 { -1.0 } else if hs < -0.45 { 1.5 } else if hs < -0.1 { 0.7 } else { 0.0 };
            let k = (q * steps * 0.8 + lit).clamp(0.0, steps);
            ras.put(c.0 as f32 + u as f32, c.1 as f32 + w as f32, lin(stf(pal, k, dith(c.0 + du, c.1 + dw, seed ^ 0xC1D))));
        }
    }
}

/// A plasma jet's body along its axis (the black hole's; Benjamin, 18 Dec: "getting the jets
/// looking like plasma"): `put(r, across, colour)` for each block, r from 0 to `len` out from its
/// root. A white-hot core 1-2 blocks wide; round it a sheath of FIRE 1-3 whose edge boils and
/// flickers, block by block, as turbulence runs out along it; knots of brightness travelling out;
/// now and then a blue spark of its field at the sheath's edge; widening a little with distance.
/// All of it in step with `jv`, its strength.
fn jet_body(put: &mut dyn FnMut(f64, f64, [f32; 3]), len: f64, jv: f64, t: f64, seed: u64) {
    let speed = 30.0 + 60.0 * jv;
    let n = (len * 2.0) as i32;
    for k in 0..=n {
        let r = k as f64 * 0.5;
        let flow = r - t * speed;
        let knot = (flow.rem_euclid(11.0 - 5.0 * jv)) < 2.0 + 1.5 * jv;
        let turb = vnoise(seed, flow * 0.18, t * 0.7);
        let core = if jv > 0.5 { 1.0 } else { 0.0 };
        let sheath = core + 0.5 + (1.0 + 2.5 * jv) * (0.4 + 0.6 * turb) + r * 0.03 * jv;
        let m = sheath.ceil() as i32;
        for jj in -m..=m {
            let a = (jj as f64).abs();
            if a > sheath {
                continue;
            }
            let edge_n = vnoise(seed ^ 0x7E7, flow * 0.5 + jj as f64 * 3.1, t * 3.0);
            let c = if a <= core {
                if knot { st(&FIRE, 0) } else { st(&FIRE, 1) }
            } else if a > sheath - 1.0 {
                // (The boiling edge: on and off block by block, a field spark now and then.)
                if edge_n < 0.35 {
                    continue;
                } else if edge_n > 0.93 {
                    st(&ION, 1)
                } else {
                    st(&FIRE, if jv > 0.5 { 3 } else { 4 })
                }
            } else if knot {
                st(&FIRE, 1)
            } else {
                st(&FIRE, if edge_n > 0.5 { 2 } else { 3 })
            };
            put(r, jj as f64, c);
        }
    }
}

/// The family's rope painter (the director's E27): two strands twisted round a curve `pt(k)` (k 0
/// to 1), each `w` blocks thick, a twist every `twist` m, coloured by `col(k, strand)`: a
/// continuous body with steady edges, never a chain of puffs (the 9 Dec beam ruling).
fn rope(ras: &mut Raster, pt: &dyn Fn(f64) -> (f64, f64), w: i32, twist: f64, col: &dyn Fn(f64, usize) -> [f32; 3]) {
    let mut len = 0.0;
    let mut prev = pt(0.0);
    for s in 1..=48 {
        let p = pt(s as f64 / 48.0);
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
        let along = k * len;
        for strand in 0..2usize {
            let off = 0.9 * (TAU * along / twist + strand as f64 * PI).sin();
            for j in 0..w {
                let o = off + j as f64 - (w - 1) as f64 / 2.0;
                ras.put((p.0 + nx * o).round() as f32, (p.1 + ny * o).round() as f32, lin(col(k, strand)));
            }
        }
    }
}

/// A straight run of blocks from `a` to `b` in `col` (a push, a laser).
fn line(ras: &mut Raster, a: (f64, f64), b: (f64, f64), col: [f32; 3]) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
    for s in 0..=n {
        let k = s as f64 / n as f64;
        ras.put((a.0 + (b.0 - a.0) * k).round() as f32, (a.1 + (b.1 - a.1) * k).round() as f32, lin(col));
    }
}

fn fusion(d: &Dev, o: &mut Out) {
    let t = d.now;
    let lev = lever();
    // (Startup (Benjamin, 18 Dec: "The artificial star should be made with lasers and plasma"):
    // the keepers come down out of the cell with the drop; then each fires a laser at one point,
    // a spark is struck, and the star swells to size as they back away like opening hands.)
    let drop_k = (d.p.boot.heart as f64).clamp(0.0, 1.0);
    let mech = (d.p.boot.mech as f64).clamp(0.0, 1.0);
    let lasing = mech < 0.35 && drop_k >= 1.0;
    let grow = smooth(((mech - 0.35) / 0.65).clamp(0.0, 1.0));
    // (Banked, 70% of its size and dimmer; burning, eased to full over 2 s (the director's E10r).)
    let burn_k = d.heat.clamp(0.0, 1.0);
    let r_star = 14.0 * grow * (0.7 + 0.3 * burn_k);
    let hatch = (0.0, d.heart_drop - 2.0);
    // The lash (E12): every 60-120 s walking, on a stamp; a 1 s warning before it.
    // (The simulation decides it (its Lash event: where it reaches, when, the cutters it burns);
    // the drawing follows: aimed at that point, a 1 s warning before.)
    let ev = d.a.events.iter().filter(|e| e.0 == AccEventKind::Lash && e.3 <= t + 1.0).max_by(|a, b| a.3.total_cmp(&b.3)).copied();
    let (lt, li, lash_v, lash_n) = match ev {
        Some(e) => {
            let hc0 = d.heart_c();
            let (vx, vy) = (e.1 - hc0.0, e.2 - hc0.1);
            let (ca, sa) = (d.heart_ang.cos(), d.heart_ang.sin());
            (e.3, e.3.to_bits() >> 8, (vx * ca + vy * sa, -vx * sa + vy * ca), e.4)
        }
        None => (-1e9, 0, (0.0, -40.0), 0),
    };
    let lk = t - lt;
    let warn = if lk < 0.0 && lk > -1.0 { 1.0 + lk } else { 0.0 };
    let lash_on = (0.0..3.0).contains(&lk) && grow >= 1.0;
    let lash_a = lash_v.1.atan2(lash_v.0);
    // (From the star's limb to the ground point the simulation aimed at: exactly its kill line.)
    let lash_reach = (lash_v.0.hypot(lash_v.1) - 14.0).max(10.0);
    // The small flares (E11): one every 3-6 s, clustered on one side (the side by the minute).
    let side = -PI / 2.0 + (h((t / 40.0).floor() as u64, 3, 0xF1A) - 0.5) * 3.0;
    let (ft, fi) = last_event(t, 3.0, 6.0, 0xF1B);
    let fk = t - ft;
    let f_hold = 1.0 + h(fi, 1, 0xF1C);
    let f_life = 0.8 + f_hold + 1.5;
    let flare_a = side + (h(fi, 2, 0xF1D) - 0.5) * 1.2;
    // (Eased: toward a flare's side over its first 0.5 s and back over its last 0.7; toward the
    // lash's through its warning, back over its last second.)
    let flare_pull = if fk < f_life && grow >= 1.0 { 0.5 * smooth((fk / 0.5).min(1.0)) * smooth(((f_life - fk) / 0.7).min(1.0)) } else { 0.0 };
    let lash_pull = if warn > 0.0 { smooth(warn) } else if (0.0..3.0).contains(&lk) { smooth(((3.0 - lk) / 1.0).min(1.0)) } else { 0.0 };
    let crowd = flare_pull.max(lash_pull);
    let pulls = [(flare_a, flare_pull), (lash_a, lash_pull)];
    // (Strain shown in the star itself (the director's E30): it bulges toward its slack side, away
    // from where the keepers crowd and push, 2 blocks to 5 on the lever `acc_strain`, easing;
    // calm, the bulge wanders slowly.)
    let (bulge_dir, bulge) = {
        let (e0, ei) = last_event(t, 4.0, 9.0, 0xB06);
        let q = smooth(((t - e0) / 1.5).clamp(0.0, 1.0));
        let a0 = TAU * h(ei.saturating_sub(1), 1, 0xB07);
        let a1 = TAU * h(ei, 1, 0xB07);
        let da = (a1 - a0 + PI).rem_euclid(TAU) - PI;
        let calm_a = a0 + da * q;
        let (cs, cp) = if lash_pull >= flare_pull { (lash_a, lash_pull) } else { (flare_a, flare_pull) };
        let slack_a = cs + PI;
        let mix = cp.min(1.0);
        let dd = (slack_a - calm_a + PI).rem_euclid(TAU) - PI;
        (calm_a + dd * mix, (1.0 + 3.0 * mix) * lev[7].clamp(0.5, 2.5) * burn_k)
    };
    let r_at = |a: f64| -> f64 {
        let c = (a - bulge_dir).cos().max(0.0);
        r_star + bulge * c * c
    };
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    // The star (E10): 28 m across, irregular granules 3-5 blocks with HALO 2 lanes, re-forming
    // block by block over 6-10 s; its outer 2 blocks a step down; 1-2 spot groups drifting
    // across; a fringe of 1-block hairs.
    if r_star > 0.5 {
        let nr = (r_star + bulge + 4.0).ceil() as i32;
        let gcell = |gx: i64, gy: i64| -> (f64, f64) {
            let k = ((gx + 512) as u64) << 16 ^ (gy + 512) as u64;
            let per = 6.0 + 4.0 * h(k, 1, 0x6A0);
            let off = h(k, 2, 0x6A1) * per;
            let e = ((t + off) / per).floor();
            let q = smooth(((t + off) / per - e).min(1.0));
            let j = |ee: f64, s: u64| h(k, ee as u64 ^ s, 0x6A2);
            let jx = j(e - 1.0, 11) + (j(e, 11) - j(e - 1.0, 11)) * q;
            let jy = j(e - 1.0, 13) + (j(e, 13) - j(e - 1.0, 13)) * q;
            (gx as f64 * 4.0 + jx * 4.0, gy as f64 * 4.0 + jy * 4.0)
        };
        let spots: Vec<(f64, f64)> = (0..1 + (h((t / 90.0) as u64, 1, 0x5B0) < 0.5) as u64)
            .map(|si| {
                let per = 60.0 + 30.0 * h(si, 2, 0x5B1);
                let f = ((t + si as f64 * 37.0) / per).fract();
                let y = (h(si, ((t + si as f64 * 37.0) / per) as u64, 0x5B2) - 0.5) * r_star;
                (-r_star + 2.0 * r_star * f, y)
            })
            .collect();
        // (The granules' points worked out once a frame, not nine times a block; zoomed out, a
        // block a drawn cell (the performance pass, 18 Dec).)
        let gn = (nr / 4 + 2) as i64;
        let side = (2 * gn + 1) as usize;
        let pts: Vec<(f64, f64)> = (0..side * side).map(|i| gcell((i % side) as i64 - gn, (i / side) as i64 - gn)).collect();
        let pt_at = |gx: i64, gy: i64| pts[((gy + gn) as usize).min(side - 1) * side + ((gx + gn) as usize).min(side - 1)];
        let stepc = ras.grid().max(1.0) as usize;
        for w in (-nr..=nr).step_by(stepc) {
            for u in (-nr..=nr).step_by(stepc) {
                let (fu, fw) = (u as f64, w as f64);
                let dd = fu.hypot(fw);
                let ra = r_at(fw.atan2(fu));
                if dd > ra + 0.5 {
                    continue;
                }
                let (gx, gy) = ((fu / 4.0).floor() as i64, (fw / 4.0).floor() as i64);
                let (mut d1, mut d2, mut best) = (1e9f64, 1e9f64, (0i64, 0i64));
                for oy in -1..=1 {
                    for ox in -1..=1 {
                        let pt = pt_at(gx + ox, gy + oy);
                        let dq = (pt.0 - fu).hypot(pt.1 - fw);
                        if dq < d1 {
                            d2 = d1;
                            d1 = dq;
                            best = (gx + ox, gy + oy);
                        } else if dq < d2 {
                            d2 = dq;
                        }
                    }
                }
                let lane = d2 - d1 < 0.9;
                let mut k = if lane { 2 } else if h(((best.0 + 512) as u64) << 16 ^ (best.1 + 512) as u64, 3, 0x6A3) < 0.45 { 0 } else { 1 };
                if dd > ra - 2.0 {
                    k += 1;
                }
                // (Banked: no white.)
                if burn_k < 0.5 && k == 0 {
                    k = 1;
                }
                for sp in &spots {
                    let ds = (fu - sp.0).hypot(fw - sp.1);
                    if ds < 1.6 {
                        k = 4;
                    } else if ds < 2.8 {
                        k = 3;
                    }
                }
                // (The flare's foot: a patch going HALO 0.)
                if fk < f_life && dd > r_star - 4.0 {
                    let fa = fw.atan2(fu);
                    if ((fa - flare_a + PI).rem_euclid(TAU) - PI).abs() < 0.2 {
                        k = 0;
                    }
                }
                ras.put(u as f32, w as f32, lin(st(&HALO, k)));
            }
        }
        // The fringe: hairs 1-3 blocks round the limb, each living 2-5 s.
        let bins = (r_star * 4.0) as u64;
        for b in 0..bins {
            let a = TAU * b as f64 / bins as f64;
            let per = 2.0 + 3.0 * h(b, 1, 0x7A0);
            let e = ((t + h(b, 2, 0x7A1) * per) / per).floor() as u64;
            let len = (h(b, e, 0x7A2) * 3.2) as i32;
            for s in 1..=len {
                let r = r_at(a) + s as f64;
                ras.put((a.cos() * r).round() as f32, (a.sin() * r).round() as f32, lin(st(&HALO, (2 + s as usize).min(4))));
            }
        }
        // A small flare's loop: 2 thick, rising 6-16 m in 0.8 s, held, draining back in 1.5 s;
        // HALO 1 at its feet, HALO 3 at its top.
        if fk < f_life && grow >= 1.0 && burn_k > 0.5 {
            // (An open hook, never a closed handle: its far end lifts off the limb (the art
            // critic, 18 Dec); its height in step with the star's size.)
            let tall_max = (6.0 + 10.0 * h(fi, 4, 0xF1E)) * r_star / 14.0;
            let k_h = if fk < 0.8 { smooth(fk / 0.8) } else if fk < 0.8 + f_hold { 1.0 } else { 1.0 - smooth((fk - 0.8 - f_hold) / 1.5) };
            let tall = tall_max * k_h;
            let span = 0.18 + 0.15 * h(fi, 5, 0xF1F);
            // (The family's rope (E27, E31): two twisted strands of a block each, as the lash is,
            // smaller; HALO 1 braided with HALO 3, dimming as it drains.)
            let drain = if k_h < 1.0 && fk > 1.0 { 1.0 - k_h } else { 0.0 };
            rope(
                &mut ras,
                &|k: f64| {
                    let a = flare_a - span + 2.0 * span * k;
                    let r = r_star + tall * (PI * k * 0.8).sin();
                    (a.cos() * r, a.sin() * r)
                },
                1,
                4.0,
                &|_k, strand| st(&HALO, ((if strand == 0 { 1.0 } else { 3.0 }) + drain * 2.0) as usize),
            );
            // (Its far end frays into a spray of 3-6 single blocks (the director's E31).)
            let a_end = flare_a + span;
            let r_end = r_star + tall * (PI * 0.8).sin();
            for j in 0..3 + (h(fi, 6, 0xF20) * 4.0) as u64 {
                let da = (h(fi, 10 + j, 0xF21) - 0.3) * 0.25;
                let dr = 1.0 + h(fi, 20 + j, 0xF22) * 3.0 * k_h;
                let (x, y) = ((a_end + da).cos() * (r_end + dr), (a_end + da).sin() * (r_end + dr));
                ras.put(x.round() as f32, y.round() as f32, lin(st(&HALO, 2 + (j % 2) as usize)));
            }
        }
    }
    // The lash (E12): a twisted rope of 2 strands, HALO 1 braided with HALO 3, a twist every 6 m,
    // reaching 40 m (more on the lever) in 0.4 s, a HALO 0 head; its outer part pinching off and
    // fading over 2 s, its root draining back.
    let mut lash_tip = None;
    if lash_on {
        // (To the point the simulation aimed at, never short of it (the accuracy critic, 18 Dec:
        // cutters died past its drawn tip); the lever thickens it.)
        let reach = lash_reach;
        let thick = (2.0 * lev[5].max(0.5)).round().clamp(2.0, 4.0) as i32;
        let out = reach * smooth((lk / 0.4).min(1.0));
        let pinch = if lk > 0.6 { ((lk - 0.6) / 2.0).min(1.0) } else { 0.0 };
        let root_end = out * 0.55 * (1.0 - pinch);
        let (ca, sa) = (lash_a.cos(), lash_a.sin());
        let (nx, ny) = (-sa, ca);
        let n = (out * 2.0) as i32;
        for s in 0..=n {
            let r = s as f64 * 0.5;
            let seg_outer = r > out * 0.55;
            if seg_outer && pinch >= 1.0 {
                continue;
            }
            if !seg_outer && r > root_end && pinch > 0.0 {
                continue;
            }
            let fade = if seg_outer { pinch * 2.0 } else { 0.0 };
            let x0 = r_star + r;
            for (strand, ph) in [(0, 0.0), (1, PI)] {
                let off = 1.2 * (TAU * r / 6.0 + ph).sin();
                let (px, py) = (ca * x0 + nx * off, sa * x0 + ny * off);
                let head = out - r < 5.0 && pinch == 0.0;
                let k = if head { 0.0 } else if strand == 0 { 1.0 } else { 3.0 };
                let c = st(&HALO, (k + fade) as usize);
                for dw in 0..thick {
                    ras.put((px + nx * dw as f64).round() as f32, (py + ny * dw as f64).round() as f32, lin(c));
                }
            }
        }
        if pinch < 1.0 {
            lash_tip = Some(d.heart_pt(ca * (r_star + out), sa * (r_star + out)));
        }
    }
    // The keepers (E2): 12, each its own orbit 4-10 m off the star; up to 40% pushing (E3); the
    // two nearest the lash burning out and falling (E5), replaced from the cradle's hatch.
    let n_keep = 12usize;
    let burn_set: Vec<usize> = if (0.0..60.0).contains(&lk) {
        let mut v: Vec<(f64, usize)> = (0..n_keep)
            .map(|i| {
                let p = keeper_at(lt, i, (0.0, 0.0), 18.0, 24.0, &[(lash_a, 1.0)], 0x6E7);
                let a = p.1.atan2(p.0);
                (((a - lash_a + PI).rem_euclid(TAU) - PI).abs(), i)
            })
            .collect();
        v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        v.iter().take(2 + (h(li, 9, 0x1A7) < 0.5) as usize + (lev[5] > 1.2) as usize + (lev[5] > 2.0) as usize).map(|x| x.1).collect()
    } else {
        Vec::new()
    };
    let mut wrecks: Vec<(f64, f64)> = Vec::new();
    for i in 0..n_keep {
        // (Each keeper's push on its own clock: never all at once.)
        let push_slot = ((t + i as f64 * 0.37) / 1.3).floor() as u64;
        let orbit = keeper_at(t, i, (0.0, 0.0), (r_star + 4.0).max(8.0), (r_star + 10.0).max(12.0), &pulls, 0x6E7);
        // (In the startup: down out of the hatch with the drop, then on round the point as it
        // wakes, eased all the way: no last jump.)
        let f_out = 0.5 * drop_k + 0.5 * smooth((mech / 0.3).clamp(0.0, 1.0));
        let mut at = (hatch.0 + (orbit.0 - hatch.0) * f_out, hatch.1 + (orbit.1 - hatch.1) * f_out);
        let pressed = i % 3 == 2;
        if burn_set.contains(&i) && lk >= 0.0 && grow >= 1.0 {
            let fall = lk - 0.2;
            if fall < 0.0 {
                keeper(&mut ras, at, d.lc, d.lamp, pressed, 0.01, 0);
                continue;
            }
            // (Falling, turning a quarter every 0.25 s, its lamp stepping FIRE 3, 4, 5 over 0.3 s,
            // a soot wisp behind it, until it lands on the ground under it: never into the rock
            // (the accuracy critic, 18 Dec); its wreck lies there, FIRE 5, dark after 2 s, a
            // minute. (A visible fall, not the body's real pull, which is a few mm/s^2 here.))
            let from = keeper_at(lt, i, (0.0, 0.0), (r_star + 4.0).max(8.0), (r_star + 10.0).max(12.0), &[(lash_a, 1.0)], 0x6E7);
            let wpt = d.heart_pt(from.0, from.1);
            let gp = d.ground_under(wpt);
            let gap = ((wpt.0 - gp.0).hypot(wpt.1 - gp.1) - 1.5).max(0.0);
            let drop = (0.5 * 6.0 * fall * fall).min(gap);
            if drop < gap {
                at = (from.0, from.1 - drop);
                keeper(&mut ras, at, d.lc, d.lamp, pressed, (fall / 0.3).min(0.99), (fall / 0.25) as i32);
                ras.put(at.0.round() as f32, (at.1 + 3.0).round() as f32, lin(st(&SOOT, 2)));
            } else {
                wrecks.push(gp);
            }
            // (A replacement rising from the hatch from 2 s on, eased to its orbit and staying.)
            if fall >= 2.0 {
                let q = smooth(((fall - 2.0) / 2.5).clamp(0.0, 1.0));
                let rep = (hatch.0 + (orbit.0 - hatch.0) * q, hatch.1 + (orbit.1 - hatch.1) * q);
                keeper(&mut ras, rep, d.lc, d.lamp, pressed, 0.0, 0);
            }
            continue;
        }
        keeper_lit(&mut ras, at, d.lc, d.lamp, pressed, 0.0, 0, Some(((0.0, 0.0), st(&HALO, 3))));
        if r_star > 1.0 {
            let pushing = h(i as u64, push_slot, 0x9A5) < 0.25 + 0.15 * crowd;
            if pushing {
                let l = at.0.hypot(at.1).max(1.0);
                let (ux, uy) = (-at.0 / l, -at.1 / l);
                let len = 2.0 + (h(i as u64, push_slot, 0x9A6) * 3.0).floor();
                let rim = (ux * -r_star, uy * -r_star);
                let from = (rim.0 - ux * len, rim.1 - uy * len);
                line(&mut ras, from, rim, st(&ION, 2));
                ras.put(rim.0.round() as f32, rim.1.round() as f32, lin(st(&ION, 1)));
            }
        }
        // (The startup's lasers: every keeper firing at the one point.)
        if lasing && drop_k >= 1.0 {
            line(&mut ras, at, (0.0, 0.0), st(&HALO, if (t * 8.0 + i as f64).sin() > 0.0 { 0 } else { 1 }));
        }
    }
    if lasing && drop_k >= 1.0 {
        let spark = (mech / 0.35 * 2.0 * lev[6].clamp(0.5, 2.5)).round() as i32;
        for w in -spark..=spark {
            for u in -spark..=spark {
                if u * u + w * w <= spark * spark {
                    ras.put(u as f32, w as f32, lin(st(&HALO, 0)));
                }
            }
        }
    }
    // The bristles under the cradle (E4), straining toward the lash's warning.
    let strain = if warn > 0.0 { warn } else if lash_on { 1.0 - (lk / 3.0) } else { 0.3 * crowd };
    bristles(&mut ras, t, d.heart_drop - 1.0, 8, (0.0, 0.0), (strain * lev[7]).min(1.0), st(&HALO, 3), 0xB70);
    o.quads += ras.flush(o.pos, o.col);
    // The cradle, no stalk: the star floats under its bristles (E1).
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 8);
    o.quads += ras.flush(o.pos, o.col);
    // Fallen keepers: their wrecks where each landed, FIRE 5, dark after 2 s more, a minute.
    for g in wrecks {
        let mut ras = d.ras_level(g);
        let c = if lk < 5.0 { st(&FIRE, 5) } else { Metal::Dark.rgb(0.18) };
        for u in -1..=1 {
            ras.put(u as f32, 1.0, lin(if u == 0 { c } else { Metal::Bone.lit(0.3, -1) }));
        }
        o.quads += ras.flush(o.pos, o.col);
    }
    // Where the lash strikes the ground (the cinematic critic, 18 Dec: it landed on nothing): the
    // ground's top cells thrown out sideways and up, glowing, then scorched FIRE 3, 5, soot
    // while its event is kept; the cutters it burned flicking FIRE and falling near its line.
    if (0.3..12.0).contains(&lk) && grow >= 1.0 {
        let tip_w = d.heart_pt(lash_a.cos() * (r_star + lash_reach), lash_a.sin() * (r_star + lash_reach));
        let gp = d.ground_under(tip_w);
        let mut ras = d.ras_level(gp);
        let sc = if lk < 2.0 { st(&FIRE, 3) } else if lk < 6.0 { st(&FIRE, 5) } else { st(&SOOT, 4) };
        for u in -3i32..=3 {
            if (u.abs() < 3 || h(li, u as u64 + 9, 0x5C0) < 0.6) && h(li, u as u64 + 20, 0x5C1) < 0.9 {
                ras.put(u as f32, 0.0, lin(sc));
            }
        }
        let tau = lk - 0.35;
        if (0.0..2.0).contains(&tau) {
            let n = 10 + (6.0 * lev[5].max(0.5)) as u64;
            for k in 0..n {
                let vx = (h(li, k, 0x5C2) - 0.5) * 24.0;
                let vy = 6.0 + h(li, k, 0x5C3) * 12.0;
                let (x, y) = (vx * tau, vy * tau - 0.5 * 9.0 * tau * tau);
                if y < -1.0 {
                    continue;
                }
                let c = if tau < 0.6 { st(&FIRE, 2) } else { st(&DUST, 2 + (k % 3) as usize) };
                ras.put(x.round() as f32, y.round() as f32 + 1.0, lin(c));
            }
        }
        o.quads += ras.flush(o.pos, o.col);
        if (0.0..1.5).contains(&lk) && lash_n > 0 {
            let mut ras = d.ras_heart(0.0, (0.0, 0.0));
            let (ca, sa) = (lash_a.cos(), lash_a.sin());
            for j in 0..lash_n as u64 {
                let q = 0.4 + 0.6 * h(li, j, 0x5C4);
                let r = r_star + lash_reach * q;
                let side = (h(li, j, 0x5C5) - 0.5) * 6.0;
                let (x, y) = (ca * r - sa * side, sa * r + ca * side - 4.0 * lk * lk);
                ras.put(x.round() as f32, y.round() as f32, lin(st(&FIRE, if lk < 0.5 { 1 } else if lk < 1.0 { 3 } else { 5 })));
            }
            o.quads += ras.flush(o.pos, o.col);
        }
    }
    // Light: the star's, and the lash's tip on what it touches (one light a group).
    let hc = d.heart_c();
    if r_star > 1.0 {
        o.lights.push((hc.0, hc.1, 70.0, light_of(st(&HALO, 1)), (1.0 * grow) as f32));
    }
    if let Some(tip) = lash_tip {
        let g = d.ground_under(tip);
        o.lights.push((g.0, g.1, 60.0, light_of(st(&HALO, 1)), 1.4));
    }
    if lasing {
        o.lights.push((hc.0, hc.1, 30.0, light_of(st(&HALO, 0)), 0.8));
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
            // (Topping out at HALO 2: the star is the one focus (the director's E34).)
            ras.put(d.lx(dx as f32), y as f32, lin(if near { st(&HALO, 2) } else { st(&HALO, 3) }));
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
    // (The plasma arch over the V of sky is gone: the parts engine's beamline crosses the V
    // instead, a rising arch in its lower half (the director's answers, 17 Dec: it "replaces
    // the 1-block pink arch, which goes").)
    let _ = (PI, geo.crown);
    o.quads += ras.flush(o.pos, o.col);

    // (The star carries its own light, above: one light a group.)
}

// ---- 3: antimatter ----

/// A ram's-horn pair (E17): from one point two stepped spirals of `n` blocks curling opposite
/// ways (PLASMA 2, 3, 4 along the tail), drawn in over 0.15 s and fading in place over 1 s.
fn ram_horns(d: &Dev, o: &mut Out, at: (f64, f64), age: f64, salt: u64) {
    if !(0.0..1.15).contains(&age) {
        return;
    }
    let mut rr = d.ras_world(at);
    let n = 8 + (h(salt, 1, 0x4A0) * 12.0) as i32;
    let shown = ((age / 0.15).min(1.0) * n as f64) as i32;
    let fade = ((age - 0.15) / 1.0).max(0.0) * 2.0;
    let a0 = h(salt, 2, 0x4A1) * TAU;
    for side in [-1.0, 1.0] {
        let (mut x, mut y, mut a) = (0.0f64, 0.0f64, a0 + side * 0.3);
        for s in 0..shown {
            a += side * (0.12 + s as f64 * 0.035);
            x += a.cos();
            y += a.sin();
            let k = 2.0 + 3.0 * s as f64 / n as f64 + fade;
            if k < 5.0 {
                rr.put(x.round() as f32, y.round() as f32, lin(st(&PLASMA, k as usize)));
            }
        }
    }
    o.quads += rr.flush(o.pos, o.col);
}

fn antimatter(d: &Dev, o: &mut Out) {
    let t = d.now;
    let lev = lever();
    // A strike coming (the simulation's ground strike: decided as the foot
    // starts to hang, landing on the stamp).
    let warn = d.a.events.iter().filter(|e| e.0 == AccEventKind::Flare && t >= e.3 - 1.0 && t < e.3 + 12.0).map(|e| (e.1, e.2, e.3)).next();
    // The scare (E19): every 150-300 s on a stamp, 3 s, no effect on the simulation.
    let sl = lever()[7].clamp(0.3, 3.0);
    let (sc_t, _) = d.drum_event(150.0 / sl, 300.0 / sl, 0x5CA);
    // (Startup (Benjamin, 18 Dec: "The antimatter motes should be split apart from one seed
    // mote"): one seed carried down by the keepers; it stretches, splits, and the two halves are
    // hauled apart and swell to their sizes.)
    let drop_k = (d.p.boot.heart as f64).clamp(0.0, 1.0);
    let mech = (d.p.boot.mech as f64).clamp(0.0, 1.0);
    let split = smooth(((mech - 0.25) / 0.45).clamp(0.0, 1.0));
    let swell = smooth(((mech - 0.55) / 0.45).clamp(0.0, 1.0));
    // Two stars (E16): 10 m and 14 m across, side by side 23 m apart, never passing through each
    // other (the critics, 18 Dec: seen edge on they overlapped every 3 s): the gap wanders as the
    // keepers push (eased random targets, none periodic), and closes only in a strike's warning
    // or a scare.
    let warn_k = match warn {
        Some(w) if t < w.2 => smooth(((t - (w.2 - 0.8)) / 0.8).clamp(0.0, 1.0)),
        Some(w) => 1.0 - smooth(((t - w.2) / 0.8).clamp(0.0, 1.0)),
        None => 0.0,
    };
    let sk = t - sc_t;
    let scare_k = if (0.0..3.0).contains(&sk) { smooth((sk / 0.6).min(1.0)) * smooth(((3.0 - sk) / 0.8).min(1.0)) } else { 0.0 };
    let wander = {
        let (e0, ei) = last_event(t, 2.0, 5.0, 0xA51);
        let q = smooth(((t - e0) / 1.5).clamp(0.0, 1.0));
        let a = h(ei.saturating_sub(1), 1, 0xA52);
        let b = h(ei, 1, 0xA52);
        a + (b - a) * q
    };
    let pull_in = (0.12 * wander).max(0.5 * warn_k).max(0.75 * scare_k);
    let sep = (23.0 - 11.0 * pull_in) * split;
    // (Their size from the antimatter stored (its charge's cube root), from the seed's up (the
    // director's E36; the accuracy critic, 18 Dec: they swelled on the clock while it held none).)
    let held = 0.45 + 0.55 * (d.a.charge as f64).clamp(0.0, 1.0).cbrt();
    let (ra_, rb) = (1.0 + 4.0 * swell * held, 1.5 + 5.5 * swell * held);
    // (A slow bob each, its own: the pair tilting a little, never crossing.)
    let (ya, yb) = (1.5 * (t * 0.23 + 1.0).sin() * swell, 1.5 * (t * 0.17 + 4.0).sin() * swell);
    let (xa, xb) = (sep * 0.58, -sep * 0.42);
    // (The axis between them rocking up to 20 degrees, re-drawn every 4-12 s at random and eased
    // (the director's E35).)
    let rock = {
        let (e0, ei) = last_event(t, 4.0, 12.0, 0xA53);
        let q = smooth(((t - e0) / 1.5).clamp(0.0, 1.0));
        let a = (h(ei.saturating_sub(1), 1, 0xA54) - 0.5) * 0.7;
        let b = (h(ei, 1, 0xA54) - 0.5) * 0.7;
        (a + (b - a) * q) * split
    };
    let (cr_, sr_) = (rock.cos(), rock.sin());
    let (xa, ya, xb, yb) = (xa * cr_ - ya * sr_, xa * sr_ + ya * cr_, xb * cr_ - yb * sr_, xb * sr_ + yb * cr_);
    let stars = [(xa, ya, ra_, 0usize), (xb, yb, rb, 1usize)];
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    // The bridge: a sparking stream B to A, PLASMA 0/2, brighter as they drift within 18 m.
    // (No bar between them (habit 27): sparks across the gap between their tips, only while it is
    // under 20 m.)
    let gap_m = (xa - ra_) - (xb + rb);
    if split > 0.05 && xa - xb < 20.0 {
        let n = gap_m.max(1.0).ceil() as i32;
        for s2 in 0..=n {
            let k = s2 as f64 / n.max(1) as f64;
            let slot = ((t + s2 as f64 * 0.11) / 0.12) as u64;
            if h(s2 as u64, slot, 0xB23) > 0.55 {
                continue;
            }
            let x = xb + rb + gap_m * k;
            let y = yb + (ya - yb) * k + (h(s2 as u64, slot, 0xB21) - 0.5) * 2.5;
            let c = if h(s2 as u64, slot, 0xB22) < 0.5 { st(&PLASMA, 0) } else { st(&PLASMA, 2) };
            ras.put(x.round() as f32, y.round() as f32, lin(c));
        }
    }
    // Each star the family's cloud in PLASMA (E36): a churning body lit from above, no outline,
    // leaning toward its partner (a teardrop, more as the gap closes), PLASMA 0 sparks only on
    // the facing side.
    let lean = 1.0 + 2.0 * pull_in;
    for &(x, y, r, which) in &stars {
        let (ox, oy) = if which == 0 { (xb, yb) } else { (xa, ya) };
        ex_cloud(&mut ras, (x, y), r, lean, (ox - x, oy - y), &PLASMA, 0.2 - 0.15 * pull_in, 0.0, 0xA5 + which as u64, t);
        let facing = if which == 0 { -1.0 } else { 1.0 };
        let slot = (t / 0.15).floor() as u64;
        for k in 0..((4.0 + 10.0 * pull_in) as u64) {
            let a = (h(k, slot ^ which as u64, 0x5A7) - 0.5) * 1.6 + if facing < 0.0 { PI } else { 0.0 };
            let rr = r + lean * 0.5;
            ras.put((x + a.cos() * rr).round() as f32, (y + a.sin() * rr).round() as f32, lin(st(&PLASMA, 0)));
        }
    }
    // The keepers (E2): two teams of 5, each round its star, pushing it away from the other (E3);
    // in a strike's warning one team loses its grip (its lamps dark, drifting out), eased.
    let slack_team = (warn.map_or(0.0, |w| w.2) as u64 % 2) as usize;
    for team in 0..2usize {
        let (cx, cy, r) = if team == 0 { (xa, ya, ra_) } else { (xb, yb, rb) };
        // (Each team on its star's outer side, fixed: A's to +x, B's to -x.)
        let away = if team == 0 { 0.0 } else { PI };
        let slack_k = if team == slack_team { warn_k } else { 0.0 };
        for k in 0..5usize {
            let i = team * 5 + k;
            let push_slot = ((t + i as f64 * 0.41) / 1.1).floor() as u64;
            let mut at = keeper_at(t, i, (cx, cy), r + 4.0 + 4.0 * slack_k, r + 8.0 + 6.0 * slack_k, &[(away, 0.4 + 0.6 * scare_k)], 0xA9E);
            let hatch = (0.0, d.heart_drop - 2.0);
            let f_out = 0.6 * drop_k + 0.4 * smooth((mech / 0.3).clamp(0.0, 1.0));
            at = (hatch.0 + (at.0 - hatch.0) * f_out, hatch.1 + (at.1 - hatch.1) * f_out);
            keeper_lit(&mut ras, at, d.lc, d.lamp * (1.0 - slack_k as f32), k == 2, 0.0, 0, Some(((cx, cy), st(&PLASMA, 3))));
            let pushing = slack_k < 0.5 && split > 0.5 && h(i as u64, push_slot, 0x9A7) < 0.3 + 0.1 * scare_k;
            if pushing {
                let (dx, dy) = (cx - at.0, cy - at.1);
                let l = dx.hypot(dy).max(1.0);
                let (ux, uy) = (dx / l, dy / l);
                let rim = (cx - ux * r, cy - uy * r);
                line(&mut ras, at, rim, st(&ION, 2));
                ras.put(rim.0.round() as f32, rim.1.round() as f32, lin(st(&ION, 1)));
            }
        }
    }
    let scare = scare_k > 0.5;
    let warning = warn_k > 0.5;
    let strain = if warning || scare { 1.0 } else { 0.1 };
    bristles(&mut ras, t, d.heart_drop - 1.0, 9, (0.0, 0.0), strain, st(&PLASMA, 3), 0xB7A);
    o.quads += ras.flush(o.pos, o.col);
    // The cradle, no neck, no gimbal (E1).
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 9);
    o.quads += ras.flush(o.pos, o.col);
    // (Its light dipping as the pair closes in.)
    let blink = 1.0 - 0.35 * pull_in;
    let hc = d.heart_c();
    if swell > 0.0 {
        o.lights.push((hc.0, hc.1, 60.0, light_of(st(&PLASMA, 2)), (0.9 + 0.4 * d.fill) * blink as f32 * swell as f32));
    }
    // Ram's-horn tracks (E17): 1-3 a second within 40 m (more on the lever), replacing the rings.
    let rate = 2.0 * lev[2];
    for slot in 0..3u64 {
        let kk = ((t * rate).floor() as u64).saturating_sub(slot);
        if h(kk, 1, 0xA77) > 0.7 {
            continue;
        }
        let born = kk as f64 / rate + h(kk, 2, 0xA78) / rate;
        let a = h(kk, 3, 0xA79) * TAU;
        let r = 12.0 + 28.0 * h(kk, 4, 0xA7A);
        if swell > 0.5 {
            ram_horns(d, o, (hc.0 + a.cos() * r, hc.1 + a.sin() * r), t - born, kk);
        }
    }
    // The strike: a mote falling from the heart to the ground point at a
    // steady speed as the foot hangs, then on the stamp a filled flash (the
    // simulation's blast throws the ground); sparkles on the crater floor.
    if let Some((x, y, t0)) = warn {
        if t < t0 {
            // (A mote torn off the smaller star, falling.)
            let from = d.heart_pt(xa, 0.0);
            let kk = (t - (t0 - 1.0)).clamp(0.0, 1.0);
            let p = (from.0 + (x - from.0) * kk * kk, from.1 + (y - from.1) * kk * kk);
            let mut rr = d.ras_world(p);
            for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                rr.put(du, dw, lin(st(&PLASMA, 1)));
            }
            o.quads += rr.flush(o.pos, o.col);
            o.lights.push((p.0, p.1, 20.0, light_of(st(&PLASMA, 1)), 0.8));
        } else {
            let age = t - t0;
            let size = (4.0 + 4.0 * h(t0.to_bits() >> 12, 1, 0x5B9)) * lev[2];
            // (The hit throws 3-5 ram's-horn pairs.)
            let pairs = 3 + (h(t0.to_bits() >> 12, 2, 0x5BC) * 3.0) as u64;
            for k in 0..pairs {
                let a = TAU * h(t0.to_bits() >> 12, 10 + k, 0x5BD);
                let r = 4.0 + 10.0 * h(t0.to_bits() >> 12, 20 + k, 0x5BE);
                ram_horns(d, o, (x + a.cos() * r, y + a.sin() * r.abs()), age - 0.05 * k as f64, t0.to_bits() >> 12 ^ k);
            }
            if age < 0.75 {
                let k = if age < 0.15 { age / 0.15 } else { 1.0 + (age - 0.15) / 0.6 };
                // (The family's cloud in PLASMA, white at its first frames, cooling and breaking
                // up: no bullseye (the director's E38).)
                let mut rr = d.ras_world((x, y));
                let heat = if k < 0.35 { 0.0 } else { (k - 0.35) * 0.5 };
                ex_cloud(&mut rr, (0.0, 0.0), size / 2.0 * k.clamp(0.2, 1.0), 0.0, (0.0, 1.0), &PLASMA, heat, ((k - 1.0) * 1.2).max(0.0), t0.to_bits() >> 12, t);
                o.quads += rr.flush(o.pos, o.col);
                o.lights.push((x, y, 90.0, light_of(st(&PLASMA, 0)), 2.5 * (1.0 - (age / 0.75) as f32)));
            } else {
                let mut rr = Raster::new(d.scr, (d.to_screen)(d.p.mid.0, d.p.mid.1), 0.0);
                for i in 0..6u64 {
                    if h(i, (t * 10.0) as u64, 0x5BA) < 0.4 {
                        let r = x.hypot(y).max(1.0);
                        let off = (h(i, 1, 0x5BB) - 0.5) * 8.0;
                        let q = d.ground_under((x - y / r * off + x / r * 6.0, y + x / r * off + y / r * 6.0));
                        rr.put((q.0 - d.p.mid.0).floor() as f32, (q.1 - d.p.mid.1).floor() as f32 + 1.0, lin(st(&PLASMA, if age < 8.0 { 3 } else { 4 })));
                    }
                }
                o.quads += rr.flush(o.pos, o.col);
            }
        }
    }
    // Zaps: an arc from the nearer star to the cutter, then a flash.
    for e in d.a.events.iter().filter(|e| e.0 == AccEventKind::Zap) {
        let age = t - e.3;
        if !(0.0..1.15).contains(&age) {
            continue;
        }
        // (From the nearer star to the cutter.)
        let star = { let (pa, pb) = (d.heart_pt(xa, ya), d.heart_pt(xb, yb)); if (pa.0 - e.1).hypot(pa.1 - e.2) < (pb.0 - e.1).hypot(pb.1 - e.2) { pa } else { pb } };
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
        ram_horns(d, o, (e.1, e.2), age, e.3.to_bits() >> 10);
        if age < 0.5 {
            o.lights.push((e.1, e.2, 30.0, light_of(st(&PLASMA, 1)), 1.5 * (1.0 - age as f32 / 0.5)));
        }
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
#[allow(dead_code)]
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
#[allow(dead_code)]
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
    // It grows as it eats (E24): the hole 12 to 16 m, the disk 34 to 44 m, eased.
    // (From the mass the simulation booked it eating, whoever was watching (the critics, 18 Dec):
    // full grown at 10,000 t.)
    let g = 1.0 + 0.33 * (d.a.eaten_kg / 1.0e7).min(1.0);
    // (Startup (Benjamin, 18 Dec: "the black hole should be a mini neutron star taken over the
    // edge by a pure energy beam from orbit"): a neutron star let down with the drop, its beams
    // sweeping; a beam from orbit falls on it, it flares and collapses, and the hole and its disk
    // open from the point.)
    let drop_k = (d.p.boot.heart as f64).clamp(0.0, 1.0);
    let mech = (d.p.boot.mech as f64).clamp(0.0, 1.0);
    // (The birth's dark flash (the cinematic critic's challenge, the director's E40): the beam
    // swells; a front runs inward from 120 m to the hole, every lit cell it passes dropping to a
    // third of its light; 0.2 s of nothing, the beam cut; then the disk lights from the hole out
    // and the light comes back tinted FIRE.)
    let form = smooth(((mech - 0.4) / 0.6).clamp(0.0, 1.0));
    let waking = d.p.boot.t < 1e8;
    let beam = drop_k >= 1.0 && (0.0..0.33).contains(&mech) && waking;
    if waking && drop_k >= 1.0 && mech < 1.0 {
        let hc0 = d.heart_c();
        if (0.2..0.33).contains(&mech) {
            let front = 120.0 * (1.0 - (mech - 0.2) / 0.13);
            push_dim(hc0, front, 120.0, 0.33);
        } else if (0.33..0.4).contains(&mech) {
            push_dim(hc0, 0.0, 120.0, 0.33);
        } else if mech >= 0.4 {
            push_dim(hc0, 0.0, 120.0, (0.33 + 0.67 * form) as f32);
            o.lights.push((hc0.0, hc0.1, 80.0, light_of(FIRE.0[2]), (0.8 * form * (1.0 - form) * 4.0) as f32));
        }
    }
    if form < 1.0 && waking {
        let hc = d.heart_c();
        let mut ras = d.ras_heart(0.0, (0.0, 0.0));
        if mech < 0.33 {
            // The neutron star: 3 blocks, white with an ION rim, two beams sweeping (a pulsar).
            let hot = if beam { (mech / 0.35 * 2.0) as i32 } else { 0 };
            for w in -3..=3 {
                for u in -3i32..=3 {
                    let r = ((u * u + w * w) as f64).sqrt();
                    if r <= 3.4 {
                        ras.put(u as f32, w as f32, lin(if r < 2.0 + hot as f64 * 0.5 { STEAM.0[0] } else { st(&ION, 1) }));
                    }
                }
            }
            // (Its two polar beams wobbling ±15 degrees over 4 s, eased: never a spin (the
            // director's E42).)
            let a = PI / 2.0 + 0.26 * (t * TAU / 4.0).sin();
            for sgn in [-1.0, 1.0] {
                for k in 4..14 {
                    ras.put((sgn * a.cos() * k as f64).round() as f32, (sgn * a.sin() * k as f64).round() as f32, lin(st(&ION, if k < 8 { 1 } else { 2 })));
                }
            }
        } else if mech < 0.4 {
            // (Nothing: the dark moment.)
        } else {
            // The collapse falls inward, not out (the cinematic critic, 18 Dec), and the hole
            // opens behind it.
            let fl = (1.0 - form / 0.4).max(0.0);
            if fl > 0.0 {
                // (The family's cloud in ION, drawn in to the point and cooling as it goes.)
                ex_cloud(&mut ras, (0.0, 0.0), 2.0 + 12.0 * fl, 0.0, (0.0, 1.0), &ION, 0.6 * (1.0 - fl), (0.6 - fl).max(0.0), 0xC0B, t);
            }
        }
        // The keepers holding it, down with the drop.
        for i in 0..6usize {
            let mut at = keeper_at(t, i, (0.0, 0.0), 10.0, 16.0, &[], 0xB0E);
            if drop_k < 1.0 {
                let hatch = (0.0, d.heart_drop - 2.0);
                at = (hatch.0 + (at.0 - hatch.0) * drop_k * 0.6, hatch.1 + (at.1 - hatch.1) * drop_k * 0.6);
            }
            keeper(&mut ras, at, d.lc, d.lamp, i % 3 == 2, 0.0, 0);
        }
        o.quads += ras.flush(o.pos, o.col);
        let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
        cradle(&mut ras, 9);
        o.quads += ras.flush(o.pos, o.col);
        // The beam from orbit (E41): down out of the sky through the V of sky into the maw,
        // swelling 3 to 5 blocks; inside the body the core's own spine glowing ION down to the
        // mouth (never a line over the plates); from the mouth a 2-block beam to the star.
        if beam {
            let geo = d.geo;
            let maw = d.chassis(0.0, (geo.maw_y + geo.maw_h) as f32);
            let sky = (maw.0 + d.up.0 * 400.0, maw.1 + d.up.1 * 400.0);
            // (Its width on the lever, `acc_birth`: 3 to 9 blocks.)
            let w = 3 + ((2.0 + 4.0 * (lev[6] - 1.0).max(0.0)) * smooth((mech / 0.2).min(1.0))) as i32;
            wline(d, o, sky, maw, w, STEAM.0[0], st(&ION, 1));
            let mut cr = d.ras_chassis();
            for y in geo.y0..geo.maw_y {
                for dx in -1..=0 {
                    cr.put(d.lx(dx as f32), y as f32, lin(st(&ION, if (y + (t * 40.0) as i32) % 6 < 2 { 1 } else { 2 })));
                }
            }
            o.quads += cr.flush(o.pos, o.col);
            let mouth = d.chassis(0.0, geo.y0 as f32);
            wline(d, o, mouth, hc, 2, st(&ION, 0), st(&ION, 1));
            o.lights.push((maw.0, maw.1, 60.0, light_of(st(&ION, 1)), 1.4));
            o.lights.push((hc.0, hc.1, 50.0, light_of(st(&ION, 0)), 1.2));
        } else {
            o.lights.push((hc.0, hc.1, 30.0, light_of(st(&ION, 1)), 0.6));
        }
        if form <= 0.0 {
            return;
        }
    }
    let g = g * form.max(0.05);
    let eats = |e: &&(AccEventKind, f64, f64, f64, u32)| matches!(e.0, AccEventKind::EatCell | AccEventKind::EatRubble | AccEventKind::EatCutters) && t >= e.3;
    // Its appetite: each thing eaten counts as it arrives, easing in and
    // dying away, so the disk brightens and dims with no jump.
    let appetite: f64 = d.a.events.iter().filter(eats).map(|e| smooth((t - e.3) / 2.0) * (-(t - e.3) / 4.0).exp() / 5.0).sum::<f64>().min(1.0);
    let glow = appetite * 3.0;
    // The meal: it starts when it has eaten hard the last 2 s, never within
    // 180 s of the last; the hole lowers 10 m over 2 s, holds while it eats
    // (3 s at least), rises over 3 s; its jets fire once, 2 s in.
    let recent = d.a.events.iter().filter(eats).filter(|e| t - e.3 < 2.0).count();
    // (No meal within 20 s of its birth (E25r): the first jets read as the beam coming back.)
    let born = t - d.a.landed > d.a.wake_s + 20.0;
    let start_now = born && recent >= 4 && m.meal.is_none_or(|(s, _)| t - s > 180.0);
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
    let (dr, dh) = (17.0 * g, 3.0 * g.sqrt());
    let base = 4.0 - glow;
    for u in -(dr as i32)..=(dr as i32) {
        for w in -(dh as i32)..=(dh as i32) {
            let q = (u as f64 / dr).powi(2) + (w as f64 / dh).powi(2);
            if q > 1.0 || (u as f64).abs() < 6.0 * g && w <= 1 && w >= -1 {
                continue;
            }
            let side = (u as f64 / dr + 1.0) / 2.0;
            let swirl = 0.4 * (t * 3.0 - u as f64 * 0.5).sin();
            ras.put(u as f32, w as f32, lin(stf(&FIRE, (base * 0.3 + side * 4.0 + swirl).clamp(0.0, 5.0), dith(u as f64, w as f64, 0xD15))));
        }
    }
    band(&mut ras, &|k| {
        let a = PI * k;
        (a.cos() * 9.0 * g, 2.0 + a.sin() * 7.5 * g)
    }, 1, &|k, _, dd| Some(stf(&FIRE, (base * 0.25 + (1.0 - k) * 3.0).clamp(0.0, 5.0), dd)));
    // The hole: black, 12 m (to 16 as it grows), a photon ring.
    let rh = 6.0 * g;
    let nh = (rh + 1.5).ceil() as i32;
    for w in -nh..=nh {
        for u in -nh..=nh {
            let r = ((u * u + w * w) as f64).sqrt();
            if r <= rh {
                ras.put(u as f32, w as f32, lin(Metal::Dark.rgb(0.0)));
            } else if r <= rh + 1.0 {
                // (A broken arc, never a closed ring, never white: FIRE 1 on the approaching
                // side, FIRE 3-4 on the receding, a gap of 3+ blocks at its foot; white only in
                // a swallow's flash (the art critic and the director, 17 Dec).)
                let a = (w as f64).atan2(u as f64).to_degrees();
                if (w as f64) < -rh * 0.7 && u.abs() <= 2 {
                    continue;
                }
                let c = if a > -100.0 && a < 100.0 { FIRE.0[1] } else if a.abs() >= 100.0 && a.abs() < 150.0 { FIRE.0[3] } else { FIRE.0[4] };
                ras.put(u as f32, w as f32, lin(c));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // The grip (Benjamin, 18 Dec: "the containment vessel for the black hole is strange. it looks
    // like a claw game. make it look a little less like a simple machine"): three tendrils, not
    // talons, each its own length and reach, out of the cradle's underside and curling down round
    // the hole, a spine of bone vertebrae every 3 blocks held in sinew, tapering, writhing slowly
    // each at its own pace; their tips coiled emitters, the field glinting there and in arcs
    // between them. (No two alike, never mirrored.)
    let catch = if (0.6..1.2).contains(&ff) { 1.0 } else { 0.0 };
    let mut tips = Vec::new();
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let cr = d.heart_drop - 2.0;
    // (root x, reach out, end angle round the hole (rad, from straight down), length scale, phase)
    let tendrils: [(f64, f64, f64, f64, f64); 3] = [(-7.0, 21.0 * g, -2.1, 1.0, 0.0), (2.0, 15.0 * g, 2.5, 0.85, 2.1), (8.0, 24.0 * g, 1.2, 1.1, 4.3)];
    for (ti, &(rx, reach, end_a, lk, ph)) in tendrils.iter().enumerate() {
        let root = (rx, cr);
        // (Its end on a circle round the hole, held off it by `reach`, a little in on a footfall.)
        let rr = reach - 2.0 * catch;
        let tip = (end_a.sin() * rr * lk.min(1.0), -end_a.cos() * rr * lk.min(1.0) * 0.8);
        tips.push((tip, ti != 1));
        let bend = if rx < 0.0 { -1.0 } else { 1.0 };
        let pt = |k: f64| -> (f64, f64) {
            // (Out from the root, round and in toward its tip: a quadratic curve bowed outward,
            // writhing a block or two across.)
            let ctrl = (rx + bend * reach * 0.9, cr * 0.2);
            let a = (1.0 - k) * (1.0 - k);
            let b = 2.0 * k * (1.0 - k);
            let c2 = k * k;
            let (x, y) = (a * root.0 + b * ctrl.0 + c2 * tip.0, a * root.1 + b * ctrl.1 + c2 * tip.1);
            let wr = (k * PI * 3.0 + t * (0.5 + 0.2 * ti as f64) + ph).sin() * 1.5 * (k * (1.0 - k) * 4.0);
            (x + wr, y + wr * 0.5)
        };
        band(
            &mut ras,
            &pt,
            4,
            &|k, j, _| {
                let w = (4.0 * (1.0 - k * 0.7)).ceil() as i32;
                if j >= w {
                    return None;
                }
                // (Vertebrae every 3 blocks along it, sinew between.)
                let seg = ((k * 90.0 * lk) as i64) % 3 == 0;
                Some(if seg { Metal::Bone.lit(0.55, if j == 0 { 1 } else { 0 }) } else { Metal::Sinew.lit(0.4, if ti == 1 { -1 } else { 0 }) })
            },
        );
        // (The emitter: a coil of 3 rings of bone round an ION point.)
        for (du, dw) in [(-1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            ras.put((tip.0 + du).round() as f32, (tip.1 + dw).round() as f32, lin(Metal::Bone.lit(0.6, 0)));
        }
        ras.put(tip.0.round() as f32, tip.1.round() as f32, lin(st(&ION, if stutter > 0 { stutter } else { 1 })));
    }
    // The cusp arcs: front-left to rear-left, front-left to front-right
    // (under it), front-right to rear-right.
    let pulse = (t / 1.5) % 1.0 * 3.0;
    for (ai, &(a, b)) in [(0usize, 1usize), (1, 2)].iter().enumerate() {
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
                // (A step down, ION 4 with a pulse of ION 2, so the disk's crescent leads (E44).)
                Some(st(&ION, if stutter > 0 { stutter.max(2) } else if hot { 2 } else { 4 }))
            },
        );
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(&mut ras, 9);
    o.quads += ras.flush(o.pos, o.col);
    // Six keepers (E2), the last kept 35-45 m out; bristles leaning to the hole (E4/E20).
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    for i in 0..6usize {
        let far = i == 5;
        let at = keeper_at(t, i, (slip, -lower), if far { 35.0 } else { 20.0 * g }, if far { 45.0 } else { 28.0 * g }, &[(-PI / 2.0, 0.2 * appetite)], 0xB0E);
        keeper_lit(&mut ras, at, d.lc, d.lamp, i % 3 == 2, 0.0, 0, Some(((slip, -lower), st(&ION, 3))));
    }
    bristles(&mut ras, t, d.heart_drop - 1.0, 9, (slip, -lower), (appetite * 1.5).min(1.0), st(&ION, 3), 0xB7B);
    o.quads += ras.flush(o.pos, o.col);
    let hc = d.heart_pt(slip, -lower);
    // Its jets (E25), once a meal: one straight, continuous ION 0-1 jet 3 blocks wide up the core
    // and out through the V of sky for 1.5 s; the downward one stops 20 m short of the ground
    // and only its light lands there.
    // (Each meal a smaller dark dip as it begins: half the birth's depth.)
    if let Some((ms, _)) = m.meal {
        if (0.0..0.6).contains(&(t - ms)) {
            push_dim(hc, 0.0, 120.0, (0.66 + 0.34 * ((t - ms) / 0.6)) as f32);
        }
    }
    // Its jets (Benjamin, 18 Dec: "let the bay catch the upper jet and be the stream of particles
    // that runs the generators. Then the bottom jet should scorch the ground beneath, sometime
    // dislodging and sometimes drilling holes. vary the intensity of the jets as a function of
    // how much matter was pulled into it recently"): their strength the simulation's (what it
    // pulled in lately); the disk's FIRE, in knots running out (never the beam's white).
    let _ = jets;
    let jv = (d.a.jet as f64).clamp(0.0, 1.0) * form;
    if jv > 0.04 {
        let wide = if jv > 0.45 { 1 } else { 0 };
        let speed = 30.0 + 50.0 * jv;
        let gap = 14.0 - 8.0 * jv;
        let mut ras = d.ras_heart(0.0, (slip, -lower));
        // Up: from the hole into the bay under the cradle, where it is caught.
        let up_len = (d.heart_drop + lower - 2.0 - rh - 1.0).max(0.0);
        jet_body(&mut |r, j, c| ras.put(j as f32, (rh + 1.0 + r).round() as f32, lin(c)), up_len, jv, t, 0x7E1);
        o.quads += ras.flush(o.pos, o.col);
        let _ = (wide, gap);
        // Down: from the hole's foot straight to the ground under it, always reaching it, however
        // the hole swings (Benjamin, 18 Dec: "the jet on the bottom needs to always hit the
        // ground").
        // (Straight out along its pole, never bent toward the ground under it (Benjamin, 18 Dec:
        // "the jets need to be a straight line at the poles of the black hole"): run down the
        // pole until it meets the ground, so it always strikes it.)
        let foot = d.heart_pt(slip, -lower - rh - 1.0);
        let (ux, uy) = (d.heart_ang.sin(), -d.heart_ang.cos());
        let mut dl = 0.0f64;
        let mut gnd = d.ground_under(foot);
        while dl < 400.0 {
            let q = (foot.0 + ux * dl, foot.1 + uy * dl);
            let g = d.ground_under(q);
            if q.0.hypot(q.1) <= g.0.hypot(g.1) + 0.5 {
                gnd = (q.0, q.1);
                break;
            }
            dl += 1.0;
        }
        let (dx, dy) = (ux * dl, uy * dl);
        let dl = dl.max(1e-6);
        let (nx, ny) = (-uy, ux);
        let mut wr = d.ras_world(foot);
        jet_body(&mut |r, j, c| wr.put((ux * r + nx * j).round() as f32, (uy * r + ny * j).round() as f32, lin(c)), dl, jv, t, 0x7E2);
        o.quads += wr.flush(o.pos, o.col);
        // (More than a picture (Benjamin, 18 Dec): the jet drives the air along it, and where it
        // strikes it throws hot gas, rock dust and the smoke of scorched rock into the fluid.)
        for q in [0.3, 0.6, 0.9] {
            let at = (foot.0 + dx * q, foot.1 + dy * q);
            let sp = (20.0 + 40.0 * jv) as f32;
            o.smoke_movers_push(at, 3.0 + 3.0 * jv, (ux as f32 * sp, uy as f32 * sp));
        }
        let up_g = (-ux, -uy);
        o.fire.push(crate::energy_art::FirePuff { at: (gnd.0 + up_g.0 * 2.0, gnd.1 + up_g.1 * 2.0), r: 2.0 + 4.0 * jv, fuel: 0.0, burn: 0.0, heat: (700.0 + 1300.0 * jv) as f32, vel: ((up_g.0 * (8.0 + 20.0 * jv)) as f32, (up_g.1 * (8.0 + 20.0 * jv)) as f32), dust: (0.01 + 0.03 * jv) as f32, soot: 0.004, room: 60.0, per_s: 6.0, keep: 15.0 });
        o.smoke.push((gnd.0 + up_g.0 * 3.0, gnd.1 + up_g.1 * 3.0, 0.0, (0.15 + 0.45 * jv) as f32, 0.9, false));
        if jv > 0.3 {
            o.dust.push((gnd.0, gnd.1, (6.0 + 12.0 * jv) as f32));
        }
        // Caught by the bay, the stream of particles running up the core to the generators.
        let geo = d.geo;
        let mut cr = d.ras_chassis();
        let span = (geo.maw_y - geo.y0).max(1) as f64;
        let n_p = (4.0 + 14.0 * jv) as i32;
        for k in 0..n_p {
            let y = geo.y0 as f64 + ((t * speed * 0.6 + k as f64 * span / n_p as f64).rem_euclid(span));
            cr.put(d.lx(if k % 2 == 0 { -1.0 } else { 0.0 }), y.floor() as f32, lin(st(&FIRE, if jv > 0.6 { 1 } else { 2 })));
        }
        o.quads += cr.flush(o.pos, o.col);
        // Where the lower jet meets the ground: the ground's own top scorched, wider and hotter
        // with its strength, dust thrown sideways when it is strong.
        let mut gr = d.ras_level(gnd);
        let half = (2.0 + 2.0 * jv).round() as i32;
        for u in -half..=half {
            let c = if u.abs() <= half / 2 && jv > 0.5 { st(&FIRE, 3) } else if u.abs() < half { st(&FIRE, 5) } else { st(&SOOT, 3) };
            gr.put(u as f32, 0.0, lin(c));
        }
        if jv > 0.4 {
            for k in 0..(6.0 * jv) as u64 {
                let per = 0.6 + 0.5 * h(k, 1, 0xD0A);
                let ph = ((t + h(k, 2, 0xD0B) * per) / per).fract();
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let x = side * (half as f64 + ph * (6.0 + 8.0 * jv));
                let y = 1.0 + ph * 4.0 * (1.0 - ph) * 3.0;
                gr.put(x.round() as f32, y.round() as f32, lin(st(&DUST, 2 + (ph * 3.0) as usize)));
            }
        }
        o.quads += gr.flush(o.pos, o.col);
        o.lights.push((hc.0, hc.1, 50.0, light_of(FIRE.0[1]), (0.4 + 0.9 * jv) as f32));
        o.lights.push((gnd.0, gnd.1, 30.0 + 20.0 * jv, light_of(FIRE.0[2]), (0.3 + 0.9 * jv) as f32));
    }
    // The ground under it loosened or drilled by the lower jet (the simulation's work): a burst
    // of light and dust at the moment.
    for e in d.a.events.iter().filter(|e| matches!(e.0, AccEventKind::JetLoosen | AccEventKind::JetDrill)) {
        let age = t - e.3;
        if (0.0..0.8).contains(&age) {
            let gnd = d.ground_under(hc);
            let k = if e.0 == AccEventKind::JetDrill { 1.6 } else { 1.0 };
            o.lights.push((gnd.0, gnd.1, 40.0 * k, light_of(FIRE.0[1]), (1.5 * k * (1.0 - age / 0.8)) as f32));
        }
    }
    // The ground's hedgehog (E22): loose ground within 30 m of its plumb line standing up in
    // spikes 1-3 blocks, every 3-5 m, leaning toward the plumb line, taller as it eats.
    // (One batch of blocks for all of them, laid along the ground at the plumb point; none far
    // off, where a spike is under a pixel (the performance pass, 18 Dec).)
    if d.scr.mpp < 2.5 {
        let g0 = d.ground_under(hc);
        let r0 = g0.0.hypot(g0.1).max(1.0);
        let (tx, ty) = (-g0.1 / r0, g0.0 / r0);
        let mut ras = d.ras_level(g0);
        let mut x = -30.0;
        let mut k = 0u64;
        while x <= 30.0 {
            let gp = d.ground_under((g0.0 + tx * x, g0.1 + ty * x));
            // (Its height over the plumb point's ground, along the up there.)
            let up = (gp.0 - g0.0) * g0.0 / r0 + (gp.1 - g0.1) * g0.1 / r0;
            // (Loose dust lifting off the ground toward it, a mote or two each, every one on its
            // own clock: no columns of rock drawn in the air (the accuracy critic, 18 Dec), no
            // shared beat (the art critic).)
            let per = 0.5 + 0.6 * h(k, 3, 0x4E9);
            let ph = ((t + h(k, 4, 0x4EA) * per) / per).fract();
            let rise = ph * (1.0 + 2.0 * appetite);
            let lean = if x < 0.0 { 1.0 } else { -1.0 };
            if h(k, ((t + h(k, 4, 0x4EA) * per) / per) as u64, 0x4E6) < 0.5 + 0.5 * appetite {
                ras.put((x + lean * rise * 0.5).round() as f32, (up + 1.0 + rise).round() as f32, lin(st(&DUST, 2 + (ph * 3.0) as usize)));
            }
            x += 3.0 + 2.0 * h(k, 1, 0x4E7) + (h(k, 2, 0x4E8) - 0.5) * 2.0;
            k += 1;
        }
        o.quads += ras.flush(o.pos, o.col);
    }
    // What it eats: each cell of ground sends some 20 specks of dust up a
    // twisting column into it (more on the lever), turning to fire near the
    // hole; rubble the same, bigger; swallowed cutters spiral in over 3 s.
    let per = (20.0 * lev[3]).round().max(1.0) as u64;
    let mut ras = d.ras_world(hc);
    for (kk, e) in d.a.events.iter().enumerate() {
        let age = t - e.3;
        let (dx, dy) = (e.1 - hc.0, e.2 - hc.1);
        // (Each event's own seed, from its time and place, never its place in the list: old
        // events drop off the front each second (the performance critic, 18 Dec).)
        let ek = (e.3 * 64.0) as i64 as u64 ^ ((e.1.round() as i64 as u64) << 21) ^ ((e.2.round() as i64 as u64) << 42);
        let _ = kk;
        let r0 = dx.hypot(dy).max(1.0);
        let a0 = dy.atan2(dx);
        match e.0 {
            AccEventKind::EatCell | AccEventKind::EatRubble => {
                for sp in 0..per {
                    let delay = h(ek, sp, 0xD56) * 0.8;
                    // (Each its own time to fall in, 1.6-2.8 s: they spread, never a ring.)
                    let dur = 1.6 + 1.2 * h(ek, sp, 0xD59);
                    let q = (age - delay) / dur;
                    if !(0.0..1.0).contains(&q) {
                        continue;
                    }
                    let r = r0 * (1.0 - q * q);
                    let width = 3.0 + 3.0 * (1.0 - q);
                    let a = a0 + (r0 - r) / 15.0 * TAU * 0.25 + (h(ek, sp, 0xD58) - 0.5) * width / r.max(4.0);
                    let near = r < 10.0;
                    // (In the ground's own colours until it heats near the hole.)
                    let c = if near { if r < 5.0 { FIRE.0[1] } else { FIRE.0[3] } } else { crate::energy_art::ground_c(d.a, 0.75 + 0.35 * h(ek, sp, 0xD57) as f32) };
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
                if !(0.0..dur + 4.0).contains(&age) {
                    continue;
                }
                if age >= dur {
                    // (The horizon (E23): it hangs as a red smear of 2-3 blocks on the disk's rim
                    // for 2-4 s, stepping FIRE 4 to 5, then fades.)
                    let hang = age - dur;
                    let hold = 2.0 + 2.0 * h(ek, 9, 0xD5A);
                    if hang < hold {
                        let a = a0 + TAU * 1.5;
                        let rim = 6.0 * g + 1.5;
                        for s2 in 0..3 {
                            let aa = a + s2 as f64 * 0.12;
                            ras.put((aa.cos() * rim).round() as f32, (aa.sin() * rim).round() as f32, lin(FIRE.0[if hang < hold * 0.5 { 4 } else { 5 }]));
                        }
                    }
                    continue;
                }
                let q = age / dur;
                // (Slowing as it nears the hole: fast far off, crawling at the edge.)
                let rim = 6.0 * g + 1.5;
                let r = rim + (r0 - rim) * (1.0 - q).powf(2.5);
                let turns = 1.5 * lev[3].sqrt().clamp(1.0, 2.0);
                let a = a0 + q * TAU * turns;
                let lampc = if q < 0.4 { [d.lc[0] * d.lamp, d.lc[1] * d.lamp, d.lc[2] * d.lamp] } else if q < 0.75 { FIRE.0[4] } else { FIRE.0[5] };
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
    // (Along 3 unequal spiral arms (widths differing by 30%+), not a ring of spokes: no cleared
    // disc round it (E21).)
    for (arm, width) in [(0u64, 16.0), (1, 11.0), (2, 7.0)] {
        let base = TAU * h(arm, 1, 0x5A1) + t * 0.15;
        for r in [20.0, 35.0, 50.0, 65.0, 80.0] {
            let a = base + (80.0 - r) / 40.0;
            let at = (hc.0 + a.cos() * r, hc.1 + a.sin() * r);
            let inward = (-a.cos(), -a.sin());
            let swirl = (-a.sin(), a.cos());
            let sp = 6.0 * (1.0 - r / 100.0) as f32 + 2.0;
            o.smoke_movers_push(at, width, ((inward.0 * 0.8 + swirl.0 * 0.5) as f32 * sp, (inward.1 * 0.8 + swirl.1 * 0.5) as f32 * sp));
        }
    }
    // An Einstein arc (E26): a broken arc of 1-block points over the top, at the lensing radius,
    // flickering (never a closed ring).
    {
        let mut ras = d.ras_heart(0.0, (slip, -lower));
        let re = 14.0 * g;
        for k in 0..14u64 {
            let a = PI * 0.15 + PI * 0.7 * k as f64 / 13.0;
            let per = 0.25 + 0.3 * h(k, 1, 0xE16);
            if h(k, ((t + h(k, 2, 0xE17) * per) / per) as u64, 0xE15) < 0.55 {
                ras.put((a.cos() * re).round() as f32, (a.sin() * re).round() as f32, lin(STEAM.0[1]));
            }
        }
        o.quads += ras.flush(o.pos, o.col);
    }
    // Its light: dim idle, hot as it eats.
    o.lights.push((hc.0, hc.1, 60.0, light_of(FIRE.0[3]), 0.25 + 0.3 * glow as f32));
    o.lights.push((hc.0, hc.1, 40.0, light_of(st(&ION, 2)), if stutter > 0 { 0.2 } else { 0.4 }));
}

/// Light the devices take away this frame (the black hole's dark flash), taken by the game for
/// its light pass: (x, y, inner, outer radius, factor). (The viewer never takes them.)
static DIMS: std::sync::Mutex<Vec<(f64, f64, f64, f64, f32)>> = std::sync::Mutex::new(Vec::new());

fn push_dim(at: (f64, f64), r_in: f64, r_out: f64, f: f32) {
    let mut v = DIMS.lock().unwrap();
    if v.len() < 64 {
        v.push((at.0, at.1, r_in, r_out, f));
    }
}

pub fn take_dims() -> Vec<(f64, f64, f64, f64, f32)> {
    std::mem::take(&mut *DIMS.lock().unwrap())
}

/// A straight beam in the world from `a` to `b`, `w` blocks wide: `core` down its middle, `edge`
/// at its sides.
fn wline(d: &Dev, o: &mut Out, a: (f64, f64), b: (f64, f64), w: i32, core: [f32; 3], edge: [f32; 3]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dy).max(1e-6);
    let (nx, ny) = (-dy / l, dx / l);
    let mut rr = d.ras_world(a);
    let n = (l * 2.0) as i32;
    let half = w / 2;
    for s in 0..=n {
        let k = s as f64 / n.max(1) as f64;
        for j in -half..=half {
            let (x, y) = (dx * k + nx * j as f64, dy * k + ny * j as f64);
            rr.put(x.round() as f32, y.round() as f32, lin(if j == 0 { core } else { edge }));
        }
    }
    o.quads += rr.flush(o.pos, o.col);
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
