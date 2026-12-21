//! The mother swarm as seen: a living mass of drones high over the ground.
//!
//! Its shape: along its arc the band's middle line wanders and its thickness
//! swells and thins with slow drifting waves, so it is never a smooth ribbon,
//! while its thickness on average (its volume) stays what the stockpile it
//! holds calls for. Its ends are rounded and fat, not pinched: the swarm puts
//! its mass into the edges it is growing along.
//!
//! Its depth: three layers of drones. The far layer is dim and slow; the
//! near layer brighter and quicker; between them (in the middle layer's
//! depth) sit the storage drones and anything that has come up into the
//! swarm, so they look wrapped inside it.
//!
//! What it is made of (Benjamin, 14 Dec 2026: "conform to the Matrix-style
//! drones ... a combination of all kinds of drones, including simple ones
//! that serve no purpose other than to look cool swirling around"): a
//! particle system of drones, each a formula of its number and the time
//! (see `draw`): ropes that circulate the band's length and snake through
//! it, millers looping between them; cutters, weavers, darts and lanterns.
//!
//! `Shape` is shared: the storage drones and the drawing of cutters and
//! haulers use it to know where the swarm is (to put what's inside behind).

use bevy::prelude::*;
use bevy::tasks::ParallelSlice;
use std::f64::consts::{PI, TAU};

pub struct SwarmViewPlugin;

impl Plugin for SwarmViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SwarmNow>().add_systems(Startup, setup).add_systems(PreUpdate, ease).add_systems(Update, draw);
    }
}

/// The stockpile is held in the mother swarm at this many kg per square
/// metre of it: the more it holds, the thicker it is.
pub const STORE_KG_PER_M2: f64 = 50.0;
/// Its thickness with nothing stored (m).
const BASE_THICK_M: f64 = 60.0;

/// The most blocks the band may take a frame: past that its grain coarsens
/// (performance critic, 13 Dec: at most about 20k quads).
const BAND_MOST: f64 = 18_000.0;
/// Closer in than this (m a pixel), the band's members are drawn as cutters
/// (the generated designs), at most MEMBERS_MOST of them.
const MEMBER_MPP: f64 = 0.25;
const MEMBERS_MOST: usize = 3_000;
static PUSH_MAX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The band's eyes giving light this frame, and at most how many.
static EYES_LIT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
const EYES_LIGHT_MOST: u32 = 48;

/// Depths (z) of the swarm's layers, and of what is inside it.
pub const Z_FAR: f32 = 9.0;
pub const Z_INSIDE: f32 = 9.3;
pub const Z_MID: f32 = 9.45;
pub const Z_NEAR: f32 = 9.8;

/// Where the swarm is, at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub centre: f64,
    pub half: f64,
    /// Its middle's distance from the body's centre.
    pub alt: f64,
    /// Half its thickness on average (m).
    pub h: f64,
    /// Seconds (real), for its slow changes.
    pub t: f64,
    pub whole: bool,
}

/// `f` applied to a place along and across the band.
fn fray_at(p: (f64, f64), f: &dyn Fn(f64, f64) -> (f64, f64)) -> (f64, f64) {
    f(p.0, p.1)
}

/// How far past its ends (in its mean half thicknesses) stray drones buzz.
pub const STRAY_H: f64 = 3.0;

/// Smooth wandering in [-1, 1]: a few sines at unrelated frequencies.
fn wave(x: f64, p: f64) -> f64 {
    ((x + p).sin() + 0.6 * (2.13 * x + 1.7 * p + 0.4).sin() + 0.35 * (4.71 * x - 0.9 * p + 2.1).sin()) / 1.95
}

impl Shape {
    pub fn new(mother: (f64, f64, f64), held: f64, max_radius: f64, t: f64) -> Shape {
        let (centre, half, alt) = mother;
        let length = (2.0 * half * alt).max(1.0);
        let room = ((alt - max_radius) * 0.6).max(20.0);
        // (60 m at least, from 14: Benjamin, 15 Dec, "probaly needs to be
        // thicker by default with more variations in thickness instead of
        // a thin film over the whole planet".)
        let thick = BASE_THICK_M + (held / (length * STORE_KG_PER_M2)).min(room);
        Shape { centre, half, alt, h: thick * 0.5, t, whole: half >= PI - 1e-6 }
    }

    pub fn exists(&self) -> bool {
        self.half > 0.0
    }

    /// Angle `a` brought within the swarm's arc (it may be given in any turn).
    fn local(&self, a: f64) -> f64 {
        let mut d = a - self.centre;
        while d > PI {
            d -= TAU;
        }
        while d < -PI {
            d += TAU;
        }
        d
    }

    /// At angle `a`: the band's middle (distance from the body's centre) and
    /// its half thickness there (0 off the arc).
    pub fn at(&self, a: f64) -> (f64, f64) {
        let d = self.local(a);
        if !self.whole && d.abs() > self.half {
            return (self.alt, 0.0);
        }
        // Arc distance from its middle, in units of its own scale.
        let s = d * self.alt;
        let scale = (self.h * 6.0).max(60.0);
        let x = s / scale;
        let tt = self.t;
        // Waves along it, drifting slowly (wrapping cleanly round a whole ring).
        let (wx, wy) = if self.whole { let k = (TAU * self.alt / scale / 6.0).round().max(1.0); ((d * k).cos(), (d * k).sin()) } else { (x, 0.0) };
        // (Amorphous, Benjamin, 15 Dec: "its general shape needs to be more
        // amorphous and varying in density": its middle wanders up to most
        // of its thickness, on two scales, and its thickness runs from
        // about 0.4 to 1.7 times its mean, a long swell and shorter lumps
        // on it; it was a ribbon of even thickness, its ends fat round caps,
        // "a giant paramecium".)
        let mid = self.alt + self.h * (0.6 * wave(wx * 1.3 + wy * 0.7, tt * 0.05) + 0.3 * wave(wx * 3.7 - wy * 2.1 + 1.1, tt * 0.09));
        let swell = 0.5 + 0.5 * wave(wx * 0.9 - wy * 0.5 + 3.0, -tt * 0.04);
        let lumps = 0.5 + 0.5 * wave(wx * 2.9 + wy * 1.7 + 5.0, tt * 0.07);
        let knots = 0.5 + 0.5 * wave(wx * 6.3 - wy * 3.9 + 7.0, -tt * 0.11);
        let mut half = self.h * (0.3 + 0.8 * swell + 0.4 * lumps + 0.25 * knots);
        if !self.whole {
            // The ends: a little narrower over the last few thicknesses, never pinched (Benjamin,
            // 21 Dec: "the swarm looks like a banana with as strongly as it pinches off. make the
            // ends more of a fuzzy taper with random drones buzzing around instead of a definitive
            // squeeze to high density"): it went to nothing, and every rope turning there was
            // squeezed into the tip. Its drones thin out there instead (`crowd`).
            let to_end = (self.half - d.abs()) * self.alt;
            let fade = self.h * (2.5 + 1.5 * (0.5 + 0.5 * wave(d.signum() * 7.0, tt * 0.06)));
            if to_end < fade {
                let q = (to_end / fade).max(0.0);
                half *= 0.6 + 0.4 * q * q * (3.0 - 2.0 * q);
            }
        }
        (mid, half.max(0.0))
    }

    /// The angle nearest `a` where the swarm is drawn thick: clear of its ragged ends, which thin
    /// out over the last few thicknesses to open sky. Things come out of and go into the swarm
    /// there, never past its ends (Benjamin, 21 Dec: "nothing should come from nowhere and have no
    /// destination ... spawn ... from an otherwise opaque point in the swarm").
    pub fn thick_a(&self, a: f64) -> f64 {
        if self.whole {
            return a;
        }
        let keep = (self.half - 5.0 * self.h / self.alt.max(1.0)).max(0.15 * self.half);
        self.centre + self.local(a).clamp(-keep, keep)
    }

    /// The point on the swarm's middle line at `thick_a(a)`.
    pub fn thick_point(&self, a: f64) -> (f64, f64) {
        let a0 = self.thick_a(a);
        let (mid, _) = self.at(a0);
        (a0.cos() * mid, a0.sin() * mid)
    }

    /// How crowded the swarm is at angle `a` (0.25 to 1): stretches of it
    /// loose, others thick with drones, drifting along it.
    pub fn crowd(&self, a: f64) -> f64 {
        let d = self.local(a);
        let scale = (self.h * 6.0).max(60.0);
        let x = d * self.alt / scale;
        let (wx, wy) = if self.whole { let k = (TAU * self.alt / scale / 6.0).round().max(1.0); ((d * k).cos(), (d * k).sin()) } else { (x, 0.0) };
        let c = 0.5 + 0.5 * (0.65 * wave(wx * 1.7 + wy * 1.1 + 9.0, self.t * 0.05) + 0.35 * wave(wx * 4.3 - wy * 2.3 + 2.0, -self.t * 0.08));
        let c = 0.25 + 0.75 * c.clamp(0.0, 1.0);
        if self.whole {
            return c;
        }
        // The ends: its drones thinning out over the last several thicknesses to a few strays
        // buzzing a little past it (`STRAY_H` thicknesses), a fuzzy taper, not a squeeze.
        let to_end = (self.half - d.abs()) * self.alt;
        let fade = 7.0 * self.h;
        let past = STRAY_H * self.h;
        if to_end < -past {
            return 0.0;
        }
        let q = ((to_end + past) / (fade + past)).clamp(0.0, 1.0);
        c * (0.04 + 0.96 * q * q * (3.0 - 2.0 * q))
    }

    /// Whether world point (x, y) is inside the swarm (with a margin, m).
    pub fn inside(&self, x: f64, y: f64, margin: f64) -> bool {
        if !self.exists() {
            return false;
        }
        let r = (x * x + y * y).sqrt();
        if (r - self.alt).abs() > self.h * 4.0 + margin {
            return false;
        }
        let (mid, half) = self.at(y.atan2(x));
        half > 0.0 && (r - mid).abs() <= half + margin
    }

    /// The arc's angle ranges in view, as drawn (on both sides of the join
    /// once it wraps all the way round).
    pub fn ranges(&self, v: &crate::view::View) -> Vec<(f64, f64)> {
        let (vx, vy) = (v.x, v.y);
        let span = (v.w.max(v.h) * v.mpp).max(1.0);
        let dist = (vx * vx + vy * vy).sqrt();
        let mut out = Vec::new();
        if dist < span || dist - span < 1.0 {
            out.push((self.centre - self.half, self.centre + self.half));
        } else {
            let va = vy.atan2(vx);
            let w = (span / (dist - span).max(1.0)).min(PI);
            for o in [-TAU, 0.0, TAU] {
                let c = va + o;
                let (a0, a1) = ((c - w).max(self.centre - self.half), (c + w).min(self.centre + self.half));
                if a1 > a0 {
                    out.push((a0, a1));
                }
            }
        }
        out
    }
}

/// Its four layers (far, middle, near, and the currents over the near), as
/// blocks for the card (rects.rs's `RectLayer`), and each one's corners and
/// colours as drawn this frame (six corners a block, as the cutters' own
/// drawing makes them), kept for their room.
#[derive(Resource)]
struct Layers {
    layers: [crate::rects::RectLayer; 4],
    bufs: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 4],
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<crate::rects::RectMaterial>>, mut buffers: ResMut<Assets<bevy::render::storage::ShaderBuffer>>) {
    let layers = [Z_FAR, Z_MID, Z_NEAR, Z_NEAR + 0.05].map(|z| crate::rects::RectLayer::new(&mut commands, &mut meshes, &mut materials, &mut buffers, z, 0.5));
    commands.insert_resource(Layers { layers, bufs: Default::default() });
}

/// The swarm as drawn this frame (for every drawing system). It follows
/// the simulation's swarm slowly: grown longer, thicker or higher, it takes
/// its time getting there rather than jumping.
#[derive(Resource)]
pub struct SwarmNow(pub Shape);

impl Default for SwarmNow {
    fn default() -> Self {
        SwarmNow(Shape { centre: 0.0, half: 0.0, alt: 0.0, h: 0.0, t: 0.0, whole: false })
    }
}

/// Seconds (time constants) for the drawn swarm to catch up: its length,
/// its height and its thickness.
const EASE_LENGTH_S: f64 = 10.0;
const EASE_ALT_S: f64 = 12.0;
const EASE_THICK_S: f64 = 25.0;

fn ease(mut now: ResMut<SwarmNow>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, time: Res<Time<Real>>, mut last: Local<f64>) {
    let Some(run) = run else { return };
    let real = time.elapsed_secs_f64();
    let dt = (real - *last).clamp(0.0, 0.5);
    *last = real;
    let (mother, held) = {
        let out = run.0.out.lock();
        (out.mother, out.stats.matter[0] + out.stats.matter[2])
    };
    let target = Shape::new(mother, held, body.0.max_radius, real);
    let cur = &mut now.0;
    // A new body, or the first sight of the swarm: there at once.
    if !cur.exists() || !target.exists() || (cur.centre - target.centre).abs() > 1e-9 {
        *cur = target;
        return;
    }
    let k = |tau: f64| 1.0 - (-dt / tau).exp();
    cur.half += (target.half - cur.half) * k(EASE_LENGTH_S);
    cur.alt += (target.alt - cur.alt) * k(EASE_ALT_S);
    cur.h += (target.h - cur.h) * k(EASE_THICK_S);
    cur.t = real;
    cur.whole = cur.half >= PI - 1e-3;
    if cur.whole {
        cur.half = PI;
    }
}

fn draw(mut layers: ResMut<Layers>, mut meshes: ResMut<Assets<Mesh>>, mut rect_materials: ResMut<Assets<crate::rects::RectMaterial>>, mut buffers: ResMut<Assets<bevy::render::storage::ShaderBuffer>>, view: Res<crate::view::View>, swarm: Res<SwarmNow>, lights: Res<crate::lights::Lights>, time: Res<Time<Real>>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, mut perf: ResMut<crate::log::Perf>, mut hunger_eased: Local<f64>, mut burnt_eased: Local<f64>, feeds: Res<crate::drones::Feeds>, fleet: Res<crate::drones::Fleet>) {
    let _timed = crate::log::Timed::new(&mut perf, crate::log::P_SWARMVIEW);
    let real = time.elapsed_secs_f64();
    let t_draw = std::time::Instant::now();
    let sh = swarm.0;
    let v = *view;
    let (l, b, r, t) = v.bounds();
    let mut out = std::mem::take(&mut layers.bufs);
    for o in out.iter_mut() {
        o.0.clear();
        o.1.clear();
    }
    // Hunger: the share of the swarm resting in it (nowhere to work), eased.
    if let Some(run) = &run {
        let st = &run.0.out.lock().stats;
        let resting = st.mother_resting as f64;
        let h = resting / (resting + st.drones as f64).max(1.0);
        *burnt_eased += (st.mother_burnt - *burnt_eased) * 0.05;
        *hunger_eased += (h - *hunger_eased) * 0.02;
    }
    let hunger = hunger_eased.clamp(0.0, 1.0);
    let burnt = burnt_eased.clamp(0.0, 0.9);
    let lc = lights.rgb();
    EYES_LIT.store(0, std::sync::atomic::Ordering::Relaxed);
    let light = crate::fx::LIGHT.lock().ok().and_then(|l| l.clone());
    let now_g_dbg = fleet.clock;
    let blasts_n = crate::drones::booms_lately(fleet.clock, 12.0).len();
    if dft_sim::flag!("DFT_BANDDBG") && (real * 1.0).fract() < 0.02 {
        eprintln!("banddbg push max {}", PUSH_MAX.swap(0, std::sync::atomic::Ordering::Relaxed));
    }
    if sh.exists() {
        // The grain: the ground's cells as drawn, coarser if the band in view
        // would take more than BAND_MOST blocks (performance critic, 13 Dec).
        let grid = crate::look::grid_m(&v);
        let ranges = sh.ranges(&v);
        let in_view: f64 = ranges.iter().map(|(a0, a1)| ((a1 - a0) * sh.alt).min(v.w.max(v.h) * v.mpp * 1.5)).sum();
        let g0 = grid.max(((in_view * sh.h * 4.0) / BAND_MOST).sqrt());
        // (From orbit, blocks of two pixels at least, so the clumps read;
        // closer, the ground's own grain: at 1.5 m a pixel the floor made
        // the band twice as coarse as the ground; art critic, 13 Dec.)
        let g = ((g0 / grid).ceil() * grid).max(if v.mpp > 20.0 { 2.0 * grid } else { grid });
        // Never thinner than a few blocks a side: from orbit a ragged band of
        // clumps, never a stroke (art and cinematic critics, 13 Dec).
        let min_half = 1.5 * g;
        let body_seed = body.0.spec.seed;
        let designs = (v.mpp <= MEMBER_MPP).then(|| crate::machines::cutters(body_seed));
        let scr = crate::machines::Screen::from(&v);
        // Lumps (murmuration groups) along the arc, a few hundred metres to a
        // couple of kilometres, drifting, stretching and parting; hunting
        // ribbons tearing along it, more and faster the hungrier it is.
        let boil = 1.0 + 2.0 * hunger * crate::tune::spectacle(dft_sim::spectacle::Part::SwarmBoil);
        // Where cells are pouring out to feed flocks below: the band gathers
        // over each (its cells crowding to the stream's head).
        let _ = &feeds;
        // Blasts lately: a front scatters the cells it reaches, and they
        // gather again over a few seconds (the lever's `swarm_flinch`); the
        // flash lights them for a moment.
        let now_g = fleet.clock;
        let flinch = crate::tune::spectacle(dft_sim::spectacle::Part::SwarmFlinch);
        // (Each blast's reach: twice as far as its front blows machines
        // away on the ground, the swarm's cells being light.)
        let blasts: Vec<(dft_sim::swarm::Boom, f64)> = crate::drones::booms_lately(now_g, 12.0)
            .into_iter()
            .map(|b| {
                let r = 2.0 * b.air_m as f64;
                (b, r)
            })
            .filter(|(b, r)| (b.air_x.hypot(b.air_y) - sh.alt).abs() < 3.0 * r + sh.h * 3.0)
            .collect();
        // The swarm as drones (Benjamin, 14 Dec: "adjust the mother swarm to
        // conform to the Matrix-style drones ... a combination of all kinds
        // of drones, including simple ones that serve no purpose other than
        // to look cool swirling around"): a particle system, each drone a
        // formula of its number and the time.
        // - Ropes: dense streams that run the band's length along one side,
        //   turn in its fat ends and come back along the other (round and
        //   round a ring-shaped swarm). A rope's bends stay nearly where
        //   they are while its drones pour through them, each following the
        //   one ahead; each corkscrews round the rope.
        // - Millers: loose drones on their own looping paths between the
        //   ropes, drifting along the band.
        // Three depths (far: small, dim, slow; near: brighter, quicker) and
        // four kinds: cutters; weavers (long tendrils); darts (small, twice
        // as fast); lanterns (slow millers with a bright eye).
        let len = if sh.whole { TAU * sh.alt } else { 2.0 * sh.half * sh.alt };
        let cap = (1.6 * sh.h).min(0.2 * len);
        let straight = (len - 2.0 * cap).max(1.0);
        let cap_len = 3.0 * cap;
        let per = if sh.whole { len } else { 2.0 * straight + 2.0 * cap_len };
        // (A few thick ropes with sky between them: twenty thin ones a
        // metre apart read as an even speckle with an outline.)
        let n_ropes = ((2.0 * sh.h / 7.0) as usize).clamp(5, 24);
        let shapes = v.mpp <= 0.6;
        // The view's stretch of the band (m along it from its middle).
        let spans: Vec<(f64, f64)> = ranges.iter().map(|&(a0, a1)| ((a0 - sh.centre) * sh.alt, (a1 - sh.centre) * sh.alt)).collect();
        let in_view_m: f64 = spans.iter().map(|(a, b)| b - a).sum::<f64>().max(1.0);
        // How many would be drawn, against the most (a steady sample past it).
        let per_m = 2.0 * n_ropes as f64 / 2.0 * 1.15;
        let most = if shapes { MEMBERS_MOST as f64 * 2.0 } else { crate::tune::screen("mother_budget", 26_000.0) };
        let share = (most / (per_m * in_view_m)).min(1.0);
        // (Only every `stride`th place is looked at when under half are drawn.)
        let stride: i64 = ((0.5 / share.max(1e-12)).floor() as i64).max(1);
        // A place in the band (m along from its middle, a share of its half
        // thickness across) in the world, and the band's half thickness there.
        let place = |s: f64, wl: f64| -> ((f64, f64), f64, f64) {
            let a = sh.centre + s / sh.alt;
            // (A stray past its end: about the end's own height and thickness.)
            let (mid, half) = sh.at(if sh.whole { a } else { a.clamp(sh.centre - sh.half, sh.centre + sh.half) });
            let half_d = half.max(min_half);
            // (Not held at its edge: clamped there, every drone straying out
            // piled up on it, an outline, "a giant paramecium"; Benjamin, 15
            // Dec. The drones' own spread thins out toward the edge, with a
            // few stragglers past it.)
            let rr = mid + wl.clamp(-1.6, 1.6) * half_d;
            ((a.cos() * rr, a.sin() * rr), half_d, a)
        };
        // A front's scatter (as the band's cells were scattered): where a
        // drone at (x, y), s along and w across, is thrown to now, and the
        // share of drones there missing while they fly.
        let scatter = |x: f64, y: f64, s: f64, w: f64| -> (f64, f64, f64) {
            let (mut x, mut y) = (x, y);
            let mut gone = 0.0f64;
            for (bl, rf) in &blasts {
                let (at, t0, rf) = ((bl.air_x, bl.air_y), bl.t, *rf);
                let (ex, ey) = (x - at.0, y - at.1);
                let dd = ex.hypot(ey).max(1.0);
                let reach = rf * flinch;
                // (When its front reaches here, by the shock's own table.)
                if dd >= reach {
                    continue;
                }
                let ta = t0 + bl.air_t as f64 + bl.air_front.secs(dd);
                let since = now_g - ta;
                if since <= 0.0 {
                    continue;
                }
                // The band tears into fragments (Benjamin, 13 Dec), each
                // flung its own way and distance and coming back at its own
                // pace; its drones loosen a little.
                let fs = (4.0 * sh.h).clamp(6.0, 150.0);
                let fk = dft_sim::noise::hash((s / fs).floor() as i64 as u64, (w / (fs * 0.6)).floor() as i64, (t0 * 100.0) as i64, 0xF1A6);
                let (f1, f2, f3) = (dft_sim::noise::unit(fk), crate::rnd::unit(fk, 1), crate::rnd::unit(fk, 2));
                let far = (0.15 * reach).clamp(15.0, 300.0 * flinch.max(1.0)) * (1.0 - dd / reach) * (0.5 + 1.1 * f2);
                let ft = bl.air_front.secs(dd + 1.0) - bl.air_front.secs(dd);
                let v0 = (0.5 / ft.max(1e-4)).max(1.0);
                let slow = (far / v0).max(0.05);
                let tau = 1.5 + 4.5 * f3;
                let push = far * (1.0 - (-since / slow).exp()) * (-since / tau).exp();
                let turn = (f1 - 0.5) * 1.2;
                let (ox, oy) = (ex / dd, ey / dd);
                let (dx, dy) = (ox * turn.cos() - oy * turn.sin(), ox * turn.sin() + oy * turn.cos());
                let hc = dft_sim::noise::hash((s / 2.0).floor() as i64 as u64, (w / 2.0).floor() as i64, 0, 0xF1A7);
                let (j1, j2) = (dft_sim::noise::unit(hc) - 0.5, crate::rnd::unit(hc, 1) - 0.5);
                x += dx * push + j1 * 0.08 * push;
                y += dy * push + j2 * 0.08 * push;
                gone = gone.max(0.25 * f2 * (push / far.max(1e-6)).clamp(0.0, 1.0));
                PUSH_MAX.fetch_max(push as u32, std::sync::atomic::Ordering::Relaxed);
            }
            (x, y, gone)
        };
        let (fx0, fy0) = ((v.w as f32 * 0.5).fract(), (v.h as f32 * 0.5).fract());
        let tcell = (crate::machines::cutter_cell_m() / v.mpp as f32).round();
        // One drone, drawn: its kind (0 cutter, 1 weaver, 2 dart, 3 lantern),
        // its depth, where, its heading.
        let paint = |o: &mut [(Vec<[f32; 3]>, Vec<[f32; 4]>); 3], members: &mut usize, key: u64, kind: u8, layer: usize, x: f64, y: f64, dir: (f64, f64), _a: f64| {
            // (A drone's reach, 4 m, and the shared margin at this zoom: cull.rs.)
            let m = 4.0 + crate::cull::EDGE_PX * v.mpp;
            if x < l - m || x > r + m || y < b - m || y > t + m {
                return;
            }
            let dim = [0.5f32, 0.75, 1.0][layer];
            let gr = (key % 1000) as f32 / 1000.0;
            let p = v.to_screen(x, y);
            let (pos, col) = &mut o[layer];
            let lamp = crate::lights::Lights::glimmer(real, key) * dim;
            let eye = crate::machines::lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]);
            let metal = |m: crate::look::Metal| {
                let c = m.rgb(gr);
                let mut c = crate::machines::lin([c[0] * dim, c[1] * dim, c[2] * dim]);
                if let Some(add) = light.as_ref().and_then(|lf| lf.at(x, y)) {
                    for k in 0..3 {
                        c[k] += add[k];
                    }
                }
                c
            };
            let quad = |pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, cx: f32, cy: f32, side: f32, c: [f32; 4]| {
                let ax = (cx - 0.5 * side - fx0).round() + fx0;
                let ay = (cy - 0.5 * side - fy0).round() + fy0;
                pos.extend_from_slice(&[[ax, ay, 0.0], [ax + side, ay, 0.0], [ax + side, ay + side, 0.0], [ax, ay, 0.0], [ax + side, ay + side, 0.0], [ax, ay + side, 0.0]]);
                col.extend_from_slice(&[c; 6]);
            };
            let (hx, hy) = (dir.0 as f32, dir.1 as f32);
            if let (Some(ds), true) = (&designs, *members < MEMBERS_MOST * 2) {
                *members += 1;
                // Tendrils streaming behind (a weaver's long), under the body.
                let segs = match kind {
                    1 => 7,
                    2 => 2,
                    3 => 0,
                    _ => 3,
                };
                if tcell >= 1.0 {
                    let ph = real as f32 * 5.0 + (key % 97) as f32;
                    for side in [-1.0f32, 1.0] {
                        for j in 0..segs {
                            let back = (0.55 + 0.3 * j as f32) / v.mpp as f32;
                            let sway = (0.22 * side + 0.16 * (ph - 0.9 * j as f32 + side).sin() * (1.0 + 0.35 * j as f32)) / v.mpp as f32;
                            quad(pos, col, p.x - hx * back - hy * sway, p.y - hy * back + hx * sway, tcell, metal(crate::look::Metal::Sinew));
                        }
                    }
                }
                match kind {
                    2 => {
                        // A dart: a sliver of pale metal behind an eye.
                        let c = (1.0 / v.mpp as f32 * 0.5).round().max(1.0);
                        quad(pos, col, p.x - hx * c, p.y - hy * c, c, metal(crate::look::Metal::Bone));
                        quad(pos, col, p.x, p.y, c, eye);
                    }
                    3 => {
                        // A lantern: a dark shell round a bright eye.
                        let c = (1.0 / v.mpp as f32).round().max(1.0);
                        // (Four plates round the eye, a cross, each with a
                        // tendril drifting from it.)
                        let ph = real as f32 * 1.7 + (key % 53) as f32;
                        for (k, (dx, dy)) in [(0.0f32, -1.0f32), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)].into_iter().enumerate() {
                            quad(pos, col, p.x + dx * c, p.y + dy * c, c, metal(if dy > 0.5 { crate::look::Metal::Strut } else { crate::look::Metal::Armour }));
                            let sway = 0.6 * (ph + k as f32 * 1.6).sin() * c;
                            quad(pos, col, p.x + dx * 2.0 * c - dy * sway, p.y + dy * 2.0 * c + dx * sway, (0.5 * c).round().max(1.0), metal(crate::look::Metal::Sinew));
                            quad(pos, col, p.x + dx * 2.8 * c - dy * 1.6 * sway, p.y + dy * 2.8 * c + dx * 1.6 * sway, (0.5 * c).round().max(1.0), metal(crate::look::Metal::Sinew));
                        }
                        let k = 0.6 + 0.4 * (real as f32 * 1.3 + (key % 61) as f32).sin();
                        quad(pos, col, p.x, p.y, c, crate::machines::lin([lc[0] * k, lc[1] * k, lc[2] * k]));
                        if EYES_LIT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < EYES_LIGHT_MOST {
                            crate::fx::emit(x, y, 9.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.4 * k);
                        }
                    }
                    _ => crate::machines::draw_cutter(ds, &scr, p, key, (hx, hy), 1, [lc[0] * dim, lc[1] * dim, lc[2] * dim], crate::lights::Lights::glimmer(real, key), None, pos, col),
                }
            } else {
                // A mark: a cutter's own size and never under two pixels; a
                // dart one pixel less, a lantern one more, with its eye.
                let base = ((1.4 / v.mpp) as f32).max(2.0).round();
                match kind {
                    2 => quad(pos, col, p.x, p.y, (base - 1.0).max(1.0), metal(crate::look::Metal::Bone)),
                    3 => {
                        quad(pos, col, p.x, p.y, base + 1.0, metal(crate::look::Metal::Armour));
                        let k = 0.6 + 0.4 * (real as f32 * 1.3 + (key % 61) as f32).sin();
                        quad(pos, col, p.x, p.y, 1.0, crate::machines::lin([lc[0] * k, lc[1] * k, lc[2] * k]));
                        if EYES_LIT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < EYES_LIGHT_MOST {
                            crate::fx::emit(x, y, 9.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.4 * k);
                        }
                    }
                    _ => {
                        quad(pos, col, p.x, p.y, base, metal(if layer == 0 { crate::look::Metal::Armour } else { crate::look::Metal::Strut }));
                        // (A weaver's tail, and one eye in three.)
                        if kind == 1 {
                            quad(pos, col, p.x - hx * base, p.y - hy * base, 1.0, metal(crate::look::Metal::Sinew));
                        }
                        if key % 3 == 0 {
                            quad(pos, col, p.x + if hx >= 0.0 { 0.5 } else { -0.5 } * (base - 1.0), p.y + if hy >= 0.0 { 0.5 } else { -0.5 } * (base - 1.0), 1.0, eye);
                        }
                    }
                }
            }
        };
        let unit = |h: u64, k: u64| crate::rnd::unit(h, k);
        // A task a rope, and one for the millers.
        let jobs: Vec<usize> = (0..=n_ropes).collect();
        let parts = jobs.par_chunk_map(bevy::tasks::ComputeTaskPool::get(), 1, |_, chunk| {
            let ri = chunk[0];
            let mut o: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 3] = Default::default();
            let mut members = 0usize;
            if ri == n_ropes {
                // The millers: an anchor every few metres of band, each
                // drifting along it and looping round its place (three
                // turnings laid on one another, as a waiting cutter's).
                let sp = (9.0 / n_ropes as f64).max(0.4);
                for &(s0, s1) in &spans {
                    // (A little past its ends too: the strays, `crowd`.)
                    let reach = 60.0f64.max((STRAY_H + 1.0) * sh.h);
                    let (j0, j1) = (((s0 - reach) / sp).floor() as i64, ((s1 + reach) / sp).ceil() as i64);
                    // (Every `stride`th when only a share is drawn: looked at
                    // one by one, an Earth-size swarm's hundred million
                    // places took 30 ms a frame to pass over.)
                    let mut j = j0 - j0.rem_euclid(stride);
                    while j <= j1 {
                        let jj = j;
                        j += stride;
                        let j = jj;
                        let h = dft_sim::noise::hash(j as u64, 1, 0, 0x7B01);
                        if unit(h, 1) >= share * stride as f64 || unit(h, 2) < 0.8 * burnt {
                            continue;
                        }
                        let layer = (unit(h, 3) * 3.0) as usize % 3;
                        let slow = [0.6, 0.8, 1.0][layer] * boil;
                        let kind = if unit(h, 4) < 0.08 { 3 } else if unit(h, 4) < 0.35 { 1 } else { 0 };
                        let lazy = if kind == 3 { 0.45 } else { 1.0 };
                        let sj = j as f64 * sp + 40.0 * (real * 0.03 * slow + unit(h, 5) * TAU).sin();
                        if !sh.whole && sj.abs() > len * 0.5 + STRAY_H * sh.h {
                            continue;
                        }
                        let at = |tt: f64| {
                            let (a1, a2, a3) = (TAU * (tt * slow * lazy / (9.0 + 14.0 * unit(h, 6)) * if unit(h, 7) < 0.5 { 1.0 } else { -1.0 } + unit(h, 8)), TAU * (tt * slow * lazy / (4.0 + 5.0 * unit(h, 9)) * if unit(h, 10) < 0.5 { 1.0 } else { -1.0 } + unit(h, 11)), TAU * (tt * slow / (1.6 + 1.8 * unit(h, 12)) + unit(h, 13)));
                            let (r1, r2) = (0.25 + 0.5 * unit(h, 14), 0.1 + 0.2 * unit(h, 15));
                            let ds = (14.0 + 26.0 * unit(h, 16)) * a1.cos() + 7.0 * a2.cos() + 1.5 * a3.cos();
                            // (Across: crowded at the middle, thinning to its
                            // edges and a little past, a sum of three draws
                            // with a slow loop over it.)
                            let wl = 1.25 * (unit(h, 17) + unit(h, 19) + unit(h, 20) - 1.5) * 0.66 + 0.35 * (r1 * a1.sin() + r2 * a2.sin());
                            let (q, half_d, a) = place(sj + ds, wl);
                            (q, sj + ds, wl * half_d, a)
                        };
                        let (q, s, w, a) = at(real);
                        if unit(h, 21) > sh.crowd(a) {
                            continue;
                        }
                        let (q2, ..) = at(real + 0.1);
                        let (x, y, gone) = scatter(q.0, q.1, s, w);
                        if unit(h, 18) < gone {
                            continue;
                        }
                        let d = (q2.0 - q.0, q2.1 - q.1);
                        let dl = d.0.hypot(d.1).max(1e-9);
                        paint(&mut o, &mut members, h, kind, layer, x, y, (d.0 / dl, d.1 / dl), a);
                    }
                }
                return o;
            }
            // A rope: its depth, pace and sense, its lane, its bends, how
            // thick it is and how far apart its drones.
            let hr = dft_sim::noise::hash(ri as u64, 0, 0, 0x7B10);
            let layer = (unit(hr, 1) * 3.0) as usize % 3;
            let pace = (12.0 + 20.0 * unit(hr, 2)) * [0.6, 0.8, 1.0][layer] * boil;
            let sense = if unit(hr, 3) < 0.5 { 1.0 } else { -1.0 };
            // (Inner lanes: out to 0.72 of the way to the edge, and clamped
            // there, the ropes drew the band's outline.)
            let lane = 0.05 + 0.4 * unit(hr, 4);
            let side = if unit(hr, 5) < 0.5 { 1.0 } else { -1.0 };
            let bend_m = 90.0 + 220.0 * unit(hr, 6);
            let bend = 0.12 + 0.22 * unit(hr, 7);
            let thick = 0.1 + 0.16 * unit(hr, 8);
            let pitch = 22.0 + 30.0 * unit(hr, 9);
            let n = ((per / (1.4 + 1.2 * unit(hr, 10))).floor() as i64).max(1);
            let spacing = per / n as f64;
            let run = real * pace + unit(hr, 11) * per;
            // A place along the rope (m round it) in the band: m along from
            // the band's middle and a share of its half thickness across.
            let on_rope = |p: f64| -> (f64, f64) {
                let p = p.rem_euclid(per);
                let (s, wl) = if sh.whole {
                    (p - len * 0.5, side * lane)
                } else if p < straight {
                    (p - straight * 0.5, lane)
                } else if p < straight + cap_len {
                    let f = PI * (p - straight) / cap_len;
                    (straight * 0.5 + cap * f.sin(), lane * f.cos())
                } else if p < 2.0 * straight + cap_len {
                    (straight * 0.5 - (p - straight - cap_len), -lane)
                } else {
                    let f = PI * (p - 2.0 * straight - cap_len) / cap_len;
                    (-straight * 0.5 - cap * f.sin(), -lane * f.cos())
                };
                // (Its bends, drifting a tenth as fast as its drones pour
                // through them.)
                (s, wl + bend * (TAU * (p / bend_m) + real * pace * 0.1 * TAU / bend_m + unit(hr, 12) * TAU).sin())
            };
            // The stretches of the rope the window can see (m round it).
            let mut seen: Vec<(f64, f64)> = Vec::new();
            for &(s0, s1) in &spans {
                let (s0, s1) = (s0 - 40.0, s1 + 40.0);
                if sh.whole {
                    seen.push((s0 + len * 0.5, s1 + len * 0.5));
                    continue;
                }
                let (a, b2) = (s0.max(-straight * 0.5), s1.min(straight * 0.5));
                if b2 > a {
                    seen.push((a + straight * 0.5, b2 + straight * 0.5));
                    seen.push((straight + cap_len + straight * 0.5 - b2, straight + cap_len + straight * 0.5 - a));
                }
                if s1 > straight * 0.5 {
                    seen.push((straight, straight + cap_len));
                }
                if s0 < -straight * 0.5 {
                    seen.push((2.0 * straight + cap_len, per));
                }
            }
            for (pa, pb) in seen {
                // Drone k is at k spacings plus the rope's run (the other
                // way round for a rope of the other sense).
                let (k0, k1) = if sense > 0.0 { (((pa - run) / spacing).floor() as i64, ((pb - run) / spacing).ceil() as i64) } else { (((-pb - run) / spacing).floor() as i64, ((-pa - run) / spacing).ceil() as i64) };
                let mut k = k0 - k0.rem_euclid(stride);
                while k <= k1 {
                    let kc = k;
                    k += stride;
                    let k = kc;
                    let kk = k.rem_euclid(n);
                    let h = dft_sim::noise::hash(kk as u64, ri as i64, 0, 0x7B11);
                    if unit(h, 1) >= share * stride as f64 || unit(h, 2) < 0.8 * burnt {
                        continue;
                    }
                    let u_kind = unit(h, 3);
                    let kind = if u_kind < 0.16 { 2 } else if u_kind < 0.32 { 1 } else { 0 };
                    // (A dart runs the rope twice as fast as the rest.)
                    let own = (unit(h, 4) - 0.5) * 0.8 * spacing + if kind == 2 { real * pace } else { 0.0 };
                    let p = sense * (k as f64 * spacing + run + own);
                    let twist = thick * (TAU * (p / pitch) + unit(h, 5) * TAU).sin() + (unit(h, 6) - 0.5) * thick;
                    // (Frayed toward the band's ends: each drone of a rope turning there scattered
                    // along and across, out past the end too, so the turn is a loose cloud, not a
                    // crisp arc: Benjamin, 21 Dec, "a fuzzy taper with random drones buzzing around".)
                    let fray = |s: f64, wl: f64| -> (f64, f64) {
                        if sh.whole {
                            return (s, wl);
                        }
                        let e = ((s.abs() - (straight * 0.5 - cap)) / (2.0 * cap)).clamp(0.0, 1.0);
                        let buzz = (real * (0.7 + 0.6 * unit(h, 11)) + unit(h, 12) * TAU).sin();
                        (s + s.signum() * e * (unit(h, 9) * (STRAY_H + 1.0) * sh.h + 0.3 * cap * buzz), wl + e * ((unit(h, 10) - 0.5) * 1.6 + 0.2 * buzz))
                    };
                    let (s, wl) = fray_at(on_rope(p), &fray);
                    let (q, half_d, a) = place(s, wl + twist);
                    if unit(h, 8) > sh.crowd(a) {
                        continue;
                    }
                    let (s2, wl2) = fray_at(on_rope(p + sense * 1.5), &fray);
                    let (q2, ..) = place(s2, wl2 + twist);
                    let (x, y, gone) = scatter(q.0, q.1, s, (wl + twist) * half_d);
                    if unit(h, 7) < gone {
                        continue;
                    }
                    let d = (q2.0 - q.0, q2.1 - q.1);
                    let dl = d.0.hypot(d.1).max(1e-9);
                    paint(&mut o, &mut members, h, kind, layer, x, y, (d.0 / dl, d.1 / dl), a);
                }
            }
            o
        });
        for o in parts {
            for (li, (p, c)) in o.into_iter().enumerate() {
                out[li].0.extend_from_slice(&p);
                out[li].1.extend_from_slice(&c);
            }
        }
    }
    if dft_sim::flag!("DFT_BANDDBG") && (real * 1.0).fract() < 0.02 {
        eprintln!("banddbg blasts {} clock {:.1} centre {:.3} exists {} alt {:.0} h {:.1} half {:.3} hunger {:.2} quads {:?} mpp {:.2}", blasts_n, now_g_dbg, sh.centre, sh.exists(), sh.alt, sh.h, sh.half, hunger, out.iter().map(|o| o.0.len() / 6).collect::<Vec<_>>(), v.mpp);
    }
    // DFT_DRAWPROF: the mother swarm's own time and how many it drew.
    if dft_sim::flag!("DFT_DRAWPROF") {
        static ACC: std::sync::Mutex<(f64, u32)> = std::sync::Mutex::new((0.0, 0));
        let mut a = ACC.lock().unwrap_or_else(|e| e.into_inner());
        a.0 += t_draw.elapsed().as_secs_f64() * 1000.0;
        a.1 += 1;
        if a.1 >= 300 {
            eprintln!("motherprof: {:.2} ms a frame, {} blocks drawn, {:.2} m a pixel", a.0 / 300.0, out.iter().map(|o| o.0.len() / 6).sum::<usize>(), v.mpp);
            *a = (0.0, 0);
        }
    }
    let Layers { layers: rl, bufs } = &mut *layers;
    for (l, o) in rl.iter_mut().zip(out.iter()) {
        l.send(crate::rects::blocks(&o.0, &o.1, 1.0, 0.5), &mut meshes, &mut rect_materials, &mut buffers);
    }
    *bufs = out;
}
