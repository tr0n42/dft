//! The mother swarm as seen: a living mass of drones high over the ground.
//!
//! Its shape: along its arc the band's middle line wanders and its thickness
//! swells and thins with slow drifting waves, so it is never a smooth ribbon,
//! while its thickness on average (its volume) stays what the stockpile it
//! holds calls for. Its ends are rounded and fat, not pinched: the swarm puts
//! its mass into the edges it is growing along.
//!
//! Its depth: three layers of drones. The far layer is small, dim and slow;
//! the near layer large, brighter and quicker; between them (in the middle
//! layer's depth) sit the storage drones and anything that has come up into
//! the swarm, so they look wrapped inside it. Currents of drones zip through
//! it in swirling streams.
//!
//! `Shape` is shared: the storage drones and the drawing of cutters and
//! haulers use it to know where the swarm is (to put what's inside behind).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::camera::visibility::NoFrustumCulling;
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

/// Smooth wandering in [-1, 1]: a few sines at unrelated frequencies.
fn wave(x: f64, p: f64) -> f64 {
    ((x + p).sin() + 0.6 * (2.13 * x + 1.7 * p + 0.4).sin() + 0.35 * (4.71 * x - 0.9 * p + 2.1).sin()) / 1.95
}

impl Shape {
    pub fn new(mother: (f64, f64, f64), held: f64, max_radius: f64, t: f64) -> Shape {
        let (centre, half, alt) = mother;
        let length = (2.0 * half * alt).max(1.0);
        let room = ((alt - max_radius) * 0.6).max(20.0);
        let thick = 14.0 + (held / (length * STORE_KG_PER_M2)).min(room);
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
        let mid = self.alt + 0.45 * self.h * wave(wx * 1.3 + wy * 0.7, tt * 0.05);
        let mut half = self.h * (1.0 + 0.55 * wave(wx * 0.9 - wy * 0.5 + 3.0, -tt * 0.04));
        if !self.whole {
            // The ends: rounded, and fat (the swarm piles into its growing edges).
            let to_end = (self.half - d.abs()) * self.alt;
            let cap = self.h * 1.6;
            if to_end < cap {
                let q = to_end / cap;
                half *= (1.0 - (1.0 - q) * (1.0 - q)).max(0.0).sqrt();
            }
            half *= 1.0 + 0.6 * (-to_end / (self.h * 5.0)).exp();
        }
        (mid, half.max(0.0))
    }

    /// Whether world point (x, y) is inside the swarm (with a margin, m).
    pub fn inside(&self, x: f64, y: f64, margin: f64) -> bool {
        if !self.exists() {
            return false;
        }
        let r = (x * x + y * y).sqrt();
        if (r - self.alt).abs() > self.h * 3.0 + margin {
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

#[derive(Resource)]
struct Layers {
    far: Handle<Mesh>,
    mid: Handle<Mesh>,
    near: Handle<Mesh>,
    currents: Handle<Mesh>,
}

fn empty_mesh() -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
    m
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let mut make = |z: f32| {
        let h = meshes.add(empty_mesh());
        commands.spawn((Mesh2d(h.clone()), MeshMaterial2d(materials.add(ColorMaterial::default())), Transform::from_xyz(0.0, 0.0, z), NoFrustumCulling));
        h
    };
    let far = make(Z_FAR);
    let mid = make(Z_MID);
    let near = make(Z_NEAR);
    let currents = make(Z_NEAR + 0.05);
    commands.insert_resource(Layers { far, mid, near, currents });
}

fn take(mesh: &mut Mesh) -> (Vec<[f32; 3]>, Vec<[f32; 4]>) {
    let p = match mesh.remove_attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    };
    let c = match mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    };
    (p, c)
}

fn put(mesh: &mut Mesh, mut p: Vec<[f32; 3]>, mut c: Vec<[f32; 4]>) {
    if p.is_empty() {
        p.extend_from_slice(&[[0.0; 3]; 3]);
        c.extend_from_slice(&[[0.0; 4]; 3]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
}

fn square(pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, x: f32, y: f32, h: f32, c: [f32; 4]) {
    pos.extend_from_slice(&[[x - h, y - h, 0.0], [x + h, y - h, 0.0], [x + h, y + h, 0.0], [x - h, y - h, 0.0], [x + h, y + h, 0.0], [x - h, y + h, 0.0]]);
    col.extend_from_slice(&[c; 6]);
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

fn draw(layers: Res<Layers>, mut meshes: ResMut<Assets<Mesh>>, view: Res<crate::view::View>, swarm: Res<SwarmNow>, lights: Res<crate::lights::Lights>, time: Res<Time<Real>>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, mut perf: ResMut<crate::log::Perf>, mut hunger_eased: Local<f64>, mut burnt_eased: Local<f64>, feeds: Res<crate::drones::Feeds>, fleet: Res<crate::drones::Fleet>) {
    let _timed = crate::log::Timed::new(&mut perf, crate::log::P_SWARMVIEW);
    let real = time.elapsed_secs_f64();
    let sh = swarm.0;
    let v = *view;
    let (l, b, r, t) = v.bounds();
    let mut out: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 4] = std::array::from_fn(|_| (Vec::new(), Vec::new()));
    for (i, hdl) in [&layers.far, &layers.mid, &layers.near, &layers.currents].into_iter().enumerate() {
        if let Some(mut m) = meshes.get_mut(hdl) {
            out[i] = take(&mut m);
        }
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
    if std::env::var_os("DFT_BANDDBG").is_some() && (real * 1.0).fract() < 0.02 {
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
        let lump_m = (sh.h * 30.0).clamp(300.0, 2500.0);
        let boil = 1.0 + 2.0 * hunger * crate::tune::spectacle(dft_sim::spectacle::Part::SwarmBoil);
        // Where cells are pouring out to feed flocks below: the band gathers
        // over each (its cells crowding to the stream's head).
        let ring = TAU * sh.alt;
        let feeds_s: Vec<(f64, f64)> = feeds.0.iter().map(|&(a, n)| (a * sh.alt, (n / 40.0).min(1.0))).collect();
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
        let flow = 6.0 * boil;
        let density = |s: f64, w: f64, half: f64| -> f64 {
            let k0 = (s / lump_m).floor() as i64;
            let mut lumps = 0.0;
            for k in k0 - 2..=k0 + 2 {
                let hk = dft_sim::noise::hash(k as u64, 0, 0, 0x7A11);
                let (u1, u2, u3) = (dft_sim::noise::unit(hk), crate::rnd::unit(hk, 1), crate::rnd::unit(hk, 2));
                // (Each drifts at its own pace and swings about its place.)
                let c = (k as f64 + 0.5) * lump_m + (real * (0.02 + 0.03 * u1) * boil + u2 * 6.28).sin() * 0.35 * lump_m + real * flow * (u3 - 0.5);
                let wd = lump_m * (0.25 + 0.3 * u2) * (1.0 + 0.25 * (real * 0.05 + u1 * 6.28).sin());
                lumps += (0.55 + 0.6 * u3) * (-((s - c) / wd).powi(2)).exp();
            }
            for &(sf, k) in &feeds_s {
                let mut ds = (s - sf).rem_euclid(ring);
                if ds > ring * 0.5 {
                    ds -= ring;
                }
                lumps += 0.9 * k * (-(ds / 90.0).powi(2)).exp();
            }
            let thick = 0.55 + 0.7 * lumps.min(1.2);
            let across = 1.0 - (w.abs() / (half * thick).max(1e-6)).min(1.0);
            // (Thinner by the share of it blasts burnt off, its reach kept,
            // until it regrows: Benjamin, 13 Dec.)
            let mut d = (lumps * 1.3).min(1.0) * across.powf(0.4) * (1.0 - 0.8 * burnt);
            // Hunting ribbons: long swept arcs and dives along the band.
            let nr = (2.0 + 10.0 * hunger) as i64;
            let span = lump_m * 4.0;
            let r0 = (s / span).floor() as i64;
            for k in r0 - 1..=r0 + 1 {
                for j in 0..nr.min(12) {
                    let hr = dft_sim::noise::hash(k as u64, j, 0, 0x7A22);
                    let (q1, q2, q3) = (dft_sim::noise::unit(hr), crate::rnd::unit(hr, 1), crate::rnd::unit(hr, 2));
                    let speed = (20.0 + 40.0 * q1) * boil * if q2 < 0.5 { 1.0 } else { -1.0 };
                    let cs = (k as f64 + q3) * span + (real * speed).rem_euclid(span) - span * 0.5;
                    let len = 40.0 + 120.0 * q2;
                    let ds = s - cs;
                    if ds.abs() > len {
                        continue;
                    }
                    let cw = half * 0.8 * (real * 0.25 + q1 * 6.28 + ds / len).sin();
                    if (w - cw).abs() < 1.5 * g {
                        d = d.max(0.9 * (1.0 - ds.abs() / len));
                    }
                }
            }
            d
        };
        let hue_free = |m: crate::look::Metal, gr: f32| crate::machines::lin(m.rgb(gr));
        let pulse = |a: f64| crate::lights::Lights::pulse(real, a);
        // Stretches of arc a few hundred blocks long, worked out on all cores.
        let mut cells: Vec<(f64, f64)> = Vec::new();
        for &(a0, a1) in &ranges {
            let step = 256.0 * g / sh.alt;
            let mut a = a0;
            while a < a1 {
                cells.push((a, (a + step).min(a1)));
                a += step;
            }
        }
        let parts = cells.par_chunk_map(bevy::tasks::ComputeTaskPool::get(), 1, |_, chunk| {
            let (a0, a1) = chunk[0];
            let mut o: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 3] = Default::default();
            let mut members = 0usize;
            // Blocks along the arc at the grain, in view.
            let s0 = a0 * sh.alt;
            let s1 = a1 * sh.alt;
            let mut s = (s0 / g).floor() * g;
            while s < s1 {
                let a = s / sh.alt;
                let (mid, half) = sh.at(a);
                if half > 0.0 {
                    let half_d = half.max(min_half);
                    let (ux, uy) = (a.cos(), a.sin());
                    // (Quick reject: this stretch of band off screen.)
                    let (cx, cy) = (ux * mid, uy * mid);
                    if cx > l - 3.0 * half_d && cx < r + 3.0 * half_d && cy > b - 3.0 * half_d && cy < t + 3.0 * half_d {
                        let mut w = -(half_d * 2.0);
                        while w <= half_d * 2.0 {
                            let d = density(s, w, half_d);
                            if d > 0.02 {
                                // The texture travels with the flow (never
                                // speckle shimmering in place).
                                let u = ((s - flow * real) / g).floor() as i64;
                                let jw = (w / g).floor() as i64;
                                let hh = dft_sim::noise::hash(u as u64, jw, 0, 0x7A33);
                                let fill = dft_sim::noise::unit(hh);
                                // (A front's scatter: pushed out from the
                                // blast, a share missing, then gathering;
                                // its flash: lit a few steps up.)
                                let rr = mid + w;
                                let (mut x, mut y) = (ux * rr, uy * rr);
                                let mut gone = 0.0f64;
                                let mut flash = 0.0f64;
                                for (bl, rf) in &blasts {
                                    let (at, t0, rf) = ((bl.air_x, bl.air_y), bl.t, *rf);
                                    let (ex, ey) = (x - at.0, y - at.1);
                                    let dd = ex.hypot(ey).max(1.0);
                                    // (The flash lights it through the light
                                    // field alone: lifted a step here too, it
                                    // went cream, past the palette's lightest;
                                    // art critic, 13 Dec.)
                                    let _ = &mut flash;
                                    let reach = rf * flinch;
                                    // (When its front reaches here, by the
                                    // shock's own table, as the smoke is
                                    // pushed: at sound speed it came half a
                                    // second late; Benjamin, 13 Dec.)
                                    let ta = if dd < reach { t0 + bl.air_t as f64 + bl.air_front.secs(dd) } else { f64::INFINITY };
                                    if dd < reach && now_g > ta {
                                        // The band tears into fragments (Benjamin,
                                        // 13 Dec: "temporarily break apart the swarm
                                        // instead of just stretch it ... coalesce back
                                        // together a bit later"): each a few cells to a
                                        // hundred metres of band, flung its own way and
                                        // distance, coming back at its own pace, so gaps
                                        // open between them; its cells loosen a little.
                                        // (Pieces a few times the band's half
                                        // thickness, so they read as solid clumps
                                        // with sky between; as long as 150 m they
                                        // were wider than the band and dissolved;
                                        // art and cinematic critics, 13 Dec.)
                                        let fs = (4.0 * sh.h).clamp(6.0, 150.0);
                                        let fk = dft_sim::noise::hash((s / fs).floor() as i64 as u64, (w / (fs * 0.6)).floor() as i64, (t0 * 100.0) as i64, 0xF1A6);
                                        let (f1, f2, f3) = (dft_sim::noise::unit(fk), crate::rnd::unit(fk, 1), crate::rnd::unit(fk, 2));
                                        let since = now_g - ta;
                                        if since > 0.0 {
                                            // (Flung tens of metres to a few hundred,
                                            // by how near and how big: thrown its
                                            // whole reach, it all left the screen.)
                                            let far = (0.15 * reach).clamp(15.0, 300.0 * flinch.max(1.0)) * (1.0 - dd / reach) * (0.5 + 1.1 * f2);
                                            // The front passing hands it its push and
                                            // runs on (Benjamin, 13 Dec: "flinch
                                            // outwards with the blast front moving
                                            // past it, imparting energy"): it starts
                                            // at half the front's own speed there (the
                                            // wind behind a shock is slower than the
                                            // shock), slowed by the air till it stops
                                            // at `far`, then drifts back at its own pace.
                                            let ft = bl.air_front.secs(dd + 1.0) - bl.air_front.secs(dd);
                                            let v0 = (0.5 / ft.max(1e-4)).max(1.0);
                                            let slow = (far / v0).max(0.05);
                                            let tau = 1.5 + 4.5 * f3;
                                            let push = far * (1.0 - (-since / slow).exp()) * (-since / tau).exp();
                                            let turn = (f1 - 0.5) * 1.2;
                                            let (ox, oy) = (ex / dd, ey / dd);
                                            let (dx, dy) = (ox * turn.cos() - oy * turn.sin(), ox * turn.sin() + oy * turn.cos());
                                            // (Cells keyed by their place in the band,
                                            // not the flowing texture: no flicker.)
                                            let hc = dft_sim::noise::hash((s / g).floor() as i64 as u64, (w / g).floor() as i64, 0, 0xF1A7);
                                            let (j1, j2) = (dft_sim::noise::unit(hc) - 0.5, crate::rnd::unit(hc, 1) - 0.5);
                                            // (A little loosening of its cells:
                                            // at 0.3 of the push each scattered on
                                            // its own into an even spray.)
                                            x += dx * push + j1 * 0.04 * push;
                                            y += dy * push + j2 * 0.04 * push;
                                            // (The leading fragments thinned while they fly.)
                                            gone = gone.max(0.25 * f2 * (push / far.max(1e-6)).clamp(0.0, 1.0));
                                            PUSH_MAX.fetch_max(push as u32, std::sync::atomic::Ordering::Relaxed);
                                        }
                                    }
                                }
                                if fill < d * (1.0 - gone) {
                                    if x > l - g && x < r + g && y > b - g && y < t + g {
                                        let gr = crate::rnd::unit(hh, 7) as f32;
                                        let lit = crate::rnd::unit(hh, 9) < 0.05 && d > 0.45;
                                        let step = ((d * 4.0) as usize).min(4);
                                        let (layer, metal) = match step {
                                            0 => (0, crate::look::Metal::Dark),
                                            1 => (0, crate::look::Metal::Sinew),
                                            2 => (1, crate::look::Metal::Armour),
                                            3 => (2, crate::look::Metal::Strut),
                                            _ => (2, crate::look::Metal::Bone),
                                        };
                                        if let (Some(ds), true) = (&designs, members < MEMBERS_MOST) {
                                            // Close in: a member, drawn as a cutter, facing the flow.
                                            members += 1;
                                            let dir = if crate::rnd::unit(hh, 11) < 0.5 { (-uy as f32, ux as f32) } else { (uy as f32, -ux as f32) };
                                            let p = v.to_screen(x, y);
                                            let (pos, col) = &mut o[layer];
                                            crate::machines::draw_cutter(ds, &scr, p, hh, dir, if lit { 1 } else { 0 }, lc, pulse(a), None, pos, col);
                                        } else {
                                            let c = if lit {
                                                let k = pulse(a);
                                                // (A few eyes a frame give light, as the
                                                // mockup's swarm does: art critic, 13 Dec.)
                                                if EYES_LIT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < EYES_LIGHT_MOST {
                                                    crate::fx::emit(x, y, 4.0 * g, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.35 * k);
                                                }
                                                crate::machines::lin([lc[0] * k, lc[1] * k, lc[2] * k])
                                            } else {
                                                // Lit by the world's light (blasts below,
                                                // fires, its own eyes), as the ground is.
                                                let mut c = hue_free(metal, gr);
                                                if let Some(lf) = &light {
                                                    if let Some(add) = lf.at(x, y) {
                                                        for k in 0..3 {
                                                            c[k] += add[k];
                                                        }
                                                    }
                                                }
                                                c
                                            };
                                            // Snapped to the world's grid, in whole
                                            // pixels (from the band's own coordinates
                                            // its blocks sat between pixels and were
                                            // blended soft; art critic, 13 Dec).
                                            let (sx, sy) = ((x / g).floor() * g + 0.5 * g, (y / g).floor() * g + 0.5 * g);
                                            let p = v.to_screen(sx, sy);
                                            let side = (g / v.mpp).round().max(1.0) as f32;
                                            let half_px = 0.5 * side;
                                            let (cx, cy) = ((p.x - half_px).round() + half_px, (p.y - half_px).round() + half_px);
                                            let (pos, col) = &mut o[layer];
                                            square(pos, col, cx, cy, half_px, c);
                                        }
                                    }
                                }
                            }
                            w += g;
                        }
                    }
                }
                s += g;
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
    if std::env::var_os("DFT_BANDDBG").is_some() && (real * 1.0).fract() < 0.02 {
        eprintln!("banddbg blasts {} clock {:.1} centre {:.3} exists {} alt {:.0} h {:.1} half {:.3} hunger {:.2} quads {:?} mpp {:.2}", blasts_n, now_g_dbg, sh.centre, sh.exists(), sh.alt, sh.h, sh.half, hunger, out.iter().map(|o| o.0.len() / 6).collect::<Vec<_>>(), v.mpp);
    }
    for (i, hdl) in [&layers.far, &layers.mid, &layers.near, &layers.currents].into_iter().enumerate() {
        if let Some(mut m) = meshes.get_mut(hdl) {
            let (p, c) = std::mem::take(&mut out[i]);
            put(&mut m, p, c);
        }
    }
}
