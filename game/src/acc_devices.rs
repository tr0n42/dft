//! The Accumulator's five devices, each a machine of its own (Benjamin, 17
//! Dec 2026: "the power production methods need to be way more unique and
//! entertaining along with upper level internals unique to each"), drawn
//! after the art director's Five Temperaments
//! (docs/art-direction/2026-12-17-accumulator-devices/direction.md): each
//! owns its heart, the core's contents, its crown or stack, the lobes'
//! skin, a rhythm, a trace on the ground and a rare event of its own.
//!
//! - 0 the furnace: a slag ladle on trunnions, dripping, now and then
//!   tipping to pour a pool that crusts; lumps falling down a choked flue to
//!   a grate of flame; soot streaks and glowing seams; leaning chimneys that
//!   spit flame on the cough.
//! - 1 fission: the sapper grown to 36 m and kept a breath short of
//!   meltdown: a cracked cocoon with an eye, a green haze of specks, sparks,
//!   a twitch; five control rods breathing in the core, their caps rattling;
//!   now and then an excursion (it heats like an armed sapper, the rods slam,
//!   every seam vents steam); green fallout glinting on the ground.
//! - 2 fusion: a polished torus with a knot of plasma circling it, arches of
//!   plasma held at their tops by tiny drones (one now and then escaping and
//!   hauled back); a magnetic bottle down the core; a plasma arch over the V
//!   of sky in place of a stack.
//! - 3 antimatter: a binary of mini-stars in a cage of turning hoops, a
//!   stream between them, eclipsing; annihilations flickering round it; the
//!   simulation's ground strikes (a falling mote, then the blast) and zaps
//!   (an arc, a ring); cells packed up the core in traps; bitten lips; an arc
//!   between the horns.
//! - 4 the black hole: a naked hole, a lopsided disk, a lensed arc, held by
//!   four bone claws and arcs of field; slipping off centre at a footfall;
//!   smoke drawn into it; the simulation's swallowed cutters spiralling in,
//!   the ground and rubble it eats rising into it, each meal a pulse of
//!   light up the stalk; jets when it feeds.
//!
//! Everything is drawn block by block through `Raster`, on the palettes
//! (CRIT and HALO new here), the same in the game and the machine viewer.
//! What has to remember (drips, splats, pools, fallout) is kept here by the
//! accumulator's id, worked from the clock so the viewer's frames and the
//! game's agree.

use crate::energy_art::{mix, smooth, unit, AccGeo, Pose, Steps, FIRE, ION, PLASMA};
use crate::machines::{lin, Metal, Raster, Screen};
use bevy::math::Vec2;
use dft_sim::swarm::{AccEventKind, AccView};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// Fission's green (the sapper's, `SAP_GREEN`, as steps; the art director).
pub const CRIT: Steps = Steps(&[[0.92, 1.0, 0.8], [0.6, 1.0, 0.26], [0.4, 0.78, 0.18], [0.25, 0.5, 0.14], [0.16, 0.3, 0.12], [0.22, 0.26, 0.2]]);
/// Fusion's pink (hydrogen plasma's colour; the art director).
pub const HALO: Steps = Steps(&[[1.0, 1.0, 1.0], [1.0, 0.88, 0.95], [1.0, 0.66, 0.86], [0.92, 0.42, 0.72], [0.64, 0.24, 0.54], [0.36, 0.18, 0.34]]);
const SOOT: [[f32; 3]; 4] = [[0.3, 0.27, 0.25], [0.24, 0.21, 0.2], [0.19, 0.17, 0.16], [0.14, 0.13, 0.12]];
const STEAM: [[f32; 3]; 3] = [[0.97, 0.97, 0.99], [0.88, 0.88, 0.9], [0.78, 0.78, 0.8]];
const DUST: [[f32; 3]; 3] = [[0.63, 0.58, 0.5], [0.49, 0.45, 0.39], [0.34, 0.31, 0.28]];

/// Step `k` of a palette (0 the brightest).
fn st(p: &Steps, k: usize) -> [f32; 3] {
    p.0[k.min(p.0.len() - 1)]
}

/// A palette at a fractional step (dithered by `d`, 0 to 1, so blocks change
/// one by one as it moves).
fn stf(p: &Steps, k: f64, d: f64) -> [f32; 3] {
    let k = k.max(0.0);
    let i = k.floor() as usize + if k.fract() > d { 1 } else { 0 };
    st(p, i)
}

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// A random number for (a, b) at the seed `s`.
fn h(a: u64, b: u64, s: u64) -> f64 {
    unit(a.wrapping_mul(0x9E37_79B9) ^ b.rotate_left(21), s)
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
    /// The ground's radius under it.
    pub ground_r: f64,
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
/// the air and on the ground, pools, fallout).
#[derive(Default)]
struct Mem {
    last_t: f64,
    drops: Vec<(f64, f64, f64, f64)>,
    splats: Vec<(f64, f64, f64, f32)>,
    pools: Vec<(f64, f64, f64, f32)>,
    glints: Vec<(f64, f64, f64)>,
}

static MEM: std::sync::LazyLock<std::sync::Mutex<HashMap<(u32, u8), Mem>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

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

    /// A raster in the heart's frame, its origin the heart's middle, turned
    /// `extra` radians more.
    fn ras_heart(&self, extra: f64, off: (f64, f64)) -> Raster {
        let ang = self.heart_ang + extra;
        let (ca, sa) = (self.heart_ang.cos(), self.heart_ang.sin());
        let (u, w) = (off.0, -self.heart_drop + off.1);
        let c = (self.cradle.0 + u * ca - w * sa, self.cradle.1 + u * sa + w * ca);
        Raster::new(self.scr, (self.to_screen)(c.0, c.1), ang as f32)
    }

    /// The heart's middle in the world.
    pub fn heart_c(&self) -> (f64, f64) {
        let (ca, sa) = (self.heart_ang.cos(), self.heart_ang.sin());
        let w = -self.heart_drop;
        (self.cradle.0 - w * sa, self.cradle.1 + w * ca)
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

    /// A raster with no turn at world point `at` (u, w along the world's x
    /// and y).
    fn ras_world(&self, at: (f64, f64)) -> Raster {
        Raster::new(self.scr, (self.to_screen)(at.0, at.1), 0.0)
    }

    /// The ground under world point `q`.
    fn ground_under(&self, q: (f64, f64)) -> (f64, f64) {
        let r = q.0.hypot(q.1).max(1.0);
        (q.0 / r * self.ground_r, q.1 / r * self.ground_r)
    }

    /// Seconds since its last foot came down (large if none lately).
    fn since_footfall(&self) -> f64 {
        match self.a.stride {
            Some((_, _, _, _, _, _, t0, _)) => self.now - t0,
            None => 1e9,
        }
    }

    /// The device's tier.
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

/// The lobes' skin, by device: a chassis block `b` of metal `m` at model
/// (x, y), its grain `g` and light step; Some to draw it otherwise.
pub fn skin(d: &Dev, x: i32, y: i32, m: Metal, g: f32, step: i8) -> Option<[f32; 3]> {
    let geo = d.geo;
    let t = d.real_t;
    let ax = x.abs();
    let lobe_row = |y: i32| -> Option<(i32, i32)> {
        let rows = if x >= 0 { &geo.front } else { &geo.rear };
        rows.iter().find(|r| r.0 == y).map(|r| (r.1, r.2))
    };
    let on_lobe = lobe_row(y).is_some_and(|(i, o)| ax >= i && ax <= o);
    if !on_lobe {
        return None;
    }
    let is_lip = geo.bands.iter().any(|&b| b + 1 == y);
    let is_seam = geo.bands.iter().any(|&b| b == y);
    match d.tier() {
        0 => {
            // Grime: soot streaks hanging under each lip, 2-5 a band; the
            // lowest two bands' seams glowing in runs that flicker.
            for (bi, &b) in geo.bands.iter().enumerate() {
                let lip = b + 1;
                if y < lip && y >= lip - 11 {
                    let col = (ax / 2) as u64;
                    let k = h(bi as u64 ^ (x < 0) as u64 * 77, col, 0x50A);
                    let len = 4.0 + 6.0 * h(bi as u64, col, 0x50B);
                    if k < 0.28 && ((lip - y) as f64) < len {
                        let dk = ((lip - y) as f64 / len) as f32;
                        return Some(mix(SOOT[3], SOOT[1], dk));
                    }
                }
            }
            if is_seam {
                let bi = geo.bands.iter().position(|&b| b == y).unwrap_or(99);
                if bi < 2 {
                    let run = (ax / 4) as u64;
                    if h(run, bi as u64, 0x5EA) < 0.55 {
                        let flick = (t / (0.2 + 0.4 * h(run, 3, 0x5EB))).floor() as u64;
                        return Some(FIRE.0[4 + (h(run, flick, 0x5EC) * 2.0) as usize]);
                    }
                }
            }
            if matches!(m, Metal::Light) {
                // (Lips sooted dull.)
                return Some(mix(m.lit(g, step as i32), SOOT[0], 0.5));
            }
            None
        }
        1 => {
            // Green glints in the seams, about one in 10 m, twinkling.
            if is_seam && h(ax as u64, y as u64, 0xC1) < 0.1 {
                let tw = (t * (1.5 + h(ax as u64, 7, 0xC2)) + h(ax as u64, 9, 0xC3) * 10.0).sin();
                if tw > 0.3 {
                    return Some(st(&CRIT, 2));
                }
            }
            // (The excursion: steam jets out of every seam; the plates near
            // the core heating.)
            let (ex, _) = last_event(d.now, 240.0, 360.0, 0xE5C);
            let k = d.now - ex;
            if is_seam && (4.5..6.0).contains(&k) {
                return Some(STEAM[0]);
            }
            None
        }
        2 => {
            // Slick: lips lit pink, a running light climbing each lip; no
            // grime (the darkest plates lifted a little).
            if is_lip {
                let run = ((t * 10.0 + y as f64 * 3.7) % 48.0) as i32;
                if (ax - geo.core_half - 2 - run).abs() <= 1 {
                    return Some(st(&HALO, 1));
                }
                return Some(st(&HALO, 3));
            }
            if matches!(m, Metal::Armour | Metal::Strut) {
                return Some(mix(m.lit(g, step as i32), m.lit(0.5, step as i32), 0.6));
            }
            None
        }
        3 => {
            // Violet lips, 2-4 bitten out of each lobe.
            if is_lip || (y < geo.bands.iter().map(|b| b + 1).filter(|&l| l >= y).min().unwrap_or(i32::MAX) && y + 4 > geo.bands.iter().map(|b| b + 1).filter(|&l| l >= y).min().unwrap_or(i32::MAX)) {
                let lip = geo.bands.iter().map(|b| b + 1).filter(|&l| l >= y).min().unwrap_or(y);
                let bi = geo.bands.iter().position(|&b| b + 1 == lip).unwrap_or(0) as u64;
                let side = (x < 0) as u64;
                if h(bi, side, 0xB17) < 0.45 {
                    let c = (h(bi, side, 0xB18) * 0.6 + 0.2) as f32;
                    let (i, o) = lobe_row(y).unwrap_or((0, 1));
                    let bx = i + ((o - i) as f32 * c) as i32;
                    let depth = 2 + (h(bi, side, 0xB19) * 3.0) as i32;
                    let half = 2 + (h(bi, side, 0xB1A) * 2.0) as i32;
                    let dy = lip - y;
                    let reach = half - dy * half / depth.max(1);
                    if dy < depth && (ax - bx).abs() <= reach {
                        return Some(if (ax - bx).abs() == reach || dy == depth - 1 { st(&PLASMA, 2) } else { [0.03, 0.02, 0.05] });
                    }
                }
                if is_lip {
                    return Some(st(&PLASMA, 3));
                }
            }
            None
        }
        _ => {
            // The tidal skin: the lowest band's lower edge drawn down in
            // teeth toward the hole, ION-tipped seams.
            let lowest = geo.front.first().map(|r| r.0).unwrap_or(geo.y0);
            if y < lowest + 6 {
                let tooth = (ax / 5) as u64;
                let len = 2 + (h(tooth, (x < 0) as u64, 0x71D) * 3.0) as i32;
                if y - lowest < len && (ax % 5) == 2 {
                    return Some(Metal::Dark.rgb(0.2));
                }
            }
            if is_seam && h(ax as u64, y as u64, 0x10A) < 0.06 {
                return Some(st(&ION, 2));
            }
            None
        }
    }
}

/// Everything the device draws itself: its heart (with its cradle), the
/// core's contents, its crown, and what it does to the world round it.
pub fn draw(d: &Dev, o: &mut Out) {
    let mut mem = MEM.lock().unwrap();
    let m = mem.entry((d.a.id, d.a.tier)).or_default();
    // (Played back, or a new run: start afresh.)
    if d.now < m.last_t - 1.0 || d.now > m.last_t + 600.0 {
        *m = Mem { last_t: d.now, ..Default::default() };
    }
    match d.tier() {
        0 => furnace(d, o, m),
        1 => fission(d, o, m),
        2 => fusion(d, o),
        3 => antimatter(d, o),
        _ => black_hole(d, o),
    }
    m.last_t = d.now;
}

/// A cradle over the heart: a bone cup and its mount.
fn cradle(d: &Dev, ras: &mut Raster, half: i32) {
    for x in -half..=half {
        ras.put(x as f32, 0.0, lin(Metal::Bone.lit(0.5, 0)));
        if x.abs() >= half - 1 {
            ras.put(x as f32, -1.0, lin(Metal::Bone.lit(0.5, -1)));
            ras.put(x as f32, -2.0, lin(Metal::Bone.lit(0.4, -1)));
        }
    }
    let _ = d;
}

// ---- 0: the furnace ----

fn furnace(d: &Dev, o: &mut Out, m: &mut Mem) {
    let t = d.now;
    let hr = d.heart_r;
    // The pour: every 180-300 s it tips 25 degrees over 2 s, pours for 5 s,
    // rights over 3 s; its melt drops to half and refills over 20 s.
    let (p0, pi) = last_event(t, 180.0, 300.0, 0x9008);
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
    // The ladle: 36 m at its lip, 24 at its foot, 30 tall, its open top a
    // molten surface kept level as it swings; crusted soot, dried drips.
    let (lip_w, foot_w, tall) = (hr as f32, hr as f32 * 0.67, hr as f32 * 1.67 / 2.0);
    let mut ras = d.ras_heart(tip_a, (0.0, 0.0));
    let rel = d.heart_ang - d.p.angle + tip_a;
    let (rs, rc) = (rel.sin() as f32, rel.cos() as f32);
    let level = tall - 0.5 - (1.0 - melt as f32) * tall * 0.9;
    let n = tall.ceil() as i32;
    for w in -n..=n {
        let q = (w as f32 + tall) / (2.0 * tall);
        let half = foot_w + (lip_w - foot_w) * q;
        // (Rounded at its foot.)
        let half = if w < -n + 4 { half - (4 - (w + n)) as f32 * 1.2 } else { half };
        let hn = half.ceil() as i32;
        for u in -hn..=hn {
            let edge = u.abs() >= hn - 1 || w <= -n + 1;
            let gg = h(u as u64 + 99, w as u64 + 99, 0x1AD) as f32;
            let hgt = u as f32 * rs + w as f32 * rc;
            let c = if !edge && w > n - 6 && hgt < level {
                // The melt: crust at its rim, soot islands, bright under.
                if hgt > level - 1.5 && (u.abs() >= hn - 3 || gg < 0.15) {
                    if gg < 0.4 { SOOT[1] } else { FIRE.0[4] }
                } else {
                    stf(&FIRE, 1.0 + gg as f64 * 1.2 + 0.3 * (t * 2.0 + u as f64 * 0.7).sin(), 0.5)
                }
            } else if !edge && w > n - 6 {
                [0.05, 0.03, 0.02]
            } else if [-12, -6, 0, 6, 12].iter().any(|&b| (u - b).abs() <= 1) && w > -n + 2 && w < n - 1 {
                Metal::Dark.rgb(0.2)
            } else if edge && w == n {
                FIRE.0[4]
            } else {
                // (Drips down its sides: 1-block runs from the lip, the
                // longest still hot, the rest dried to a dull glow.)
                let run = h(u as u64 + 500, 1, 0x1AE);
                let len = 2.0 + 14.0 * h(u as u64 + 500, 2, 0x1AF);
                if run < 0.32 && ((n - w) as f64) <= len {
                    let hot = h(u as u64 + 500, 3, 0x1B0) < 0.4;
                    let creep = ((t * 0.7 + run * 20.0) % len) as i32;
                    if hot && (n - w) == creep { FIRE.0[1] } else if hot { FIRE.0[3] } else { FIRE.0[5] }
                } else {
                    mix(SOOT[(gg * 3.0) as usize], Metal::Armour.lit(gg, -1), 0.25)
                }
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    // Flames licking up off the melt, 2-7 blocks, each lasting 0.3-0.8 s.
    if melt > 0.3 {
        for i in 0..12u64 {
            let slot = (t / (0.3 + 0.5 * h(i, 1, 0xF2A))).floor() as u64;
            if h(i, slot, 0xF2B) < 0.7 {
                let u = (h(i, slot ^ 5, 0xF2C) * 2.0 - 1.0) * (lip_w as f64 - 3.0);
                let len = 2 + (h(i, slot ^ 9, 0xF2D) * 6.0) as i32;
                for k in 0..len {
                    // (Up in the world, whatever the ladle's tilt.)
                    let (x, y) = (u - rs as f64 * k as f64, level as f64 + 1.0 + rc as f64 * k as f64);
                    ras.put(x.round() as f32, y.round() as f32, lin(FIRE.0[(1 + k as usize * 4 / len as usize).min(5)]));
                }
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Its trunnions: two bone arms from the cradle to its sides.
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(d, &mut ras, 10);
    for s in [-1.0f32, 1.0] {
        for i in 0..(d.heart_drop as i32) {
            let x = s * (8.0 + (lip_w - 6.0) * i as f32 / d.heart_drop as f32);
            for j in -1..=2 {
                ras.put(x + j as f32 * s, -(i as f32), lin(Metal::Bone.lit(0.5, if j == 2 { -1 } else { 0 })));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Drips: one every 1.5-4 s from its lowest point, a burst at each
    // footfall; falling under the body's pull, stretching, a splat where
    // they land that cools to a crust and stays two minutes.
    let low = d.heart_pt(0.0, -(tall as f64) - 1.0);
    let mut new: Vec<(f64, u64)> = events_in(m.last_t, t, 1.5, 4.0, 0xD819);
    let ff = d.since_footfall();
    if ff >= 0.0 && ff < t - m.last_t + 1e-6 && t - m.last_t < 1.0 {
        for i in 0..(5 + (h(t.to_bits(), 1, 0xD81A) * 8.0) as u64) {
            new.push((t - h(i, t.to_bits(), 0xD81B) * 0.2, 1000 + i));
        }
    }
    for (at, i) in new {
        let off = (h(i, 3, 0xD81C) - 0.5) * 16.0;
        let (ca, sa) = (d.p.angle.cos(), d.p.angle.sin());
        m.drops.push((low.0 + ca * off, low.1 + sa * off, at, 0.0));
    }
    let g = 9.8;
    let mut ras_list: Vec<Raster> = Vec::new();
    m.drops.retain(|&(x, y, t0, _)| {
        let r = x.hypot(y).max(1.0);
        let fall = r - d.ground_r;
        let dt = t - t0;
        let fallen = 0.5 * g * dt * dt;
        if fallen >= fall {
            m.splats.push((x / r * d.ground_r, y / r * d.ground_r, t0 + (2.0 * fall / g).sqrt(), 3.0 + 2.0 * h(t0.to_bits(), 5, 0xD81D) as f32));
            return false;
        }
        let (px, py) = (x / r * (r - fallen), y / r * (r - fallen));
        let mut rr = d.ras_level((px, py));
        let stretch = (1.0 + dt * 0.8).min(3.0) as i32;
        for k in 0..stretch {
            rr.put(0.0, k as f32, lin(if k == 0 { FIRE.0[1] } else { FIRE.0[2] }));
        }
        ras_list.push(rr);
        true
    });
    for rr in ras_list {
        o.quads += rr.flush(o.pos, o.col);
    }
    // The pour's stream, and the pool it builds.
    if pouring {
        let lip = d.heart_pt(tip_dir * lip_w as f64, tall as f64);
        let r = lip.0.hypot(lip.1);
        let fall = (r - d.ground_r).max(1.0);
        let mut rr = d.ras_level(lip);
        for k in 0..(fall as i32) {
            for j in -2..=2 {
                let gg = h(k as u64, (t * 12.0) as u64 ^ j as u64, 0x5713);
                rr.put(j as f32 + tip_dir as f32 * 2.0, -(k as f32), lin(stf(&FIRE, 1.0 + gg * 2.0, 0.5)));
            }
        }
        o.quads += rr.flush(o.pos, o.col);
        let foot = (lip.0 / r * d.ground_r, lip.1 / r * d.ground_r);
        o.lights.push((foot.0, foot.1, 40.0, [255.0, 140.0, 50.0], 1.2));
        if !m.pools.iter().any(|p| (p.2 - p0).abs() < 1.0) {
            m.pools.push((foot.0, foot.1, p0, 14.0 + 6.0 * h(pi, 4, 0x5714) as f32));
        }
        o.smoke.push((foot.0, foot.1 + 2.0, 0.0, 0.6, 0.9, false));
    }
    // Splats: FIRE 2, 4, 5, then soot over 30 s, a dark crust to 150 s.
    m.splats.retain(|s| t - s.2 < 150.0);
    m.pools.retain(|s| t - s.2 < 240.0);
    for &(x, y, t0, w) in m.splats.iter() {
        let age = t - t0;
        if age < 0.0 {
            continue;
        }
        let c = if age < 6.0 { FIRE.0[2] } else if age < 14.0 { FIRE.0[4] } else if age < 22.0 { FIRE.0[5] } else if age < 30.0 { SOOT[1] } else { SOOT[3] };
        let mut rr = d.ras_level((x, y));
        let n = (w / 2.0).ceil() as i32;
        for u in -n..=n {
            rr.put(u as f32, 0.0, lin(c));
        }
        if age < 0.4 {
            rr.put(0.0, 1.0, lin(FIRE.0[1]));
        }
        o.quads += rr.flush(o.pos, o.col);
    }
    for &(x, y, t0, w) in m.pools.iter() {
        let age = t - t0;
        // (Grows while poured, then crusts from its edge inward over 40 s.)
        let grow = (age / 6.0).clamp(0.2, 1.0) as f32;
        let n = (w * grow / 2.0).ceil() as i32;
        let crust = ((age - 8.0) / 40.0).clamp(0.0, 1.0) as f32;
        let mut rr = d.ras_level((x, y));
        for u in -n..=n {
            let from_edge = 1.0 - u.abs() as f32 / n.max(1) as f32;
            let hot = from_edge > crust;
            let gg = h(u as u64 + 7, (t * 3.0) as u64, 0x7001);
            for wv in 0..2 {
                let c = if hot { stf(&FIRE, 1.5 + gg * 1.5 + wv as f64, 0.5) } else if age < 120.0 { FIRE.0[5] } else { SOOT[2] };
                rr.put(u as f32, wv as f32, lin(c));
            }
        }
        o.quads += rr.flush(o.pos, o.col);
        if crust < 1.0 {
            o.lights.push((x, y, 25.0, [255.0, 120.0, 40.0], 0.8 * (1.0 - crust)));
            if h(t.to_bits() >> 20, 1, 0x7002) < 0.3 {
                o.smoke.push((x, y + 2.0, 0.0, 0.3, 1.0, false));
            }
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
        let c = if ph < 0.5 { Metal::Armour.lit(h(i, 3, 0xF20) as f32, -1) } else if ph < 0.8 { FIRE.0[4] } else { FIRE.0[3] };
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
    for i in 0..14u64 {
        let slot = (t / (0.3 + 0.5 * h(i, 1, 0xF1A))).floor() as u64;
        if h(i, slot, 0xF1B) < 0.6 {
            let x = (h(i, slot ^ 5, 0xF1C) * 2.0 - 1.0) * (geo.core_half + 5) as f64;
            let len = 2 + (h(i, slot ^ 9, 0xF1D) * 5.0) as i32;
            for k in 0..len {
                ras.put(d.lx(x as f32), (gy + geo.mouth_h - 2 + k) as f32, lin(FIRE.0[(1 + k as usize * 3 / len as usize).min(4)]));
            }
        }
    }
    // The tallest chimney spits a flame tongue on the cough.
    if let Some(&(sx, sy)) = geo.stacks.iter().max_by_key(|s| s.1) {
        if d.beat > 0.92 {
            let len = 6 + (h((t / 6.5) as u64, 1, 0xC0F) * 4.0) as i32;
            for k in 0..len {
                let w = if k < len / 2 { 1 } else { 0 };
                for j in -w..=w {
                    ras.put(d.lx((sx + j) as f32), (sy + 1 + k) as f32, lin(FIRE.0[(k as usize * 4 / len as usize).min(4)]));
                }
            }
            let (wx, wy) = d.chassis(sx as f32, sy as f32 + 4.0);
            o.lights.push((wx, wy, 30.0, [255.0, 160.0, 70.0], 0.9));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Its light: the melt's, under it.
    let hc = d.heart_c();
    o.lights.push((hc.0, hc.1, 110.0, [255.0, 130.0, 50.0], 0.6 + 0.5 * d.fill));
}

// ---- 1: fission ----

fn fission(d: &Dev, o: &mut Out, m: &mut Mem) {
    let t = d.now;
    let hr = d.heart_r;
    // The excursion: every 240-360 s; it heats for 4 s, the rods slam, the
    // seams vent, it greys and recovers over 10 s.
    let (ex, _) = last_event(t, 240.0, 360.0, 0xE5C);
    let ek = t - ex;
    let heating = if ek < 4.0 { ek / 4.0 } else { 0.0 };
    let after = if (4.0..16.0).contains(&ek) { 1.0 - (ek - 4.0) / 12.0 } else { 0.0 };
    // The caps' rattle: every 60-120 s, for 2-3 s.
    let (rt, ri) = last_event(t, 60.0, 120.0, 0xCA9);
    let rattle = t - rt < 2.0 + h(ri, 1, 0xCAA);
    // The twitch: every 0.8-3 s a jerk a block aside for 0.1-0.2 s.
    let (tw, twi) = last_event(t, 0.8, 3.0, 0x7E1);
    let twitch = if t - tw < 0.1 + 0.1 * h(twi, 1, 0x7E2) { if h(twi, 2, 0x7E3) < 0.5 { -1.0 } else { 1.0 } } else { 0.0 };
    let shake = if heating > 0.0 { ((t * 30.0).sin() * 2.0 * heating).round() } else { 0.0 };
    // The rods' breath (8 s): up opens the eye and brightens the heart.
    let breath = 0.5 + 0.5 * (TAU * t / 8.0).sin();
    let open = if heating > 0.0 { 1.0 } else { breath };
    let mut ras = d.ras_heart(0.0, (twitch + shake, 0.0));
    let (rx, ry) = (hr * 0.83, hr);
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
            let gg = h(u as u64 + 99, w as u64 + 99, 0xF15) as f32;
            let r_out = q.sqrt();
            let c = if (u as f64).abs() < eye_w && (w as f64).abs() < ry * 0.5 * (1.0 - (u as f64 / eye_w).powi(2)).sqrt() + 1.0 {
                // The eye: its core.
                let edge = (u as f64).abs() > eye_w - 1.5;
                if edge { st(&CRIT, 2) } else if heating > 0.5 { mix(st(&CRIT, 0), [1.0, 1.0, 1.0], heating as f32) } else { st(&CRIT, 0) }
            } else if let Some(&lvl) = crack.get(&(u, w)) {
                if heating > 0.0 && r_out < 1.0 - heating {
                    FIRE.0[2]
                } else if after > 0.0 {
                    mix(st(&CRIT, lvl as usize), FIRE.0[5], after as f32)
                } else {
                    st(&CRIT, lvl as usize)
                }
            } else {
                // Plates two steps darker than the lobes; heating from the
                // cracks out.
                let plate = Metal::Armour.lit(gg, -1);
                let plate = scale(plate, 0.7);
                let seam = (u + w * 3).rem_euclid(11) == 0 || (w - u).rem_euclid(13) == 0;
                let base = if seam { Metal::Dark.rgb(0.2) } else { plate };
                if heating > 0.0 && r_out < heating {
                    stf(&FIRE, 5.0 - heating * 2.0 + gg as f64 * 0.5, 0.5)
                } else if after > 0.0 {
                    mix(base, Metal::Dark.rgb(0.5), after as f32 * 0.5)
                } else {
                    base
                }
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(d, &mut ras, 9);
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
        let blink = (t * (2.0 + 3.0 * h(i, 5, 0x5F2)) + i as f64 * 1.7).sin() > -0.3;
        if blink {
            ras.put(x.round() as f32, y.round() as f32, lin(st(&CRIT, 1 + (h(i, 6, 0x5F3) * 3.0) as usize)));
        }
    }
    for i in 0..4u64 {
        let period = 1.3 + h(i, 1, 0x5A1);
        let ph = (t / period + h(i, 2, 0x5A2)) % 1.0;
        let k = (t / period + h(i, 2, 0x5A2)).floor() as u64;
        let a = h(i, k, 0x5A3) * TAU;
        let (x0, y0) = (a.cos() * rx * 0.9, a.sin() * ry * 0.9);
        let fall = (10.0 + 10.0 * h(i, k ^ 3, 0x5A4)) * ph * ph;
        ras.put(x0.round() as f32, (y0 - fall).round() as f32, lin(st(&CRIT, 0)));
    }
    o.quads += ras.flush(o.pos, o.col);
    // Fallout: a speck now and then settling to the ground and glinting,
    // fading over 20 s.
    for (at, i) in events_in(m.last_t, t, 0.4, 1.2, 0xFA11) {
        let off = (h(i, 1, 0xFA12) - 0.5) * 50.0;
        let hc = d.heart_c();
        let gp = d.ground_under(hc);
        let (ta, tb) = (-gp.1 / d.ground_r, gp.0 / d.ground_r);
        m.glints.push((gp.0 + ta * off, gp.1 + tb * off, at));
    }
    m.glints.retain(|g| t - g.2 < 20.0);
    for &(x, y, t0) in m.glints.iter() {
        let age = t - t0;
        if (t * 3.0 + t0 * 7.0).sin() > 0.2 - age / 20.0 {
            let mut rr = d.ras_level((x, y));
            rr.put(0.0, 0.0, lin(scale(st(&CRIT, 2), (1.0 - age / 20.0) as f32 + 0.2)));
            o.quads += rr.flush(o.pos, o.col);
        }
    }
    // The core: five bone control rods down it into the heart, their tops
    // standing out of the maw on an 8 s breath, capped; the caps rattling;
    // slammed down at the excursion.
    let geo = d.geo;
    let mut ras = d.ras_chassis();
    let rods = 5;
    let span = (2 * geo.core_half - 2).max(5);
    for r in 0..rods {
        let x = -span / 2 + r * span / (rods - 1);
        let stand = 4.0 + 10.0 * h(r as u64, 1, 0x40D);
        let slam = if ek >= 4.0 && ek < 4.0 + 0.12 * r as f64 { 0.0 } else if ek >= 4.0 && ek < 10.0 { 1.0 } else { 0.0 };
        let lift = stand * (0.4 + 0.6 * breath) * (1.0 - slam) + if heating > 0.0 { stand * 0.4 * heating } else { 0.0 };
        let top = geo.maw_y + geo.maw_h + lift as i32;
        for y in geo.y0 - 2..top {
            ras.put(d.lx(x as f32), y as f32, lin(Metal::Bone.lit(0.5, if y % 4 == 0 { -1 } else { 0 })));
        }
        let hop = if rattle && h(r as u64, (t * 8.0) as u64, 0xCAB) < 0.5 { 1 + (h(r as u64, (t * 8.0) as u64, 0xCAC) * 2.0) as i32 } else { 0 };
        for dx in -1..=1 {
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
    }
    let hc = d.heart_c();
    let li = 0.5 + 0.4 * open as f32 + 0.8 * heating as f32;
    o.lights.push((hc.0, hc.1, 110.0, [150.0, 255.0, 70.0], li));
}

// ---- 2: fusion ----

fn fusion(d: &Dev, o: &mut Out) {
    let t = d.now;
    let hr = d.heart_r;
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
            let gg = h(u as u64 + 99, w as u64 + 99, 0x70A) as f32;
            // (The plasma slot round its waist: between the hole and the
            // shell's rim, at the middle radius.)
            let mid_q = ((fu / ((rx + hx) / 2.0)).powi(2) + ((fw - hole_up * 0.5) / ((ry + hy) / 2.0)).powi(2)).sqrt();
            let in_slot = (mid_q - 1.0).abs() < 0.11 && fw < hole_up + 1.0;
            let c = if in_slot {
                let front = fw < hole_up * 0.5;
                let near_knot = (fu - knot.0).abs() < 3.0 && (knot.1 < 0.0) == front;
                if near_knot { st(&HALO, 0) } else { stf(&HALO, if front { 1.6 } else { 2.6 } + 0.4 * (t * 3.0 + fu * 0.3).sin(), gg as f64) }
            } else if q > 0.86 && fw > 0.0 {
                // The specular stripe along its upper rim.
                Metal::Light.lit(0.8, 1)
            } else if fu.abs() as i32 % 17 == 0 && q < 0.86 {
                Metal::Dark.rgb(0.3)
            } else {
                let m = if fw > 0.0 { Metal::Light } else { Metal::Bone };
                m.lit(0.5 + 0.1 * gg, if fw > ry * 0.3 { 1 } else if fw < -ry * 0.5 { -1 } else { 0 })
            };
            ras.put(u as f32, w as f32, lin(c));
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(d, &mut ras, 8);
    for i in 0..(d.heart_drop - ry) as i32 {
        ras.put(0.0, -(i as f32), lin(Metal::Bone.lit(0.5, 0)));
    }
    o.quads += ras.flush(o.pos, o.col);
    // Arches: 5 off its upper rim, each held at its top by a drone; one now
    // and then escapes and two others haul it back.
    let (et, ei) = last_event(t, 120.0, 180.0, 0xE5A);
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
        let mut tall = 8.0 + 12.0 * h(i as u64, 2, 0xA2D);
        // (Each drone drifts 2 m every 3-6 s.)
        let (dt0, di) = last_event(t + i as f64 * 1.7, 3.0, 6.0, 0xA2E + i as u64);
        let drift_k = smooth((t + i as f64 * 1.7 - dt0) / 1.5);
        let drift_prev = (h(di.saturating_sub(1), i as u64, 0xA2F) - 0.5) * 4.0;
        let drift_now = (h(di, i as u64, 0xA2F) - 0.5) * 4.0;
        let mut drift = drift_prev + (drift_now - drift_prev) * drift_k + wob;
        let mut flicker = false;
        if i == escaping && ek < 3.0 {
            if ek < 0.5 {
                flicker = true;
            } else if ek < 1.4 {
                let k = smooth(((ek - 0.5) / 0.3).min(1.0));
                tall += (30.0 - tall) * k;
                drift += 6.0 * k;
                if ek < 0.9 {
                    flash = Some(d.heart_pt(fu + drift, foot_w + tall));
                }
            } else {
                let k = 1.0 - smooth((ek - 1.4) / 1.2);
                tall += (30.0 - tall) * k;
                drift += 6.0 * k;
            }
        }
        let bob = 0.5 * (t * 1.3 + i as f64).sin();
        let top = (fu + drift, foot_w + tall + bob);
        // The arch: a stepped half-loop, brightest at its feet.
        let steps = 40;
        for s in 0..=steps {
            let a = PI * s as f64 / steps as f64;
            let (x, y) = (fu - half * a.cos() + drift * a.sin(), foot_w + (tall + bob) * a.sin());
            let foot = 1.0 - a.sin();
            let c = stf(&HALO, 3.0 - 2.0 * foot + 0.3 * (t * 4.0 + s as f64).sin(), 0.5);
            for k in 0..2 {
                ras.put((x + k as f64 * 0.7).round() as f32, y.round() as f32, lin(c));
            }
        }
        // Its drone: 2 by 2 blocks, a lamp in the swarm's colour.
        for (du, dw) in [(0.0, 1.0), (1.0, 1.0), (0.0, 2.0), (1.0, 2.0)] {
            ras.put((top.0 + du - 0.5).round() as f32, (top.1 + dw).round() as f32, lin(Metal::Armour.lit(0.5, 0)));
        }
        let lamp = if flicker && (t * 20.0).sin() > 0.0 { [0.1, 0.1, 0.1] } else { scale(d.lc, d.lamp) };
        ras.put(top.0.round() as f32, (top.1 + 3.0).round() as f32, lin(lamp));
        // (Two neighbours dart over to haul an escaped arch back.)
        if i == escaping && (0.9..2.6).contains(&ek) {
            for (j, side) in [(1.0, -1.0), (2.0, 1.0)] {
                let k = smooth(((ek - 0.9) / 0.6).min(1.0));
                let (x, y) = (top.0 + side * (3.0 - 2.0 * k) * j, top.1 + 2.0 * k);
                for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    ras.put((x + du).round() as f32, (y + dw).round() as f32, lin(Metal::Armour.lit(0.5, 0)));
                }
                ras.put(x.round() as f32, (y + 2.0).round() as f32, lin(scale(d.lc, d.lamp)));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    if let Some(at) = flash {
        let g = d.ground_under(at);
        o.lights.push((g.0, g.1, 60.0, [255.0, 150.0, 220.0], 1.4));
        o.lights.push((at.0, at.1, 40.0, [255.0, 170.0, 230.0], 1.2));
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
                for k in [-2i32, -1, 1, 2] {
                    ras.put(d.lx((dx + k) as f32), y as f32, lin(st(&HALO, 1)));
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
    // sky to the front lobe's crown, held at its apex by two drones.
    let a0 = geo.stacks.first().copied().unwrap_or(geo.shoulder);
    let a1 = geo.crown;
    let peak = a0.1.max(a1.1) as f64 + 24.0;
    let steps = 80;
    for s in 0..=steps {
        let k = s as f64 / steps as f64;
        let x = a0.0 as f64 + (a1.0 - a0.0) as f64 * k;
        let base = a0.1 as f64 + (a1.1 - a0.1) as f64 * k;
        let y = base + (peak - base) * (PI * k).sin() + 0.6 * (t * 5.0 + k * 20.0).sin();
        let foot = 1.0 - (PI * k).sin();
        for j in 0..2 {
            ras.put(d.lx(x as f32), (y + j as f64).round() as f32, lin(stf(&HALO, 3.0 - 2.0 * foot, 0.5)));
        }
    }
    let apex_x = (a0.0 + a1.0) as f64 / 2.0;
    for side in [-3.0, 3.0] {
        let (x, y) = (apex_x + side, peak + 3.0 + 0.5 * (t * 1.7 + side).sin());
        for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            ras.put(d.lx((x + du) as f32), (y + dw).round() as f32, lin(Metal::Armour.lit(0.5, 0)));
        }
        ras.put(d.lx(x as f32), (y + 2.0).round() as f32, lin(scale(d.lc, d.lamp)));
    }
    o.quads += ras.flush(o.pos, o.col);
    let hc = d.heart_c();
    o.lights.push((hc.0, hc.1, 110.0, [255.0, 150.0, 215.0], 0.7 + 0.4 * d.fill));
    let (ax, ay) = d.chassis(apex_x as f32, peak as f32);
    o.lights.push((ax, ay, 50.0, [255.0, 160.0, 220.0], 0.6));
}

// ---- 3: antimatter ----

fn antimatter(d: &Dev, o: &mut Out) {
    let t = d.now;
    let hr = d.heart_r;
    // A strike coming (the simulation's ground strike, a second's warning).
    let warn = d.a.events.iter().filter(|e| e.0 == AccEventKind::Flare && t >= e.3 - 1.0 && t < e.3 + 3.0).map(|e| (e.1, e.2, e.3)).next();
    let warning = warn.is_some_and(|w| t < w.2);
    // The cage: three bone hoops, each turning.
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    for (i, per) in [7.0f64, 11.0, 13.0].iter().enumerate() {
        let r = hr * (0.83 + 0.08 * i as f64);
        let minor = (TAU * t / per).cos();
        let tilt = i as f64 * 1.05;
        let n = (r * 7.0) as i32;
        for s in 0..n {
            let a = TAU * s as f64 / n as f64;
            let (x, y) = (a.cos() * r, a.sin() * r * minor);
            let (x, y) = (x * tilt.cos() - y * tilt.sin(), x * tilt.sin() + y * tilt.cos());
            ras.put(x.round() as f32, y.round() as f32, lin(Metal::Bone.lit(0.5, if a.sin() * minor > 0.0 { 1 } else { -1 })));
        }
    }
    // Two stars orbiting every 5 s, seen edge on: A 7 m, B 10 m, 16 m apart,
    // whichever is behind hidden where they overlap; a stream B to A.
    let th = TAU * t / 5.0;
    let (ra_, rb): (f64, f64) = (3.5 + if warning { 1.0 } else { 0.0 }, 5.0);
    let (xa, za) = (th.cos() * 9.4, th.sin());
    let (xb, zb) = (-th.cos() * 6.6, -th.sin());
    let mut stars = [(xa, za, ra_, 0usize), (xb, zb, rb, 1usize)];
    stars.sort_by(|a, b| a.1.total_cmp(&b.1));
    // The stream, trailing the orbit.
    let thick = if warning { 4 } else { 2 };
    for s in 0..=30 {
        let k = s as f64 / 30.0;
        let x = xb + (xa - xb) * k;
        let y = (PI * k).sin() * 3.0 * th.sin().signum();
        for j in 0..thick {
            ras.put(x.round() as f32, (y + j as f64 - thick as f64 / 2.0).round() as f32, lin(st(&PLASMA, 2)));
        }
    }
    for &(x, _z, r, which) in &stars {
        let n = r.ceil() as i32;
        for w in -n..=n {
            for u in -n..=n {
                let q = ((u * u + w * w) as f64).sqrt() / r;
                if q > 1.0 {
                    continue;
                }
                let c = if which == 0 { stf(&PLASMA, q * 1.5, 0.5) } else { stf(&PLASMA, 1.0 + q * 1.2, 0.5) };
                ras.put((x + u as f64).round() as f32, w as f32, lin(c));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(d, &mut ras, 9);
    o.quads += ras.flush(o.pos, o.col);
    // The double blink: dimmer when one star is behind the other.
    let overlap = (xa - xb).abs() < ra_ + rb;
    let blink = if overlap { if za < zb { 0.55 } else { 0.8 } } else { 1.0 };
    let hc = d.heart_c();
    o.lights.push((hc.0, hc.1, 120.0, [190.0, 160.0, 255.0], (0.9 + 0.4 * d.fill) * blink as f32));
    // Annihilations: 1-3 a second, 10-60 m from the heart, a white point
    // growing to a violet ring and gone in 0.4 s.
    for slot in 0..4u64 {
        let k = (t * 5.0).floor() as u64 - slot;
        if h(k, 1, 0xA77) > 0.4 {
            continue;
        }
        let born = k as f64 / 5.0 + h(k, 2, 0xA78) * 0.2;
        let age = t - born;
        if !(0.0..0.4).contains(&age) {
            continue;
        }
        let a = h(k, 3, 0xA79) * TAU;
        let r = 10.0 + 50.0 * h(k, 4, 0xA7A);
        let at = (hc.0 + a.cos() * r, hc.1 + a.sin() * r);
        ring(d, o, at, age / 0.4, 1.5, 2.5);
    }
    // The strike: a mote falling from the heart to the ground point, then
    // the flash (the simulation's blast throws the ground); sparkles after.
    if let Some((x, y, t0)) = warn {
        if t < t0 {
            let k = (t - (t0 - 1.0)).clamp(0.0, 1.0);
            let p = (hc.0 + (x - hc.0) * k * k, hc.1 + (y - hc.1) * k * k);
            let mut rr = d.ras_world(p);
            for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                rr.put(du, dw, lin(st(&PLASMA, 1)));
            }
            o.quads += rr.flush(o.pos, o.col);
            o.lights.push((p.0, p.1, 20.0, [200.0, 170.0, 255.0], 0.8));
        } else {
            let age = t - t0;
            if age < 0.15 {
                ring(d, o, (x, y), age / 0.15, 3.0, 5.0);
                o.lights.push((x, y, 90.0, [240.0, 220.0, 255.0], 2.5));
            } else {
                for i in 0..6u64 {
                    if h(i, (t * 10.0) as u64, 0x5BA) < 0.4 {
                        let (dx, dy) = ((h(i, 1, 0x5BB) - 0.5) * 6.0, h(i, 2, 0x5BC) * 3.0);
                        let mut rr = d.ras_level((x, y));
                        rr.put(dx.round() as f32, dy.round() as f32, lin(st(&PLASMA, 1)));
                        o.quads += rr.flush(o.pos, o.col);
                    }
                }
            }
        }
    }
    // Zaps: an arc from the nearer star to the cutter, then a ring.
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
        ring(d, o, (e.1, e.2), (age / 0.4).min(1.0), 1.5, 2.5);
        o.lights.push((e.1, e.2, 30.0, [220.0, 200.0, 255.0], 1.5 * (1.0 - age as f32 / 0.5)));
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
        ras.put(d.lx(-1.0), (y + 1.5).floor() as f32, lin(st(&PLASMA, 0)));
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

/// A ring of annihilation: a white point growing into a violet ring
/// `r0`..`r1` blocks across as `k` goes 0 to 1, fading.
fn ring(d: &Dev, o: &mut Out, at: (f64, f64), k: f64, r0: f64, r1: f64) {
    let mut rr = d.ras_world(at);
    if k < 0.15 {
        rr.put(0.0, 0.0, lin([1.0, 1.0, 1.0]));
    } else {
        let r = r0 + (r1 - r0) * k;
        let n = (r * 6.0) as i32;
        for s in 0..n {
            let a = TAU * s as f64 / n as f64;
            if h(s as u64, 1, 0x919) < 1.0 - k * 0.6 {
                rr.put((a.cos() * r).round() as f32, (a.sin() * r).round() as f32, lin(stf(&PLASMA, 1.0 + k * 2.0, 0.5)));
            }
        }
    }
    o.quads += rr.flush(o.pos, o.col);
    let _ = d;
}

// ---- 4: the black hole ----

fn black_hole(d: &Dev, o: &mut Out) {
    let t = d.now;
    // What it ate lately: the disk brighter for it.
    let ate = d.a.events.iter().filter(|e| matches!(e.0, AccEventKind::EatCell | AccEventKind::EatRubble | AccEventKind::EatCutters) && t - e.3 < 6.0 && t >= e.3).count();
    // (Its appetite: each thing eaten counts as it arrives, easing in and
    // dying away, so the meal swells and settles with no jump.)
    let appetite: f64 = d
        .a
        .events
        .iter()
        .filter(|e| matches!(e.0, AccEventKind::EatCell | AccEventKind::EatRubble | AccEventKind::EatCutters) && t >= e.3)
        .map(|e| smooth((t - e.3) / 2.0) * (-(t - e.3) / 4.0).exp() / 5.0)
        .sum::<f64>()
        .min(1.0);
    let feeding = appetite > 0.6;
    // (The meal's start: the first thing eaten in its last 12 s.)
    let meal_t = d.a.events.iter().filter(|e| matches!(e.0, AccEventKind::EatCell | AccEventKind::EatRubble | AccEventKind::EatCutters) && t >= e.3 && t - e.3 < 12.0).map(|e| e.3).fold(f64::INFINITY, f64::min);
    let glow = appetite * 3.0;
    // On a footfall the fields flicker and the hole slips off centre.
    let ff = d.since_footfall();
    // (Which way: by the footfall's own number, one way for the whole slip.)
    let fall_no = d.a.stride.map_or(0, |s| (s.6 * 10.0) as u64);
    let slip = if ff < 0.6 { (1.0 - ff / 0.6) * 2.0 * if h(fall_no, 1, 0x511) < 0.5 { -1.0 } else { 1.0 } } else { 0.0 };
    let flicker = ff < 0.3 && (t * 25.0).sin() > 0.0;
    let lower = 10.0 * smooth((appetite - 0.3) / 0.5);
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
            let side = (u as f64 / dr + 1.0) / 2.0; // 0 approaching (left), 1 receding
            let swirl = 0.4 * (t * 3.0 - u as f64 * 0.5).sin();
            ras.put(u as f32, w as f32, lin(stf(&FIRE, (base * 0.3 + side * 4.0 + swirl).clamp(0.0, 5.0), 0.5)));
        }
    }
    for s in 0..60 {
        let a = PI * s as f64 / 60.0;
        let (x, y) = (a.cos() * 9.0, 2.0 + a.sin() * 7.5);
        let side = (x / 9.0 + 1.0) / 2.0;
        ras.put(x.round() as f32, y.round() as f32, lin(stf(&FIRE, (base * 0.25 + side * 3.0).clamp(0.0, 5.0), 0.5)));
    }
    // The hole: black, 12 m, a photon ring.
    for w in -7..=7 {
        for u in -7..=7 {
            let r = ((u * u + w * w) as f64).sqrt();
            if r <= 6.0 {
                ras.put(u as f32, w as f32, lin([0.0, 0.0, 0.0]));
            } else if r <= 7.0 {
                ras.put(u as f32, w as f32, lin(FIRE.0[0]));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    // Containment: four bone claws at its corners pointing in, arcs of field
    // claw to claw, a pulse running round them every 1.5 s.
    let mut ras = d.ras_heart(0.0, (0.0, 0.0));
    let claws = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
    for (ci, &(sx, sy)) in claws.iter().enumerate() {
        for i in 0..10 {
            let k = i as f64 / 10.0;
            let (x, y) = (sx * (20.0 - 8.0 * k), sy * (20.0 - 8.0 * k));
            for j in -1..=1 {
                ras.put((x + j as f64 * 0.7).round() as f32, (y - j as f64 * 0.7 * sx * sy).round() as f32, lin(Metal::Bone.lit(0.5, if j > 0 { 1 } else { -1 })));
            }
        }
        // (The arc to the next claw, a stepped quarter loop.)
        let (nx, ny) = claws[(ci + 1) % 4];
        let pulse = ((t / 1.5) % 1.0) * 4.0;
        for s in 0..=24 {
            let k = s as f64 / 24.0;
            let (x0, y0) = (sx * 12.0, sy * 12.0);
            let (x1, y1) = (nx * 12.0, ny * 12.0);
            let bulge = 5.0 * (PI * k).sin();
            let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            let ml = mx.hypot(my).max(1.0);
            let (x, y) = (x0 + (x1 - x0) * k + mx / ml * bulge, y0 + (y1 - y0) * k + my / ml * bulge);
            let hot = (ci as f64 + k - pulse).abs() < 0.25;
            if !flicker || h(s as u64, (t * 30.0) as u64, 0xF11) < 0.3 {
                ras.put(x.round() as f32, y.round() as f32, lin(if hot { st(&ION, 0) } else { st(&ION, 2) }));
            }
        }
    }
    o.quads += ras.flush(o.pos, o.col);
    let mut ras = d.ras_heart(0.0, (0.0, d.heart_drop));
    cradle(d, &mut ras, 9);
    for i in 0..(d.heart_drop as i32 - 8 + lower as i32) {
        ras.put(0.0, -(i as f32), lin(Metal::Bone.lit(0.5, if i % 3 == 0 { 1 } else { 0 })));
    }
    o.quads += ras.flush(o.pos, o.col);
    let hc = d.heart_pt(slip, -lower);
    // Jets when it feeds: ION, sideways, 60 m each way.
    let since_meal = t - meal_t;
    if feeding && (2.0..3.5).contains(&since_meal) {
        let mut ras = d.ras_heart(0.0, (slip, -lower));
        for s in [-1.0f32, 1.0] {
            for k in 8..68 {
                for j in -1..=1 {
                    ras.put(s * k as f32, j as f32 + (s * k as f32 * 0.05).sin(), lin(stf(&ION, (k as f64 / 68.0) * 1.5, 0.5)));
                }
            }
        }
        o.quads += ras.flush(o.pos, o.col);
        o.lights.push((hc.0, hc.1, 120.0, [170.0, 210.0, 255.0], 1.6));
    }
    // What it eats: the ground and rubble rising to it in a twisting
    // column, swallowed cutters spiralling in, a pulse of light up the
    // stalk at each meal.
    let mut ras = d.ras_world(hc);
    for (k, e) in d.a.events.iter().enumerate() {
        let age = t - e.3;
        let (dx, dy) = (e.1 - hc.0, e.2 - hc.1);
        let r0 = dx.hypot(dy).max(1.0);
        let a0 = dy.atan2(dx);
        match e.0 {
            AccEventKind::EatCell | AccEventKind::EatRubble => {
                let dur = 2.5;
                if !(0.0..dur).contains(&age) {
                    continue;
                }
                let q = age / dur;
                let r = r0 * (1.0 - q * q);
                let a = a0 + q * q * 2.5 + 0.3 * (q * 9.0 + k as f64).sin();
                let c = DUST[(h(k as u64, 1, 0xD57) * 3.0) as usize];
                let sz = if e.0 == AccEventKind::EatRubble { 1 } else { 0 };
                for du in 0..=sz {
                    for dw in 0..=sz {
                        ras.put((a.cos() * r).round() as f32 + du as f32, (a.sin() * r).round() as f32 + dw as f32, lin(mix(c, FIRE.0[2], (q * q) as f32)));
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
                    ras.put(-10.0, 0.0, lin([1.0, 1.0, 1.0]));
                    ras.put(-9.0, 0.0, lin(FIRE.0[0]));
                    continue;
                }
                let q = age / dur;
                let r = r0 * (1.0 - q).powf(1.3);
                let a = a0 + q * TAU * 1.5;
                let lampc = mix(scale(d.lc, d.lamp), [0.5, 0.12, 0.08], q as f32);
                // (Drawn out radially into a streak as it nears.)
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
    // The meal's light: a pulse up the stalk and the core to the pods.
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
    // Its light: dim and cold idle, hot as it eats.
    o.lights.push((hc.0, hc.1, 80.0, [255.0, 170.0, 90.0], 0.25 + 0.3 * glow as f32));
    o.lights.push((hc.0, hc.1, 40.0, [150.0, 190.0, 255.0], if flicker { 0.1 } else { 0.4 }));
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

#[allow(dead_code)]
fn unused(_: &Dev) -> [f32; 3] {
    STEAM[1]
}
