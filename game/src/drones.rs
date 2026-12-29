//! Drones and haulers.
//!
//! The screen keeps its own copy of every drone's flight leg; the simulation
//! sends only the legs that changed, so handing over costs next to nothing
//! however big the swarm. Each frame every drone is moved along its leg to
//! the moment being drawn (on all cores), and drawn as a small square, one
//! mesh per kind of drone (waiting, flying out, flying home).
//!
//! Drones too small to see apart are approximated: when a drone is under a
//! few pixels across, the screen is cut into cells that size and each cell
//! with any drone of a kind in it is drawn once. What it costs to draw then
//! depends on the screen, not the swarm: half a million drones over a whole
//! planet cost the same as the few thousand pixels they cover.
use crate::view::View;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::tasks::{ComputeTaskPool, ParallelSlice};
use dft_sim::swarm::Leg;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub struct DronesPlugin;

impl Plugin for DronesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fleet>().init_resource::<Feeds>().add_systems(Startup, setup).add_systems(Update, feeds.after(draw)).add_systems(PreUpdate, advance_clock.before(crate::view::Controls)).add_systems(Update, draw);
    }
}

/// Every drone slot's current leg, as last sent by the simulation; the
/// flocks' flow fields their flights are drawn along; and the game time
/// drawn this frame (drones, haulers and units are all drawn at it).
#[derive(Resource, Default)]
pub struct Fleet {
    /// Cutters as slots: their trips, clouds and drawn places, by flock
    /// (flock flow v2, flockflow.rs).
    pub flow: crate::flockflow::Flow,
    pub legs: Vec<Leg>,
    pub paths: PathIndex,
    pub clock: f64,
    /// Buried blasts lately (where, how far they reach (m), when they went
    /// off, game s): the fog is lifted round them while they glow.
    pub blasts: Vec<(f64, f64, f64, f64)>,
    /// The moment drawn last frame (None at first).
    prev_clock: Option<f64>,
    started: bool,
}

impl Fleet {
    /// Game seconds the moment drawn moved on this frame (0 paused, or on a
    /// jump back).
    pub fn step(&self) -> f64 {
        self.prev_clock.map_or(0.0, |p| (self.clock - p).max(0.0))
    }
}

impl Fleet {
    /// Sets the moment drawn (a tape's frame: tape.rs).
    pub fn set_clock(&mut self, t: f64) {
        self.prev_clock = self.started.then_some(self.clock);
        self.clock = t;
        self.started = true;
    }

    /// Forget everything (a new body).
    pub fn clear(&mut self) {
        self.legs.clear();
        self.flow.clear();
    }
}

/// The moment drawn this frame, worked out before anything uses it (the
/// camera following a unit needs it before the drones are drawn, or it
/// trails the unit it follows by a frame).
pub fn advance_clock(mut fleet: ResMut<Fleet>, run: Option<Res<crate::Run>>, time: Res<Time<Real>>) {
    // (A tape running sets the moment drawn itself, frame by frame: tape.rs.)
    if crate::tape::real_step().is_some() {
        return;
    }
    let Some(run) = run else { return };
    let out = run.0.out.lock();
    let control = *run.0.control.lock();
    // Move the drones on from when the simulation published to now, at the
    // speed the game is actually running (the speed asked for, or slower if
    // the simulation can't keep up; as fast as it is going at the top
    // speed), so a slow simulation step doesn't freeze them. Never past a
    // quarter second, and never back in time.
    let speed = crate::sim::SPEEDS[control.speed.min(crate::sim::SPEEDS.len() - 1)];
    let actual = out.stats.speed.max(0.0);
    let rate = if actual > 0.0 { speed.min(actual * 1.05) } else if speed.is_finite() { speed } else { 0.0 };
    let ahead = match out.at {
        Some(at) if !control.paused && out.stats.launched_at.is_none() => at.elapsed().as_secs_f64().min(0.25) * rate,
        _ => 0.0,
    };
    let target = out.stats.time + ahead;
    // The moment drawn runs on a steady clock: every frame it moves on by
    // the frame's time at the game's speed, and eases toward the
    // simulation's own time rather than jumping to it or waiting for it, so
    // drones and ships move smoothly at the screen's frame rate. (Back to
    // the simulation's time at once after a jump: a new body or a load.)
    // (Up to 0.3 s a frame: held to 0.1, at 4 frames a second, which
    // Windows gives a window while the screen sleeps, the moment drawn
    // fell behind and jumped 3 s at a time, and films missed their shots;
    // 13 Dec.)
    let dt = time.delta_secs_f64().min(0.3);
    let paused = control.paused || out.stats.launched_at.is_some();
    let t = if fleet.started {
        let mut c = fleet.clock + if paused { 0.0 } else { dt * rate };
        let err = target - c;
        if err.abs() > 2.0 * rate.max(1.0) + 1.0 {
            c = target;
        } else {
            c += err * (dt * 3.0).min(1.0);
        }
        c
    } else {
        target
    };
    fleet.prev_clock = fleet.started.then_some(fleet.clock);
    fleet.clock = t;
    fleet.started = true;
}

/// The meshes: one per kind of drone, and one for the hubs.
#[derive(Resource)]
struct Meshes {
    /// Each kind out in the open, then each inside the mother swarm (drawn
    /// behind its near layers, so it looks wrapped in it).
    kinds: [Handle<Mesh>; 6],
    hubs: Handle<Mesh>,
    hubs_back: Handle<Mesh>,
    /// Cutters close enough to see their shapes (in the open, and inside
    /// the mother swarm), cell by cell in colour.
    detail: [Handle<Mesh>; 2],
    booms: Handle<Mesh>,
}

/// What the drones' drawing keeps between frames: which materials are
/// plants (not ground for feet), and the steady clock it draws by.
/// A refit's couriers drawn at most, a hauler.
const COURIERS_MOST: usize = 90;

/// A face-on hauler's turn plays a picture every this long (real s).
const HAULER_YAW_STEP_S: f64 = 0.09;

/// A cutter unseen cutting this long (game s) gets its wisps resumed when
/// next seen (about how long a wisp lasts).
const WISP_GAP_S: f64 = 6.0;

#[derive(Default)]
struct DrawMem {
    flora: Vec<bool>,
    /// Shoving in flight (see `formation`).
    shoves: Shoves,
    /// Drones flying back onto their path after it changed (see `Catch`).
    catch: std::collections::HashMap<u32, Catch>,
    /// Machines thrown by a blast's air blast, by kind and number (see
    /// `Blown`).
    blown: std::collections::HashMap<(u8, u32), Blown>,
    /// The colour of the cell each drone cut last on screen (its cargo cell
    /// flying home shows it).
    cut_col: std::collections::HashMap<u32, [u8; 3]>,
    /// The views close enough for wisps over the last WISP_GAP_S (game s,
    /// and the view's left, bottom, right, top): a cut at a spot none of
    /// them showed gets its wisps resumed (see the cuts).
    wisp_views: std::collections::VecDeque<(f64, [f64; 4])>,
    /// DFT_DRAWPROF: time per part of the draw (see `DrawProf`).
    prof: ([f64; 6], u32, f64),
    /// Chips of cuts waiting for their moment (see `Chip`).
    chips: Vec<Chip>,
    /// Stand-ins for cutters moved to another flock, flying into a hauler of
    /// their old one (see `Ghost`), and the couriers flying between flocks.
    ghosts: Vec<Ghost>,
    couriers: Vec<Courier>,
    /// The flock each drone last flew for (its legs out and home name it):
    /// a jump to another flock's is a move (see `Ghost`); any other jump is
    /// flown back onto its path.
    flock_of: Vec<u32>,
    /// DFT_CUTDBG: drawn speeds (fast drone-frames, drone-frames, fastest m/s).
    speed_stats: (u64, u64, f64),
    speed_last: std::collections::HashMap<u32, (f64, f64)>,
    speed_t: f64,
    /// Drone-frames fast two frames running, by what it is doing: waiting,
    /// flying out, flying home, dropping from the mother swarm.
    speed_kinds: [u64; 4],
    speed_fast_prev: std::collections::HashSet<u32>,
    speed_fast_now: std::collections::HashSet<u32>,
    /// Which way each hauler faces (true: along +u), kept from its last flight.
    /// Each face-on hauler's turn toward or away from the camera (steps)
    /// and when it last stepped (real s): turns play a picture at a time
    /// (cinematic critic, 15 Dec: "play a turn as animation at a fixed
    /// pace ... through every picture").
    hauler_yaw: std::collections::HashMap<u32, (i32, f64)>,
    /// How deep each hauler is shown in the mother swarm (0 out of it, 1 deep in) and when it was
    /// last eased (real s): it sinks in and comes out over a moment, not in one frame.
    hauler_depth: std::collections::HashMap<u32, (f32, f64)>,
    facing: std::collections::HashMap<u32, bool>,
    /// DFT_CUTDBG: leg changes of drones flying out, by the new leg's state
    /// (0 waiting, 1 out, 2 home, 3 resting, 4 gone), how far the drawn drone
    /// was from its cell (under 2 m, under 10, more) and whether the new leg
    /// sets off from that cell.
    cut_stats: [[[u64; 2]; 3]; 5],
    /// The same by how far the new leg's start is ahead of the moment drawn
    /// (<0, <0.1 s, <0.3, <1, more) and the distance class.
    cut_lag: [[u64; 3]; 5],
    cut_stats_t: f64,
    /// DFT_DRAWPROF: flock flow's placing and painting, summed (ms).
    flow_ms: (f64, f64),
    /// Which of the flown cutters' meshes (bits 0-5 `kinds`, 6-7 `detail`)
    /// were left empty last frame: not touched again while they stay so.
    /// (Taken and written back every frame, empty, each was marked changed
    /// and sent to the card again: eight a frame with the statistical
    /// cutters, which draw elsewhere; code review, 14 Dec.)
    empty_meshes: u16,
}

/// DFT_DRAWPROF: how long each part of the drones' draw takes, printed every
/// 300 frames (ms a frame): leg changes, cutters, haulers, chips and cuts,
/// units, the rest (performance critic, 13 Dec: one timer hid them all).
struct DrawProf {
    on: bool,
    t: std::time::Instant,
    ms: [f64; 6],
}

impl DrawProf {
    fn start() -> DrawProf {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        DrawProf { on: *ON.get_or_init(|| std::env::var_os("DFT_DRAWPROF").is_some()), t: std::time::Instant::now(), ms: [0.0; 6] }
    }
    fn mark(&mut self, k: usize) {
        if self.on {
            let now = std::time::Instant::now();
            self.ms[k] += (now - self.t).as_secs_f64() * 1000.0;
            self.t = now;
        }
    }
    fn report(&self, acc: &mut ([f64; 6], u32, f64)) {
        if !self.on {
            return;
        }
        for k in 0..6 {
            acc.0[k] += self.ms[k];
            acc.2 = acc.2.max(self.ms[1] + self.ms[2]);
        }
        acc.1 += 1;
        if acc.1 >= 300 {
            let n = acc.1 as f64;
            eprintln!("drawprof ms/frame: legs {:.2} cutters {:.2} haulers {:.2} cuts {:.2} units {:.2} rest {:.2} (worst cutters+haulers {:.1})", acc.0[0] / n, acc.0[1] / n, acc.0[2] / n, acc.0[3] / n, acc.0[4] / n, acc.0[5] / n, acc.2);
            *acc = ([0.0; 6], 0, 0.0);
        }
    }
}

/// A cutter moved to another flock is moved at once in the simulation
/// (Benjamin, 13 Dec: "emulate a machine move by building sprites that aren't
/// entities but closer to couriers ... No human can track all the cutters so
/// shortcuts like this could save cycles"). On screen a stand-in flies from
/// where it was drawn into the nearest hauler and is gone; a courier group
/// flies from that hauler to where it now is; and the cutter itself turns up
/// in its new flock's cloud, among many. None of these is anything in the
/// simulation.
struct Ghost {
    id: u64,
    from: (f64, f64),
    /// The hauler it flies into (found when first drawn).
    to: Option<(f64, f64)>,
    /// Where the cutter now is (the courier group's end).
    dest: (f64, f64),
    t0: f64,
    /// Moved to another flock: couriers fly on to it.
    courier: bool,
}

/// A few cutters' worth of couriers flying between flocks (game time), for
/// `n` moves along the same way about the same moment.
struct Courier {
    from: (f64, f64),
    to: (f64, f64),
    n: u32,
    t0: f64,
    dur: f64,
    seed: u64,
}

fn remember_flock(of: &mut Vec<u32>, i: usize, leg: &Leg) {
    if leg.flock == Leg::NO_FLOCK {
        return;
    }
    if i >= of.len() {
        of.resize(i + 1, Leg::NO_FLOCK);
    }
    of[i] = leg.flock;
}

/// A drop from the mother swarm faster than this (m/s) isn't drawn on the
/// way (see the drones' draw).
const FAST_DROP_MPS: f64 = 50.0;

/// Where a long drop from the mother swarm is drawn (Benjamin, 13 Dec: the
/// mother swarm is cellular, so a feeding stream is its cells peeling off
/// and flowing down as a loose column, not a limb): its own true progress
/// along a gentle bow shared by its flock's drops (so they read as one
/// column), spread across it most in the middle. None once landed.
fn stream_at(leg: &Leg, id: u64, now: f64) -> Option<(f64, f64)> {
    let (dx, dy) = (leg.to.0 - leg.from.0, leg.to.1 - leg.from.1);
    let len = dx.hypot(dy).max(1.0);
    let p = (now - leg.t0) * leg.speed / len;
    if !(0.0..1.0).contains(&p) {
        return None;
    }
    let (sx, sy) = (-dy / len, dx / len);
    let hf = dft_sim::noise::hash(leg.flock as u64, (leg.from.0 / 200.0).floor() as i64, (leg.from.1 / 200.0).floor() as i64, 0x57E4);
    let bend = len * 0.18 * (dft_sim::noise::unit(hf) - 0.5) * 2.0;
    let hi = dft_sim::noise::hash(id, 0, 0, 0x57E5);
    let spread = (4.0 + len * 0.03 * 4.0 * p * (1.0 - p)) * (dft_sim::noise::unit(hi) - 0.5) * 2.0;
    let off = bend * 4.0 * p * (1.0 - p) + spread;
    Some((leg.from.0 + dx * p + sx * off, leg.from.1 + dy * p + sy * off))
}

/// Blasts with an air blast lately (kept 30 game s), for what else reacts
/// to their front as drawn (the mother swarm: `AirFront`, the front the
/// condensation shell and the dust ring ride).
static RECENT_BOOMS: std::sync::Mutex<Vec<dft_sim::swarm::Boom>> = std::sync::Mutex::new(Vec::new());

/// The world before let go (a save loaded, a new body): its recent blasts,
/// which the mother swarm would flinch at again once the clock reached them.
pub fn forget_recent_booms() {
    RECENT_BOOMS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Blasts gone off within `within` game s before `now`.
pub fn booms_lately(now: f64, within: f64) -> Vec<dft_sim::swarm::Boom> {
    RECENT_BOOMS.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|b| b.t <= now && now - b.t < within).cloned().collect()
}

/// Where cells are leaving the mother swarm this frame (angle, how many),
/// for the band to gather over (see swarmview).
#[derive(Resource, Default)]
pub struct Feeds(pub Vec<(f64, f64)>);

/// Every quarter second: where long drops are leaving the mother swarm
/// (a sample of at most 60,000 legs, counts scaled back up).
fn feeds(fleet: Res<Fleet>, mut out: ResMut<Feeds>, time: Res<Time<Real>>, mut last: Local<f64>) {
    let t = time.elapsed_secs_f64();
    if t - *last < 0.25 {
        return;
    }
    *last = t;
    let sky = fleet.paths.sky_r();
    let now = fleet.clock;
    let stride = (fleet.legs.len() / 60_000).max(1);
    let mut by: std::collections::HashMap<i64, (f64, f64)> = std::collections::HashMap::new();
    for leg in fleet.legs.iter().step_by(stride) {
        if leg.state == 2 && leg.speed > FAST_DROP_MPS && leg.from.0 * leg.from.0 + leg.from.1 * leg.from.1 > sky * sky {
            let len = (leg.to.0 - leg.from.0).hypot(leg.to.1 - leg.from.1).max(1.0);
            let p = (now - leg.t0) * leg.speed / len;
            if (0.0..1.0).contains(&p) {
                let a = leg.from.1.atan2(leg.from.0);
                let e = by.entry((a * 2048.0 / std::f64::consts::TAU).floor() as i64).or_insert((0.0, 0.0));
                e.0 += a * stride as f64;
                e.1 += stride as f64;
            }
        }
    }
    out.0 = by.values().map(|&(sa, n)| (sa / n, n)).collect();
}

/// A drawn drone moved further than this at once (m) is a cutter moved to
/// another flock (see `Ghost`), not one flying back onto a changed path.
const JUMP_M: f64 = 40.0;
/// How fast stand-ins and couriers fly (m/s).
const GHOST_MPS: f64 = 24.0;
/// New haulers seen: the highest number seen so far (haulers are numbered as they are built), when
/// that was first known, the last moment drawn, and each new one's first moment and where in the
/// swarm it is built.
#[derive(Default)]
struct Births {
    /// The highest number seen (-1: none yet), once the first frame has been seen.
    max: Option<i64>,
    prev: f64,
    born: std::collections::HashMap<u32, (f64, (f64, f64))>,
}

static HAULER_BIRTHS: std::sync::LazyLock<std::sync::Mutex<Births>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(Births::default()));

/// How long the swarm takes to build a new hauler in place (game s), and then how long it takes to
/// fly from there to where it is.
const HAULER_BUILD_S: f64 = 8.0;
const HAULER_FLY_S: f64 = 4.0;
const HAULER_BIRTH_S: f64 = HAULER_BUILD_S + HAULER_FLY_S;

/// New haulers this frame: any numbered past the highest seen is built by the swarm at a place in
/// it near where the simulation has it (Benjamin, 21 Dec: "Haulers need to be built by the swarm
/// like the cargo ship. this means they can be built anywhere in the swarm"; first "haulers are
/// just popping out of nowhere at the ends of the swarm"). The haulers there when first seen (a
/// game started or loaded) are left.
fn note_hauler_births(haulers: &[dft_sim::swarm::HaulerView], now: f64, shape: &crate::swarmview::Shape) {
    let mut b = HAULER_BIRTHS.lock().unwrap();
    if now < b.prev - 0.5 {
        *b = Births::default();
    }
    b.prev = now;
    let top = haulers.iter().map(|h| h.id as i64).max().unwrap_or(-1);
    match b.max {
        // (The first frame: those there now were there before; with none, the first comes out.)
        None => b.max = Some(top),
        Some(m) => {
            for hl in haulers.iter().filter(|h| h.id as i64 > m) {
                let p = hl.at(now);
                // (Somewhere in the swarm where it is drawn thick, near over where it is going.)
                let from = if shape.exists() {
                    let u = |k: u64| crate::rnd::unit(hl.id as u64 ^ 0x4A01, k);
                    let a = shape.thick_a(p.1.atan2(p.0) + (u(1) - 0.5) * 2.0 * 150.0 / shape.alt.max(1.0));
                    let (mid, half) = shape.at(a);
                    let r = mid + (u(2) - 0.5) * half;
                    (a.cos() * r, a.sin() * r)
                } else {
                    crate::energy_art::cargo_nearest(p).unwrap_or(p)
                };
                b.born.insert(hl.id, (now, from));
                if dft_sim::flag!("DFT_HAULERDBG") {
                    eprintln!("haulerdbg: hauler {} born at {now:.1} s at ({:.0},{:.0}), out of ({:.0},{:.0})", hl.id, p.0, p.1, from.0, from.1);
                }
            }
            b.max = Some(top.max(m));
        }
    }
    b.born.retain(|_, v| now - v.0 < HAULER_BIRTH_S);
}

/// Where hauler `hl`, at `p` by the simulation, is drawn: near the mother swarm's height, inside
/// the stretch of it drawn thick (eased off as it comes down), never hanging at its bare end
/// where the simulation parks the haulers waiting for a call; and a new one built where the swarm
/// builds it, then flying from there. With it, the build under way (if it is being built: then
/// the hauler itself isn't drawn, the swarm engulfing the place, builders.rs).
fn hauler_drawn(hl: &dft_sim::swarm::HaulerView, p: (f64, f64), now: f64, shape: &crate::swarmview::Shape) -> ((f64, f64), Option<crate::builders::Site>) {
    let mut q = p;
    if shape.exists() && !shape.whole {
        let r = p.0.hypot(p.1);
        let w = ((r - (shape.alt - 6.0 * shape.h)) / (4.0 * shape.h)).clamp(0.0, 1.0);
        let w = w * w * (3.0 - 2.0 * w);
        if w > 0.0 {
            let a = p.1.atan2(p.0);
            let d = (shape.thick_a(a) - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            let aa = a + w * d;
            q = (aa.cos() * r, aa.sin() * r);
        }
    }
    let mut site = None;
    if let Some(&(t, from)) = HAULER_BIRTHS.lock().unwrap().born.get(&hl.id) {
        let age = now - t;
        let s = crate::builders::Site { id: hl.id as u64 ^ 0x4A11_0000, mid: from, half_len: HAULER_W as f64 * 0.5, half_h: HAULER_W as f64 * 0.3, angle: from.1.atan2(from.0) - std::f64::consts::FRAC_PI_2, t: age, build_s: HAULER_BUILD_S, after_s: 3.0 };
        if s.live() {
            site = Some(s);
        }
        let k = ((age - HAULER_BUILD_S) / HAULER_FLY_S).clamp(0.0, 1.0);
        let e = k * k * (3.0 - 2.0 * k);
        q = (from.0 + (q.0 - from.0) * e, from.1 + (q.1 - from.1) * e);
    }
    (q, site)
}

/// A hauler's refit couriers, booked when the refit is first drawn: the refit's start (game s),
/// when last drawn, and each courier's block (its number, its turn in the work, where it was last
/// seen from the hauler's middle, m).
struct RefitBook {
    start: f64,
    seen: f64,
    couriers: Vec<(u32, f32, (i32, i32))>,
}

static REFIT_BOOKS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<u32, RefitBook>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

/// How far a cutter's picture reaches from its middle (m): its body and its tendrils trailing.
const CUTTER_REACH_M: f64 = 3.0;

/// Cutters drawn as bodies (else marks) while a pixel is at most 0.6 m, with a buffer.
static CUTTER_SHAPES: std::sync::Mutex<crate::cull::Band> = std::sync::Mutex::new(crate::cull::Band::new(0.6, 0.06));

/// Everything a hauler at `p` draws (cull.rs): its hull and arms, `reach` m round it, and while
/// it is refitted the strand of couriers coming down to it from inside the mother swarm (`shape`).
/// (Until 21 Dec the strand went with the hauler as it left the window.)
fn hauler_box(hl: &dft_sim::swarm::HaulerView, p: (f64, f64), reach: f64, shape: &crate::swarmview::Shape) -> crate::cull::Aabb {
    let mut bb = crate::cull::Aabb::around(p, reach);
    if hl.refit.is_some() {
        let r = p.0.hypot(p.1).max(1.0);
        let from = if shape.exists() { shape.thick_point(p.1.atan2(p.0)) } else { let up = shape.alt.max(r + 60.0); (p.0 / r * up, p.1 / r * up) };
        // (Winding up to 14 m off its way.)
        bb.add_r(from, 20.0);
        bb = bb.pad(16.0);
    }
    bb
}

/// A cut's chips, thrown at real time `due`: `n` of colour `c` (sRGB
/// 0-255) at up to `speed` m/s, and a hot spark if `hot`.
struct Chip {
    due: f64,
    x: f64,
    y: f64,
    c: [f32; 3],
    n: u8,
    speed: f64,
    hot: bool,
}

fn cut_dbg() -> bool {
    static D: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *D.get_or_init(|| std::env::var_os("DFT_CUTDBG").is_some())
}

/// A machine a blast's air blast throws (the simulation's `Push`): from the
/// moment the front gets to it (game time `t0`), it is drawn thrown `dist`
/// m along `dir`, leaving at `speed` and slowing to a stop there, then flying
/// back to where the simulation has it at `back` m/s.
#[derive(Clone, Copy)]
struct Blown {
    dir: (f64, f64),
    dist: f64,
    speed: f64,
    back: f64,
    t0: f64,
}

impl Blown {
    fn from(p: &dft_sim::swarm::Push) -> Blown {
        let (dx, dy) = (p.dx as f64, p.dy as f64);
        let dist = (dx * dx + dy * dy).sqrt();
        let l = dist.max(1e-9);
        Blown { dir: (dx / l, dy / l), dist, speed: (p.speed as f64).max(1.0), back: (p.back as f64).max(1.0), t0: p.t }
    }

    /// How long it takes to get out there (s): slowing evenly to a stop.
    fn out_s(&self) -> f64 {
        2.0 * self.dist / self.speed
    }

    /// How far it is off its place at game time t.
    fn at(&self, t: f64) -> (f64, f64) {
        let dt = t - self.t0;
        if dt <= 0.0 {
            return (0.0, 0.0);
        }
        let out = self.out_s();
        let d = if dt < out {
            let q = 1.0 - dt / out;
            self.dist * (1.0 - q * q)
        } else {
            (self.dist - (dt - out) * self.back).max(0.0)
        };
        (self.dir.0 * d, self.dir.1 * d)
    }

    fn done(&self, t: f64) -> bool {
        t - self.t0 > self.out_s() + self.dist / self.back
    }
}

/// A drone whose path changed under it (sent home early as its flock came
/// into view, its drop-off point moved, a trip worked out at once out of
/// sight): rather than jump to the new path, it is drawn `off` from it at
/// game time `t0`, closing the gap at flight speed, so it flies there.
#[derive(Clone, Copy)]
struct Catch {
    off: (f64, f64),
    t0: f64,
    speed: f64,
}

impl Catch {
    /// Further than this off (m), it is drawn on its new path at once.
    const MAX_M: f64 = 3000.0;

    fn left(&self) -> f64 {
        (self.off.0 * self.off.0 + self.off.1 * self.off.1).sqrt()
    }

    /// The offset still to fly at game time t.
    fn at(&self, t: f64) -> (f64, f64) {
        let d0 = self.left();
        let gone = ((t - self.t0).max(0.0) * self.speed).min(d0);
        let k = if d0 > 1e-9 { (d0 - gone) / d0 } else { 0.0 };
        (self.off.0 * k, self.off.1 * k)
    }

    fn done(&self, t: f64) -> bool {
        (t - self.t0) * self.speed >= self.left()
    }
}

/// Machines inside the mother swarm: solid, a step darker (art critic, 13
/// Dec: they were see-through at 0.55-0.6).
fn darker(c: Color) -> Color {
    let k = c.to_srgba();
    Color::srgb(k.red * 0.4, k.green * 0.4, k.blue * 0.4)
}

/// The smallest a drone is drawn, in pixels across.
const MIN_PX: f32 = 2.0;
/// How strong a blast's flash is as a light (`fx::emit`'s strength) at its
/// brightest, before the lever: at the screen's far corners, its light
/// falls to about half that.
const FLASH_LIGHT: f64 = 2.0;
/// Zoomed out to this many metres a pixel or more, each flock is drawn as
/// one mark rather than drone by drone (a drone is a fifth of a pixel or
/// less: only a smear of marks could be drawn anyway), from ICON_MIN_PX
/// across up to ICON_MAX_PX for the biggest flocks.
pub const ICON_MPP: f64 = 5.0;

fn empty_mesh(colours: bool) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
    if colours {
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
    }
    m
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    // Waiting drones underneath, those flying home on top.
    // (Zoomed out, all one plain machine grey whatever they're doing: icons
    // for a map view come later.)
    let colours = [Color::srgba_u8(118, 124, 122, 220), Color::srgb_u8(132, 138, 136), Color::srgb_u8(128, 134, 132)];
    let kinds: [Handle<Mesh>; 6] = std::array::from_fn(|i| {
        let h = meshes.add(empty_mesh(false));
        let (c, z) = if i < 3 { (colours[i], 10.0 + i as f32) } else { (darker(colours[i - 3]), crate::swarmview::Z_INSIDE + 0.02 + 0.01 * (i - 3) as f32) };
        commands.spawn((Mesh2d(h.clone()), MeshMaterial2d(materials.add(ColorMaterial::from(c))), Transform::from_xyz(0.0, 0.0, z), NoFrustumCulling));
        h
    });
    // (Rock in the air, under the drones: air.rs.)
    let hubs = meshes.add(empty_mesh(true));
    crate::log::name_mesh(&hubs, "drones hubs");
    for (i, k) in kinds.iter().enumerate() {
        crate::log::name_mesh(k, ["drones kind 0", "drones kind 1", "drones kind 2", "drones kind 3", "drones kind 4", "drones kind 5"][i]);
    }
    commands.spawn((Mesh2d(hubs.clone()), MeshMaterial2d(materials.add(ColorMaterial::default())), Transform::from_xyz(0.0, 0.0, 14.0), NoFrustumCulling));
    // Haulers inside the mother swarm: behind its near layers.
    let hubs_back = meshes.add(empty_mesh(true));
    crate::log::name_mesh(&hubs_back, "drones hubs back");
    commands.spawn((Mesh2d(hubs_back.clone()), MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgb(0.4, 0.4, 0.4)))), Transform::from_xyz(0.0, 0.0, crate::swarmview::Z_INSIDE + 0.06), NoFrustumCulling));
    // Explosions on top.
    let booms = meshes.add(empty_mesh(true));
    crate::log::name_mesh(&booms, "drones booms");
    commands.spawn((Mesh2d(booms.clone()), MeshMaterial2d(materials.add(ColorMaterial::default())), Transform::from_xyz(0.0, 0.0, 15.0), NoFrustumCulling));
    let detail: [Handle<Mesh>; 2] = std::array::from_fn(|i| {
        let h = meshes.add(empty_mesh(true));
        let (c, z) = if i == 0 { (Color::WHITE, 10.5) } else { (Color::srgb(0.4, 0.4, 0.4), crate::swarmview::Z_INSIDE + 0.05) };
        commands.spawn((Mesh2d(h.clone()), MeshMaterial2d(materials.add(ColorMaterial::from(c))), Transform::from_xyz(0.0, 0.0, z), NoFrustumCulling));
        h
    });
    // (The cutters as slots: rects.rs's `Z_SLOTS` layers.)
    commands.insert_resource(Meshes { kinds, hubs, hubs_back, detail, booms });
}

/// A hauler's size along, for culling (m; the designs are 14-22).
const HAULER_W: usize = 24;
/// A hauler under this many pixels across is drawn as one mark.
const HAULER_MARK_PX: f32 = 8.0;
/// How long a hauler takes to settle into hovering over its flock, and to
/// gather itself up again as it lifts off (game seconds).
const SETTLE_S: f64 = 6.0;
/// How high over the ground a hauler's middle is always kept: half its
/// height, its longest tentacle and the light at its tip, and a margin, so
/// it floats and its tentacles never touch the ground.
fn hover_clear_m() -> f64 {
    4.5 + 1.0 + crate::machines::hauler_reach_down()
}
/// Haulers are kept at least this far apart (middle to middle).
const HAULER_GAP_M: f64 = 14.0;

/// A working hauler's hold is drawn filling over at least this long after
/// it arrives (the fleet's load_min_s).
const LOAD_SHOW_S: f64 = 5.0;

/// How settled a hauler is over its flock (0 to 1): settling once it has
/// arrived to be loaded, gathering itself up as it lifts off.
fn settle(hl: &dft_sim::swarm::HaulerView, now: f64) -> f32 {
    (match hl.state {
        dft_sim::swarm::HaulerState::Working => ((now - hl.since) / SETTLE_S).clamp(0.0, 1.0),
        dft_sim::swarm::HaulerState::Lifting => 1.0 - ((now - hl.t0) / SETTLE_S).clamp(0.0, 1.0),
        _ => 0.0,
    }) as f32
}
/// A colour for a cutter's cargo when its own cut wasn't seen: one of what
/// its swarm has been bringing up, picked by weight (sRGB 0-1).
fn recent_pick(recent: &[([u8; 3], f64)], id: u64) -> [f32; 3] {
    if recent.is_empty() {
        return crate::look::Metal::Dark.rgb(0.2);
    }
    let hsh = dft_sim::noise::hash(id, 0, 0, 0xC0_77);
    let total: f64 = recent.iter().map(|e| e.1).sum();
    let mut u = crate::rnd::unit(hsh, 0xCA) * total;
    let mut pick = recent[0].0;
    for (c, kg) in recent {
        if u < *kg {
            pick = *c;
            break;
        }
        u -= kg;
    }
    [pick[0] as f32 / 255.0, pick[1] as f32 / 255.0, pick[2] as f32 / 255.0]
}


/// Two triangles for a square of half-size `h` at (x, y).
/// How deep (x, y) is in the mother swarm's band: 0 at its edge or outside, 1 at `ramp_m` in
/// or deeper (capped at the band's half-depth, so a thin band still reaches 1 at its middle).
fn shape_depth(shape: &crate::swarmview::Shape, x: f64, y: f64, ramp_m: f64) -> f32 {
    if !shape.exists() {
        return 0.0;
    }
    let (mid, half) = shape.at(y.atan2(x));
    if half <= 0.0 {
        return 0.0;
    }
    let inn = half - ((x * x + y * y).sqrt() - mid).abs();
    (inn / ramp_m.min(half).max(1.0)).clamp(0.0, 1.0) as f32
}

/// Scales the colours pushed since `from` (their light, not their alpha) by `gain`.
fn shade_from(col: &mut [[f32; 4]], from: usize, gain: f32) {
    if (gain - 1.0).abs() < 1e-4 {
        return;
    }
    for c in &mut col[from..] {
        c[0] *= gain;
        c[1] *= gain;
        c[2] *= gain;
    }
}

fn square(out: &mut Vec<[f32; 3]>, x: f32, y: f32, h: f32) {
    out.extend_from_slice(&[[x - h, y - h, 0.0], [x + h, y - h, 0.0], [x + h, y + h, 0.0], [x - h, y - h, 0.0], [x + h, y + h, 0.0], [x - h, y + h, 0.0]]);
}

/// The flocks' flow fields (by flock), so a drone flying out from or
/// home to its flock on screen is drawn following the way round through
/// open space instead of straight through rock (see `Leg::drawn_at`), and
/// the highest ground (drops from the mother swarm fly over it).
#[derive(Default)]
pub struct PathIndex {
    version: u64,
    fields: Vec<Option<std::sync::Arc<dft_sim::flow::FlowField>>>,
    sky: f64,
    /// Each drone's leg's way worked out (`Leg::plan`), by drone, None until
    /// worked out (performance critic, 13 Dec: a slot a drone, no global
    /// cache). Up to PLANS_A_FRAME are worked out each frame, on all cores,
    /// changed legs first; a leg without one is placed the long way.
    plans: Vec<Option<dft_sim::swarm::LegPlan>>,
    /// Drones whose plan is to be worked out.
    stale: Vec<u32>,
    /// The fields changed: every plan to be checked.
    recheck: bool,
}

/// How many drones' ways are worked out a frame at most (a few
/// milliseconds of all cores' time at the most).
const PLANS_A_FRAME: usize = 6_000;

fn plans_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("DFT_NOPLAN").is_some())
}

impl PathIndex {
    fn set(&mut self, version: u64, fields: Vec<Option<std::sync::Arc<dft_sim::flow::FlowField>>>, sky: f64) {
        self.version = version;
        self.fields = fields;
        self.sky = sky;
        // (Plans through a field since rebuilt are worked out again; `work`
        // keeps those that still hold, checked without walking anything.)
        self.recheck = true;
    }

    /// Drone `i`'s leg changed (or every leg, `n` of them): its plan is out of date.
    fn changed(&mut self, i: usize) {
        if i >= self.plans.len() {
            self.plans.resize(i + 1, None);
        }
        self.plans[i] = None;
        self.stale.push(i as u32);
    }
    fn all_changed(&mut self, n: usize) {
        self.plans = vec![None; n];
        self.stale = (0..n as u32).rev().collect();
    }

    /// Work out up to PLANS_A_FRAME of the out-of-date plans (the latest
    /// changes first), on all cores.
    fn work(&mut self, legs: &[Leg]) {
        if plans_off() {
            return;
        }
        if self.recheck {
            self.recheck = false;
            let fields = &self.fields;
            let gone: Vec<u32> = self
                .plans
                .par_chunk_map(ComputeTaskPool::get(), 8192, |ci, part| {
                    part.iter().enumerate().filter_map(|(j, p)| {
                        let i = ci * 8192 + j;
                        match (p, legs.get(i)) {
                            (Some(p), Some(l)) if !p.holds(l, fields) => Some(i as u32),
                            _ => None,
                        }
                    }).collect::<Vec<_>>()
                })
                .into_iter()
                .flatten()
                .collect();
            for &i in &gone {
                self.plans[i as usize] = None;
            }
            self.stale.extend(gone);
        }
        if self.stale.is_empty() {
            return;
        }
        let take = self.stale.len().min(PLANS_A_FRAME);
        let ids: Vec<u32> = self.stale.split_off(self.stale.len() - take);
        let (fields, sky) = (&self.fields, self.sky);
        let made: Vec<(u32, dft_sim::swarm::LegPlan)> = ids
            .par_chunk_map(ComputeTaskPool::get(), 512, |_, part| part.iter().filter_map(|&i| legs.get(i as usize).map(|l| (i, l.plan(fields, sky)))).collect::<Vec<_>>())
            .into_iter()
            .flatten()
            .collect();
        for (i, p) in made {
            if let Some(s) = self.plans.get_mut(i as usize) {
                *s = Some(p);
            }
        }
    }

    /// Where a drone is at game time t, its whole way.
    pub fn at(&self, leg: &Leg, t: f64) -> (f64, f64) {
        leg.drawn_at(t, &self.fields, self.sky)
    }

    /// The same for drone `i`, by its plan if worked out.
    pub fn at_i(&self, i: usize, leg: &Leg, t: f64) -> (f64, f64) {
        match self.plans.get(i).copied().flatten() {
            Some(p) => leg.drawn_at_plan(t, &self.fields, self.sky, &p),
            None => leg.drawn_at(t, &self.fields, self.sky),
        }
    }

    /// Zoomed out (short flights straight; see `Leg::drawn_at_coarse`), by
    /// drone `i`'s plan if worked out.
    pub fn coarse_i(&self, i: usize, leg: &Leg, t: f64) -> (f64, f64) {
        match self.plans.get(i).copied().flatten() {
            Some(p) => leg.drawn_at_coarse_plan(t, &self.fields, self.sky, &p),
            None => leg.drawn_at_coarse(t, &self.fields, self.sky),
        }
    }

    /// The highest ground's radius (drops start above it).
    pub fn sky_r(&self) -> f64 {
        self.sky
    }

    /// Where it charts the fog far from the screen (see `Leg::charted_at`).
    pub fn charted(&self, leg: &Leg, t: f64) -> (f64, f64) {
        leg.charted_at(t, self.sky)
    }
}

/// Take a mesh's position list to refill (keeping its memory).
fn take_positions(mesh: &mut Mesh) -> Vec<[f32; 3]> {
    match mesh.remove_attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    }
}

/// Take a mesh's colour list to refill (keeping its memory: lists made new
/// each frame spent their time having the system hand over fresh, zeroed
/// memory, as the flying rock's did; 28 Nov).
fn take_colours(mesh: &mut Mesh) -> Vec<[f32; 4]> {
    match mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    }
}

/// The screen cut into cells a drone across, for drones too small to see
/// apart: each cell holds a bit per kind of drone in it.
#[derive(Default)]
struct Grid {
    cells: Vec<AtomicU8>,
}

#[allow(clippy::too_many_arguments)]
fn draw(
    meshes_r: Res<Meshes>,
    mut meshes: ResMut<Assets<Mesh>>,
    view: Res<View>,
    run: Option<Res<crate::Run>>,
    mut fleet: ResMut<Fleet>,
    mut perf: ResMut<crate::log::Perf>,
    mut grid: Local<Grid>,
    body: Res<crate::Body>,
    mut shown: Local<Vec<(dft_sim::swarm::Boom, f64, bool)>>,
    mut vl: Local<(Vec<(dft_sim::swarm::Vent, bool)>, Vec<dft_sim::swarm::Lift>)>,
    mut surges: Local<Vec<dft_sim::swarm::Surge>>,
    time: Res<Time<Real>>,
    swarm: Res<crate::swarmview::SwarmNow>,
    lights: Res<crate::lights::Lights>,
    mut mem: Local<DrawMem>,
    mut rect_frame: ResMut<crate::rects::Frame>,
) {
    // (Domes bursting, and craters beginning to be lifted out.)
    let (vents, lifts) = &mut *vl;
    let mem = &mut *mem;
    let flora = &mut mem.flora;
    let t0 = std::time::Instant::now();
    let Some(run) = run else { return };
    // Take what changed, and the moment to draw.
    let shape = swarm.0;
    // Zoomed out this far, each flock is drawn as one mark (see ICON_MPP).
    let icons = view.mpp >= ICON_MPP;
    let mut cuts: Vec<(u32, (f64, f64))> = Vec::new();
    // Blocks drawn (cutters' and haulers' detail included; performance
    // critic, 13 Dec: the block-drawn machines weren't counted).
    let mut det_quads = 0usize;
    let mut dp = DrawProf::start();
    // (The cutters' news is taken out of the outbox here and gone through
    // once the outbox is let go: gone through under its lock, a sector come
    // near with tens of thousands of trips held the simulation's publish
    // and the frame both.)
    let mut flow_news = None;
    let t_out = std::time::Instant::now();
    let (now, haulers, mut units, new_booms, recent, heights, flocks, hauler_kg) = {
        let mut out = run.0.out.lock();
        if let Some(v) = out.leg_full.take() {
            fleet.legs = v;
            mem.catch.clear();
            let n = fleet.legs.len();
            fleet.paths.all_changed(n);
        }
        // Machines a blast's air blast throws (a later throw of the same
        // one replaces an earlier).
        for p in std::mem::take(&mut out.pushes) {
            if mem.blown.len() < 300_000 {
                mem.blown.insert((p.kind, p.id), Blown::from(&p));
            }
        }
        let (trips, clouds, moves) = (std::mem::take(&mut out.slot_trips), out.slot_clouds.take(), std::mem::take(&mut out.slot_moves));
        if !trips.is_empty() || clouds.is_some() || !moves.is_empty() {
            flow_news = Some((trips, clouds, moves));
        }
        let changes = std::mem::take(&mut out.leg_changes);
        for (i, leg) in changes {
            let i = i as usize;
            if i >= fleet.legs.len() {
                fleet.legs.resize(i + 1, Leg { from: (0.0, 0.0), to: (0.0, 0.0), t0: 0.0, speed: 0.0, state: Leg::GONE, cloud: 0, flock: Leg::NO_FLOCK });
            }
            // Where it was last drawn, against where its new path has it:
            // it flies the difference rather than jumping.
            let old = fleet.legs[i];
            let id = i as u32;
            // The same trip sent again (its start moved with a sinking
            // drop-off point, or another flag): it keeps flying back as it was.
            // (Each re-send started its catch-up afresh, so it never closed:
            // cutters reached their cells drawn up to 30 m off; 13 Dec.)
            let same_trip = old.state == leg.state && old.to == leg.to && old.t0 == leg.t0;
            if same_trip {
                fleet.legs[i] = leg;
                fleet.paths.changed(i);
                continue;
            }
            // A drone that was flying out has reached its cell and cut it:
            // the bite gets its chips (drawn below, where the ground is read).
            let arrived = old.state == 1 && (leg.state == 1 || leg.state == 2) && ((leg.from.0 - old.to.0).powi(2) + (leg.from.1 - old.to.1).powi(2)).sqrt() < 1.5 && fleet.prev_clock.is_some_and(|tc| {
                let p = fleet.paths.at(&old, tc);
                let off = mem.catch.get(&id).map_or((0.0, 0.0), |c| c.at(tc));
                (p.0 + off.0 - old.to.0).powi(2) + (p.1 + off.1 - old.to.1).powi(2) < 9.0
            });
            if arrived && !icons && cuts.len() < 4000 {
                cuts.push((id, old.to));
            }
            if old.state == 1 && !icons {
                if cut_dbg() {
                    if let Some(tc) = fleet.prev_clock {
                        let p = fleet.paths.at(&old, tc);
                        let off = mem.catch.get(&id).map_or((0.0, 0.0), |c| c.at(tc));
                        let d = ((p.0 + off.0 - old.to.0).powi(2) + (p.1 + off.1 - old.to.1).powi(2)).sqrt();
                        let cont = ((leg.from.0 - old.to.0).powi(2) + (leg.from.1 - old.to.1).powi(2)).sqrt() < 1.5;
                        let k = if d < 2.0 { 0 } else if d < 10.0 { 1 } else { 2 };
                        let s = match leg.state { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => 4 };
                        mem.cut_stats[s][k][cont as usize] += 1;
                        // How far the drawing runs behind the change.
                        let lag = leg.t0 - tc;
                        let li = if lag < 0.0 { 0 } else if lag < 0.1 { 1 } else if lag < 0.3 { 2 } else if lag < 1.0 { 3 } else { 4 };
                        if leg.state <= 2 {
                            mem.cut_lag[li][k] += 1;
                        }
                    }
                }
            }
            match fleet.prev_clock {
                // (Zoomed out to flock marks, no drone is drawn: none flies back.)
                Some(tc) if !icons && old.state <= 2 && leg.state <= 2 => {
                    let was = fleet.paths.at(&old, tc);
                    let off = mem.catch.get(&id).map_or((0.0, 0.0), |c| c.at(tc));
                    let now = fleet.paths.at(&leg, tc);
                    let d = (was.0 + off.0 - now.0, was.1 + off.1 - now.1);
                    // (Closed by the time it reaches its cell, however far:
                    // the cut happens then, and must happen with it there.)
                    let left = (d.0 * d.0 + d.1 * d.1).sqrt();
                    let straight = ((leg.to.0 - leg.from.0).powi(2) + (leg.to.1 - leg.from.1).powi(2)).sqrt();
                    let arrive = if leg.speed > 0.0 { leg.t0 + straight / leg.speed - tc } else { 0.0 };
                    // (Flying out or home, it closes by the time it arrives,
                    // never faster than three times flight speed; waiting,
                    // it drifts over at flight speed. Benjamin, 13 Dec:
                    // "cutters zipping around at very fast speeds".)
                    let base = leg.speed.max(10.0);
                    let speed = if leg.state == 1 || leg.state == 2 { (left / arrive.max(0.3)).clamp(base, 3.0 * base) } else { base };
                    let c = Catch { off: d, t0: tc, speed };
                    // Moved to another flock (a far jump, not a drop-off
                    // point sliding under a waiting cutter): a stand-in flies
                    // into a hauler where it was, and it turns up where it is.
                    let was_flock = mem.flock_of.get(i).copied().unwrap_or(Leg::NO_FLOCK);
                    let other_flock = leg.flock != Leg::NO_FLOCK && was_flock != Leg::NO_FLOCK && leg.flock != was_flock;
                    // (Any far jump but a waiting cutter's drop-off point
                    // sliding: a stand-in, never a cutter zipping across.)
                    let moved = left > JUMP_M && !(old.state == 0 && leg.state == 0);
                    if moved {
                        if mem.ghosts.len() < 3000 {
                            mem.ghosts.push(Ghost { id: id as u64, from: (was.0 + off.0, was.1 + off.1), to: None, dest: now, t0: tc, courier: other_flock });
                        }
                        mem.catch.remove(&id);
                        fleet.legs[i] = leg;
                        fleet.paths.changed(i);
                        remember_flock(&mut mem.flock_of, i, &leg);
                        continue;
                    }
                    if c.left() > 1.0 && c.left() < Catch::MAX_M {
                        mem.catch.insert(id, c);
                    } else {
                        mem.catch.remove(&id);
                    }
                }
                _ => {
                    mem.catch.remove(&id);
                }
            }
            fleet.legs[i] = leg;
            fleet.paths.changed(i);
            remember_flock(&mut mem.flock_of, i, &leg);
        }
        let t = fleet.clock;
        if out.fields_version != fleet.paths.version || fleet.paths.sky == 0.0 {
            fleet.paths.set(out.fields_version, out.fields.clone(), body.0.max_radius);
        }
        {
            let Fleet { paths, legs, .. } = &mut *fleet;
            paths.work(legs);
        }
        (t, out.haulers.clone(), (out.units.clone(), out.animals.clone(), out.rigs.clone(), out.tiers, out.steam.clone()), std::mem::take(&mut out.booms), out.stats.recent_mix.clone(), out.heights.as_ref().map(|h| h.1.clone()), if icons { out.hubs.clone() } else { Vec::new() }, (out.stats.hauler_capacity_kg, out.stats.hauler_cargo_per_tier))
    };
    let ms_out = t_out.elapsed().as_secs_f64() * 1000.0;
    let t_take = std::time::Instant::now();
    let news_n = flow_news.as_ref().map_or((0, 0), |n| (n.0.len(), n.1.as_ref().map_or(0, |c| c.len())));
    match flow_news {
        Some((trips, clouds, moves)) => fleet.flow.take(trips, clouds, moves, shape.exists().then_some(shape)),
        None => fleet.flow.take(Vec::new(), None, Vec::new(), None),
    }
    let ms_take = t_take.elapsed().as_secs_f64() * 1000.0;
    // (DFT_DRAWPROF: any frame whose outbox or news took over 4 ms, said.)
    if dft_sim::flag!("DFT_DRAWPROF") && ms_out + ms_take > 4.0 {
        eprintln!("flowslow: the outbox {ms_out:.1} ms, the cutters' news {ms_take:.1} ms ({} trips, {} clouds)", news_n.0, news_n.1);
    }
    if cut_dbg() && now - mem.cut_stats_t > 10.0 {
        mem.cut_stats_t = now;
        // Where cutters are bound: points with a hauler there, on its way,
        // or none at all (counted over every drone, now).
        let key = |p: (f64, f64)| (p.0.round() as i64, p.1.round() as i64);
        let mut at: std::collections::HashSet<(i64, i64)> = Default::default();
        let mut coming: std::collections::HashSet<(i64, i64)> = Default::default();
        for hl in &haulers {
            match hl.state {
                dft_sim::swarm::HaulerState::Working => {
                    at.insert(key(hl.to));
                }
                dft_sim::swarm::HaulerState::Returning => {
                    coming.insert(key(hl.to));
                }
                _ => {}
            }
        }
        let sky = fleet.paths.sky_r();
        let mut c = [0u64; 6];
        for leg in &fleet.legs {
            let k = key(leg.to);
            let slot = if at.contains(&k) { 0 } else if coming.contains(&k) { 1 } else { 2 };
            match leg.state {
                2 if leg.from.0 * leg.from.0 + leg.from.1 * leg.from.1 <= sky * sky => c[slot] += 1,
                0 => c[3 + slot] += 1,
                _ => {}
            }
        }
        eprintln!("bound t {now:.0}: flying home to a point with a hauler {} / one on its way {} / none {}; waiting at one with a hauler {} / on its way {} / none {}", c[0], c[1], c[2], c[3], c[4], c[5]);
        eprintln!("cutdbg t {now:.0} [new state][near<2,<10,far][cont]: {:?} lag[<0,<.1,<.3,<1,more][near,mid,far]: {:?} stand-ins {} couriers {} | drawn over 60 m/s: {} of {} drone-frames, fastest {:.0} m/s; fast two frames running [waiting, out, home, drop]: {:?}", mem.cut_stats, mem.cut_lag, mem.ghosts.len(), mem.couriers.len(), mem.speed_stats.0, mem.speed_stats.1, mem.speed_stats.2, mem.speed_kinds);
    }
    dp.mark(0);
    let lc = lights.rgb();
    let v = *view;
    crate::machines::set_px_origin(&crate::machines::Screen::from(&v));
    // A cutter is about a metre (machines.rs, its cells a quarter metre):
    // its blocks are drawn while it is two pixels or more across; zoomed out
    // further, each drone is a mark (MIN_PX), approximated by screen cells.
    // (On a zoom band with a buffer, cull.rs: changing over only 6% past 0.6 m a pixel, so a
    // zoom resting on it doesn't flicker between bodies and marks.)
    let tiny = !CUTTER_SHAPES.lock().unwrap().fine(v.mpp);
    let gpx = MIN_PX;
    let real_half = (0.7 / v.mpp) as f32;
    let half = if tiny { gpx / 2.0 } else { real_half };
    // What may show (cull.rs, the one rule for every craft): the window with a margin of
    // cull::EDGE_PX at this zoom, and a drone's own reach (its body and tendrils, or its mark)
    // round its middle on top.
    let cull = crate::cull::Cull::new(&v);
    let (l, b, r, t) = cull.seen.pad((2.0 * half as f64 * v.mpp).max(CUTTER_REACH_M)).ltrb_tuple();
    let pool = ComputeTaskPool::get();
    let chunk = 16384;
    let sky = fleet.paths.sky_r();
    let audit = crate::flowaudit::on();
    let empty_was = mem.empty_meshes;
    let mut lists: [Vec<[f32; 3]>; 6] = std::array::from_fn(|i| if empty_was & (1 << i) != 0 { Vec::new() } else { meshes.get_mut(&meshes_r.kinds[i]).map(|mut mm| take_positions(&mut *mm)).unwrap_or_default() });
    let shape = &shape;
    // (Drones done flying back onto their paths are on them again; so are
    // machines thrown by a blast, and none is thrown from before the clock
    // went back, a save loaded.)
    mem.catch.retain(|_, c| !c.done(now));
    let clock_back = fleet.prev_clock.is_some_and(|p| now < p - 1.0);
    mem.blown.retain(|_, b| !clock_back && !b.done(now));
    let catch = &mem.catch;
    let blown = &mem.blown;
    // Haulers drifting after a moved drop-off point: cutters flying home to
    // it home in on the hauler where it is drawn, and those waiting there
    // move with it (Benjamin, 13 Dec: haulers as the cutters' endpoints).
    // Keyed by the point (the leg's end), the hauler's offset from it now.
    let drift: std::collections::HashMap<(i64, i64), (f64, f64)> = haulers
        .iter()
        .filter(|hl| hl.state == dft_sim::swarm::HaulerState::Working && hl.t1 > hl.t0 && now < hl.t1)
        .map(|hl| {
            let p = hl.at(now);
            ((hl.to.0.round() as i64, hl.to.1.round() as i64), (p.0 - hl.to.0, p.1 - hl.to.1))
        })
        .collect();
    let drift = &drift;
    let follow = |leg: &Leg, p: (f64, f64)| -> (f64, f64) {
        if drift.is_empty() || !(leg.state == 0 || leg.state == 2) {
            return p;
        }
        let Some(&(dx, dy)) = drift.get(&(leg.to.0.round() as i64, leg.to.1.round() as i64)) else { return p };
        let w = if leg.state == 0 {
            1.0
        } else {
            let straight = (leg.to.0 - leg.from.0).hypot(leg.to.1 - leg.from.1).max(1e-6);
            let k = ((now - leg.t0) * leg.speed / straight).clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        (p.0 + dx * w, p.1 + dy * w)
    };
    let follow = &follow;
    let caught = |id: usize, p: (f64, f64)| -> (f64, f64) {
        let p = match (blown.is_empty(), blown.get(&(0, id as u32))) {
            (false, Some(b)) => {
                let o = b.at(now);
                (p.0 + o.0, p.1 + o.1)
            }
            _ => p,
        };
        if catch.is_empty() {
            return p;
        }
        match catch.get(&(id as u32)) {
            Some(c) => {
                let o = c.at(now);
                (p.0 + o.0, p.1 + o.1)
            }
            None => p,
        }
    };
    let caught = &caught;
    if icons {
        // Each flock as one mark at its landing point, bigger the more
        // drones call it home (by the square root, so a big flock doesn't
        // swamp the view). No drone is looked at: with hundreds of
        // thousands, placing each one's mark took most of a frame, and none
        // could be told apart this far out anyway.
        // (Its flocks and far sectors are drawn by the far view: farview.rs.)
        let _ = &flocks;
    } else if tiny {
        let real_t_mid = time.elapsed_secs_f64();
        // Approximate: mark the cells, then draw each marked cell once.
        let (gw, gh) = ((v.w as f32 / gpx).ceil() as usize + 2, (v.h as f32 / gpx).ceil() as usize + 2);
        if grid.cells.len() != gw * gh {
            grid.cells = (0..gw * gh).map(|_| AtomicU8::new(0)).collect();
        } else {
            for c in &grid.cells {
                c.store(0, Relaxed);
            }
        }
        let cells = &grid.cells;
        let paths = &fleet.paths;
        fleet.legs.par_chunk_map(pool, chunk, |ci, legs| {
            for (j, leg) in legs.iter().enumerate() {
                if leg.state > 2 {
                    continue;
                }
                let i = ci * chunk + j;
                let streamed = leg.state == 2 && leg.speed > FAST_DROP_MPS && leg.from.0 * leg.from.0 + leg.from.1 * leg.from.1 > sky * sky;
                // (Up to 4 m a pixel, along the same way and in the same
                // weave as close in, so a stream keeps its shape as the
                // camera comes in; further out, short flights straight.)
                let (x, y) = if streamed {
                    match stream_at(leg, i as u64, now) {
                        Some(q) => q,
                        None => continue,
                    }
                } else if v.mpp <= 4.0 {
                    let (x, y) = caught(i, follow(leg, paths.at_i(i, leg, now)));
                    let (ox, oy) = swirl(leg, i as u64, now, real_t_mid, x, y);
                    (x + ox, y + oy)
                } else {
                    caught(i, paths.coarse_i(i, leg, now))
                };
                if x < l || x > r || y < b || y > t {
                    continue;
                }
                if audit {
                    crate::flowaudit::note(i as u32, x, y);
                }
                let p = v.to_screen(x, y);
                let gx = ((p.x + v.w as f32 / 2.0) / gpx).floor() as isize + 1;
                let gy = ((p.y + v.h as f32 / 2.0) / gpx).floor() as isize + 1;
                if gx < 0 || gy < 0 || gx as usize >= gw || gy as usize >= gh {
                    continue;
                }
                // (Read first: most cells are already marked, and writing
                // the same few cells from every core at once is slow.)
                let cell = &cells[gy as usize * gw + gx as usize];
                let inside = shape.inside(x, y, 2.0) as u8;
                let bit = 1u8 << (leg.state + 3 * inside);
                if cell.load(Relaxed) & bit == 0 {
                    cell.fetch_or(bit, Relaxed);
                }
            }
        });
        for gy in 0..gh {
            for gx in 0..gw {
                let bits = cells[gy * gw + gx].load(Relaxed);
                if bits == 0 {
                    continue;
                }
                let x = (gx as f32 - 1.0 + 0.5) * gpx - v.w as f32 / 2.0;
                let y = (gy as f32 - 1.0 + 0.5) * gpx - v.h as f32 / 2.0;
                for (k, list) in lists.iter_mut().enumerate() {
                    if bits & (1u8 << k) != 0 {
                        square(list, x, y, half);
                    }
                }
            }
        }
    } else {
        // Close enough to see each drone: draw each where it is, moving as
        // part of a swirling cloud (see `swirl`).
        let real_t = time.elapsed_secs_f64();
        let paths = &fleet.paths;
        let designs = crate::machines::cutters(body.0.spec.seed);
        let designs = &designs;
        let recent = &recent;
        let cut_col = &mem.cut_col;
        // 1: where each drone that may show is, on its leg and in its swirl.
        let seen: Vec<Seen> = fleet
            .legs
            .par_chunk_map(pool, chunk, |ci, legs| {
                let mut v = Vec::new();
                for (j, leg) in legs.iter().enumerate() {
                    if leg.state > 2 {
                        continue;
                    }
                    // (Far outside the window either end: it can't show.)
                    let off = |p: (f64, f64)| p.0 < l - 400.0 || p.0 > r + 400.0 || p.1 < b - 400.0 || p.1 > t + 400.0;
                    if off(leg.from) && off(leg.to) {
                        continue;
                    }
                    let id = (ci * chunk + j) as u64;
                    // A long drop from a far mother swarm would be drawn far
                    // faster than a cutter flies: it isn't drawn on the way,
                    // and turns up in its flock's cloud when it lands (a
                    // shortcut the eye can't see; Benjamin, 13 Dec).
                    let (x, y) = if leg.state == 2 && leg.speed > FAST_DROP_MPS && leg.from.0 * leg.from.0 + leg.from.1 * leg.from.1 > sky * sky {
                        match stream_at(leg, id, now) {
                            Some(q) => q,
                            None => continue,
                        }
                    } else {
                        let (x, y) = caught(id as usize, follow(leg, paths.at_i(id as usize, leg, now)));
                        let (ox, oy) = swirl(leg, id, now, real_t, x, y);
                        (x + ox, y + oy)
                    };
                    // (Formation pulls are at most FORM_MAX_M.)
                    if x < l - FORM_MAX_M || x > r + FORM_MAX_M || y < b - FORM_MAX_M || y > t + FORM_MAX_M {
                        continue;
                    }
                    let (dx, dy) = (leg.to.0 - leg.from.0, leg.to.1 - leg.from.1);
                    let dl = (dx * dx + dy * dy).sqrt().max(1e-9);
                    v.push(Seen { id: id as u32, x, y, state: leg.state, env: flight_env(leg, now) as f32, dir: ((dx / dl) as f32, (dy / dl) as f32), flock: flock_key(leg) });
                }
                v
            })
            .into_iter()
            .flatten()
            .collect();
        // 2: drones in flight close together pull into formation (see
        // `formation`).
        let pulls = formation(&seen, pool, real_t, &mut mem.shoves);
        // (DFT_CUTDBG: how many drawn drones move faster than three times
        // flight speed from one frame to the next, game time.)
        if cut_dbg() {
            let dt = now - mem.speed_t;
            if dt > 0.0 && dt < 0.5 {
                let mut fast = 0u64;
                let mut most = 0.0f64;
                for (k, d) in seen.iter().enumerate() {
                    let (px, py) = pulls.get(k).copied().unwrap_or((0.0, 0.0));
                    let p = (d.x + px, d.y + py);
                    if let Some(q) = mem.speed_last.get(&d.id) {
                        let v = (p.0 - q.0).hypot(p.1 - q.1) / dt;
                        if v > 60.0 {
                            fast += 1;
                            let leg = fleet.legs.get(d.id as usize);
                            let kind = match leg {
                                Some(l) if l.state == 2 && (l.from.0 * l.from.0 + l.from.1 * l.from.1).sqrt() > fleet.paths.sky_r() => 3,
                                Some(l) => l.state.min(2) as usize,
                                None => 0,
                            };
                            // (Two frames running: flying fast, not one jump.)
                            if mem.speed_fast_prev.contains(&d.id) {
                                mem.speed_kinds[kind] += 1;
                            }
                            mem.speed_fast_now.insert(d.id);
                        }
                        most = most.max(v);
                    }
                }
                mem.speed_stats.0 += fast;
                mem.speed_stats.1 += seen.len() as u64;
                mem.speed_stats.2 = mem.speed_stats.2.max(most);
            }
            mem.speed_fast_prev = std::mem::take(&mut mem.speed_fast_now);
            mem.speed_last.clear();
            for (k, d) in seen.iter().enumerate() {
                let (px, py) = pulls.get(k).copied().unwrap_or((0.0, 0.0));
                mem.speed_last.insert(d.id, (d.x + px, d.y + py));
            }
            mem.speed_t = now;
        }
        // 3: drawn.
        let parts = seen.par_chunk_map(pool, chunk, |ci, part| {
            let out: [Vec<[f32; 3]>; 6] = Default::default();
            let mut det: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 2] = Default::default();
            let mut lamps: Vec<(f64, f64)> = Vec::new();
            for (j, d) in part.iter().enumerate() {
                let (px, py) = pulls.get(ci * chunk + j).copied().unwrap_or((0.0, 0.0));
                let (x, y) = (d.x + px, d.y + py);
                if x < l || x > r || y < b || y > t {
                    continue;
                }
                if audit {
                    crate::flowaudit::note(d.id, x, y);
                }
                let p = v.to_screen(x, y);
                let inside = shape.inside(x, y, 2.0) as usize;
                let (dp, dc) = &mut det[inside];
                // Its cargo cell, flying home: the colour of what it cut, or
                // of what its swarm has been bringing up.
                let cargo = if d.state == 2 { Some(cut_col.get(&d.id).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).unwrap_or_else(|| recent_pick(recent, d.id as u64))) } else { None };
                let lamp = crate::lights::Lights::pulse(real_t, y.atan2(x));
                crate::machines::draw_cutter(designs, &crate::machines::Screen::from(&v), p, d.id as u64, d.dir, d.state, lc, lamp, cargo, dp, dc);
                if d.state != 0 && lamps.len() < 64 {
                    lamps.push((x, y));
                }
            }
            (out, det, lamps)
        });
        let mut dets: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 2] = std::array::from_fn(|i| if empty_was & (1 << (6 + i)) != 0 { Default::default() } else { meshes.get_mut(&meshes_r.detail[i]).map(|mut mm| (take_positions(&mut *mm), take_colours(&mut *mm))).unwrap_or_default() });
        // Each eye lights the cutter round it (the mockup's emit: reach 3 m),
        // up to a few thousand in view.
        let mut lit = 0;
        for (part, det, lamps) in parts {
            for &(x, y) in &lamps {
                if lit < 3000 {
                    crate::fx::emit(x, y, 3.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.3);
                    lit += 1;
                }
            }
            for k in 0..6 {
                lists[k].extend_from_slice(&part[k]);
            }
            for i in 0..2 {
                dets[i].0.extend_from_slice(&det[i].0);
                dets[i].1.extend_from_slice(&det[i].1);
            }
        }
        for (i, (mut p, mut c)) in dets.into_iter().enumerate() {
            det_quads += p.len() / 6;
            if p.is_empty() {
                if mem.empty_meshes & (1 << (6 + i)) != 0 {
                    continue;
                }
                mem.empty_meshes |= 1 << (6 + i);
                p.extend_from_slice(&[[0.0; 3]; 3]);
                c.extend_from_slice(&[[0.0; 4]; 3]);
            } else {
                mem.empty_meshes &= !(1 << (6 + i));
            }
            if let Some(mut mm) = meshes.get_mut(&meshes_r.detail[i]) {
                mm.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
                mm.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
            }
        }
    }
    if tiny || icons {
        // (No shapes drawn this frame.)
        for i in 0..2 {
            if mem.empty_meshes & (1 << (6 + i)) != 0 {
                continue;
            }
            mem.empty_meshes |= 1 << (6 + i);
            if let Some(mut mm) = meshes.get_mut(&meshes_r.detail[i]) {
                mm.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
                mm.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
            }
        }
    }
    // Cutters as slots (flock flow v2, flockflow.rs): one motion at every
    // zoom. Each is placed by its trip, its flock's streamline and its own
    // small offset; drawn as its shape while that is two pixels or more
    // across, as a steady mark of machine metal when smaller (one mark a
    // slot, so nothing flickers as the swarm flows; art critic, 14 Dec).
    {
        let real_t = time.elapsed_secs_f64();
        let hauler_at: Vec<(f64, f64)> = haulers.iter().map(|hl| hl.at(now)).collect();
        let blown_slot = |id: u32| blown.get(&(4, id)).map_or((0.0, 0.0), |b| b.at(now));
        let blown_cloud = |h: u32| blown.get(&(5, h)).map_or((0.0, 0.0), |b| b.at(now));
        // (The flow is taken out while it works: it reads the fleet's fields.)
        let mut flow = std::mem::take(&mut fleet.flow);
        // (The highest ground in a direction, from the ring the simulation
        // sends; none yet: no ground to clear.)
        let ring = heights.clone();
        let ground_r = move |a: f64| -> f64 {
            match &ring {
                Some(h) if !h.is_empty() => {
                    let n = h.len();
                    let tt = a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * n as f64;
                    let i = tt.floor() as usize % n;
                    let f = tt - tt.floor();
                    h[i] as f64 * (1.0 - f) + h[(i + 1) % n] as f64 * f
                }
                _ => 0.0,
            }
        };
        let fr = crate::flockflow::Frame {
            now,
            real_dt: time.delta_secs_f64(),
            bounds: v.bounds(),
            cull,
            band: shape.exists().then_some(*shape),
            fields: &fleet.paths.fields,
            haulers: &hauler_at,
            blown_slot: &blown_slot,
            blown_cloud: &blown_cloud,
            // (Fewer zoomed far out, where a mark covers many metres and
            // most would only be drawn over one another: at the whole body
            // 40,000 took 14 to 17 ms a frame.)
            // (And none once the far view has taken over, farview.rs: from
            // 2.5 to 5 m a pixel the marks thin out as its crust comes in.)
            budget: crate::tune::screen("flow_budget", 40_000.0) * (2.0 / v.mpp).clamp(0.25, 1.0) * (1.0 - ((v.mpp - 2.5) / 2.5).clamp(0.0, 1.0)),
            ground: &ground_r,
            chips: v.mpp <= 2.0,
        };
        let t_place = std::time::Instant::now();
        let drawn = flow.place(&fr, pool, &mut cuts);
        crate::rigs::cutter_marks(units.3[dft_sim::swarm::Hull::Cutter.index()], &drawn, [l, b, r, t]);
        flow.note_movers(&drawn, now, crate::smoke::MOVERS_MOST);
        let ms_place = t_place.elapsed().as_secs_f64() * 1000.0;
        let t_paint = std::time::Instant::now();
        // Slots lost whose moment has come: a flash and a spray of sparks
        // where each went, hotter for one that melted (its light lasts
        // DEATH_LIGHT_S on fire's steps; art critic, 13 Dec).
        {
            let (l2, b2, r2, t2) = (l - 20.0, b - 20.0, r + 20.0, t + 20.0);
            const DEATH_LIGHT_S: f64 = 0.6;
            let before = fleet.prev_clock.unwrap_or(now);
            flow.deaths.retain(|&(p, at, heat)| {
                if now < at {
                    return now > at - 30.0;
                }
                let age = now - at;
                if age > DEATH_LIGHT_S {
                    return false;
                }
                if !icons && p.0 > l2 && p.0 < r2 && p.1 > b2 && p.1 < t2 {
                    let q = (age / DEATH_LIGHT_S) * 0.6 + if heat >= 1.0 { 0.15 } else { 0.0 };
                    let f = crate::look::FIRE.at(q);
                    let c = [f[0] * 255.0, f[1] * 255.0, f[2] * 255.0];
                    if before < at {
                        crate::fx::spark(p.0, p.1, 10, c, 18.0);
                    }
                    let k = crate::look::envelope(age, DEATH_LIGHT_S, 0.02, 0.45);
                    crate::fx::emit(p.0, p.1, 6.0, c, (0.8 * k) as f32);
                }
                true
            });
        }
        fleet.flow = flow;
        let shapes = !tiny;
        let designs = crate::machines::cutters(body.0.spec.seed);
        let designs = &designs;
        let recent = &recent;
        let cut_col = &mem.cut_col;
        let scr = crate::machines::Screen::from(&v);
        let scr = &scr;
        // A mark: a cutter's own size, never under MARK_PX (as the marks
        // always were), on whole pixels.
        let mark_px = ((1.4 / v.mpp) as f32).max(crate::tune::screen("flow_mark_px", 2.0) as f32).round().max(1.0);
        let (fx0, fy0) = ((v.w as f32 * 0.5).fract(), (v.h as f32 * 0.5).fract());
        // Tendril cells: a cutter's own cell size, whole pixels (none once
        // a cell is under a pixel).
        let tendrils = crate::tune::screen("flow_tendrils", 3.0) as usize;
        let tcell = (crate::machines::cutter_cell_m() / v.mpp as f32).round();
        let show_t = fleet.flow.show_t();
        let inside_tint = Color::srgb(0.4, 0.4, 0.4).to_linear().red;
        let parts = drawn.par_chunk_map(pool, 1024, |_, part| {
            let mut det: [(Vec<[f32; 3]>, Vec<[f32; 4]>); 2] = Default::default();
            let mut lamps: Vec<(f64, f64)> = Vec::new();
            let mut notes: Vec<(u32, f64, f64)> = Vec::new();
            for d in part {
                let (x, y) = (d.x, d.y);
                if x < l || x > r || y < b || y > t {
                    continue;
                }
                if audit && !d.dropping && crate::flowaudit::watched(d.id) {
                    notes.push((d.id, x, y));
                }
                let p = v.to_screen(x, y);
                let inside = shape.inside(x, y, 2.0) as usize;
                let (dp, dc) = &mut det[inside];
                // Hot from its cuts: its eye runs from the swarm's colour
                // toward a hot orange-red, brighter.
                let lamp = crate::lights::Lights::glimmer(real_t, d.id as u64);
                let (lc_d, lamp_d) = if d.heat > 0.0 {
                    let k = d.heat.min(1.0);
                    ([lc[0] + (1.0 - lc[0]) * k, lc[1] + (0.35 - lc[1]) * k, lc[2] + (0.1 - lc[2]) * k], lamp.max(0.6 + 0.4 * k))
                } else {
                    (lc, lamp)
                };
                if shapes {
                    let cargo = if d.state == 2 { Some(cut_col.get(&d.id).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).unwrap_or_else(|| recent_pick(recent, d.id as u64))) } else { None };
                    // (Its heading comes in sixteenths, each step kept until
                    // it is well past it: flockflow.rs `steady`.)
                    let a = d.dir.1.atan2(d.dir.0);
                    // Its tendrils (Benjamin, 14 Dec: the Matrix's "squids"):
                    // two thin trails of sinew streaming behind it in
                    // flight, each bend a beat behind the one before, and
                    // reaching for the rock while it cuts. Under the body.
                    if tendrils > 0 && tcell >= 1.0 {
                        let (hx, hy) = if d.cutting { (-a.cos(), -a.sin()) } else { (a.cos(), a.sin()) };
                        let ph = show_t as f32 * if d.cutting { 9.0 } else { 5.0 } + (d.id % 97) as f32;
                        for side in [-1.0f32, 1.0] {
                            for j in 0..tendrils {
                                let back = (0.55 + 0.3 * j as f32) / v.mpp as f32;
                                let sway = (0.22 * side + 0.16 * (ph - 0.9 * j as f32 + side).sin() * (1.0 + 0.4 * j as f32)) / v.mpp as f32;
                                let (tx, ty) = (p.x - hx * back - hy * sway, p.y - hy * back + hx * sway);
                                let ax = (tx - 0.5 * tcell - fx0).round() + fx0;
                                let ay = (ty - 0.5 * tcell - fy0).round() + fy0;
                                let g = 0.3 + 0.2 * j as f32;
                                let c = crate::machines::lin(crate::machines::Metal::Sinew.rgb(g));
                                dp.extend_from_slice(&[[ax, ay, 0.0], [ax + tcell, ay, 0.0], [ax + tcell, ay + tcell, 0.0], [ax, ay, 0.0], [ax + tcell, ay + tcell, 0.0], [ax, ay + tcell, 0.0]]);
                                dc.extend_from_slice(&[c; 6]);
                            }
                        }
                    }
                    crate::machines::draw_cutter(designs, scr, p, d.id as u64, (a.cos(), a.sin()), d.state, lc_d, lamp_d, cargo, dp, dc);
                    if d.state != 0 && lamps.len() < 64 {
                        lamps.push((x, y));
                    }
                } else {
                    // A steady mark of its hull's metal (each its own grime),
                    // with its eye on one in three that are out or coming home.
                    let g = (dft_sim::noise::hash(d.id as u64, 0, 0, 0x6417) % 1000) as f32 / 1000.0;
                    let m = if d.state == 0 { crate::machines::Metal::Strut } else { crate::machines::Metal::Bone };
                    let c = crate::machines::lin(m.rgb(g));
                    let ax = (p.x - 0.5 * mark_px - fx0).round() + fx0;
                    let ay = (p.y - 0.5 * mark_px - fy0).round() + fy0;
                    let (bx, by) = (ax + mark_px, ay + mark_px);
                    dp.extend_from_slice(&[[ax, ay, 0.0], [bx, ay, 0.0], [bx, by, 0.0], [ax, ay, 0.0], [bx, by, 0.0], [ax, by, 0.0]]);
                    dc.extend_from_slice(&[c; 6]);
                    if mark_px >= 2.0 && d.state != 0 {
                        let e = crate::machines::lin([lc_d[0] * lamp_d, lc_d[1] * lamp_d, lc_d[2] * lamp_d]);
                        let (ex, ey) = (if d.dir.0 >= 0.0 { bx - 1.0 } else { ax }, if d.dir.1 >= 0.0 { by - 1.0 } else { ay });
                        dp.extend_from_slice(&[[ex, ey, 0.0], [ex + 1.0, ey, 0.0], [ex + 1.0, ey + 1.0, 0.0], [ex, ey, 0.0], [ex + 1.0, ey + 1.0, 0.0], [ex, ey + 1.0, 0.0]]);
                        dc.extend_from_slice(&[e; 6]);
                    }
                }
            }
            // To the card as 16-byte blocks (rects.rs), not meshes of six
            // corners a block (inside the mother swarm, dimmed as its
            // mesh's grey material dimmed it), made here on each helper.
            // (Tens of thousands of cutters seen close: the meshes were
            // copied and sent whole every frame; the code review of 14 Dec
            // 2026.)
            let recs = [crate::rects::blocks(&det[0].0, &det[0].1, 1.0, 0.5), crate::rects::blocks(&det[1].0, &det[1].1, inside_tint, 0.5)];
            (recs, lamps, notes)
        });
        let mut recs_all: [Vec<[u32; 4]>; 2] = Default::default();
        let mut lit = 0;
        for (det, lamps, notes) in parts {
            if audit {
                crate::flowaudit::note_all(&notes);
            }
            for &(x, y) in &lamps {
                if lit < 3000 {
                    crate::fx::emit(x, y, 3.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.3);
                    lit += 1;
                }
            }
            for i in 0..2 {
                det_quads += det[i].len();
                recs_all[i].extend_from_slice(&det[i]);
            }
        }
        rect_frame.1 = recs_all;
        if audit {
            crate::flowaudit::flow_stats(&fleet.flow.stats);
        }
        if dp.on {
            let ms_paint = t_paint.elapsed().as_secs_f64() * 1000.0;
            mem.flow_ms.0 += ms_place;
            mem.flow_ms.1 += ms_paint;
            if dft_sim::flag!("DFT_DRAWPROF") && ms_place + ms_paint > 6.0 {
                eprintln!("flowslow: placing {ms_place:.1} ms, painting {ms_paint:.1} ms ({} drawn, {:.2} m a pixel)", fleet.flow.stats.drawn, v.mpp);
            }
            if mem.prof.1 == 299 {
                let st = &fleet.flow.stats;
                eprintln!("flowprof: {} flocks in reach holding {} slots, {} drawn (share {:.2}), {:.2} m a pixel; placing {:.2} ms a frame, painting {:.2} (threads {})", st.flocks, st.slots, st.drawn, st.share, v.mpp, mem.flow_ms.0 / 300.0, mem.flow_ms.1 / 300.0, pool.thread_num());
eprintln!("flowmovers (this frame): {} slots given to the smoke as bodies moving through it", fleet.flow.movers.len());
                                eprintln!("flowrock (this frame): in rock / looked at: waiting {}/{}, flying out {}/{}, flying home {}/{}, between flocks {}/{}, dropping {}/{}", st.in_rock[0], st.looked[0], st.in_rock[1], st.looked[1], st.in_rock[2], st.looked[2], st.in_rock[3], st.looked[3], st.in_rock[4], st.looked[4]);
                mem.flow_ms = (0.0, 0.0);
            }
        }
    }
    dp.mark(1);
    if audit {
        // (Which method drew them: flock marks, marks straight, marks along
        // their ways, shapes.)
        let method = if icons { 3 } else if tiny && v.mpp > 4.0 { 2 } else if tiny { 1 } else { 0 };
        let mut at: Vec<(f64, f64)> = haulers.iter().map(|hl| hl.at(now)).collect();
        at.extend(haulers.iter().map(|hl| hl.to));
        at.extend(fleet.flow.clouds());
        crate::flowaudit::frame(now, time.elapsed_secs_f64(), v.mpp, v.bounds(), method, &at, sky);
    }
    let mut quads = det_quads;
    for (k, mut list) in lists.into_iter().enumerate() {
        quads += list.len() / 6;
        if list.is_empty() {
            if mem.empty_meshes & (1 << k) != 0 {
                continue;
            }
            mem.empty_meshes |= 1 << k;
            // (An empty mesh makes the renderer complain every frame.)
            list.extend_from_slice(&[[0.0; 3]; 3]);
        } else {
            mem.empty_meshes &= !(1 << k);
        }
        if let Some(mut mm) = meshes.get_mut(&meshes_r.kinds[k]) {
            mm.insert_attribute(Mesh::ATTRIBUTE_POSITION, list);
        }
    }
    // The haulers: block-built carriers (one-metre cells, as the ground),
    // upright to the body, their hold filling from the bottom with what
    // their flock has been cutting, in its own colours (see cargo.rs).
    let (mut pos_b, mut col_b) = meshes.get_mut(&meshes_r.hubs_back).map(|mut mm| (take_positions(&mut *mm), take_colours(&mut *mm))).unwrap_or_default();
    if let Some(mut mm) = meshes.get_mut(&meshes_r.hubs) {
        let mut pos = take_positions(&mut *mm);
        let mut col = take_colours(&mut mm);
        let real_t = time.elapsed_secs_f64();
        // A cell's size on screen (never under a pixel: a hauler stays
        // readable zoomed out).
        let cell_px = ((1.0 / v.mpp) as f32).max(0.25);
        let reach = HAULER_W as f64 * cell_px as f64 * v.mpp;
        // Where each is drawn: always floating high enough over the ground
        // that its tentacles never touch it, bobbing gently there.
        let ground = |a: f64| -> Option<f64> {
            let h = heights.as_ref()?;
            let n = h.len();
            if n == 0 {
                return None;
            }
            let tt = (a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * n as f64;
            let i = tt.floor() as usize % n;
            let f = tt - tt.floor();
            Some(h[i] as f64 * (1.0 - f) + h[(i + 1) % n] as f64 * f)
        };
        let near = reach + 60.0;
        let mut placed: Vec<(usize, f64, f64, f32)> = Vec::new();
        note_hauler_births(&haulers, now, shape);
        let painter = crate::swarmview::Painter::new(&v, real_t, lc, body.0.spec.seed);
        let mut members = 0usize;
        for (k, hl) in haulers.iter().enumerate() {
            let ((x, y), site) = hauler_drawn(hl, hl.at(now), now, shape);
            // (Being built: the swarm engulfing the place; the hauler shows once it is done.)
            if let Some(site) = site {
                if cull.sees(&crate::cull::Aabb::around(site.mid, HAULER_W as f64 * 2.0 + 300.0)) {
                    let (bp, bc) = (&mut pos_b, &mut col_b);
                    let (mut fp, mut fc) = (Vec::new(), Vec::new());
                    crate::builders::draw_site(&painter, shape, &site, (&mut fp, &mut fc), (bp, bc), &mut members);
                    pos.extend_from_slice(&fp);
                    col.extend_from_slice(&fc);
                }
                if site.t < site.build_s {
                    continue;
                }
            }
            // (Thrown by a blast's air blast, and flying back.)
            let (x, y) = match blown.get(&(1, hl.id)) {
                Some(bl) => {
                    let o = bl.at(now);
                    (x + o.0, y + o.1)
                }
                None => (x, y),
            };
            if !cull.sees(&hauler_box(hl, (x, y), near, shape)) {
                continue;
            }
            // A hauler moves the smoke it is in (Benjamin, 14 Dec: "haulers
            // are not interacting with smoke, everything should be"): as a
            // body 8 m across flying through it, and hovering, by the wash
            // of what holds it up, straight down.
            {
                let (p0, p1) = (hl.at(now - 0.05), hl.at(now));
                let vel = ((p1.0 - p0.0) / 0.05, (p1.1 - p0.1) / 0.05);
                let speed = vel.0.hypot(vel.1);
                let wake = crate::tune::spectacle(dft_sim::spectacle::Part::MoverWake);
                let rr = x.hypot(y).max(1.0);
                let (vel, speed) = if speed < 3.0 { ((-x / rr * 9.0, -y / rr * 9.0), 9.0) } else { (vel, speed.min(120.0)) };
                let rate = 0.5 * 64.0 * speed / 512.0 * wake * 4.0;
                crate::smoke::mover(crate::smoke::Mover { at: (x, y), r: 8.0, vel: (vel.0 as f32, vel.1 as f32), rate: rate as f32 });
            }
            let ext = settle(hl, now);
            let (mut x, mut y) = (x, y);
            // Waiting at its point: floating slowly up and down.
            if ext > 0.0 {
                let r0 = (x * x + y * y).sqrt().max(1.0);
                let f = 1.0 + ext as f64 * 1.6 * (real_t * 0.75 + hl.id as f64 * 1.37).sin() / r0;
                x *= f;
                y *= f;
            }
            let rr = (x * x + y * y).sqrt().max(1.0);
            if let Some(g) = ground(y.atan2(x)) {
                // (Never below the hover height, so it comes down to it and
                // levels off smoothly, and never touches down.)
                let bob = 0.6 * (real_t * 0.8 + hl.id as f64 * 1.37).sin();
                let need = g + hover_clear_m() + bob;
                if rr < need {
                    x *= need / rr;
                    y *= need / rr;
                }
            }
            placed.push((k, x, y, ext));
        }
        // Only haulers hovering over their flock are kept apart, and only as
        // far as they have settled, so the push fades in on arrival and out
        // on lifting. In flight they pass freely in front of and behind each
        // other. (A stopgap: hover spots will be shared out so that no two
        // take the same one.)
        // (Only those hovering are pushed, and only by neighbours: each
        // pass looks in the 3 x 3 squares, HAULER_GAP_M wide, round each.
        // Every pair was looked at before, six times a frame: with a couple
        // of thousand haulers in view, most of a frame.)
        let hovering: Vec<usize> = (0..placed.len()).filter(|&i| placed[i].3 > 0.0).collect();
        let key = |x: f64, y: f64| ((x / HAULER_GAP_M).floor() as i64, (y / HAULER_GAP_M).floor() as i64);
        let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
        let mut near_js: Vec<usize> = Vec::new();
        for _ in 0..6 {
            grid.clear();
            for &i in &hovering {
                grid.entry(key(placed[i].1, placed[i].2)).or_default().push(i);
            }
            for &i in &hovering {
                let (kx, ky) = key(placed[i].1, placed[i].2);
                near_js.clear();
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        if let Some(v) = grid.get(&(kx + dx, ky + dy)) {
                            near_js.extend(v.iter().copied().filter(|&j| j > i));
                        }
                    }
                }
                near_js.sort_unstable();
                for &j in &near_js {
                    let w = placed[i].3.min(placed[j].3) as f64;
                    if w <= 0.0 {
                        continue;
                    }
                    let (dx, dy) = (placed[j].1 - placed[i].1, placed[j].2 - placed[i].2);
                    let d = (dx * dx + dy * dy).sqrt();
                    if d >= HAULER_GAP_M {
                        continue;
                    }
                    // Apart along the line between them (along the ground,
                    // if they are on top of each other).
                    let (ux, uy) = if d > 1e-6 {
                        (dx / d, dy / d)
                    } else {
                        let a = placed[i].2.atan2(placed[i].1);
                        (-a.sin(), a.cos())
                    };
                    let push = (HAULER_GAP_M - d) * 0.5 * w;
                    placed[i].1 -= ux * push;
                    placed[i].2 -= uy * push;
                    placed[j].1 += ux * push;
                    placed[j].2 += uy * push;
                }
            }
        }
        // Stand-ins and couriers (see `Ghost`): each stand-in flies into the
        // nearest hauler of where it was (or fades where it is, with none
        // near), then a courier group carries on to where the cutter now is.
        {
            let near_hauler = |p: (f64, f64)| -> Option<(f64, f64)> {
                placed.iter().map(|&(_, x, y, _)| (x, y)).filter(|q| (q.0 - p.0).hypot(q.1 - p.1) < 600.0).min_by(|a, b| (a.0 - p.0).hypot(a.1 - p.1).total_cmp(&(b.0 - p.0).hypot(b.1 - p.1)))
            };
            let cdesigns = crate::machines::cutters(body.0.spec.seed);
            let scr = crate::machines::Screen::from(&v);
            let draw = !tiny && !icons;
            let mut done: Vec<((f64, f64), (f64, f64))> = Vec::new();
            mem.ghosts.retain_mut(|g| {
                let to = *g.to.get_or_insert_with(|| near_hauler(g.from).unwrap_or(g.from));
                let dist = (to.0 - g.from.0).hypot(to.1 - g.from.1);
                let dur = (dist / GHOST_MPS).clamp(0.6, 30.0);
                let k = ((now - g.t0) / dur).clamp(0.0, 1.0);
                if k >= 1.0 || now < g.t0 - 5.0 {
                    if g.courier {
                        done.push((to, g.dest));
                    }
                    return false;
                }
                if draw {
                    let e = k * k * (3.0 - 2.0 * k);
                    let (x, y) = (g.from.0 + (to.0 - g.from.0) * e, g.from.1 + (to.1 - g.from.1) * e);
                    if cull.sees_point((x, y), CUTTER_REACH_M) {
                        let dir = ((to.0 - g.from.0) as f32, (to.1 - g.from.1) as f32);
                        crate::machines::draw_cutter(&cdesigns, &scr, v.to_screen(x, y), g.id, dir, 2, lc, 0.6, None, &mut pos, &mut col);
                    }
                }
                true
            });
            // Courier groups: moves along much the same way within a couple of
            // seconds go together.
            for (from, to) in done {
                let key = |p: (f64, f64)| ((p.0 / 100.0).round() as i64, (p.1 / 100.0).round() as i64);
                if let Some(c) = mem.couriers.iter_mut().find(|c| key(c.from) == key(from) && key(c.to) == key(to) && now - c.t0 < 2.0) {
                    c.n += 1;
                } else if mem.couriers.len() < 300 {
                    let dist = (to.0 - from.0).hypot(to.1 - from.1);
                    mem.couriers.push(Courier { from, to, n: 1, t0: now, dur: (dist / GHOST_MPS).clamp(1.0, 60.0), seed: dft_sim::noise::hash(key(from).0 as u64, key(to).0, key(to).1, 0xC0E1) });
                }
            }
            mem.couriers.retain(|c| {
                let k = (now - c.t0) / c.dur;
                if !(0.0..1.0).contains(&k) {
                    return now < c.t0;
                }
                if draw {
                    // Up and over between the two flocks (raised away from
                    // the body's middle), a few of them in a loose knot.
                    let e = k * k * (3.0 - 2.0 * k);
                    let (mx, my) = ((c.from.0 + c.to.0) * 0.5, (c.from.1 + c.to.1) * 0.5);
                    let rr = mx.hypot(my).max(1.0);
                    let lift = 0.25 * (c.to.0 - c.from.0).hypot(c.to.1 - c.from.1) * (std::f64::consts::PI * e).sin();
                    let (bx, by) = (c.from.0 + (c.to.0 - c.from.0) * e + mx / rr * lift, c.from.1 + (c.to.1 - c.from.1) * e + my / rr * lift);
                    let dir = ((c.to.0 - c.from.0) as f32, (c.to.1 - c.from.1) as f32);
                    for j in 0..c.n.min(6) {
                        let h = dft_sim::noise::hash(c.seed, j as i64, 0, 0xC0E2);
                        let jx = (dft_sim::noise::unit(h) - 0.5) * 6.0 + (now * 1.3 + j as f64).sin() * 0.8;
                        let jy = (dft_sim::noise::unit(h ^ 0x55) - 0.5) * 6.0 + (now * 1.1 + j as f64 * 2.0).cos() * 0.8;
                        let (x, y) = (bx + jx, by + jy);
                        if cull.sees_point((x, y), CUTTER_REACH_M) {
                            crate::machines::draw_cutter(&cdesigns, &scr, v.to_screen(x, y), h, dir, 2, lc, 0.6, None, &mut pos, &mut col);
                        }
                    }
                }
                true
            });
        }
        // Each hauler drawn at its own lever tiers (cargo, flight speed,
        // agility): the designs for tiers not cooked yet are cooked in the
        // background, the tier-0 ones drawn meanwhile.
        let (cap0, per_tier) = (if hauler_kg.0 > 0.0 { hauler_kg.0 } else { 5.0e6 }, if hauler_kg.1 > 0.0 { hauler_kg.1 } else { 1.5 });
        let holds = crate::machines::hauler_holds(cap0, per_tier);
        let seed = body.0.spec.seed;
        let hdesigns = crate::machines::haulers_t(seed, holds, [0; crate::machines::HAULER_LEVER_N]);
        let mut tier_sets: std::collections::HashMap<crate::machines::HaulerTiers, Option<std::sync::Arc<Vec<crate::machines::Design>>>> = std::collections::HashMap::new();
        let mut set_for = |t: crate::machines::HaulerTiers| -> Option<std::sync::Arc<Vec<crate::machines::Design>>> { tier_sets.entry(t).or_insert_with(|| crate::machines::haulers_ready(seed, holds, t)).clone() };
        let mut lit_haulers = 0usize;
        // (The inside layer's tint, linear, as its material has it: what a hauler deep in the
        // swarm is drawn at.)
        let inside_tint_h = Color::srgb(0.4, 0.4, 0.4).to_linear().red;
        let scr = crate::machines::Screen::from(&v);
        let mut hlights: Vec<crate::machines::MachineLight> = Vec::new();
        // Cutters coming in to hand over (slot trips in their last 1.5 s
        // home, or just in): where each is, straight in from its last cut.
        let arriving: Vec<(f64, f64, f64)> = fleet.flow.arriving.iter().copied().filter(|&(x, y, _)| x > l - 60.0 && x < r + 60.0 && y > b - 60.0 && y < t + 60.0).collect();
        for &(k, x, y, ext) in &placed {
            let hl = &haulers[k];
            if !cull.sees(&hauler_box(hl, (x, y), reach, shape)) {
                continue;
            }
            let p = v.to_screen(x, y);
            // How deep in the mother swarm: 0 at its edge (and out), 1 a ramp's width in, eased so
            // a hauler sinks in and comes out over a moment. It used to flip in one frame between
            // full light in front of the swarm and the inside layer's tint behind it (Benjamin,
            // 23 Dec: "They just blink between dark and light"). Its light follows the depth, and
            // it moves behind the swarm's near layers half way in, when it is already half dim.
            let depth = {
                let want = shape_depth(shape, x, y, crate::tune::screen("hauler_fade_m", 30.0));
                let e = mem.hauler_depth.entry(hl.id).or_insert((want, real_t));
                let k = (1.0 - (-(real_t - e.1).max(0.0) / crate::tune::screen("hauler_fade_s", 0.5).max(0.01)).exp()) as f32;
                e.0 += (want - e.0) * k;
                e.1 = real_t;
                e.0
            };
            let back = depth >= 0.5;
            if dft_sim::flag!("DFT_HAULDBG") {
                let raw = hl.at(now);
                eprintln!("hauldbg t {now:.2} id {} state {:?} at {:.1},{:.1} raw {:.1},{:.1} thick {:.3} depth {depth:.2} back {back} ext {ext:.2}", hl.id, hl.state, x, y, raw.0, raw.1, shape.thick_a(raw.1.atan2(raw.0)));
            }
            let tint = 1.0 + (inside_tint_h - 1.0) * depth;
            let gain = if back { tint / inside_tint_h } else { tint };
            let (pos, col) = if back { (&mut pos_b, &mut col_b) } else { (&mut pos, &mut col) };
            let col0 = col.len();
            let a = y.atan2(x);
            let angle = (a - std::f64::consts::FRAC_PI_2) as f32;
            let lamp = crate::lights::Lights::pulse(real_t, a);
            // Its design (machines.rs: generated per body, by its number),
            // facing the way it last flew, upright to the body in steps.
            let di = (dft_sim::noise::hash(hl.id as u64, 0, 0, 0x4A11) % hdesigns.len() as u64) as usize;
            let own = set_for(hl.tiers);
            let d_own: &crate::machines::Design = own.as_ref().and_then(|s| s.get(di)).unwrap_or(&hdesigns[di]);
            // A refit under way: drawn as the design it is becoming, its new
            // blocks fitted in their turns (machines.rs), once that design
            // is cooked.
            let refit_set = hl.refit.and_then(|r| set_for(r.0).map(|s| (s, r)));
            if dft_sim::flag!("DFT_REFITDBG") && hl.refit.is_some() && (real_t * 2.0).fract() < 0.02 {
                eprintln!("refit in view: hauler {} at {now:.1} s, design cooked {}, picture cells {}", hl.id, refit_set.is_some(), d_own.vturns.len());
            }
            let d: &crate::machines::Design = refit_set.as_ref().and_then(|(s, _)| s.get(di)).unwrap_or(d_own);
            let moving = matches!(hl.state, dft_sim::swarm::HaulerState::Lifting | dft_sim::swarm::HaulerState::Returning);
            if moving {
                let (dx, dy) = (hl.to.0 - hl.from.0, hl.to.1 - hl.from.1);
                // (Along the body: right of up is +u.)
                let along = dx * a.sin() - dy * a.cos();
                if along.abs() > 5.0 {
                    mem.facing.insert(hl.id, along > 0.0);
                }
            }
            let right = *mem.facing.entry(hl.id).or_insert(dft_sim::noise::hash(hl.id as u64, 1, 0, 0x4A12) % 2 == 0);
            // A face-on hauler turns its face toward where it flies, up to
            // 45 degrees flying straight along the body; facing the camera
            // while it works.
            let yaw = {
                let want = if moving {
                    let (dx, dy) = (hl.to.0 - hl.from.0, hl.to.1 - hl.from.1);
                    let along = (dx * a.sin() - dy * a.cos()) / dx.hypot(dy).max(1.0);
                    ((along * 1.5).clamp(-1.0, 1.0) * crate::machines::VOX_TURN_MOST as f64).round() as i32
                } else {
                    0
                };
                let e = mem.hauler_yaw.entry(hl.id).or_insert((want, real_t));
                if e.0 != want && real_t - e.1 >= HAULER_YAW_STEP_S {
                    e.0 += (want - e.0).signum();
                    e.1 = real_t;
                }
                e.0
            };
            let ang = crate::machines::steady_angle((1u64 << 40) | hl.id as u64, angle);
            // Too small to see its blocks (under HAULER_MARK_PX across): one
            // block of hull its size, its lamp's colour at the middle (no
            // outline; its blocks, a couple of hundred each for every hauler
            // in view, were most of a zoomed-out frame).
            if d.w as f32 / (v.mpp as f32) < HAULER_MARK_PX {
                let h = (0.5 * d.w as f32 / v.mpp as f32).max(1.0).round();
                square(pos, p.x.round(), p.y.round(), h);
                col.extend_from_slice(&[crate::machines::lin(crate::look::Metal::Armour.rgb(0.5)); 6]);
                square(pos, p.x.round(), p.y.round(), 0.5);
                col.extend_from_slice(&[crate::machines::lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]); 6]);
                shade_from(col, col0, gain);
                quads += 1;
                continue;
            }
            let mix: crate::cargo::Mix = hl.mix.iter().filter(|e| e.1 > 0.0).map(|e| (body.0.mats.get(e.0).colour, e.1 as f64)).collect();
            let (_, _, hw, hh) = crate::machines::hold_box(d);
            let ore = crate::cargo::ore_cells(&mix, hw, hh, hl.id as u64 * 7919);
            // (Its hold fills over the loading time at least, however fast
            // the loads came: the fleet's load_min_s.)
            let shown = if hl.state == dft_sim::swarm::HaulerState::Working { hl.fill.min(((now - hl.since) / LOAD_SHOW_S).clamp(0.0, 1.0) as f32) } else { hl.fill };
            let full = (shown.clamp(0.0, 1.0) * d.hold.len() as f32).round() as usize;
            // Thrusting: lifting off, flying back, or settling in.
            let thrust = moving || (hl.state == dft_sim::swarm::HaulerState::Working && ext < 1.0);
            // The nearest cutter coming in, within reach of its long arms
            // (twice their length): the arms meet it, harder the nearer,
            // letting go half a second after it is in.
            let reach_m = 2.0 * crate::machines::hauler_reach_down() as f64;
            let reach = arriving
                .iter()
                .map(|&(cx, cy, late)| (cx - x, cy - y, late))
                .filter(|&(dx, dy, _)| dx * dx + dy * dy < reach_m * reach_m)
                .min_by(|a, b| (a.0 * a.0 + a.1 * a.1).total_cmp(&(b.0 * b.0 + b.1 * b.1)))
                .map(|(dx, dy, late)| {
                    let (sn, cs) = (ang as f64).sin_cos();
                    let (lx, ly) = (dx * cs + dy * sn, -dx * sn + dy * cs);
                    let near = 1.0 - (dx.hypot(dy) / reach_m).min(1.0);
                    let g = (near * 1.5).min(1.0) * (1.0 - (late.max(0.0) / 0.5)).max(0.0) * ext as f64;
                    (lx as f32, ly as f32, g as f32)
                });
                        let refit_look = refit_set.as_ref().map(|(_, r)| {
                let prog = if now < r.2 { -1.0 } else { ((now - r.2) / (r.3 - r.2).max(1e-3)).clamp(0.0, 1.0) as f32 };
                (d_own, prog)
            });
            let look = crate::machines::HaulerLook { id: hl.id, right, angle: ang, ext, thrust, full, ore: &ore, lc, lamp, t: real_t, reach, yaw, tiers: refit_set.as_ref().map_or(hl.tiers, |(_, r)| r.0), refit: refit_look };
            hlights.clear();
            quads += crate::machines::draw_hauler(&scr, p, d, &look, pos, col, &mut hlights);
            crate::rigs::hauler_marks(units.3[dft_sim::swarm::Hull::Hauler.index()], hl.id, x, y, p, cell_px * 0.5, ang, right, now, real_t, lc, pos, col);
            shade_from(col, col0, gain);
            // The refit's couriers (Benjamin, 15 Dec: "have couriers descend,
            // envelop a unit, and upgrade it in situ"): stand-ins, one for each
            // block being fitted or taken off (up to COURIERS_MOST), coming down
            // from the mother swarm overhead in a winding strand, settling on
            // their blocks, and going back up as each block is done.
            if let (Some((_, r)), true) = (refit_set.as_ref(), !d.vturns.is_empty() && !d_own.vturns.is_empty()) {
                let tstep = std::f32::consts::TAU / 16.0;
                let step = ((ang / tstep).round() as i32).rem_euclid(16) as usize;
                let yi = (yaw.clamp(-crate::machines::VOX_TURN_MOST, crate::machines::VOX_TURN_MOST) + crate::machines::VOX_TURN_MOST) as usize;
                let cells = crate::machines::refit_cells(d_own, d, yi, step);
                // (The refit's couriers are booked when it is first drawn (Benjamin's rule, 21 Dec:
                // every courier spawns at a launch point and is removed only where it lands): each
                // keeps to one block, by the block's own number, all the refit long; picked afresh
                // each frame from the blocks changing at the hauler's turn as drawn, they were
                // counted in and out and swapped blocks as it turned.)
                let mut books = REFIT_BOOKS.lock().unwrap();
                books.retain(|_, b| now - b.seen < 30.0 && b.seen <= now + 1.0);
                let book = books.entry(hl.id).or_insert_with(|| RefitBook { start: f64::NAN, seen: now, couriers: Vec::new() });
                if book.start != r.1 {
                    let n = cells.len().min(COURIERS_MOST);
                    book.start = r.1;
                    book.couriers = (0..n).map(|i| {
                        let c = cells[i * cells.len() / n.max(1)];
                        (c.4, c.2, (c.0, c.1))
                    }).collect();
                }
                book.seen = now;
                let at: std::collections::HashMap<u32, (i32, i32)> = cells.iter().map(|c| (c.4, (c.0, c.1))).collect();
                for c in book.couriers.iter_mut() {
                    if let Some(&o) = at.get(&c.0) {
                        c.2 = o;
                    }
                }
                let booked = book.couriers.clone();
                drop(books);
                let n = booked.len();
                // (From inside the mother swarm as drawn, over the hauler or at its nearer thick
                // stretch; from its height straight up, they came out of open sky where the swarm
                // was not overhead. Benjamin's rule, 21 Dec.)
                let mother = if shape.exists() { shape.thick_point(a) } else { (a.cos() * shape.alt.max(x.hypot(y) + 60.0), a.sin() * shape.alt.max(x.hypot(y) + 60.0)) };
                let prog = look.refit.map_or(1.0, |r| r.1);
                if dft_sim::flag!("DFT_REFITDBG") && (real_t * 2.0).fract() < 0.02 {
                    eprintln!("refit drawn: hauler {} at {now:.1} s, work {prog:.2}, {} blocks changing, {n} couriers", hl.id, cells.len());
                }
                for (i, &(_, turn, (cx, cy))) in booked.iter().enumerate() {
                    let target = (x + cx as f64 + 0.5, y + cy as f64 + 0.5);
                    let hsh = dft_sim::noise::hash(hl.id as u64, i as i64, 0, 0xC0E1);
                    let ph = dft_sim::noise::unit(hsh) * std::f64::consts::TAU;
                    // (Along the way: a share 0 at the mother swarm, 1 on its block.)
                    let along = if now < r.2 {
                        let f = ((now - r.1) / (r.2 - r.1).max(1e-3)).clamp(0.0, 1.0);
                        let off = 0.3 * dft_sim::noise::unit(hsh ^ 7);
                        ((f - off) / (1.0 - off)).clamp(0.0, 1.0)
                    } else if (turn as f64) > prog as f64 {
                        1.0
                    } else {
                        1.0 - ((prog - turn) as f64 / 0.25).clamp(0.0, 1.0)
                    };
                    if along <= 0.0 {
                        continue;
                    }
                    let e = along * along * (3.0 - 2.0 * along);
                    let (mx, my) = (mother.0 + (target.0 - mother.0) * e, mother.1 + (target.1 - mother.1) * e);
                    // (Winding: off the straight way most at mid-flight.)
                    let (dx, dy) = (target.0 - mother.0, target.1 - mother.1);
                    let dl = dx.hypot(dy).max(1.0);
                    let wind = (along * std::f64::consts::PI).sin() * 14.0 * (now * 0.9 + ph + along * 6.0).sin();
                    let wob = if along >= 1.0 { 0.25 * (now * 3.0 + ph).sin() } else { 0.0 };
                    let (wx, wy) = (mx - dy / dl * wind + wob, my + dx / dl * wind);
                    let dir = if along >= 1.0 { ((now + ph).cos() as f32, 1.0) } else { (dx as f32, dy as f32) };
                    let sp = v.to_screen(wx, wy);
                    crate::machines::draw_courier(&scr, sp, hl.id.wrapping_mul(97).wrapping_add(i as u32), dir, lc, lamp, pos, col);
                }
            }
            if lit_haulers < 600 {
                for &((dx, dy), reach, c, i) in &hlights {
                    crate::fx::emit(x + dx as f64, y + dy as f64, reach as f64, c, i);
                }
            }
            lit_haulers += 1;
        }
        // The accumulators (accumulator.rs): legs, glow, couriers over the
        // body's sprite; their light on the ground.
        {
            let accs = run.0.out.lock().stats.accs.clone();
            let mut al: Vec<(f64, f64, f64, [f32; 3], f32)> = Vec::new();
            // (The ground's real top under a point, for what its devices lay
            // on the ground: the middle of the top solid cell straight down,
            // looked for from 8 m over it to 60 m under.)
            let mirror = run.0.mirror.read_recursive();
            let ground = |q: (f64, f64)| -> (f64, f64) {
                let r = q.0.hypot(q.1).max(1.0);
                let (ux, uy) = (q.0 / r, q.1 / r);
                for k in -8..60 {
                    let rr = r - k as f64;
                    let (x, y) = ((ux * rr).floor() as i64, (uy * rr).floor() as i64);
                    if mirror.get(x, y).unwrap_or_else(|| body.0.base_material(x, y)) != dft_sim::materials::VACUUM {
                        return (ux * (rr - 0.5), uy * (rr - 0.5));
                    }
                }
                (ux * (r - 60.0), uy * (r - 60.0))
            };
            // (Each as one of two boxes reaches the view (cull.rs): the machine, a box round it of
            // its size and the black hole's reach (the performance critic, 17 Dec), drawn whole;
            // else its couriers' lanes, up to the storage ships hundreds of metres away, drawn
            // alone (until 21 Dec they went with the machine as it left the window, a stream
            // in the middle of the screen vanishing at once). Its devices' memory runs from the
            // clock, so frames skipped cost nothing in what is shown.)
            let mut vis: Vec<(&dft_sim::swarm::AccView, bool)> = Vec::new();
            for a in &accs {
                let g = a.foot_r.iter().sum::<f64>() / 4.0 + 110.0;
                // (Falling from orbit it is far over its ground: judged where it is then.)
                let mid = if now < a.landed + 1.0 { crate::accumulator::pose(a, now).mid } else { (a.a.cos() * g, a.a.sin() * g) };
                if cull.sees(&crate::cull::Aabb::around(mid, 220.0)) {
                    vis.push((a, true));
                } else if cull.sees(&crate::accumulator::courier_box(a, now)) {
                    vis.push((a, false));
                }
            }
            // (Each in view built on its own thread into its own blocks, then laid in order and its
            // smoke poured here: a herd of them is scenery (Benjamin, 18 Dec: "We will have a
            // number of these walking around so we have to make them cheap to maintain per
            // frame").)
            let t_acc = std::time::Instant::now();
            crate::accumulator::set_levers();
            let one = |&(a, whole): &(&dft_sim::swarm::AccView, bool)| {
                let lamp = crate::lights::Lights::pulse(real_t, a.a);
                crate::accumulator::build(&scr, &v, a, now, real_t, lc, lamp, &ground, whole)
            };
            // (DFT_ACC_SERIAL=1 builds them one by one: to measure against.)
            let built: Vec<_> = if dft_sim::flag!("DFT_ACC_SERIAL") {
                vis.iter().map(one).collect()
            } else {
                // (On a pool of their own: the simulation keeps the shared one busy.)
                use rayon::prelude::*;
                crate::accumulator::draw_pool().install(|| vis.par_iter().map(one).collect())
            };
            let t_lay = std::time::Instant::now();
            let par_ms = t_lay.duration_since(t_acc).as_secs_f64() * 1000.0;
            // (Laid in parallel too, each straight into its own stretch of the frame's room: copied
            // one by one on this thread it was 1.9 ms of 20 MB for five close in.)
            {
                let n_p: usize = built.iter().map(|b| b.pos.len()).sum();
                let n_c: usize = built.iter().map(|b| b.col.len()).sum();
                let (b_p, b_c) = (pos.len(), col.len());
                pos.reserve(n_p);
                col.reserve(n_c);
                {
                    let mut sp = &mut pos.spare_capacity_mut()[..n_p];
                    let mut sc = &mut col.spare_capacity_mut()[..n_c];
                    let mut jobs = Vec::with_capacity(built.len());
                    for b in &built {
                        let (hp, tp) = std::mem::take(&mut sp).split_at_mut(b.pos.len());
                        let (hc, tc) = std::mem::take(&mut sc).split_at_mut(b.col.len());
                        jobs.push((hp, hc, b));
                        sp = tp;
                        sc = tc;
                    }
                    let lay = |(hp, hc, b): (&mut [std::mem::MaybeUninit<[f32; 3]>], &mut [std::mem::MaybeUninit<[f32; 4]>], &crate::accumulator::Built)| {
                        for (d, v) in hp.iter_mut().zip(&b.pos) {
                            d.write(*v);
                        }
                        for (d, v) in hc.iter_mut().zip(&b.col) {
                            d.write(*v);
                        }
                    };
                    if dft_sim::flag!("DFT_ACC_SERIAL") {
                        jobs.into_iter().for_each(lay);
                    } else {
                        use rayon::prelude::*;
                        crate::accumulator::draw_pool().install(|| jobs.into_par_iter().for_each(lay));
                    }
                }
                // SAFETY: every slot in b_p..b_p + n_p (and the colours') was written just above:
                // the stretches split off the spare room cover it exactly, one per Accumulator,
                // each filled from a buffer of that very length.
                unsafe {
                    pos.set_len(b_p + n_p);
                    col.set_len(b_c + n_c);
                }
            }
            for (&(a, whole), b) in vis.iter().zip(built) {
                quads += b.quads;
                al.extend_from_slice(&b.lights);
                if whole {
                    crate::accumulator::pour(&v, a, now, real_t, &b.puffs);
                }
                crate::accumulator::give_back(b.pos, b.col);
                if whole {
                    let tier = units.3[dft_sim::swarm::Hull::Accumulator.index()];
                    if tier != dft_sim::swarm::Tier::Normal {
                        let p = crate::accumulator::pose(a, now);
                        crate::rigs::acc_marks(tier, a.id, p.mid, p.angle, p.facing, now, real_t, &v, cell_px, lc, &mut pos, &mut col);
                    }
                }
            }
            crate::accumulator::pour_movers(&v);
            if dft_sim::flag!("DFT_DRAWPROF") && !vis.is_empty() {
                eprintln!("accprof: {:.2} ms for {} in view, {} quads so far (built {:.2}, laid and poured {:.2})", t_acc.elapsed().as_secs_f64() * 1000.0, vis.len(), quads, par_ms, t_lay.elapsed().as_secs_f64() * 1000.0);
            }
            for (x, y, reach, c, i) in al {
                crate::fx::emit(x, y, reach, c, i);
            }
            // The energy storage ships cruising over the mother swarm (eships.rs: mechanical
            // beetles whose abdomens hold the store's layered fluid; Benjamin, 20 Dec).
            if shape.exists() {
                let (store, made_other, spent, scrap, scrap_s) = {
                    let out = run.0.out.lock();
                    let st = &out.stats;
                    let (m, sp) = st.grid.as_ref().map_or((0.0, 0.0), |g| (g.made_rate.iter().sum::<f64>() - g.made_rate[dft_sim::energy::Source::Accumulator as usize], g.spent_rate.iter().sum::<f64>()));
                    (st.store.clone(), m, sp, st.exit.scrap.clone(), st.exit.scrap_each_s)
                };
                let lamp = crate::lights::Lights::pulse(real_t, shape.centre);
                let inp = crate::eships::Inputs { store: &store, made_other, spent, now, lc, lamp, scrap: &scrap, scrap_s };
                let t_ships = std::time::Instant::now();
                let q0 = quads;
                // The swarm building a new ship: up out of the band, engulfing it while it is
                // built, back after (builders.rs; Benjamin, 21 Dec: "The swarm needs to stream up
                // to the energy storage building site and engulf the area like it does with the
                // cargo ship"). Its far side drawn under the ships, its near side over them. (Each
                // ship where it was last frame.)
                let painter = crate::swarmview::Painter::new(&v, real_t, lc, body.0.spec.seed);
                let mut members = 0usize;
                let (mut sfp, mut sfc, mut sbp, mut sbc) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                for sn in crate::eships::ships_now() {
                    let Some(&(_, _, _, built, _)) = store.ships.iter().find(|s| s.0 == sn.seed) else { continue };
                    if built <= 1.0 {
                        continue;
                    }
                    let site = crate::builders::Site { id: sn.seed, mid: sn.mid, half_len: sn.len * 0.5, half_h: sn.len * 0.15, angle: sn.up.1.atan2(sn.up.0) - std::f64::consts::FRAC_PI_2, t: now - built, build_s: crate::eships::BIRTH_S, after_s: 4.0 };
                    crate::builders::draw_site(&painter, shape, &site, (&mut sfp, &mut sfc), (&mut sbp, &mut sbc), &mut members);
                }
                pos.extend_from_slice(&sbp);
                col.extend_from_slice(&sbc);
                quads += crate::eships::draw(&scr, &|x, y| v.to_screen(x, y), &|a| shape.at(a), shape.centre, shape.half, shape.alt, shape.whole, &inp, &mut pos, &mut col);
                pos.extend_from_slice(&sfp);
                col.extend_from_slice(&sfc);
                if dft_sim::flag!("DFT_DRAWPROF") {
                    eprintln!("shipprof: {:.2} ms, {} ships, {} in view, {} quads", t_ships.elapsed().as_secs_f64() * 1000.0, store.ships.len() + crate::eships::fake_count(), crate::eships::drawn(), quads - q0);
                }
            }
        }
        dp.mark(2);
        // The specialists (sappers, tunnelers, heat-sink bots, foresters).
        // Solid ground for feet: the screen's copy of the world (plants
        // aren't ground).
        if flora.len() != body.0.mats.len() {
            *flora = (0..body.0.mats.len()).map(|m| body.0.mats.get(m as dft_sim::materials::MatId).name.starts_with("flora ")).collect();
        }
        let mirror = run.0.mirror.read_recursive();
        let solid = |x: i64, y: i64| -> bool {
            let m = mirror.get(x, y).unwrap_or_else(|| body.0.material(x, y));
            m != dft_sim::materials::VACUUM && !flora.get(m as usize).copied().unwrap_or(false)
        };
        // Each cut seen on screen: chips of the face's own rock flicked out,
        // and one hot spark (cinematic critic, 13 Dec: cutting had no beat).
        if !tiny {
            if mem.cut_col.len() > 200_000 {
                mem.cut_col.clear();
            }
            // (Views older than WISP_GAP_S, or from the future after a load,
            // forgotten.)
            while mem.wisp_views.front().is_some_and(|v| now - v.0 > WISP_GAP_S || v.0 > now) {
                mem.wisp_views.pop_front();
            }
            for &(id, (x, y)) in &cuts {
                if x < l || x > r || y < b || y > t {
                    continue;
                }
                let (cx, cy) = (x.floor() as i64, y.floor() as i64);
                let face = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().find_map(|&(dx, dy)| {
                    let m = mirror.get(cx + dx, cy + dy).unwrap_or_else(|| body.0.material(cx + dx, cy + dy));
                    (m != dft_sim::materials::VACUUM).then(|| body.0.mats.get(m).colour)
                });
                let Some(c) = face else { continue };
                mem.cut_col.insert(id, c);
                // Its wisps resumed (Benjamin, 15 Dec: "we'll need some kind
                // of 'resume from' state for smoke ... to imitate smoke
                // already in progress when the zoom could otherwise see it
                // ... so it doesn't look like the cutters start drilling when
                // I zoom in"): a cut at a spot no view showed close in over
                // the last WISP_GAP_S (zoomed in, scrolled to, loaded) gets
                // the wisps it would have made lately, already risen and
                // spread by their age, as if it had been cutting all along.
                // Not the same wisps, but the same look. (By cutter, a cutter
                // back from a trip home was resumed too, and the wisps piled
                // up into a cloud.)
                let (fx, fy) = (cx as f64 + 0.5, cy as f64 + 0.5);
                let seen = mem.wisp_views.iter().any(|v| fx >= v.1[0] && fx <= v.1[2] && fy >= v.1[1] && fy <= v.1[3]);
                if !seen {
                    let h = dft_sim::noise::hash(id as u64, cx, cy, 0x7715);
                    let n = 1 + (crate::rnd::unit(h, 0) * 3.0) as usize;
                    for k in 0..n {
                        let u = |j: u64| crate::rnd::unit(h, 10 * k as u64 + j + 1);
                        crate::smoke::wisp(cx as f64 + 0.5, cy as f64 + 0.5, now, (0.5 + 0.8 * u(1)) as f32, 2.0 * u(2) - 1.0, 0.5 + 5.5 * u(3));
                    }
                }
                // Each bite its own (Benjamin, 13 Dec: cutters start working in
                // a pattern, so the chips came in patterns): a little later or
                // sooner, anywhere on the cell, none to four chips at their own
                // speed and shade, a hot spark only now and then.
                let h = dft_sim::noise::hash(id as u64, cx, cy, (now * 10.0) as u64 ^ 0xC417);
                let u = |k: u64| crate::rnd::unit(h, k);
                if mem.chips.len() < 4000 {
                    let shade = (0.82 + 0.3 * u(1)) as f32;
                    mem.chips.push(Chip {
                        due: real_t + 0.4 * u(2) * u(2),
                        x: cx as f64 + 0.15 + 0.7 * u(3),
                        y: cy as f64 + 0.15 + 0.7 * u(4),
                        c: [(c[0] as f32 * shade).min(255.0), (c[1] as f32 * shade).min(255.0), (c[2] as f32 * shade).min(255.0)],
                        n: [0u8, 1, 1, 2, 2, 2, 3, 4][(u(5) * 8.0) as usize % 8],
                        speed: 2.5 + 6.0 * u(6),
                        hot: u(7) < 0.35,
                    });
                }
            }
            // This view, for the cuts of the frames to come (the same view
            // as the last kept once, its time renewed).
            let here = [l, b, r, t];
            match mem.wisp_views.back_mut() {
                Some(v) if v.1 == here => v.0 = now,
                _ => {
                    mem.wisp_views.push_back((now, here));
                    if mem.wisp_views.len() > 2000 {
                        mem.wisp_views.pop_front();
                    }
                }
            }
        }
        // The chips whose moment has come.
        mem.chips.retain(|ch| {
            if ch.due > real_t {
                return true;
            }
            if ch.n > 0 {
                crate::fx::spark(ch.x, ch.y, ch.n as usize, ch.c, ch.speed);
            }
            if ch.hot {
                crate::fx::spark(ch.x, ch.y, 1, [255.0, 190.0, 110.0], ch.speed * 1.6);
                // Now and then a puff of smoke with the spark, the rock's
                // dust and a little soot, warm, into the smoke module's air
                // (Benjamin, 14 Dec: "randomly generate puffs of smoke as
                // cutters break through material, causing sparks ... add
                // some smoke on occasion"). `cut_smoke`: the share of hot
                // sparks that smoke.
                let roll = crate::rnd::unit(dft_sim::noise::hash((ch.x * 16.0) as i64 as u64, (ch.y * 16.0) as i64, (ch.due * 100.0) as i64, 0x50FF), 1);
                // (Since 15 Dec a thin wisp about a cutter across, not a puff
                // 8 m wide: `smoke::wisp`.)
                if roll < crate::tune::screen("cut_smoke", 0.4) {
                    let side = 2.0 * crate::rnd::unit(dft_sim::noise::hash((ch.x * 16.0) as i64 as u64, (ch.y * 16.0) as i64, 7, 0x51DE), 2) - 1.0;
                    crate::smoke::wisp(ch.x, ch.y, now, (0.5 + 0.8 * roll) as f32, side, 0.0);
                }
            }
            false
        });
        // Walkers thrown by a blast's air blast, body, legs and all.
        if !blown.is_empty() {
            for u in units.0.iter_mut().filter(|u| matches!(u.kind, dft_sim::production::Unit::Forester | dft_sim::production::Unit::Abductor)) {
                if let Some(bl) = blown.get(&(2, u.id)) {
                    let o = bl.at(now);
                    let sh = |p: &mut (f64, f64)| {
                        p.0 += o.0;
                        p.1 += o.1;
                    };
                    sh(&mut u.from);
                    sh(&mut u.to);
                    sh(&mut u.mark);
                    sh(&mut u.claw);
                    sh(&mut u.sweep_from);
                }
            }
        }
        dp.mark(3);
        crate::units::draw(&units.0, now, real_t, &v, [l, b, r, t], cell_px, lc, &solid, &mut pos, &mut col);
        crate::rigs::unit_marks(&units.0, &units.3, now, real_t, &v, [l, b, r, t], cell_px, lc, &mut pos, &mut col);
        crate::rigs::steam(&units.4, now, &v, [l, b, r, t], cell_px, &mut pos, &mut col);
        crate::rigs::draw(&units.2, now, real_t, &v, [l, b, r, t], cell_px, lc, &mut pos, &mut col);
        dp.mark(4);
        // (Spotter drones: one for each strike or beam called in.)
        {
            let mut tg = crate::kinetic::targets();
            tg.extend(crate::ion::targets(now));
            // (Plants block its laser and its view, not only rock: the
            // accuracy critic, 10 Dec.)
            let opaque = |x: i64, y: i64| mirror.get(x, y).unwrap_or_else(|| body.0.material(x, y)) != dft_sim::materials::VACUUM;
            crate::units::spotters(&tg, now, real_t, &v, [l, b, r, t], cell_px, lc, &solid, &opaque, &mut pos, &mut col);
        }
        crate::units::draw_animals(&units.1, now, real_t, &v, [l, b, r, t], cell_px, &mut pos, &mut col);
        drop(mirror);
        if pos.is_empty() {
            pos.extend_from_slice(&[[0.0; 3]; 3]);
            col.extend_from_slice(&[[0.0; 4]; 3]);
        }
        mm.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mm.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
    if let Some(mut mm) = meshes.get_mut(&meshes_r.hubs_back) {
        if pos_b.is_empty() {
            pos_b.extend_from_slice(&[[0.0; 3]; 3]);
            col_b.extend_from_slice(&[[0.0; 4]; 3]);
        }
        mm.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos_b);
        mm.insert_attribute(Mesh::ATTRIBUTE_COLOR, col_b);
    }
    let real = time.elapsed_secs_f64();
    // Explosions, built of blocks like everything else: a white-hot core
    // that collapses in a moment; a burst of fire-blocks flung out, cooling
    // from white through yellow, orange and red to drifting smoke; a ring of
    // dust racing out along the shock; embers arcing away and falling back,
    // trailing; and a scatter of the swarm's own lights from the wreckage.
    // The bigger the blast, the more of all of it, and the longer it lasts.
    // (When the clock drawn goes back, a save loaded or a new body, buried
    // blasts still waiting for it are from the time before.)
    let back = fleet.prev_clock.is_some_and(|p| now < p - 1.0);
    shown.retain(|(bm, at, _)| {
        if bm.buried {
            !back && now - bm.t < BURIED_LIFE_S.max(ground_ring_life(bm)).max(crate::fissure::life(bm)).max(crate::cine::life(bm))
        } else if open_charge(bm) {
            !back && now - bm.t < boom_life(bm.size_m).max(fireball_life(bm)).max(ground_ring_life(bm)).max(crate::antimatter::life(bm)).max(crate::fissure::life(bm)).max(crate::cine::life(bm))
        } else {
            real - at < boom_life(bm.size_m)
        }
    });
    fleet.blasts.retain(|b| !back && now - b.3 < BURIED_LIFE_S);
    for b in new_booms {
        // (Not a fissure charge's: it leaves no heat, and goes off seconds
        // after its dart, drawing its own.)
        if b.buried && b.fissure_m <= 0.0 {
            fleet.blasts.push((b.x, b.y, b.size_m as f64, b.t));
        }
        if b.air_m > 0.0 {
            let mut r = RECENT_BOOMS.lock().unwrap_or_else(|e| e.into_inner());
            r.retain(|o| b.t - o.t < 30.0);
            if r.len() < 64 {
                r.push(b.clone());
            }
        }
        if shown.len() < 600 {
            shown.push((b, real, false));
        }
    }
    // Domes bursting, drawn by the game's clock too (see below).
    vents.retain(|(vn, _)| !back && now - vn.t < vent_fluid_life(vn.size_m));
    lifts.retain(|l| !back && now - l.t < l.dur + 600.0);
    for l in std::mem::take(&mut run.0.out.lock().lifts) {
        if lifts.len() < 100 {
            lifts.push(l);
        }
    }
    for vn in std::mem::take(&mut run.0.out.lock().vents) {
        if vents.len() < 100 {
            vents.push((vn, false));
        }
    }
    // Base surges, by the game's clock too.
    let ks = crate::tune::spectacle(dft_sim::spectacle::Part::SurgeSize);
    surges.retain(|sg| !back && now - sg.t < sg.life_s as f64 * ks.max(1.0));
    for sg in std::mem::take(&mut run.0.out.lock().surges) {
        if surges.len() < 50 {
            surges.push(sg);
        }
    }
    // Slopes that slid (dft_sim talus.rs): the dust they raise flows over
    // the ground as a small base surge from where they came down, drawn as
    // every surge is (flow.rs), one to each 100 m stretch at a time, as big
    // as the drop and the lever's `slide_dust` make it. (Drawn as particles,
    // each one square growing to five, the dust lay over the rock in flat
    // tiles off the ground's grid: the art critic, 9 Dec.)
    {
        let k = crate::tune::spectacle(dft_sim::spectacle::Part::SlideDust) as f32;
        let mut stretch: std::collections::HashMap<(i64, i64), (f64, f64, f32, f32)> = Default::default();
        for (x, y, n, drop) in std::mem::take(&mut run.0.out.lock().slides) {
            let key = ((x / 100.0).floor() as i64, (y / 100.0).floor() as i64);
            let e = stretch.entry(key).or_insert((x, y, 0.0, 0.0));
            e.2 += n;
            e.3 = e.3.max(drop);
        }
        for (_, (x, y, n, drop)) in stretch {
            if k <= 0.0 || surges.len() >= 50 || n < 20.0 || surges.iter().any(|sg| sg.slide && now - sg.t < 2.0 && (sg.x - x).hypot(sg.y - y) < 80.0) {
                continue;
            }
            let reach = ((0.8 * drop + 0.4 * n.sqrt()) * k).clamp(8.0, 160.0);
            surges.push(dft_sim::swarm::Surge { x, y, t: now, reach_m: reach, tau_s: 1.2, life_s: (4.0 + 0.05 * drop) * k.sqrt(), nuclear: false, slide: true });
        }
    }
    // Kinetic strikes on their way (see kinetic.rs).
    crate::kinetic::take(std::mem::take(&mut run.0.out.lock().strikes), now);
    {
        let mut o = run.0.out.lock();
        let (shows, nows, events) = (std::mem::take(&mut o.ion_shows), std::mem::take(&mut o.ion_now), std::mem::take(&mut o.ion_events));
        drop(o);
        crate::ion::take(shows, nows, events, now);
    }
    // A charge (buried, or in the open) is drawn by the game's own clock from
    // the moment it went off (`Boom::t`), as the simulation works it out, so
    // its flash, shock ring, fireball and glow keep step with the ground at
    // any game speed. (It can come in a moment before the clock drawn gets
    // there: it then waits.)
    let (vl, vb, vr, vt) = v.bounds();
    let mut slow = 1.0f64;
    for (b, _, fired) in shown.iter_mut() {
        if !(b.buried || open_charge(b)) || now < b.t || b.fissure_m > 0.0 {
            continue;
        }
        let first = !*fired;
        *fired = true;
        // Only a blast the player can see (or its fireball) flashes and
        // shakes the screen; anywhere else the physics just runs.
        let m = b.fireball_m.max(b.glow_m) as f64;
        if !(b.x > vl - m && b.x < vr + m && b.y > vb - m && b.y < vt + m) {
            continue;
        }
        let kt = (b.size_m as f64 / 2.2 / 14.0).powi(3);
        // Slow motion (the lever's `slow_motion`, none today): a blast of a
        // kiloton or more in view, held for its first second or so (longer
        // the bigger), easing back over the next.
        if kt >= 1.0 {
            let k = crate::tune::spectacle(dft_sim::spectacle::Part::SlowMotion);
            let hold = 1.0 + 0.4 * kt.log10();
            let w = if (now - b.t) < hold { 1.0 } else { (1.0 - ((now - b.t) - hold) / 1.0).max(0.0) };
            slow = slow.min(1.0 - (1.0 - k) * w);
        }
        if first {
            // Hot flecks thrown out of the broken rock.
            if b.charge == dft_sim::charge::Charge::Antimatter {
                crate::fx::spark(b.x, b.y, 60, [215.0, 205.0, 255.0], 55.0);
                crate::fx::spark(b.x, b.y, 14, [160.0, 120.0, 255.0], 35.0);
            } else {
                crate::fx::spark(b.x, b.y, 50, [255.0, 200.0, 120.0], 45.0);
                crate::fx::spark(b.x, b.y, 14, [150.0, 255.0, 90.0], 30.0);
            }
        }
        // How bright its flash is and how hard the screen shakes, each
        // dying away by the game's clock (at normal speed as fast as the
        // proving ground's, by 3 and 18 pixels a second), set every frame.
        let (fl, sh, fl_s) = if b.buried {
            // A charge going off underground: no flash over the screen.
            // (Until 8 Dec the proving ground's white flash over everything:
            // the second skeptical pass, a buried 10 kt washing the sky pale
            // at 0.02 s, before anything reaches the air. Its light is the
            // glow in the rock, which stops 3 m into it: look rule 13.)
            (0.0, (3.0 + 5.0 * (kt * 10.0 + 1.0).log10()).min(22.0), 1.0)
        } else if b.charge == dft_sim::charge::Charge::Antimatter {
            // An antimatter charge in the open: a short white flash (its
            // core is small), leaving the violet glow of the air.
            (0.6, (5.0 + 7.0 * (kt * 10.0 + 1.0).log10()).min(26.0), 0.2)
        } else if b.nuclear {
            // A nuclear charge in the open: its flash whites out
            // everything, while its fireball grows (at most 1.5 s).
            (1.0, (6.0 + 8.0 * (kt * 10.0 + 1.0).log10()).min(30.0), (1.0f64 / 3.0).max((b.fireball_s as f64).min(1.5)))
        } else {
            // A conventional one's flash is small and short.
            let f = (0.25 + (kt + 1.0).log10() * 0.1).min(0.5);
            (f, (4.0 + 6.0 * (kt * 10.0 + 1.0).log10()).min(26.0), f / 3.0)
        };
        let age = now - b.t;
        let f = fl * crate::tune::spectacle(dft_sim::spectacle::Part::Flash) * (1.0 - age / fl_s).max(0.0);
        // (The shake is the blast's cinematic beats' now: cine.rs.)
        let _ = sh;
        // The flash is a light, in the one lighting engine: from the blast,
        // reaching well past the screen's far corners so it falls off
        // little over the view, it lights the ground's face and the air,
        // and rock only its skin deep. (Until 9 Dec a white sheet over the
        // whole window, which lit rock hundreds of metres down as brightly
        // as the sky, and was capped at 1 so the lever's `flash` part could
        // not raise it: the critics, 8 Dec.)
        if f > 0.0 {
            let far = [(vl, vb), (vl, vt), (vr, vb), (vr, vt)].iter().map(|c| (c.0 - b.x).hypot(c.1 - b.y)).fold(0.0, f64::max);
            let c = if b.charge == dft_sim::charge::Charge::Antimatter {
                [235.0, 228.0, 255.0]
            } else if b.nuclear {
                [255.0, 248.0, 232.0]
            } else {
                [255.0, 228.0, 185.0]
            };
            crate::fx::emit(b.x, b.y, 3.0 * far + m, c, (FLASH_LIGHT * f) as f32);
        }
    }
    crate::sim::SLOW.store(slow.to_bits(), std::sync::atomic::Ordering::Relaxed);
    if let Some(mut mm) = meshes.get_mut(&meshes_r.booms) {
        let mut pos = take_positions(&mut mm);
        let mut col = take_colours(&mut mm);
        let mut budget = 120_000usize;
        let px = (1.0 / v.mpp) as f32;
        let block = |pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, x: f64, y: f64, m: f32, c: [f32; 4]| {
            if c[3] <= 0.01 {
                return;
            }
            let s = v.to_screen(x, y);
            // Snapped to whole pixels: hard-edged blocks.
            let hh = (m * px * 0.5).max(1.0).round();
            let (sx, sy) = (s.x.round(), s.y.round());
            // (To the effect blocks' own buffer: see rects.rs.)
            let _ = (&pos, &col);
            crate::rects::put(sx - hh, sy - hh, sx + hh, sy + hh, c);
        };
        // Fire's colour as it cools (0 white-hot .. 1 smoke): the shared
        // palette, in steps (look.rs).
        let heat = |q: f32| -> [f32; 3] { crate::look::FIRE.at(q as f64) };
        // The ground's height by direction (m from the centre), where the
        // simulation has sent it.
        let ground_at = |a: f64| -> Option<f64> {
            let h = heights.as_ref()?;
            let n = h.len();
            if n == 0 {
                return None;
            }
            let tt = (a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * n as f64;
            let i = tt.floor() as usize % n;
            let f = tt - tt.floor();
            Some(h[i] as f64 * (1.0 - f) + h[(i + 1) % n] as f64 * f)
        };
        let under = |x: f64, y: f64| ground_at(y.atan2(x)).is_some_and(|g| x.hypot(y) < g);
        // Cell by cell, whether it is open, as the screen's copy of the
        // world has it; and the ground as made (see paint::Ground).
        // (Ground falling in place counts as there: see look::Falling.
        // Taken before the screen's copy is read: the simulation takes them
        // the other way round.)
        let falling = {
            let (runs, chunks) = {
                let o = run.0.out.lock();
                (o.runs.clone(), o.chunks.clone())
            };
            let (l, b, r, t) = v.bounds();
            let (mw, mh) = (0.5 * (r - l), 0.5 * (t - b));
            std::sync::Arc::new(crate::look::Falling::new(&runs).with_air(&chunks, (l - mw, b - mh, r + mw, t + mh)))
        };
        // (The same for the light pass after: look::share_falling.)
        crate::look::share_falling(&falling, v.bounds());
        let mirror = run.0.mirror.read();
        // (Out of the game's copy of the world, the ground as generated
        // without its life: asked by a fluid's walls over kilometres, the
        // life's chunks were built there on the spot, a third of a second
        // in a 1 Mt blast's first frame (performance sub-milestone, 10 Dec).
        // A plant out there is no wall to a fluid's cells tens of metres
        // across, and isn't drawn over by these effects.)
        let open = |x: i64, y: i64| mirror.get(x, y).unwrap_or_else(|| body.0.base_material(x, y)) == dft_sim::materials::VACUUM && !falling.holds(x, y);
        let was = |x: f64, y: f64| {
            let d = x.hypot(y).max(1e-9);
            body.0.surface_radius(x / d, y / d)
        };
        // An antimatter charge's trap failing, before it goes off.
        crate::antimatter::prelude(&mut pos, &mut col, &v, real);
        for (bm, at, _) in shown.iter() {
            let size = bm.size_m.max(2.0) as f64;
            let life = boom_life(bm.size_m);
            let age = if bm.buried || open_charge(bm) { now - bm.t } else { real - at };
            if age < 0.0 {
                continue;
            }
            // The smoke module: a blast in the
            // open puts in only what is physically there, hot gas and soot
            // the size of its fireball while it forms and dust off the
            // ground under it for the inflow to lift; the air makes the
            // rest (docs/design/smoke-module.md).
            // Its air front, once (a charge in the open: half a nuclear
            // charge's yield goes into the blast; the ground doubles a
            // surface burst's, 1.8).
            // (Only where there is air: the accuracy critic, 11 Dec.)
            if !bm.buried && now - bm.t < 1.0 && body.0.spec.atmosphere_m > 0.0 {
                static FRONTS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
                let mut seen = FRONTS.lock().unwrap_or_else(|e| e.into_inner());
                let key = bm.seed ^ (bm.t * 1000.0) as u64;
                if !seen.contains(&key) {
                    seen.push(key);
                    if seen.len() > 512 {
                        seen.remove(0);
                    }
                    let kt = (bm.size_m as f64 / 2.2 / 14.0).powi(3);
                    let tnt = kt * 1.0e6 * if bm.nuclear { 0.5 } else { 1.0 } * 1.8;
                    crate::smoke::pulse((bm.x, bm.y), bm.t, tnt);
                }
            }
            if !bm.buried && bm.fireball_m > 0.0 && age < fireball_life(bm).max(4.0) {
                let gage = now - bm.t;
                let dtf = crate::cine::fluid_dt(bm.seed ^ 0x5340_4B45, now);
                if gage >= 0.0 && dtf > 0.0 {
                    // (Its hot gas from a share of its yield, not a set
                    // temperature over the drawn fireball: a third of a
                    // nuclear charge's, a quarter of a chemical one's
                    // (detonation products and afterburning), heating air to
                    // `hot` over a ball sized to hold it: at the drawn
                    // fireball's size a 1 kt chemical blast got 0.5% of its
                    // yield and made almost no cloud; the accuracy critic.)
                    let kt = (bm.size_m as f64 / 2.2 / 14.0).powi(3);
                    let joules = kt * 4.184e12 * if bm.nuclear { 0.33 } else { 0.25 };
                    let hot_k = if bm.nuclear { 3000.0 } else { 2000.0 };
                    let r_heat = (3.0 * joules / (4.0 * std::f64::consts::PI * 1.2 * 1004.0 * hot_k)).cbrt();
                    let r = r_heat * crate::tune::spectacle(dft_sim::spectacle::Part::FireballSize);
                    // (Its hot gas put in while it forms, at most two
                    // seconds: a fireball forms in a second or two, and the
                    // drawn fireball's growth time, longer for big ones, kept
                    // a 1 Mt blast's heat pinned at the ground for 25 s.)
                    let tf = (bm.fireball_s as f64).clamp(0.1, 2.0);
                    let rr = bm.x.hypot(bm.y).max(1.0);
                    let up = (bm.x / rr, bm.y / rr);
                    let size = (10.0 * r).max(400.0);
                    let hot = hot_k as f32;
                    if gage < tf {
                        let k = (dtf / tf) as f32;
                        let rg = r * (gage / tf).max(0.2).powf(0.4);
                        crate::smoke::source(crate::smoke::Source { fuel: 0.0, burn: 0.0, age0: 0.0, at: (bm.x + up.0 * 1.0 * rg, bm.y + up.1 * 1.0 * rg), r: rg, dust: if bm.nuclear { 0.002 * k } else { 0.0 }, soot: if bm.nuclear { 0.0004 * k } else { 0.01 * k }, steam: 0.0, heat: hot, vel: (0.0, 0.0), take: 0.0, size });
                    }
                    // (Dust at the ground under it, a little narrower than
                    // it, for the inflow under the rising fireball to draw
                    // up into its stem. Poured over a dome 1.5 times its
                    // width at once, a 1 Mt blast's dust stood as an opaque
                    // dome 2.5 km high that hid everything moving in it.)
                    if gage < 4.0 {
                        let k = (dtf / 4.0) as f32;
                        crate::smoke::source(crate::smoke::Source { fuel: 0.0, burn: 0.0, age0: 0.0, at: (bm.x + up.0 * 0.15 * r, bm.y + up.1 * 0.15 * r), r: 0.6 * r, dust: 0.02 * k, soot: 0.0, steam: 0.0, heat: 0.0, vel: (0.0, 0.0), take: 0.0, size });
                    }
                    // While the fireball is drawn, the air's hot gas is held
                    // with it: where it is, as big, rising as it rises, so
                    // when it fades the cloud is already where it was. (Put
                    // in once at the ground, the gas rose slower and smaller
                    // than the drawn fireball, which broke up high over a
                    // separate pale dome: the art critic, 12 Dec, "one
                    // explosion, not parts".) Only the air dragged toward its
                    // rise (`smoke_hold_take`): heat held there as well made
                    // the air expand every step, which blew the smoke out
                    // into a shell round the fireball (filmed, 12 Dec).
                    if gage >= tf {
                        if let Some((fx, fy, fr)) = fireball_now(bm, gage) {
                            let t = (gage - tf).max(0.0);
                            let w = (crate::cine::thermal_rise(bm, t + 0.1) - crate::cine::thermal_rise(bm, t)) / 0.1;
                            let take = crate::tune::screen("smoke_hold_take", 0.15) as f32;
                            crate::smoke::source(crate::smoke::Source { fuel: 0.0, burn: 0.0, age0: 0.0, at: (fx, fy), r: 0.9 * fr, dust: 0.0, soot: 0.0, steam: 0.0, heat: 0.0, vel: ((up.0 * w) as f32, (up.1 * w) as f32), take, size });
                        }
                    }
                }
            }
            // What runs out along the ground, by the game's clock (drawn
            // first: it reaches far past the rest).
            if budget > 0 {
                let start = pos.len();
                // (A charge's air blast raises the ground's dust where its
                // front crosses it, in the smoke module: smoke/mod.rs.)
                // A buried charge on a body with no air (no air blast to
                // draw): dust thrown up off the jumping ground as the shock
                // gets to each place (`Boom::spall_m` either side), settling
                // out over a second and a half. (The ground itself flies as
                // the simulation throws it.)
                let sd = age - bm.t_surface as f64;
                if bm.buried && bm.air_m <= 0.0 && bm.spall_m > 0.0 && sd >= 0.0 && sd < SPALL_DUST_S {
                    let rr = (bm.x * bm.x + bm.y * bm.y).sqrt().max(1.0);
                    let a0 = bm.y.atan2(bm.x);
                    let g0 = rr + bm.depth_m.max(0.0) as f64;
                    let d = bm.depth_m.max(0.0) as f64;
                    let sr = bm.shock_mps as f64 * age;
                    let front = if sr > d { (sr * sr - d * d).sqrt().min(bm.spall_m as f64) } else { 0.0 };
                    let (cx, cy) = (a0.cos() * g0, a0.sin() * g0);
                    let span = bm.spall_m as f64 + 30.0;
                    if front > 0.0 && cx > l - span && cx < r + span && cy > b - span && cy < t + span {
                        let fade = (1.0 - sd / SPALL_DUST_S) as f32;
                        let seed = dft_sim::noise::hash((bm.x * 8.0) as i64 as u64, (bm.y * 8.0) as i64, (bm.t * 10.0) as i64, 0x5BA1);
                        let n = ((front * 0.8) as usize).clamp(12, 600);
                        let m = (bm.spall_m * 0.008).clamp(1.0, 4.0);
                        for i in 0..n as u64 {
                            let un = |j: u64| crate::rnd::unit(seed, i * 4 + j);
                            let x = (un(0) * 2.0 - 1.0) * front;
                            let ga = a0 + x / g0;
                            let rise = un(1) * (1.0 + 6.0 * sd) * (1.0 - x.abs() / (bm.spall_m as f64 + 1.0)).max(0.2);
                            let gg = ground_at(ga).unwrap_or(g0) + rise + 0.5;
                            // (A puff of the world's own cells: look.rs rule 7.)
                            let fm = crate::look::fine_m(&v, n as f64, m as f64 * 1.8, 60_000.0);
                            crate::look::puff(&v, (ga.cos() * gg, ga.sin() * gg), m as f64 * 1.8, fm, (ga.cos(), ga.sin()), &crate::look::DUST, 0.25 + 0.5 * un(2), 0.5 * fade * (0.5 + 0.5 * un(3) as f32), seed ^ i, &under);
                        }
                    }
                }
                budget = budget.saturating_sub((pos.len() - start) / 6);
            }
            let reach = (size * 3.0 + 60.0).max(bm.fireball_m as f64 * 2.5).max(bm.glow_m as f64).max(bm.fissure_m * 1.6);
            if bm.x < l - reach || bm.x > r + reach || bm.y < b - reach || bm.y > t + reach || budget == 0 {
                continue;
            }
            // Its cinematic beats, shared by every kind (see cine.rs).
            {
                let start = pos.len();
                let gr = crate::paint::Ground { at: &ground_at, under: &under, open: &open, was: &was };
                let lift = lifts.iter().find(|l| l.seed == bm.seed).map(|l| (l.t - bm.t, l.dur));
                if !crate::fx::hidden('c') {
                    { let _s = bevy::log::info_span!("fx cine").entered(); crate::cine::draw(&mut pos, &mut col, &v, bm, age, &gr, lift); }
                }
                budget = budget.saturating_sub((pos.len() - start) / 6);
            }
            // A fissure charge: its dart, cracks, explosive and detonation,
            // all its own (see fissure.rs).
            if bm.fissure_m > 0.0 {
                let start = pos.len();
                let gr = crate::paint::Ground { at: &ground_at, under: &under, open: &open, was: &was };
                { let _s = bevy::log::info_span!("fx fissure").entered(); crate::fissure::draw(&mut pos, &mut col, &v, bm, age, &gr, (real * 60.0) as u64); }
                budget = budget.saturating_sub((pos.len() - start) / 6);
                continue;
            }
            // Its light: a flash, fading as it burns out.
            let fade = (1.0 - age / life).clamp(0.0, 1.0) as f32;
            let anti = bm.charge == dft_sim::charge::Charge::Antimatter;
            // (An antimatter charge's in violet and white, never fire's
            // colours: see antimatter.rs.)
            // (In steps of the palette: until 9 Dec antimatter's blended
            // smoothly between its stops, colours on no palette.)
            let pal = |q: f32| if anti { crate::look::PLASMA.at(q as f64) } else { heat(q) };
            // (Not a buried one's, after its flash: a light at the charge
            // for seconds lit the rock all round it, a glowing cone up
            // through solid ground to the crater; its gas glows where the
            // ground is open, cine.rs `Cavity`. 4 Dec.)
            if !bm.buried {
                crate::fx::emit(bm.x, bm.y, (size * 1.4 + 8.0) * crate::tune::spectacle(dft_sim::spectacle::Part::Light), if anti { [210.0, 190.0, 255.0] } else { [255.0, 200.0, 140.0] }, 2.2 * fade * fade);
            }
            let seed = dft_sim::noise::hash((bm.x * 8.0) as i64 as u64, (bm.y * 8.0) as i64, (*at * 10.0) as i64, 0xB0_0B);
            let u = |k: u64| crate::rnd::unit(seed, k);
            // Opacity in quarters, dithered by each piece's own roll (rule 8).
            let quarter = |a: f32, k: u64| crate::look::alpha_dither(a, u(k) - 0.5);
            // Up (away from the body), and along the ground.
            let rr = (bm.x * bm.x + bm.y * bm.y).sqrt().max(1.0);
            let (ux, uy) = (bm.x / rr, bm.y / rr);
            let g = 9.0;
            if bm.buried {
                // Underground (all by the game's clock): a white-hot flash of
                // light lighting the rock far round, gone in under a second;
                // a shock ring of blocks racing out past the blast's reach,
                // white at its front with dust behind, fading (the proving
                // ground's rings); and the broken rock's heat, glowing and
                // fading.
                // (A conventional charge's flash is small and short, and it
                // melts nothing: it leaves no glow.)
                let max = bm.size_m as f64;
                let (flash_s, flash_k) = if bm.nuclear { (0.8, 1.0) } else { (0.15, 0.6) };
                let fl = (1.0 - age / flash_s).max(0.0) as f32;
                if fl > 0.0 {
                    let c = if anti { [225.0, 210.0, 255.0] } else { [255.0, 235.0, 190.0] };
                    crate::fx::emit(bm.x, bm.y, max * 1.4 * flash_k, c, 3.0 * flash_k as f32 * fl * fl);
                }
                // The ring runs at the shock's own speed through the rock
                // (kilometres a second), so it reaches the ground over the
                // charge when the simulation has it do so (`t_surface`): at
                // full speed it crosses a 10 kt blast's 80 m of rock in a frame
                // or two, slowed down it can be watched. Out to 1.3 times the
                // blast's size, and past the ground over it.
                let ring_end = (max * 1.3).max(bm.depth_m as f64 * 1.2);
                let ring_r = bm.shock_mps as f64 * age;
                if ring_r < ring_end {
                    let q = ring_r / ring_end;
                    let a = (1.0 - q) as f32;
                    let mut seen = std::collections::HashSet::new();
                    // (In blocks about a pixel across, whole metres, on their
                    // own grid, and only those on screen: in metre blocks a
                    // 100 Mt to 100 Gt ring was hundreds of thousands of
                    // blocks a frame, a thirtieth of a pixel each zoomed out,
                    // 10 to 30 ms frames for its first seconds; 1 Dec.)
                    let bs = v.mpp.max(1.0).round();
                    // Ragged, in the rock only: its radius wanders by a few
                    // per cent round the charge (the rock is not the same
                    // everywhere), a block in four left out, none drawn in
                    // the open (the air over the ground, the shaft). (Until
                    // 8 Dec a clean circle of pixel blocks, carried on up
                    // into the sky: the second skeptical pass, "a thin
                    // smooth circle".)
                    let ph = [u(70) * 6.283, u(71) * 6.283, u(72) * 6.283];
                    let wander = |ang: f64| 1.0 + 0.07 * (3.0 * ang + ph[0]).sin() + 0.045 * (7.0 * ang + ph[1]).sin() + 0.03 * (13.0 * ang + ph[2]).sin();
                    // (A broken band of the rock crumbling, an eighth of
                    // its radius deep, not a line traced round: one block
                    // wide it still read as a drawn circle, 8 Dec. How
                    // strong: the spectacle lever's `shock_ring`; a shock in
                    // rock is not really seen.)
                    let ring_k = 0.45 * crate::tune::spectacle(dft_sim::spectacle::Part::ShockRing) as f32;
                    let band = (0.12 * ring_r).max(3.0 * bs) / bs;
                    // (Its dust trails it by a share of how far it goes, as
                    // the proving ground's did by a metre or two at 10 kt.)
                    // (The rock crumbling, in dust's colours: until 9 Dec
                    // white, orange and grey of no palette painted over the
                    // strata, fire-coloured round antimatter too; at the
                    // lever's top an opaque ring. At most half opaque, in
                    // quarters.)
                    for (k, (back, c)) in [(0.0, crate::look::DUST.at(0.0)), (0.02, crate::look::DUST.at(0.4)), (0.04, crate::look::DUST.at(0.8))].into_iter().enumerate() {
                        let rr_ = (ring_r - back * ring_end).max(0.0);
                        let n = ((rr_ * 6.0 / bs) as usize).max(24);
                        let deep = (band.ceil() as usize).clamp(1, 12);
                        for i in 0..n * deep {
                            let (i, dj) = (i / deep, i % deep);
                            let ang = (i as f64 + 0.5 * k as f64) / n as f64 * std::f64::consts::TAU;
                            let r_here = rr_ * wander(ang) - dj as f64 * bs;
                            let cc = (((bm.x + ang.cos() * r_here) / bs).round() * bs, ((bm.y + ang.sin() * r_here) / bs).round() * bs);
                            if cc.0 < vl - bs || cc.0 > vr + bs || cc.1 < vb - bs || cc.1 > vt + bs {
                                continue;
                            }
                            let key = ((cc.0 / bs) as i64, (cc.1 / bs) as i64);
                            // (Half its blocks left out, more of them deeper
                            // in the band: it frays behind its front.)
                            let keep = 0.5 * (1.0 - dj as f64 / deep as f64);
                            if crate::rnd::unit(dft_sim::noise::hash(key.0 as u64, key.1, k as i64, seed), 3) > keep || open(cc.0.floor() as i64, cc.1.floor() as i64) {
                                continue;
                            }
                            if seen.insert(key) {
                                let g = crate::rnd::unit(dft_sim::noise::hash(key.0 as u64, key.1, k as i64, seed), 4) - 0.5;
                                block(&mut pos, &mut col, cc.0, cc.1, bs as f32, [c[0], c[1], c[2], crate::look::alpha_dither((a * (0.9 - 0.25 * k as f32) * ring_k).min(0.5), g)]);
                            }
                        }
                    }
                }
                // (Its heat's light after the flash comes from its gas, where
                // the ground is open: cine.rs `Cavity`. Until 4 Dec a light
                // at the charge lit the rock all round it, a glowing cone
                // through solid ground.)
                continue;
            }
            let start = pos.len();
            // A charge in the open on a body with air: its fireball (by the
            // game's clock, as the simulation has it vaporise what is in it).
            // It grows to full size quickly (as the time to the 0.4), white-hot
            // and lighting everything round; then rises, swelling and cooling
            // through yellow, orange and red to smoke. A nuclear one's is huge
            // and lasts seconds; a conventional one's, its hot gas, is small,
            // orange and gone in a moment. On the ground it is a dome.
            // An antimatter charge in the open: its glowing air, lightning,
            // needles and sparks, the ground's skin, the haze after, the
            // camera speckled (see antimatter.rs).
            if bm.glow_m > 0.0 {
                let kt = (bm.size_m as f64 / 2.2 / 14.0).powi(3);
                let gr = crate::antimatter::Ground { at: &ground_at, under: &under, open: &open, was: &was };
                { let _s = bevy::log::info_span!("fx antimatter").entered(); crate::antimatter::draw(&mut pos, &mut col, &v, bm, age, kt, &gr, (real * 60.0) as u64); }
            }
            let ball = bm.fireball_m as f64 * crate::tune::spectacle(dft_sim::spectacle::Part::FireballSize);
            let ball_life = fireball_life(bm);
            // (DFT_HIDE=x: left out.)
            if ball > 0.0 && age < ball_life && !crate::fx::hidden('x') {
                let tf = (bm.fireball_s as f64).max(0.01);
                let grow = (age / tf).min(1.0).powf(0.4);
                let q = if age < tf { 0.0 } else { ((age - tf) / (ball_life - tf).max(0.1)).clamp(0.0, 1.0) };
                // (Its hot gas rising as a buoyant thermal: cine.rs. Until 9
                // Dec a nuclear one rose at a set 0.12 of its radius a
                // second, and an antimatter charge's core sped up at 17 g.)
                let tt = (age - tf).max(0.0);
                let rise = crate::cine::thermal_rise(bm, tt);
                let rad = ball * grow.max(0.03) * (1.0 + 0.35 * q);
                let (cx, cy) = (bm.x + ux * rise, bm.y + uy * rise);
                let glow = (1.0 - q) as f32;
                let light = if anti { [225.0, 215.0, 255.0] } else { [255.0, 235.0, 200.0] };
                // (Blinding as it forms, then dimming fast: at full strength
                // over its whole life a big one's light washed everything for
                // two and a half of its radii pure white for ten seconds and
                // more, the ground and what it threw lost in it: 3 Dec.)
                let dim = if age < tf { 1.0 } else { glow * glow * glow };
                crate::fx::emit(cx, cy, (rad * 2.5 + 20.0) * crate::tune::spectacle(dft_sim::spectacle::Part::Light), light, if bm.nuclear { 2.6 } else { 1.6 } * dim);
                // The shared cloud (look.rs): fire's or plasma's blocks,
                // hottest at its heart, boiling, cooling down the palette
                // and breaking up from its edge. (It was a smooth ball of
                // triangles, which read as a smudge: Benjamin, 30 Nov.)
                // (Thinning as it goes to smoke: its cloud, cine.rs's
                // `Mushroom`, takes over.)
                let alpha = crate::look::envelope(age, ball_life, 0.0, 0.4 * ball_life) as f32;
                let qq = q * q.sqrt();
                let cl = if anti {
                    // An antimatter charge's leftover core: plasma, drawn
                    // out into a teardrop as it rises away and fades,
                    // dulling and breaking up.
                    crate::look::Cloud { c: (cx, cy), up: (ux, uy), r: rad * (1.0 - 0.3 * qq), tall: 1.0 + 0.4 * qq, low: 1.0 + 1.4 * qq, heat: q, pal: &crate::look::PLASMA, base: 0.0, rag: 0.3 + 0.5 * q, holes: (q - 0.35).max(0.0) * 1.4, alpha, seed, t: age, blocks: 160_000.0, grain_r: ball * 1.35 * 2.4 * 1.35, churn_r: ball }
                } else {
                    // (Its grain no bigger than it is while it grows: sized
                    // for the grown ball, the first moments' small ball had
                    // no lumps at all, a smooth disc pasted on; 7 Dec.)
                    let grain = ball * 1.35 * 1.25 * 1.35;
                    let grain = if age < tf { grain.min(rad * 2.0).max(grain * 0.08) } else { grain };
                    crate::look::Cloud { c: (cx, cy), up: (ux, uy), r: rad, tall: 1.0 + 0.25 * q, low: 0.9, heat: q, pal: &crate::look::FIRE, base: if bm.nuclear { 0.0 } else { 0.22 }, rag: if age < tf { 0.3 } else { 0.22 + 0.35 * q }, holes: (q - 0.5).max(0.0) * 1.6, alpha, seed, t: age, blocks: 160_000.0, grain_r: grain, churn_r: ball }
                };
                { let _s = bevy::log::info_span!("fx fireball").entered(); crate::look::cloud(&mut pos, &mut col, &v, &cl, &under); }
            }
            // The core: a ragged white-hot knot, gone in a blink (inside a
            // fireball, not seen).
            let core_t = 0.12 + 0.02 * size.sqrt();
            if age < core_t && ball <= 0.0 {
                let q = (age / core_t) as f32;
                let rad = size * 0.32 * (0.6 + 0.8 * q as f64);
                let n = ((rad * rad * 1.5) as usize).clamp(8, 900);
                for i in 0..n {
                    let a = u(i as u64 * 3) * std::f64::consts::TAU;
                    let d = u(i as u64 * 3 + 1).sqrt() * rad;
                    let c = pal(q * 0.3 + 0.1 * u(i as u64 * 3 + 2) as f32);
                    block(&mut pos, &mut col, bm.x + a.cos() * d, bm.y + a.sin() * d, 1.0, [c[0], c[1], c[2], 1.0 - q * 0.5]);
                }
            }
            // The fire: blocks flung out, slowed by their own smoke, cooling.
            // (An antimatter charge's small white core too, while its air
            // glows: the swarm's lights showed through it as a green dot.)
            let ball_now = fireball_now(bm, age).or_else(|| (bm.charge == dft_sim::charge::Charge::Antimatter && bm.fireball_m > 0.0 && age < 0.5 * crate::antimatter::GLOW_LIFE_S).then(|| (bm.x, bm.y, bm.fireball_m as f64 * 1.2)));
            // (A nuclear fireball's own fire is the fireball: blocks flung
            // out of it, an explosive's look, with the lever only, none at
            // its real end; a 10 Mt air burst rained glitter under it.)
            // (None up to today's look: at it, a 10 Mt burst threw a ring of
            // white specks 1.6 km out in half a second; from there to the
            // movie end, all of them.)
            let nuke_fire = if bm.nuclear { ((crate::tune::screen("spectacle", 0.35) - 0.35) / 0.65).clamp(0.0, 1.0) } else { 1.0 };
            let fire = if crate::fx::hidden('f') { 0 } else { ((40.0 + size * 10.0) * crate::tune::spectacle(dft_sim::spectacle::Part::FlungFire) * nuke_fire).min(4000.0) as usize };
            for i in 0..fire {
                let k = 1000 + i as u64 * 5;
                let a = u(k) * std::f64::consts::TAU;
                let sp = size * (0.6 + 1.6 * u(k + 1)) * if u(k + 4) < 0.15 { 2.0 } else { 1.0 };
                let own = life * (0.35 + 0.65 * u(k + 2));
                if age > own {
                    continue;
                }
                let q = (age / own) as f32;
                // Distance with drag: quick out, then hanging.
                let dist = sp * (1.0 - (-age * 3.0).exp()) / 3.0 * 2.2;
                let rise = (age * age * 1.2) * (0.5 + u(k + 3)) * q as f64 * 3.0;
                let (x, y) = (bm.x + a.cos() * dist + ux * rise, bm.y + a.sin() * dist + uy * rise);
                // (Not in the ground: flung down into it, they twinkled
                // white all through the rock under a blast in the open:
                // Benjamin, 4 Dec.)
                if under(x, y) || !open(x.floor() as i64, y.floor() as i64) {
                    continue;
                }
                // (Nor inside a glowing fireball, hidden in its white-hot
                // gas: drawn over it, a 1 Mt one's were thousands of red
                // pixels peppered through it; 8 Dec.)
                if ball_now.is_some_and(|(cx, cy, r)| (x - cx).hypot(y - cy) < 0.9 * r) {
                    continue;
                }
                let c = pal(q * 1.05);
                // (A metre or two, as the world's own cells: look.rs rule
                // 7. Up to nine, they were squares 15 pixels across.)
                let m = if u(k + 3) < 0.3 + 0.4 * q as f64 { 2.0 } else { 1.0 };
                let alpha = quarter(if q < 0.6 { 1.0 } else { 1.0 - (q - 0.6) / 0.4 } * 0.95, k + 4);
                if anti {
                    // (Streaks of plasma, not squares: from where it was a
                    // moment ago to where it is.)
                    let ta = (age - 0.06).max(0.0);
                    let da = sp * (1.0 - (-ta * 3.0).exp()) / 3.0 * 2.2;
                    let ra = (ta * ta * 1.2) * (0.5 + u(k + 3)) * q as f64 * 3.0;
                    let back = (bm.x + a.cos() * da + ux * ra, bm.y + a.sin() * da + uy * ra);
                    // (In the world's blocks: until 9 Dec smooth lines fading
                    // from nothing along their length.)
                    crate::paint::block_line(&mut pos, &mut col, &v, back, (x, y), m, [c[0], c[1], c[2], alpha]);
                } else {
                    block(&mut pos, &mut col, x, y, m as f32, [c[0], c[1], c[2], alpha]);
                }
            }
            // The shock: a ring of dust racing out and thinning. (Not for a
            // charge's air blast, drawn above running out along the ground
            // at its own speed: this ring trailed the machines it threw.)
            let ring_t = 0.9 + 0.04 * size;
            if age < ring_t && bm.air_m <= 0.0 {
                let q = (age / ring_t) as f32;
                let rad = size * 2.6 * (age / ring_t).powf(0.45);
                let n = ((rad * 1.2) as usize).clamp(16, 800);
                for i in 0..n {
                    let a = (i as f64 + u(5000 + i as u64)) / n as f64 * std::f64::consts::TAU;
                    let d = rad * (0.93 + 0.1 * u(6000 + i as u64));
                    let c = crate::look::DUST.at(0.2 + 0.6 * q as f64);
                    let (x, y) = (bm.x + a.cos() * d, bm.y + a.sin() * d);
                    if under(x, y) || !open(x.floor() as i64, y.floor() as i64) {
                        continue;
                    }
                    block(&mut pos, &mut col, x, y, 1.0, [c[0], c[1], c[2], quarter((1.0 - q) * 0.55, 7000 + i as u64)]);
                }
            }
            // Embers: arcing out and falling back, with short trails.
            // (A nuclear fireball throws none really, it swallows what is
            // near: with the lever, none at its real end. At most 60 to 180
            // m/s, a streak from where each was a tenth of a second ago:
            // flung at up to a kilometre a second, a 1 Mt blast's four
            // trail points each lay 50 m apart, rays of dots all round it;
            // the accuracy pass, 8 Dec.)
            let lever = crate::tune::screen("spectacle", 0.35);
            let nuke_k = if bm.nuclear { (lever / 0.35).clamp(0.0, 3.0) } else { 1.0 };
            let embers = ((14.0 + size * 2.5) * crate::tune::spectacle(dft_sim::spectacle::Part::Embers) * nuke_k).min(1600.0) as usize;
            for i in 0..embers {
                let k = 9000 + i as u64 * 5;
                let a = u(k) * std::f64::consts::TAU;
                let sp = (size * (1.2 + 2.2 * u(k + 1)) + 10.0).min(60.0 + 120.0 * u(k + 3));
                let own = life * (0.5 + 0.5 * u(k + 2));
                if age > own {
                    continue;
                }
                let (vx, vy) = (a.cos() * sp, a.sin() * sp);
                let at = |tt: f64| (bm.x + vx * tt - ux * 0.5 * g * tt * tt, bm.y + vy * tt - uy * 0.5 * g * tt * tt);
                let (x, y) = at(age);
                // (Not in the ground: flung down into it, embers and the
                // swarm's blinking lights streaked white through the rock
                // under a blast in the open: "little checkerboards of
                // white blocks underground ... blinking", Benjamin, 4 Dec.)
                if under(x, y) || !open(x.floor() as i64, y.floor() as i64) {
                    continue;
                }
                let back = at((age - 0.1).max(0.0));
                let q = (age / own) as f32;
                let c = pal(0.08 + q * 0.4);
                // (In the world's blocks, a metre: until 9 Dec smooth thin
                // lines fading in along their length, off the grid.)
                crate::paint::block_line(&mut pos, &mut col, &v, back, (x, y), 1.0, [c[0], c[1], c[2], quarter(1.0 - q, k + 4)]);
            }
            // The swarm's lights from the wreckage, going out as they fall.
            let lights_n = ((size * 0.8) as usize).clamp(4, 160);
            for i in 0..lights_n {
                let k = 20000 + i as u64 * 4;
                let a = u(k) * std::f64::consts::TAU;
                let sp = size * (0.5 + 1.2 * u(k + 1)) + 4.0;
                let own = life * (0.6 + 0.4 * u(k + 2));
                if age > own {
                    continue;
                }
                let (x, y) = (bm.x + a.cos() * sp * age - ux * 0.5 * g * age * age, bm.y + a.sin() * sp * age - uy * 0.5 * g * age * age);
                if under(x, y) || !open(x.floor() as i64, y.floor() as i64) {
                    continue;
                }
                // (Not inside a glowing fireball: a green dot in its middle
                // in its first instants; 8 Dec.)
                if ball_now.is_some_and(|(cx, cy, r)| (x - cx).hypot(y - cy) < 0.95 * r) {
                    continue;
                }
                // (Fading in quarters, not blinking: until 9 Dec they
                // switched between full and a third three to seven times a
                // second; "nothing blinks", art-style.md.)
                let q = (age / own) as f32;
                block(&mut pos, &mut col, x, y, 0.8, [lc[0], lc[1], lc[2], quarter(1.0 - q, k + 3)]);
            }
            budget = budget.saturating_sub((pos.len() - start) / 6);
        }
        // Kinetic strikes coming in, their trails and the spotter's mark.
        { let _s = bevy::log::info_span!("fx kinetic").entered(); crate::kinetic::draw(&v, now, &crate::paint::Ground { at: &ground_at, under: &under, open: &open, was: &was }); }
        { let _s = bevy::log::info_span!("fx ion").entered(); crate::ion::draw(&v, now, &crate::paint::Ground { at: &ground_at, under: &under, open: &open, was: &was }); }
        // A buried blast's dome bursting (the simulation's `Vent`), by the
        // game's clock: a nuclear charge's hot gas and glowing rock let out,
        // a glow over the crater and a column of glowing blocks rising and
        // cooling; a conventional charge's a puff of brown fumes and dust,
        // with no glow. (The ground itself flies as the simulation throws it.)
        for (vn, fired) in vents.iter_mut() {
            let age = now - vn.t;
            // (DFT_HIDE=e: left out.)
            if age < 0.0 || crate::fx::hidden('e') {
                continue;
            }
            let size = vn.size_m.max(4.0) as f64;
            let reach = size * 2.0 + 60.0;
            if vn.x < l - reach || vn.x > r + reach || vn.y < b - reach || vn.y > t + reach || budget == 0 {
                continue;
            }
            let start = pos.len();
            let life = vent_life(vn.size_m);
            let fade = (1.0 - age / life).clamp(0.0, 1.0) as f32;
            let rr = (vn.x * vn.x + vn.y * vn.y).sqrt().max(1.0);
            let (ux, uy) = (vn.x / rr, vn.y / rr);
            // Under the ground, but not in its crater: there the screen's
            // ground is still where it was, and the cloud cut off there
            // drew a flat line over the gas filling the crater (3 Dec).
            let under_v = |x: f64, y: f64| {
                if !under(x, y) {
                    return false;
                }
                let mut da = y.atan2(x) - vn.y.atan2(vn.x);
                if da > std::f64::consts::PI {
                    da -= std::f64::consts::TAU;
                } else if da < -std::f64::consts::PI {
                    da += std::f64::consts::TAU;
                }
                !((da * rr).abs() < 0.5 * size && x.hypot(y) > rr - 0.35 * size)
            };
            if !*fired {
                *fired = true;
                if vn.nuclear {
                    crate::fx::spark(vn.x, vn.y, 40, [255.0, 170.0, 80.0], size * 0.6 + 10.0);
                } else {
                    for _ in 0..12 {
                        crate::fx::blast_dust(vn.x, vn.y, [120.0, 92.0, 60.0], size * 0.3 + 4.0, size * 0.4, 2.5);
                    }
                }
            }
            if vn.nuclear {
                crate::fx::emit(vn.x, vn.y, size * 1.2 + 8.0, [255.0, 170.0, 90.0], 2.4 * fade * fade);
            }
            // (A conventional charge's gas comes out as a sharp second pulse
            // of pressure, on a body with air: its air blast's ring, drawn
            // with its `Boom`, leaves from here now.)
            let seed = dft_sim::noise::hash((vn.x * 8.0) as i64 as u64, (vn.y * 8.0) as i64, (vn.t * 10.0) as i64, 0x7E47);
            // (The gas let out poured into the smoke module's air at the
            // crater's mouth, rising as a thermal and breaking up into the
            // air (Benjamin, 10 Dec: fluid smoke on every kind of blast; 12
            // Dec: the new smoke only). A nuclear charge's brief glow at the
            // mouth is drawn.)
            vent_fluid(vn, now, seed, &v, &under_v, &open);
            // (Its glow at the mouth painted only with `blast_gas_over_ground`:
            // see cine.rs. The fluid's own hot gas glows there.)
            if vn.nuclear && crate::tune::screen("blast_gas_over_ground", 0.0) > 0.5 {
                let fq = age / (1.0 + 0.004 * size);
                if fq < 1.0 {
                    let grow = (age / (0.25 * life)).min(1.0).powf(0.5);
                    let foot = crate::look::Cloud {
                        c: (vn.x + ux * size * 0.08, vn.y + uy * size * 0.08),
                        up: (ux, uy),
                        r: size * 0.3 * (0.6 + 0.4 * grow),
                        tall: 1.1,
                        low: 0.4,
                        pal: &crate::look::FIRE,
                        base: 0.3,
                        heat: fq,
                        rag: 0.8,
                        holes: fq * 0.9,
                        alpha: (0.95 * crate::look::envelope(fq, 1.0, 0.05, 0.5)) as f32,
                        seed: seed ^ 0xF007,
                        t: age * 8.0,
                        blocks: 120_000.0,
                        grain_r: size * 1.05 * 1.3 * 1.35,
                        churn_r: size * 0.3,
                    };
                    crate::look::cloud(&mut pos, &mut col, &v, &foot, &under_v);
                }
            }
            budget = budget.saturating_sub((pos.len() - start) / 6);
        }
        // A crater's base surge (the simulation's `Surge`), by the game's
        // clock: a low cloud of dust rolling out along the ground either side,
        // quickly at first and slowing, thickest at its rolling front, and
        // thinning away over a minute or so (greyer for a nuclear charge,
        // browner for a conventional one).
        for sg in surges.iter() {
            let age = now - sg.t;
            // (DFT_HIDE=b: left out.)
            if age < 0.0 || budget == 0 || crate::fx::hidden('b') {
                continue;
            }
            // (Its reach, slowing and life on the lever's `surge_size`;
            // the crater it comes out of as it is.)
            let ks = crate::tune::spectacle(dft_sim::spectacle::Part::SurgeSize);
            let crater_half = sg.reach_m.max(4.0) as f64 / dft_sim::swarm::SURGE_RADII;
            let reach = sg.reach_m.max(4.0) as f64 * ks;
            let span = reach + 60.0;
            if sg.x < l - span || sg.x > r + span || sg.y < b - span || sg.y > t + span {
                continue;
            }
            let life = sg.life_s.max(1.0) as f64 * ks;
            let fade = crate::look::envelope(age, life, 0.8, 0.5 * life) as f32;
            if fade <= 0.0 {
                continue;
            }
            let seed = dft_sim::noise::hash((sg.x * 8.0) as i64 as u64, (sg.y * 8.0) as i64, (sg.t * 10.0) as i64, 0x5E26);
            // (Its dust poured into the smoke module's air at the crater's
            // edges, cold and heavy,
            // running out along the ground either side and slowing: a
            // gravity current in the same fluid as the blast's other dust,
            // one painter, grain and palette, not a second fluid beside it
            // stopped at the edge of its own box (all three critics, 10 Dec).)
            {
                let tau = sg.tau_s.max(0.1) as f64 * ks;
                let dt = crate::cine::fluid_dt(seed ^ 0x5E26_F1D0, now);
                let go = (-age / tau).exp();
                // (None on a body with no air: a base surge is dust carried
                // along the ground by air. Poured there, the 2.5 km asteroid
                // had dust running out of a crater 60 to 90 s after its
                // blast, into a cloud nothing cleared; 14 Dec.)
                if dt > 0.0 && age < 3.0 * tau && !crate::smoke::vacuum() {
                    let half = crater_half;
                    let rr = sg.x.hypot(sg.y).max(1.0);
                    let (ux, uy) = (sg.x / rr, sg.y / rr);
                    let (tx, ty) = (-uy, ux);
                    let v0 = reach / tau;
                    // (None poured inside its own fireball while that
                    // glows, as flow.rs's dust isn't drawn there: poured
                    // into it, a 10 Mt blast's surge stood in the fireball
                    // as two grey domes, showing as it thinned; accuracy
                    // critic, 11 Dec. The fluid smoke's fireball being the
                    // same, see the flow.rs case below.)
                    let ball = shown.iter().filter(|(bm, _, _)| (bm.t - sg.t).abs() < 0.5 && (bm.x - sg.x).hypot(bm.y - sg.y) < 2.0 * reach).find_map(|(bm, _, _)| fireball_now(bm, now - bm.t));
                    for (i, sd) in [-1.0f64, 1.0].iter().enumerate() {
                        for j in 0..3u64 {
                            // (Its front, where it has got to, as well as its
                            // root: poured only at the crater's edge, its push
                            // was lost in a few cells and it never ran out.)
                            let f = crate::rnd::unit(seed ^ (age * 60.0) as u64, i as u64 * 8 + j);
                            let front = half + (reach - half) * (1.0 - go);
                            let o = half * 0.8 + (front - half * 0.8) * f;
                            let at = (sg.x + tx * sd * o + ux * 3.0, sg.y + ty * sd * o + uy * 3.0);
                            let vo = v0 * go * 0.8;
                            if ball.is_some_and(|(bx, by, br)| (at.0 - bx).hypot(at.1 - by) < 0.85 * br) {
                                continue;
                            }
                            crate::smoke::pour_full(at.0, at.1, 1.5, 0.2 * vo, (tx * sd * vo, ty * sd * vo), (0.2 * half) as f32, (8.0 * go * dt) as f32, 0.0, if sg.nuclear { 1.0 } else { 0.8 });
                        }
                    }
                }
            }
        }
        if pos.is_empty() {
            pos.extend_from_slice(&[[0.0; 3]; 3]);
            col.extend_from_slice(&[[0.0; 4]; 3]);
        }
        mm.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mm.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
    // The upright blocks put down while drawing the effects, for rects.rs.
    rect_frame.0 = crate::rects::take();
    crate::look::next_frame();
    crate::look::set_atmosphere(body.0.spec.atmosphere_m);
    perf.quads = quads;
    dp.mark(5);
    dp.report(&mut mem.prof);
    perf.add(crate::log::P_DRONES, t0);
}


/// How long a buried blast's heat is seen glowing (s; it was 4: Benjamin,
/// 26 Nov, it should fade fairly quickly).
const BURIED_LIFE_S: f64 = 2.5;

/// How long an explosion this big takes to burn out (seconds).

fn boom_life(size_m: f32) -> f64 {
    (1.4 + 0.06 * size_m as f64).min(6.0)
}

/// How long a dome's burst is seen (game s), for a crater this wide (m).
/// How long a buried charge's vented cloud lasts drawn as a fluid (s): it
/// rises, hangs and breaks up into the air over its second half (a game
/// rule, as a blast cloud's is: Sedan's dust hung for minutes).
fn vent_fluid_life(size_m: f32) -> f64 {
    (18.0 + 0.08 * size_m as f64).min(75.0)
}

/// A buried charge's vented cloud as a fluid: its gas and dust poured in at
/// the crater's mouth as the dome bursts and boiling out of it for a while
/// after, hot, into the one fluid that takes all of a blast's loose dust
/// (dustplume.rs), so its jets, skirt and vent are one cloud. (In a plume of
/// its own, it overlapped that one and was drawn twice over, a dark box,
/// and held in a thermal's sphere with no stem it was a smooth egg.)
fn vent_fluid(vn: &dft_sim::swarm::Vent, now: f64, seed: u64, _v: &View, _under: &(dyn Fn(f64, f64) -> bool + Sync), _open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    let age = now - vn.t;
    let size = vn.size_m.max(4.0) as f64;
    let life = vent_fluid_life(vn.size_m);
    if age > life {
        return;
    }
    let key = seed ^ 0x7E47_F1D0;
    let dt = crate::cine::fluid_dt(key, now);
    let rr = vn.x.hypot(vn.y).max(1.0);
    let up = (vn.x / rr, vn.y / rr);
    let side = (-up.1, up.0);
    let rnd = |k: u64| crate::rnd::unit(seed ^ 0x7E4F, k);
    // Poured in as the dome bursts (its first seconds), then boiling out of
    // the mouth, less and less, for a third of its life.
    // (Hard over its first half second or so, as fast as the painted one
    // rose: over a second or more, in eight small pours, the burst had no
    // shape for two seconds; cinematic and art critics, 10 Dec.)
    let t_burst = (0.04 * life).clamp(0.5, 2.0);
    let boil = if age < t_burst { 1.0 } else { (1.0 - (age - t_burst) / (0.33 * life)).max(0.0) * 0.25 };
    if boil <= 0.0 || dt <= 0.0 {
        return;
    }
    let k0 = (age * 30.0) as u64 * 16;
    // (While it bursts, along the whole column it shoots up, the dirt
    // thrown up there, not only at the mouth: poured at the mouth in cells
    // a few metres across, its push was lost at once and the burst stood
    // half as tall as the painted one's for its first two seconds
    // (cinematic and art critics, 10 Dec). After, boiling at the mouth.)
    let col = if age < 2.0 * t_burst { 2.2 * size * (1.0 - (-age * 2.5 / t_burst).exp()) } else { 0.15 * size };
    for i in 0..8u64 {
        let k = k0 + i;
        let x = (rnd(k) - 0.5) * size * 0.5;
        let z = size * 0.05 + rnd(k + 7) * col;
        let at = (vn.x + side.0 * x + up.0 * z, vn.y + side.1 * x + up.1 * z);
        let w = (size / t_burst) * (0.5 + 0.8 * rnd(k + 3));
        // (Hot gas for a nuclear charge, warm for a chemical one, mostly the
        // ground's dirt: accuracy critic, 10 Dec.)
        crate::smoke::pour_hot(at.0, at.1, w, 0.3 * w, (size * 0.15) as f32, (10.0 * boil * dt) as f32, if vn.nuclear { 1.2 } else { 0.25 }, if vn.nuclear { 1.0 } else { 0.6 });
    }
}

fn vent_life(size_m: f32) -> f64 {
    // (Its dust hangs over the crater a while: Sedan's for minutes. Until
    // 30 Nov at most 6 s, gone before a big crater's lip had formed.)
    (3.0 + 0.02 * size_m as f64).min(40.0)
}

/// How long the dust thrown up off a buried charge's jumping ground is seen
/// (game s after its shock gets there), on a body with no air.
const SPALL_DUST_S: f64 = 1.5;

/// How long (game s after it went off) a charge's rings along the ground
/// run: its air blast's out to where it no longer moves machines, or the
/// dust off its jumping ground (0 for neither).
fn ground_ring_life(bm: &dft_sim::swarm::Boom) -> f64 {
    let air = if bm.air_m > 0.0 { bm.air_t as f64 + bm.air_front.secs(bm.air_m as f64) } else { 0.0 };
    let dust = if bm.spall_m > 0.0 { bm.t_surface as f64 + SPALL_DUST_S } else { 0.0 };
    air.max(dust)
}

/// A charge going off in the open (on the ground or over it), not a drone's
/// wreck: drawn by the game's clock, as the simulation has it.
fn open_charge(bm: &dft_sim::swarm::Boom) -> bool {
    !bm.buried && bm.shock_mps > 0.0
}

/// Where a charge in the open's fireball is `age` s after it went off and
/// how big (its middle and radius, m), while it is seen and not yet thinned
/// to smoke (the first two thirds of its life); none otherwise. (As drawn
/// in `draw`; antimatter's core excepted.)
fn fireball_now(bm: &dft_sim::swarm::Boom, age: f64) -> Option<(f64, f64, f64)> {
    let ball = bm.fireball_m as f64 * crate::tune::spectacle(dft_sim::spectacle::Part::FireballSize);
    let life = fireball_life(bm);
    if ball <= 0.0 || age < 0.0 || age > 0.67 * life || bm.charge == dft_sim::charge::Charge::Antimatter {
        return None;
    }
    let tf = (bm.fireball_s as f64).max(0.01);
    let grow = (age / tf).min(1.0).powf(0.4);
    let q = if age < tf { 0.0 } else { ((age - tf) / (life - tf).max(0.1)).clamp(0.0, 1.0) };
    let rise = crate::cine::thermal_rise(bm, (age - tf).max(0.0));
    let rr = bm.x.hypot(bm.y).max(1.0);
    Some((bm.x + bm.x / rr * rise, bm.y + bm.y / rr * rise, ball * grow.max(0.03) * (1.0 + 0.35 * q)))
}

/// How long a charge in the open's fireball is seen (game s; 0 for none): a
/// nuclear one's some seconds, longer the bigger (7.5 s at 10 kt, at most
/// 14); a conventional one's about a second.
pub(crate) fn fireball_life(bm: &dft_sim::swarm::Boom) -> f64 {
    if bm.fireball_m <= 0.0 {
        return 0.0;
    }
    let tf = (bm.fireball_s as f64).max(0.01);
    let k = crate::tune::spectacle(dft_sim::spectacle::Part::FireballLife);
    let today = if bm.nuclear { (3.0 + 6.0 * tf).min(14.0) } else { (0.5 + 10.0 * tf).min(2.5) };
    if !bm.nuclear {
        return k * today;
    }
    // A nuclear one's real glow: some 25 times the time to its flash's peak
    // (0.042 s x kt^0.44: 3 s at 10 kt, 21 s at 1 Mt). At the lever's real
    // end that, at today's today's, past it today's times the lever: between
    // real and today by the lever's own measure (its anchors). (Today's
    // times the lever alone gave a 1 Mt fireball 6 s at the real end, a
    // third of its real glow: the accuracy pass, 8 Dec.)
    let kt = (bm.size_m as f64 / 2.2 / 14.0).powi(3).max(1e-3);
    let real = 25.0 * 0.042 * kt.powf(0.44);
    // (Today's never shorter than the real glow: capped at 14 s, a 10 Mt
    // fireball glowed 14 s at today's lever against some 60 s real, so
    // raising the lever from its real end shortened it, against the lever's
    // contract that its parts only grow from there; accuracy critic, 11 Dec.)
    let today = today.max(real);
    let a = dft_sim::spectacle::at(dft_sim::spectacle::Part::FireballLife, 0.0);
    if k >= 1.0 || a >= 1.0 {
        return k * today;
    }
    let s = ((k.max(a)).ln() - a.ln()) / -a.ln();
    real * (today / real).powf(s)
}

/// A drone that may show this frame: where its leg and swirl put it, and how
/// far into a flight it is (`flight_env`: 0 at either end, 1 mid-flight).
struct Seen {
    id: u32,
    x: f64,
    y: f64,
    state: u8,
    env: f32,
    /// Its way of flight (a unit vector).
    dir: (f32, f32),
    /// Its flock (`flock_key`).
    flock: u64,
}

/// Which flock a drone's flight belongs to: its hauler's end of the flight
/// (where it set off, flying out; where it is going, flying home).
fn flock_key(leg: &Leg) -> u64 {
    let hub = if leg.state == 2 { leg.to } else { leg.from };
    dft_sim::noise::hash((hub.0 * 0.25).round() as i64 as u64, (hub.1 * 0.25).round() as i64, 0, 0x6A11)
}

/// A drone in flight shoved out of the stream by another (real time `t`,
/// shoved along `dir`, flying along `way`).
#[derive(Clone, Copy)]
struct Knock {
    t: f64,
    dir: (f64, f64),
    way: (f64, f64),
}

/// A drone lunging at another (real time `t`; `hit` once it has landed).
#[derive(Clone, Copy)]
struct Lunge {
    t: f64,
    victim: u32,
    hit: bool,
}

/// Shoving in flight, remembered from frame to frame: lunges under way,
/// drones knocked out lately, and each flock's last shove (by its cycle).
#[derive(Default)]
struct Shoves {
    lunges: std::collections::HashMap<u32, Lunge>,
    knocks: std::collections::HashMap<u32, Knock>,
    fired: std::collections::HashMap<u64, u64>,
}

/// Shoving in flight (cutters racing each other to the rock): about once
/// every SHOVE_EVERY_S in each flock (seconds of real time, varying by
/// flock; rare but noticeable), one of its drones in flight lunges at the
/// nearest beside it (within LUNGE_M); the one hit is knocked aside, drops
/// back along the stream and works its way in again further back, over
/// KNOCK_S.
const SHOVE_EVERY_S: (f64, f64) = (12.0, 18.0);
const LUNGE_S: f64 = 0.3;
const LUNGE_M: f64 = 3.0;
const KNOCK_S: f64 = 2.6;
/// How far the one hit is knocked aside, and how far back it drops (m).
const KNOCK_SIDE_M: f64 = 2.2;
const KNOCK_BACK_M: f64 = 4.0;

/// A swell that rises to 1 at `peak` seconds and dies away after.
fn swell(tau: f64, peak: f64) -> f64 {
    if tau <= 0.0 {
        return 0.0;
    }
    let u = tau / peak;
    u * (1.0 - u).exp()
}

/// 0 at either end of a flight (and while not flying), rising to 1 in the
/// middle: formation fades in after take-off and out before arrival, so
/// every drone still reaches its cell exactly. Short hops barely gather.
fn flight_env(leg: &Leg, t: f64) -> f64 {
    if leg.state != 1 && leg.state != 2 {
        return 0.0;
    }
    let (dx, dy) = (leg.to.0 - leg.from.0, leg.to.1 - leg.from.1);
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 1e-6 {
        return 0.0;
    }
    let k = ((t - leg.t0) * leg.speed / dist).clamp(0.0, 1.0);
    (k * std::f64::consts::PI).sin() * (dist / 40.0).min(1.0)
}

/// How far a drone is ever pulled out of its own line (m).
const FORM_MAX_M: f64 = 3.0;
/// How far a flying drone feels its neighbours (m), and the spacing it keeps.
const FORM_R: f64 = 7.0;
const FORM_SEP: f64 = 1.6;
/// It heeds at most this many neighbours (starlings heed about seven; a
/// few more keep it smooth as neighbours come and go).
const FORM_NEIGHBOURS: usize = 12;
/// More drones in flight in view than this: no formation (too small to see
/// apart anyway, and it would cost).
const FORM_MOST: usize = 60_000;

/// Flocking for drones in flight, drawing only (the simulation's flights are
/// legs; this bends them for the eye). Reynolds' boids with smooth weights
/// so nothing jumps from frame to frame: each flying drone is drawn toward
/// the middle of its neighbours flying the same way (cohesion: loose
/// streams gather into ribbons) and pushed off any too close (separation),
/// all faded by `flight_env` so take-off and arrival stay exact. Neighbours
/// come from a grid of FORM_R squares (Reynolds' spatial hashing). Returns
/// the pull for each of `seen`, in metres (empty: none).
fn formation(seen: &[Seen], pool: &ComputeTaskPool, real_t: f64, sh: &mut Shoves) -> Vec<(f64, f64)> {
    sh.knocks.retain(|_, k| real_t - k.t < KNOCK_S && real_t >= k.t);
    sh.lunges.retain(|_, l| real_t - l.t < LUNGE_S && real_t >= l.t);
    if sh.fired.len() > 20_000 {
        sh.fired.clear();
    }
    let flying: Vec<u32> = (0..seen.len() as u32).filter(|&i| seen[i as usize].env > 0.02).collect();
    if flying.len() < 2 || flying.len() > FORM_MOST {
        return Vec::new();
    }
    let key = |x: f64, y: f64| ((x / FORM_R).floor() as i64, (y / FORM_R).floor() as i64);
    let mut grid: std::collections::HashMap<(i64, i64), Vec<u32>> = std::collections::HashMap::with_capacity(flying.len() / 2);
    for &i in &flying {
        let d = &seen[i as usize];
        grid.entry(key(d.x, d.y)).or_default().push(i);
    }
    let grid = &grid;
    // (its pull, and the nearest beside it within LUNGE_M)
    let pulls: Vec<(u32, (f64, f64), Option<u32>)> = flying
        .par_chunk_map(pool, 4096, |_, part| {
            let mut out = Vec::with_capacity(part.len());
            for &i in part {
                let d = &seen[i as usize];
                let (kx, ky) = key(d.x, d.y);
                let (mut cx, mut cy, mut w_sum) = (0.0, 0.0, 0.0);
                let (mut sx, mut sy) = (0.0, 0.0);
                let mut heeded = 0;
                // The nearest beside it flying the same way (for a lunge).
                let mut nearest: Option<(f64, u32)> = None;
                'look: for gy in ky - 1..=ky + 1 {
                    for gx in kx - 1..=kx + 1 {
                        for &j in grid.get(&(gx, gy)).into_iter().flatten() {
                            if j == i {
                                continue;
                            }
                            let o = &seen[j as usize];
                            if o.state != d.state {
                                continue;
                            }
                            let (dx, dy) = (o.x - d.x, o.y - d.y);
                            let dd = (dx * dx + dy * dy).sqrt();
                            if dd >= FORM_R {
                                continue;
                            }
                            if dd < LUNGE_M && nearest.is_none_or(|(nd, _)| dd < nd) {
                                nearest = Some((dd, j));
                            }
                            // Smooth weights: a neighbour fades in as it comes near.
                            let w = (1.0 - dd / FORM_R).powi(2) * o.env as f64;
                            cx += w * dx;
                            cy += w * dy;
                            w_sum += w;
                            if dd < FORM_SEP && dd > 1e-6 {
                                let push = (1.0 - dd / FORM_SEP).powi(2) * FORM_SEP;
                                sx -= dx / dd * push;
                                sy -= dy / dd * push;
                            }
                            heeded += 1;
                            if heeded >= FORM_NEIGHBOURS {
                                break 'look;
                            }
                        }
                    }
                }
                let e = d.env as f64;
                // (Divided by 1 + the weights: a lone pair pulls gently, a
                // crowd firmly, and never past the crowd's middle.)
                let (mut px, mut py) = (e * (0.8 * cx / (1.0 + w_sum) + 0.7 * sx), e * (0.8 * cy / (1.0 + w_sum) + 0.7 * sy));
                let m = (px * px + py * py).sqrt();
                if m > FORM_MAX_M {
                    px *= FORM_MAX_M / m;
                    py *= FORM_MAX_M / m;
                }
                out.push((i, (px, py), nearest.map(|n| n.1)));
            }
            out
        })
        .into_iter()
        .flatten()
        .collect();
    let mut all = vec![(0.0, 0.0); seen.len()];
    // Each flock whose moment has come and that hasn't shoved yet this
    // cycle: its drone in flight with one close beside it and the lowest
    // draw this cycle lunges.
    let cycle_of = |g: u64| {
        let every = SHOVE_EVERY_S.0 + (SHOVE_EVERY_S.1 - SHOVE_EVERY_S.0) * dft_sim::noise::unit(g ^ 0x5B0C);
        (real_t / every + crate::rnd::unit(g, 0x77)).floor() as u64
    };
    let mut pick: std::collections::HashMap<u64, (u64, u32, u32)> = std::collections::HashMap::new();
    for &(i, p, near) in &pulls {
        all[i as usize] = p;
        let d = &seen[i as usize];
        let Some(j) = near else { continue };
        if d.env < 0.4 || sh.lunges.contains_key(&d.id) || sh.knocks.contains_key(&d.id) {
            continue;
        }
        let c = cycle_of(d.flock);
        if sh.fired.get(&d.flock) == Some(&c) {
            continue;
        }
        let draw = dft_sim::noise::hash(d.id as u64, c as i64, 0, 0x5B0D);
        if pick.get(&d.flock).is_none_or(|b| draw < b.0) {
            pick.insert(d.flock, (draw, d.id, seen[j as usize].id));
        }
    }
    for (g, (_, a, v)) in pick {
        sh.fired.insert(g, cycle_of(g));
        sh.lunges.insert(a, Lunge { t: real_t, victim: v, hit: false });
    }
    if sh.lunges.is_empty() && sh.knocks.is_empty() {
        return all;
    }
    // Where the drones in a shove are this frame.
    let mut at: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for &(i, _, _) in &pulls {
        let id = seen[i as usize].id;
        if sh.lunges.contains_key(&id) || sh.knocks.contains_key(&id) || sh.lunges.values().any(|l| l.victim == id) {
            at.insert(id, i as usize);
        }
    }
    // A lunge: a quick dart at its victim, which is hit at the dart's height.
    let mut hits = Vec::new();
    for (a, l) in sh.lunges.iter_mut() {
        let (Some(&ia), Some(&iv)) = (at.get(a), at.get(&l.victim)) else { continue };
        let (d, o) = (&seen[ia], &seen[iv]);
        let (dx, dy) = (o.x - d.x, o.y - d.y);
        let dd = (dx * dx + dy * dy).sqrt().max(1e-6);
        let to = (dx / dd, dy / dd);
        let u = (real_t - l.t) / LUNGE_S;
        let dart = (u * std::f64::consts::PI).sin() * dd.min(1.5) * d.env as f64;
        all[ia].0 += to.0 * dart;
        all[ia].1 += to.1 * dart;
        if u > 0.5 && !l.hit {
            l.hit = true;
            hits.push((l.victim, Knock { t: real_t, dir: to, way: (o.dir.0 as f64, o.dir.1 as f64) }));
        }
    }
    for (v, k) in hits {
        sh.knocks.entry(v).or_insert(k);
    }
    // Knocked lately: aside fast, dropping back slower, then in again.
    for (v, k) in &sh.knocks {
        let Some(&iv) = at.get(v) else { continue };
        let e = seen[iv].env as f64;
        let tau = real_t - k.t;
        let side = KNOCK_SIDE_M * swell(tau, 0.25);
        let back = KNOCK_BACK_M * swell(tau, 0.8) * (1.0 - tau / KNOCK_S).max(0.0);
        all[iv].0 += (k.dir.0 * side - k.way.0 * back) * e;
        all[iv].1 += (k.dir.1 * side - k.way.1 * back) * e;
    }
    all
}

/// How far a drone strays from its simulated path, for the look of a
/// swarm up close (drawing only; the simulation never sees it). Three
/// motions, each strongest where it fits:
/// - waiting at its flock, it circles the hauler in a loose cloud;
/// - flying, it weaves side to side, most in mid-flight, none at either end;
/// - cutting, it hovers and darts about the cell.
/// A slow flow field, the same for drones near each other, is added to all
/// of it, so the cloud boils as one rather than each drone jittering alone.
/// How far from a drop-off point a cutter flying to it starts making for its
/// own place in the cloud there (m).
const CLOUD_EASE_M: f64 = 40.0;

fn swirl(leg: &Leg, id: u64, t_game: f64, t: f64, x: f64, y: f64) -> (f64, f64) {
    let h = dft_sim::noise::hash(id, 0, 0, 0x5717);
    let u1 = dft_sim::noise::unit(h);
    let u2 = crate::rnd::unit(h, 0x9E37);
    let u3 = crate::rnd::unit(h, 0x51ED);
    // The shared flow: a slowly turning field over space.
    let fa = (x * 0.045 + t * 0.35).sin() + (y * 0.05 - t * 0.27).cos() + (x * 0.017 - y * 0.021 + t * 0.11).sin();
    let flow = (fa.cos() * 1.2, fa.sin() * 1.2);
    let (dx, dy) = (leg.to.0 - leg.from.0, leg.to.1 - leg.from.1);
    let dist = (dx * dx + dy * dy).sqrt();
    let k = if dist < 1e-6 { 1.0 } else { ((t_game - leg.t0).max(0.0) * leg.speed / dist).min(1.0) };
    let phase = u1 * std::f64::consts::TAU;
    // A loose cloud about its drop-off point, high in clear air (out to the
    // fleet's wait_cloud_m, 30 m): each drone on its own slow orbit, some
    // close in, some further out.
    let orbit = || {
        let r = 4.5 + 25.5 * u2 * u2;
        let w = (0.25 + 0.5 * u3) * if u1 < 0.5 { 1.0 } else { -1.0 };
        let a = phase + t * w;
        let wob = 1.0 + 0.25 * (t * (0.7 + u2) + phase).sin();
        (a.cos() * r * wob, a.sin() * r * wob * 0.8)
    };
    // Flying to (or from) a drop-off point, it heads for (or leaves) its own
    // place in the cloud there over the last (first) CLOUD_EASE_M, so
    // arriving cutters spread out round the point rather than pile onto it.
    let mut join = 0.0;
    if leg.state == 1 || leg.state == 2 {
        let ease = CLOUD_EASE_M.min(0.5 * dist);
        let s = |x: f64| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        if leg.cloud & 2 != 0 {
            join = if ease < 1e-6 { 1.0 } else { 1.0 - s((1.0 - k) * dist / ease) };
        }
        if leg.cloud & 1 != 0 && ease > 1e-6 {
            join = f64::max(join, 1.0 - s(k * dist / ease));
        }
    }
    let (mut ox, mut oy) = if leg.state == 0 {
        orbit()
    } else if k < 1.0 {
        // In flight: weave across the line of flight, fading in and out.
        let env = (k * std::f64::consts::PI).sin();
        let amp = (dist * 0.08).min(4.0) * (0.4 + 0.6 * u2) * env;
        // Mostly a wave shared by every drone of its flock (keyed by the
        // flock's end of the flight), running back along the stream, so a
        // flock's drones snake together like a ribbon; a little of its own.
        let g = flock_key(leg);
        let (gp, gw) = (dft_sim::noise::unit(g) * std::f64::consts::TAU, 0.9 + 0.6 * crate::rnd::unit(g, 0x1F));
        let along = k * dist;
        let wave = (t * gw - along * 0.15 + gp).sin();
        let own = (t * (1.5 + 2.0 * u3) + phase).sin();
        let s = (0.75 * wave + 0.25 * own) * amp;
        (-dy / dist * s, dx / dist * s)
    } else if leg.state == 1 {
        // Cutting: hovering and darting about the cell.
        let a = phase + t * (2.0 + 3.0 * u3);
        let r = 0.5 + 0.4 * (t * 5.0 + phase * 3.0).sin();
        (a.cos() * r, a.sin() * r)
    } else {
        (0.0, 0.0)
    };
    if join > 0.0 {
        let (cx, cy) = orbit();
        ox += cx * join;
        oy += cy * join;
    }
    // Less of the shared flow while cutting, so drones stay at their cell.
    let f = if leg.state == 1 && k >= 1.0 { 0.2 } else { 1.0 };
    (ox + flow.0 * f, oy + flow.1 * f)
}

