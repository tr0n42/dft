//! Flock flow v2 on the screen: the cutters (as slots) drawn by one motion
//! at every zoom and through every event (Benjamin, 14 Dec 2026: "a patchwork
//! model that isn't smooth, with entire groups of cutters teleporting, swarms
//! moving positions suddenly, and zooming in and out causing the cutters to
//! re-initialize"). Design and reviews: docs/critiques/2026-12-14-flock-flow-v2/.
//!
//! - **One place.** Where a slot is comes from `dft_sim::flock_flow` (its
//!   trip, its flock's streamline, the clocks) whatever the zoom.
//! - **Tracers.** Each drawn slot keeps one small offset `d` from that place.
//!   If the place moves further in a frame than a cutter can fly (its
//!   drop-off point moved, it was given another trip, anything), `d` takes up
//!   the difference and closes at a cutter's pace: nothing teleports,
//!   whatever the cause. A slot given to this flock by the simulation comes
//!   out of the flock's hauler; one taken from it flies into the hauler. A
//!   slot merely coming into the sample or the window appears where it is.
//! - **One sample.** A slot is drawn while its own rank (a hash of its
//!   number) is under the sample's share, which follows how many are in view
//!   against a budget: zooming out only ever drops slots from the picture,
//!   zooming in only adds them, each where it already was.
//!
//! All of it is kept by flock, so only flocks near the window are looked at.

use bevy::tasks::{ComputeTaskPool, ParallelSliceMut};
use dft_sim::eikonal::Way;
use dft_sim::flock_flow as ff;
use crate::cull::{Aabb, Cull, Regions};
use dft_sim::swarm::{SlotCloud, SlotTripView};
// (Bevy's maps, with a fast hasher, as fog.rs: the standard one's hashing
// showed in the frame's hot loops; the code review of 14 Dec 2026.)
use bevy::platform::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A drawn cutter is never flown faster than this to close a gap (m/s), and
/// a place moving faster than GAP_MPS (game time) is a gap to close.
const CLOSE_MPS: f64 = 24.0;
const GAP_MPS: f64 = 48.0;
/// How far round the window a flock's cloud may be for its cuts' chips to be shown (m). (What
/// of a flock is drawn is by its box: cull.rs.)
const REACH_M: f64 = 260.0;
/// A hop between cells is drawn over this long at least (s).
const HOP_LEAST_S: f64 = 0.25;
/// The sample of a flock's trips is picked afresh every this many frames.
const PICK_EVERY: u64 = 20;
/// A trip is kept this long past its end (game s) for its slot to turn up
/// in the cloud; then the slot is gone (retired at the hauler, moved).
const TRIP_GRACE_S: f64 = 3.0;

/// One of a trip's two ways (out to its first cell, home from its last):
/// traced once, when first drawn, and kept (a leg finishes on the field it
/// set off on, whatever is swept after).
#[derive(Default)]
enum Leg {
    #[default]
    NotYet,
    Straight,
    Way(Box<Way>),
}

struct Trip {
    v: SlotTripView,
    out: Leg,
    home: Leg,
    /// Which way is open at each stop's cell (unit vectors; filled as the
    /// stops are reached).
    open: Vec<(f64, f64)>,
    /// How many of its cuts have shown their chips.
    chipped: usize,
    /// The flock it is flying over from (a trip with no cuts, from that
    /// flock's coil): until it leaves it keeps its place in that coil.
    from_flock: Option<u32>,
    /// How high a flight between flocks arches over the line between its
    /// ends (m), worked out once: enough to clear the ground between.
    arch: Option<f64>,
    /// Everything its flight can be drawn over (`trip_box`; cull.rs).
    bb: Aabb,
    /// A drop from the mother swarm: the angle round the body it leaves the swarm at, fixed when
    /// it comes, inside the stretch of the drawn swarm that is thick (`drop_launch`), and how
    /// wide its whirlpool's mouth may be there (half the swarm's thickness).
    drop: Option<(f64, f64)>,
}

/// Where a drop from the mother swarm leaves it, fixed when its trip comes (Benjamin, 21 Dec:
/// cutters "need to emanate from the swarm itself in some form instead of spawning out of thin
/// air ... If you need to spawn something out of thin air, make sure you do it from an otherwise
/// opaque point in the swarm"): the angle the simulation gives it (straight over its flock, or
/// the swarm's nearer end), kept clear of the band's ragged ends (they thin out over the last few
/// thicknesses, and the end itself is open sky), and the widest its whirlpool's mouth may be
/// there, inside the band's thickness (its mouth was up to 220 m across, batches starting well
/// outside the swarm). None for a whole ring's swarm or none at all.
fn drop_launch(from: (f64, f64), shape: Option<&crate::swarmview::Shape>) -> Option<(f64, f64)> {
    let sh = shape?;
    let a0 = sh.thick_a(from.1.atan2(from.0));
    let (_, half) = sh.at(a0);
    Some((a0, (0.8 * half).max(6.0)))
}

/// Whether a trip with no cuts is a drop from the mother swarm (not a flight between flocks):
/// `trip_place`'s test.
fn is_drop(v: &SlotTripView) -> bool {
    let len = (v.home.0 - v.from.0).hypot(v.home.1 - v.from.1).max(1.0);
    let dur = (v.home_at - v.t0).max(0.05);
    v.stops.is_empty() && !(v.from.0.hypot(v.from.1) < v.home.0.hypot(v.home.1) + 200.0 && len / dur < 45.0)
}

/// How far a flock's waiting cutters mill round its cloud (m), with what a blast throws them.
const COIL_M: f64 = 120.0;
/// Padding on a flock's box for what moves between its refreshes (a blast's throw, a slot
/// climbing away), m.
const FLOCK_PAD_M: f64 = 40.0;

/// Everything a trip's flight can be drawn over: its ends and stops, with room for its lane and
/// its place in the coil, and for a flight with no cuts its arch over the body's curve and the
/// ground between (a flight between flocks), or its whirlpool's mouth and bow (a drop from the
/// mother swarm: `trip_place`). Worked out when the trip comes and when it changes.
fn trip_box(v: &SlotTripView) -> Aabb {
    let mut bb = Aabb::EMPTY;
    bb.add(v.from);
    bb.add(v.home);
    for s in &v.stops {
        bb.add(s.0);
    }
    let m = if v.stops.is_empty() {
        let len = (v.home.0 - v.from.0).hypot(v.home.1 - v.from.1);
        let bulge = len * len / (8.0 * v.home.0.hypot(v.home.1).max(100.0)) + 40.0;
        let funnel = (0.2 * len).clamp(40.0, 220.0) + 0.06 * len;
        110.0 + bulge.max(funnel)
    } else {
        70.0
    };
    bb.pad(m)
}

#[derive(Clone, Copy)]
struct Tracer {
    p: (f64, f64),
    d: (f64, f64),
    seen: u64,
    /// Going (see `Going`): where to, and how fast it is going now (m/s).
    leaving: Option<(Going, (f64, f64), f64)>,
    /// Its heading as drawn, in sixteenths of a turn (kept until the true
    /// heading is three quarters of a step past it: no turning to and fro).
    turn: i8,
}

#[derive(Default)]
struct Flock {
    at: (f64, f64),
    /// Its cutters wait inside the mother swarm (the small start): home, they are gone into it.
    inside: bool,
    idle: Vec<u32>,
    idle_set: HashSet<u32>,
    trips: HashMap<u32, Trip>,
    tracers: HashMap<u32, Tracer>,
    /// The last frame it was in view.
    seen: u64,
    /// Its slots on trips that are in the sample (see `place_flock`), the
    /// frame they were picked and the sample's share then.
    picked: Vec<u32>,
    picked_at: u64,
    picked_share: f64,
    /// Slots the simulation took from it that are shown going (see `Going`).
    going: HashMap<u32, Going>,
    /// Everything of it that can be drawn: its cloud's coil, every trip's box, slots shown
    /// going (cull.rs). Only grows as news comes; worked out afresh every PICK_EVERY frames.
    bb: Aabb,
}

impl Flock {
    /// Its box worked out afresh from all it holds.
    fn refit(&mut self) {
        let mut bb = Aabb::EMPTY;
        if !self.idle.is_empty() || !self.trips.is_empty() {
            bb.add_r(self.at, COIL_M);
        }
        for t in self.trips.values() {
            bb.union(&t.bb);
        }
        for t in self.tracers.values() {
            bb.add_r(t.p, 20.0);
            if let Some((Going::Up, _, _)) = t.leaving {
                climb(&mut bb, t.p);
            }
        }
        self.bb = bb.pad(FLOCK_PAD_M);
    }
}

/// A slot climbing away to the mother swarm from `p`: its way up added to `bb`.
fn climb(bb: &mut Aabb, p: (f64, f64)) {
    let r = p.0.hypot(p.1).max(1.0);
    bb.add_r(p, 30.0);
    bb.add_r((p.0 / r * (r + 600.0), p.1 / r * (r + 600.0)), 120.0);
}


/// How a slot that has left its flock (other than by flying to another) is
/// shown going: into its hauler (worn out, recycled there), or climbing
/// away to the mother swarm (given to a flock too far to fly to: it comes
/// down there as a new cutter drops).
#[derive(Clone, Copy, PartialEq)]
enum Going {
    Hauler,
    Up,
}

/// A slot as drawn this frame.
#[derive(Clone, Copy)]
pub struct Drawn {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub dir: (f32, f32),
    /// 0 waiting, 1 flying out or cutting, 2 flying home.
    pub state: u8,
    pub heat: f32,
    /// Dropping from the mother swarm (a feeding stream: far faster than a
    /// cutter flies, by design), or a stand-in flying into a hauler for a
    /// slot that has left its flock: the motion audit leaves these out.
    pub dropping: bool,
    /// At its cell, cutting (its tendrils reach for the rock).
    pub cutting: bool,
}

/// What one frame's placing found, for the log and the motion audit.
#[derive(Default, Clone, Copy)]
pub struct Stats {
    /// Flocks looked at, slots in them, slots drawn, the sample's share.
    pub flocks: u32,
    pub slots: u32,
    pub drawn: u32,
    pub share: f32,
    /// Gaps taken up this frame, and the widest offset being closed (m).
    pub gaps: u32,
    pub widest: f32,
    /// Slots cutting drawn more than 2 m from their place.
    pub cutting_off: u32,
    /// The gaps by what the slot was doing: waiting, flying out, at the
    /// face (cutting or hopping), flying home.
    pub gaps_by: [u32; 4],
    /// Slots drawn inside rock (by their flock's own chart of the ground),
    /// by what they were doing: waiting, flying out, flying home, flying
    /// over from another flock, dropping from the mother swarm; and how
    /// many of each were looked at. Counted only with DFT_DRAWPROF.
    pub in_rock: [u32; 5],
    pub looked: [u32; 5],
}

#[derive(Default)]
pub struct Flow {
    flocks: HashMap<u32, Flock>,
    /// Slots lost (where, when in game time, how hot), for their beat.
    pub deaths: Vec<((f64, f64), f64, f32)>,
    share: f64,
    show_t: f64,
    frame: u64,
    prev_now: Option<f64>,
    pub stats: Stats,
    /// Slots coming in to hand over this frame (where drawn, seconds since
    /// they got home: negative before), for the haulers' arms.
    pub arriving: Vec<(f64, f64, f64)>,
    sweep: usize,
    /// Places slots will be, for the fog of war to chart when the game's
    /// clock reaches each (game ms, x and y in whole metres): along every
    /// flight and at every cell cut, whatever the window shows.
    chart: std::sync::Mutex<Chart>,
    /// A sample of the slots drawn this frame as bodies through the air,
    /// for the smoke to be stirred by (where, how fast in m a game second,
    /// how many slots each stands for): see `note_movers`.
    pub movers: Vec<((f64, f64), (f32, f32), f32)>,
    mover_prev: HashMap<u32, (f64, f64)>,
    mover_now: Option<f64>,
    /// Trips sent by the simulation and not gone through yet (see `take`).
    waiting: std::collections::VecDeque<SlotTripView>,
    /// The flocks filed by where their boxes lie (cull.rs), the flocks shown last frame, and
    /// those whose boxes grew since they were last filed.
    regions: Regions,
    shown: Vec<u32>,
    grew: HashSet<u32>,
    /// Where the round of boxes worked out afresh has got to (see `place`).
    refit_at: usize,
}

/// How long a frame spends taking in trips the simulation sent, ms (see `take`).
const NEWS_MS: f64 = 1.5;

/// Flights slots are on, for the fog of war to chart along as the game's
/// clock reaches each place on them (see `Flow::chart`). Each flight is
/// kept whole, filed under the time of the next place on it still to be
/// charted, and only that place is worked out when its time comes. (Every
/// place along every new flight was worked out and filed as the flight was
/// sent, up to 60,000 in one frame when a far sector came near, at about
/// 200 ns each: frames of 12 to 24 ms. The swarm bench, 14 Dec.)
#[derive(Default)]
struct Chart {
    by_time: std::collections::BTreeMap<u64, Vec<ChartFlight>>,
    n: usize,
}

#[derive(Clone, Copy)]
struct ChartFlight {
    a: (f64, f64),
    b: (f64, f64),
    t0: f64,
    t1: f64,
    /// Over the ground (by angle and height: see `chart_flight`): the
    /// start's angle and radius, the turn and the change in radius.
    over: Option<(f64, f64, f64, f64)>,
    /// Places along it, and how many are charted.
    n: u32,
    k: u32,
}

/// Game seconds a bucket of the chart spans (a place is charted up to this
/// much before the slot gets there: unseen).
const CHART_BUCKET_S: f64 = 0.1;

impl Chart {
    fn bucket(t: f64) -> u64 {
        (t.max(0.0) / CHART_BUCKET_S) as u64
    }

    fn file(&mut self, f: ChartFlight) {
        let t = f.t0 + (f.t1 - f.t0) * ((f.k + 1) as f64 / f.n as f64);
        self.by_time.entry(Self::bucket(t)).or_default().push(f);
    }

    /// Place `k` (1..=n) of flight `f`.
    fn place(f: &ChartFlight, k: u32) -> (f64, f64) {
        let u = k as f64 / f.n as f64;
        match f.over {
            Some((a0, r0, da, dr)) => {
                let (an, r) = (a0 + da * u, r0 + dr * u);
                (an.cos() * r, an.sin() * r)
            }
            None => (f.a.0 + (f.b.0 - f.a.0) * u, f.a.1 + (f.b.1 - f.a.1) * u),
        }
    }
}

/// A flight is charted every this many metres along it.
const CHART_STEP_M: f64 = 12.0;
/// No more than this many flights wait to be charted (new ones are left out
/// past it: a swarm of a million cutters).
const CHART_MOST: usize = 400_000;

static DBG_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn dbg() -> bool {
    static D: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *D.get_or_init(|| std::env::var_os("DFT_FLOWDBG").is_some())
}

/// A slot's rank in the sample (0 to 1): drawn while under the share.
fn rank(id: u32) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(id as u64, 0, 0, 0x5A3F))
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// What a frame's placing needs from the rest of the drawing.
pub struct Frame<'a> {
    pub now: f64,
    pub real_dt: f64,
    /// The window in the world (l, b, r, t).
    pub bounds: (f64, f64, f64, f64),
    /// What may show (cull.rs): the window with its margin.
    pub cull: Cull,
    /// The mother swarm as drawn (drops leave from inside it).
    pub band: Option<crate::swarmview::Shape>,
    pub fields: &'a [Option<Arc<dft_sim::flow::FlowField>>],
    /// Where the haulers are drawn.
    pub haulers: &'a [(f64, f64)],
    /// How far a blast has thrown a slot on a trip (by its drawn id) or a
    /// flock's cloud (by flock), now.
    pub blown_slot: &'a (dyn Fn(u32) -> (f64, f64) + Sync),
    pub blown_cloud: &'a (dyn Fn(u32) -> (f64, f64) + Sync),
    /// The most slots drawn.
    pub budget: f64,
    /// The highest ground's distance from the body's centre in a direction
    /// (radians): flights between flocks clear it.
    pub ground: &'a (dyn Fn(f64) -> f64 + Sync),
    /// Whether cuts' chips are wanted (cutters big enough to see).
    pub chips: bool,
}

impl Flow {
    /// Forget everything (a save loaded, a new body).
    pub fn clear(&mut self) {
        *self = Flow::default();
    }

    /// Keeps a sample of this frame's drawn slots (at most `most`) with
    /// their speeds, for the smoke (smoke/mod.rs `step`). (Until 14 Dec
    /// only flown cutters stirred smoke: slots went through it and left it
    /// still; Benjamin: "machines don't interact with it like they should".)
    pub fn note_movers(&mut self, drawn: &[Drawn], now: f64, most: usize) {
        self.movers.clear();
        let dt = self.mover_now.map_or(0.0, |p| now - p);
        self.mover_now = Some(now);
        let stride = (drawn.len() / most.max(1)).max(1) as u32;
        let mut next: HashMap<u32, (f64, f64)> = HashMap::with_capacity(self.mover_prev.len().max(64));
        for d in drawn {
            if d.id.wrapping_mul(2_654_435_761) % stride != 0 || next.len() >= most {
                continue;
            }
            if dt > 1e-4 && dt < 0.5 {
                if let Some(q) = self.mover_prev.get(&d.id) {
                    let v = ((d.x - q.0) / dt, (d.y - q.1) / dt);
                    let sp = v.0.hypot(v.1);
                    if (1.0..120.0).contains(&sp) {
                        self.movers.push(((d.x, d.y), (v.0 as f32, v.1 as f32), stride as f32));
                    }
                }
            }
            next.insert(d.id, (d.x, d.y));
        }
        self.mover_prev = next;
    }

    /// The show clock (game time, never faster than `ff::SHOW_RATE_MOST`).
    pub fn show_t(&self) -> f64 {
        self.show_t
    }

    /// The places slots have reached by game time `now` since the last
    /// call (see `chart`), for the fog of war.
    pub fn take_chart(&self, now: f64) -> Vec<(f64, f64)> {
        let mut q = self.chart.lock().unwrap_or_else(|e| e.into_inner());
        let due = Chart::bucket(now);
        let mut out = Vec::new();
        let mut again: Vec<ChartFlight> = Vec::new();
        while out.len() < 60_000 {
            let Some(e) = q.by_time.first_entry() else { break };
            if *e.key() > due {
                break;
            }
            for mut f in e.remove() {
                // Its places whose time has come, and it filed again under
                // its next (or let go at its end).
                while f.k < f.n && Chart::bucket(f.t0 + (f.t1 - f.t0) * ((f.k + 1) as f64 / f.n as f64)) <= due {
                    f.k += 1;
                    let p = Chart::place(&f, f.k);
                    out.push((p.0.round(), p.1.round()));
                }
                if f.k < f.n {
                    again.push(f);
                } else {
                    q.n = q.n.saturating_sub(1);
                }
            }
        }
        for f in again {
            q.file(f);
        }
        out
    }

    /// A flight from `a` (at `t0`) to `b` (at `t1`) to be charted along its
    /// straight line, and its end.
    fn chart_flight(&self, a: (f64, f64), b: (f64, f64), t0: f64, t1: f64, over: bool) {
        if !t0.is_finite() || !t1.is_finite() {
            return;
        }
        let mut q = self.chart.lock().unwrap_or_else(|e| e.into_inner());
        if q.n > CHART_MOST {
            return;
        }
        let d = (b.0 - a.0).hypot(b.1 - a.1);
        let n = ((d / CHART_STEP_M).ceil() as u32).clamp(1, 400);
        // (A flight between flocks goes over the ground, by angle and
        // height: charted along the straight line between them it lifted
        // the fog in bands through the body; Benjamin, 14 Dec.)
        let over = over.then(|| {
            let (r0, r1) = (a.0.hypot(a.1), b.0.hypot(b.1));
            let a0 = a.1.atan2(a.0);
            let mut da = b.1.atan2(b.0) - a0;
            if da > std::f64::consts::PI {
                da -= std::f64::consts::TAU;
            } else if da < -std::f64::consts::PI {
                da += std::f64::consts::TAU;
            }
            (a0, r0, da, r1 - r0)
        });
        q.file(ChartFlight { a, b, t0, t1, over, n, k: 0 });
        q.n += 1;
    }

    /// Where the flock with the most trips cuts now: the middle (median x, median y) of its
    /// trips' cut cells, and how many trips (for --follow cuts: game/src/rigs.rs).
    pub fn busiest_cuts(&self) -> Option<((f64, f64), usize)> {
        let f = self.flocks.values().filter(|f| f.trips.values().any(|t| !t.v.stops.is_empty())).max_by_key(|f| f.trips.len())?;
        let mut xs: Vec<f64> = Vec::new();
        let mut ys: Vec<f64> = Vec::new();
        for t in f.trips.values() {
            for s in &t.v.stops {
                xs.push(s.0.0);
                ys.push(s.0.1);
            }
        }
        if xs.is_empty() {
            return None;
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        ys.sort_by(|a, b| a.total_cmp(b));
        Some(((xs[xs.len() / 2], ys[ys.len() / 2]), f.trips.len()))
    }

    /// Where each flock's cloud waits (for the audit: things may come and go there).
    pub fn clouds(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        self.flocks.values().map(|f| f.at)
    }

    /// Take what the simulation sent: trips set off or changed, (when they
    /// changed) every flock's cloud, and slots that left a flock other than
    /// by a trip (slot, from, to: see `Sim::take_slot_moves`).
    pub fn take(&mut self, trips: Vec<SlotTripView>, clouds: Option<Vec<SlotCloud>>, moves: Vec<(u32, u32, u32)>, band: Option<crate::swarmview::Shape>) {
        let frame = self.frame;
        let share_now = self.share.min(1.0);
        let mut flights: Vec<((f64, f64), (f64, f64), f64, f64, bool)> = Vec::new();
        // (For no longer than NEWS_MS a frame, the oldest first, the rest
        // waiting their turn (300 at least, and an eighth of what waits, so
        // a backlog never lasts): a far sector come near sends thousands at
        // once, a trip takes some 3 microseconds to take in (its flights
        // charted for the fog), and all in one frame they were frames of
        // 9 to 18 ms (the swarm bench, 14 Dec). A game at its usual pace
        // sends a few hundred a frame and none wait.)
        self.waiting.extend(trips);
        let t_news = std::time::Instant::now();
        let at_least = 300usize.max(self.waiting.len() / 8);
        let mut taken = 0usize;
        while let Some(v) = self.waiting.pop_front() {
            taken += 1;
            if taken > at_least && taken % 64 == 0 && t_news.elapsed().as_secs_f64() * 1000.0 > NEWS_MS {
                self.waiting.push_front(v);
                break;
            }
            self.grew.insert(v.flock);
            let f = self.flocks.entry(v.flock).or_default();
            if v.lost {
                if self.deaths.len() < 4000 {
                    self.deaths.push((v.home, v.home_at, v.heat));
                }
                // (Its trip ends where it was lost.)
                if let Some(t) = f.trips.get_mut(&v.slot) {
                    t.v.home = v.home;
                    t.v.home_at = v.home_at;
                    t.v.lost = true;
                    t.bb = trip_box(&t.v);
                    f.bb.union(&t.bb);
                }
                continue;
            }
            match f.trips.get_mut(&v.slot) {
                // The same trip, a stop further on or turned for home: its
                // ways already traced are kept.
                Some(t) if t.v.t0 == v.t0 => {
                    let home_changed = t.v.home != v.home;
                    // (What is new of it, for the fog: hops to stops added,
                    // and its flight home once that is set.)
                    for k in t.v.stops.len().max(1)..v.stops.len() {
                        flights.push((v.stops[k - 1].0, v.stops[k].0, v.stops[k - 1].2, v.stops[k].1, false));
                    }
                    if !t.v.home_at.is_finite() && v.home_at.is_finite() {
                        if let Some(last) = v.stops.last() {
                            flights.push((last.0, v.home, last.2, v.home_at, false));
                        }
                    }
                    t.v = v;
                    let launch = t.bb;
                    t.bb = trip_box(&t.v);
                    if t.drop.is_some() {
                        t.bb.union(&launch);
                    }
                    f.bb.union(&t.bb);
                    if home_changed {
                        t.home = Leg::NotYet;
                    }
                }
                _ => {
                    // (For the fog: its flight out and the stops it has, or
                    // its flight over from another flock; not a drop from
                    // the mother swarm's height.)
                    match v.stops.first() {
                        Some(first) => {
                            flights.push((v.from, first.0, v.t0, first.1, false));
                            for k in 1..v.stops.len() {
                                flights.push((v.stops[k - 1].0, v.stops[k].0, v.stops[k - 1].2, v.stops[k].1, false));
                            }
                            if v.home_at.is_finite() {
                                if let Some(last) = v.stops.last() {
                                    flights.push((last.0, v.home, last.2, v.home_at, false));
                                }
                            }
                        }
                        None if v.home_at.is_finite() && v.from.0.hypot(v.from.1) < v.home.0.hypot(v.home.1) + 200.0 => flights.push((v.from, v.home, v.t0, v.home_at, true)),
                        None => {}
                    }
                    // (In the sample: picked at once, not at the next
                    // picking, or it would be gone from the picture till then.)
                    if rank(v.slot) < share_now && !f.picked.contains(&v.slot) {
                        f.picked.push(v.slot);
                    }
                    let mut bb = trip_box(&v);
                    let drop = if is_drop(&v) { drop_launch(v.from, band.as_ref()) } else { None };
                    if let (Some((a0, _)), Some(sh)) = (drop, band.as_ref()) {
                        // (Its launch point in the swarm, with room for the band's wander and the
                        // whirlpool's mouth.)
                        let (mid, half) = sh.at(a0);
                        bb.add_r((a0.cos() * mid, a0.sin() * mid), 2.0 * sh.h + half + 30.0);
                    }
                    f.bb.union(&bb);
                    f.trips.insert(v.slot, Trip { v, out: Leg::NotYet, home: Leg::NotYet, open: Vec::new(), chipped: 0, from_flock: None, arch: None, bb, drop });
                }
            }
        }
        let t_a = t_news.elapsed().as_secs_f64() * 1000.0;
        let n_fl = flights.len();
        for (a, b, t0, t1, over) in flights {
            self.chart_flight(a, b, t0, t1, over);
        }
        let t_b = t_news.elapsed().as_secs_f64() * 1000.0;
        let n_mv = moves.len();
        let clouds_came = clouds.is_some();
        for (i, from, to) in moves {
            // (The whole flock gone: folded into a far sector.)
            if i == u32::MAX {
                self.flocks.remove(&from);
                self.regions.remove(from);
                continue;
            }
            // (Drawn in the flock it left: it is followed into the one it
            // joined when it flies there, a trip with no cuts setting off
            // from where it was; lost, it is let go; else (recycled at its
            // hauler, gone up to the mother swarm) it is shown going.)
            let mut carried: Option<Tracer> = None;
            let mut left_from = None;
            if let Some(f) = self.flocks.get_mut(&from) {
                f.trips.remove(&i);
                left_from = Some(f.at);
                if f.seen + 1 >= frame {
                    // (Taken off its flock's waiting list only when no new
                    // lists came with this news: they replace every list
                    // just below. Looked for one by one through the whole
                    // list, thousands of slots changing flock at once (a
                    // far sector come near) were a frame of 25 ms.)
                    if !clouds_came {
                        if let Some(k) = f.idle.iter().position(|&x| x == i) {
                            f.idle.swap_remove(k);
                        }
                    }
                    f.idle_set.remove(&i);
                    if to == dft_sim::swarm::SLOT_LOST {
                        f.tracers.remove(&i);
                    } else if to == dft_sim::swarm::SLOT_RETIRED {
                        if f.tracers.contains_key(&i) {
                            f.going.insert(i, Going::Hauler);
                        }
                    } else {
                        carried = f.tracers.remove(&i);
                    }
                }
            }
            if to < dft_sim::swarm::SLOT_LOST {
                if let (Some(tr), Some(at)) = (carried, left_from) {
                    let flies = self.flocks.get(&to).and_then(|g| g.trips.get(&i)).is_some_and(|t| t.v.stops.is_empty() && (t.v.from.0 - at.0).hypot(t.v.from.1 - at.1) < 200.0);
                    if flies {
                        if let Some(g) = self.flocks.get_mut(&to) {
                            g.tracers.insert(i, tr);
                            if let Some(t) = g.trips.get_mut(&i) {
                                t.from_flock = Some(from);
                            }
                        }
                    } else if let Some(f) = self.flocks.get_mut(&from) {
                        // (By the mother swarm: it climbs away from here.)
                        climb(&mut f.bb, tr.p);
                        self.grew.insert(from);
                        f.tracers.insert(i, tr);
                        f.going.insert(i, Going::Up);
                    }
                }
            }
        }
        if let Some(clouds) = clouds {
            let mut live: HashSet<u32> = HashSet::with_capacity(clouds.len());
            for c in clouds {
                live.insert(c.flock);
                let f = self.flocks.entry(c.flock).or_default();
                f.at = c.at;
                f.inside = c.inside;
                f.bb.add_r(c.at, COIL_M + FLOCK_PAD_M);
                self.grew.insert(c.flock);
                // (Which slots wait there, looked up by number, only for
                // flocks in view: `place` makes it afresh when it is out of date.)
                f.idle_set.clear();
                f.idle = c.idle;
            }
            // A flock no longer listed has no cloud (its slots on trips fly on).
            let regions = &mut self.regions;
            self.flocks.retain(|h, f| {
                if !live.contains(h) {
                    f.idle.clear();
                    f.idle_set.clear();
                }
                let keep = live.contains(h) || !f.trips.is_empty() || !f.tracers.is_empty();
                if !keep {
                    regions.remove(*h);
                }
                keep
            });
        }
        if dft_sim::flag!("DFT_DRAWPROF") {
            let t_c = t_news.elapsed().as_secs_f64() * 1000.0;
            if t_c > 4.0 {
                eprintln!("newsprof: trips {t_a:.1} ms ({taken} taken), fog charting {:.1} ms ({n_fl} flights), moves and clouds {:.1} ms ({n_mv} moves)", t_b - t_a, t_c - t_b);
            }
        }
    }

    /// Place every slot to be drawn this frame. `cuts` gets each cut done
    /// since the last frame in the flocks in view (drawn id, the cell's
    /// middle), for its chips.
    pub fn place(&mut self, fr: &Frame, pool: &ComputeTaskPool, cuts: &mut Vec<(u32, (f64, f64))>) -> Vec<Drawn> {
        let now = fr.now;
        let back = self.prev_now.is_some_and(|p| now < p - 1.0);
        if back {
            // (The clock went back: a save loaded.)
            for f in self.flocks.values_mut() {
                f.tracers.clear();
                f.going.clear();
            }
            self.show_t = now;
        }
        let dt = self.prev_now.map_or(0.0, |p| (now - p).clamp(0.0, 5.0));
        self.show_t += dt.min(ff::SHOW_RATE_MOST * fr.real_dt.max(0.0));
        self.prev_now = Some(now);
        self.frame += 1;
        let frame = self.frame;
        // (None to draw: the far view has taken over.)
        if fr.budget < 1.0 {
            self.share = 0.0;
            self.stats = Stats::default();
            self.arriving.clear();
            return Vec::new();
        }
        // The flocks that may show (cull.rs): each one whose box (its coil, every trip's flight,
        // slots shown going) reaches the view with its margin, found from the regions round the
        // view. (Until 21 Dec a flock was looked at only while its cloud was within 260 m of the
        // window, and its cutters out on trips further than that vanished mid-screen with it.)
        // Boxes that grew with this frame's news are filed again, and a share of all of them
        // worked out afresh, so each is every PICK_EVERY frames (they only grow in between:
        // never too small).
        {
            let n = self.flocks.len();
            let per = n.div_ceil(PICK_EVERY as usize).max(1);
            let keys: Vec<u32> = self.flocks.keys().copied().skip(self.refit_at).take(per).collect();
            self.refit_at = if keys.len() < per { 0 } else { self.refit_at + per };
            for h in keys {
                if let Some(f) = self.flocks.get_mut(&h) {
                    f.refit();
                    self.regions.set(h, f.bb);
                }
            }
            for h in std::mem::take(&mut self.grew) {
                if let Some(f) = self.flocks.get(&h) {
                    self.regions.set(h, f.bb);
                }
            }
        }
        let vis = self.regions.visible(&fr.cull);
        // (Out of view since last frame: nothing of it is followed. Just come into view: what it
        // was shown doing before is forgotten.)
        for h in std::mem::take(&mut self.shown) {
            if vis.binary_search(&h).is_err() {
                if let Some(f) = self.flocks.get_mut(&h) {
                    f.tracers.clear();
                    f.going.clear();
                }
            }
        }
        // (Taken out of the map while placed, so only the flocks in view are gone through.)
        let mut seen: Vec<(u32, Flock)> = Vec::with_capacity(vis.len());
        let mut slots = 0usize;
        for &h in &vis {
            let Some(mut f) = self.flocks.remove(&h) else { continue };
            if f.seen + 1 != frame {
                f.going.clear();
            }
            slots += f.idle.len() + f.trips.len();
            f.seen = frame;
            if f.idle_set.len() != f.idle.len() {
                f.idle_set = f.idle.iter().copied().collect();
            }
            seen.push((h, f));
        }
        self.shown = vis;
        // The sample's share: all of them under the budget, else the budget's
        // worth; it moves a little a frame so slots come and go one by one.
        let want = (fr.budget / slots.max(1) as f64).min(1.0);
        self.share = if self.share <= 0.0 { want } else { self.share + (want - self.share).clamp(-0.03 * self.share, 0.03 * self.share.max(0.02)) };
        let share = self.share.min(1.0);
        let show_t = self.show_t;
        let chips = fr.chips;
        let per = |part: &mut [(u32, Flock)]| -> (Vec<Drawn>, Vec<(u32, (f64, f64))>, Stats, Vec<(f64, f64, f64)>) {
            let mut out = Vec::new();
            let mut cut = Vec::new();
            let mut st = Stats::default();
            let mut arr = Vec::new();
            for (h, f) in part.iter_mut() {
                place_flock(*h, f, fr, share, show_t, frame, dt, chips, &mut out, &mut cut, &mut st, &mut arr);
            }
            (out, cut, st, arr)
        };
        let n_flocks = seen.len();
        // (A flock a task: a flock holds hundreds of slots, and eight to a
        // task left most cores idle: 10 ms a frame for 11,000 slots.)
        let parts = seen.par_chunk_map_mut(pool, 1, |_, part| per(part));
        for (h, f) in seen {
            self.flocks.insert(h, f);
        }
        let mut drawn = Vec::new();
        let mut stats = Stats { flocks: n_flocks as u32, slots: slots as u32, share: share as f32, ..Default::default() };
        self.arriving.clear();
        for (d, c, s, a) in parts {
            self.arriving.extend(a);
            drawn.extend(d);
            if cuts.len() < 4000 {
                cuts.extend(c);
            }
            stats.gaps += s.gaps;
            stats.widest = stats.widest.max(s.widest);
            stats.cutting_off += s.cutting_off;
            for k in 0..4 {
                stats.gaps_by[k] += s.gaps_by[k];
            }
            for k in 0..5 {
                stats.in_rock[k] += s.in_rock[k];
                stats.looked[k] += s.looked[k];
            }
        }
        stats.drawn = drawn.len() as u32;
        self.stats = stats;
        // Trips long over in flocks out of view are let go a few flocks a frame.
        let keys: Vec<u32> = self.flocks.keys().copied().skip(self.sweep).take(16).collect();
        self.sweep = if keys.len() < 16 { 0 } else { self.sweep + 16 };
        for h in keys {
            if let Some(f) = self.flocks.get_mut(&h) {
                if f.seen != frame {
                    f.trips.retain(|_, t| !(t.v.home_at.is_finite() && now > t.v.home_at + TRIP_GRACE_S));
                }
            }
        }
        drawn
    }
}

/// A heading in sixteenths of a turn, a step kept until the true heading is
/// three quarters of a step past it (`prev` i8::MIN: none yet). Returns the
/// step and its unit vector.
fn steady(prev: i8, dir: (f64, f64)) -> (i8, (f32, f32)) {
    let step = std::f64::consts::TAU / 16.0;
    let ideal = dir.1.atan2(dir.0) / step;
    let cur = if prev == i8::MIN {
        ideal.round()
    } else {
        let d = (ideal - prev as f64 + 8.0).rem_euclid(16.0) - 8.0;
        if d.abs() > 0.75 { ideal.round() } else { prev as f64 }
    };
    let cur = (cur as i32).rem_euclid(16);
    let a = cur as f64 * step;
    (cur as i8, (a.cos() as f32, a.sin() as f32))
}

/// The unit vector away from the body's centre at `p`.
fn up_at(p: (f64, f64)) -> (f64, f64) {
    let l = p.0.hypot(p.1).max(1e-9);
    (p.0 / l, p.1 / l)
}

/// Which way is open at `cell` by the room round it (toward more room), or
/// up with no streamlines.
fn open_by_room(e: Option<&dft_sim::eikonal::Eikonal>, cell: (f64, f64)) -> (f64, f64) {
    if let Some(e) = e {
        let g = e.clear_grad(cell.0, cell.1);
        let l = g.0.hypot(g.1);
        if l > 1e-3 {
            return (g.0 / l, g.1 / l);
        }
    }
    up_at(cell)
}

/// A trip's way to (or from) `cell`, traced on the flock's streamlines; its
/// far end set at the landing by the cell's open side.
fn trace(e: Option<&dft_sim::eikonal::Eikonal>, cell: (f64, f64)) -> Leg {
    let Some(mut w) = e.and_then(|e| e.trace(cell)) else { return Leg::Straight };
    if w.pts.len() < 2 {
        return Leg::Straight;
    }
    let open = ff::open_side(&w);
    let n = w.pts.len();
    w.pts[n - 1] = ff::landing(cell, open);
    Leg::Way(Box::new(w))
}

/// Whether to count slots drawn inside rock (DFT_DRAWPROF set).
fn rock_count() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DFT_DRAWPROF").is_some())
}

/// Where a slot on trip `t` is at game time `now` (its place, heading and
/// state), or None once it is home. `dock`: its flock's cloud.
fn trip_place(t: &mut Trip, e: Option<&dft_sim::eikonal::Eikonal>, cloud: (f64, f64), now: f64, show_t: f64, ground: &(dyn Fn(f64) -> f64 + Sync), band: Option<&crate::swarmview::Shape>) -> Option<((f64, f64), (f64, f64), u8)> {
    let v = &t.v;
    let who = ff::Who { id: v.slot, flock: v.flock, wave_n: v.wave_n, lag: v.lag, t0: v.t0 };
    if v.lost && now >= v.home_at {
        return None;
    }
    // No cuts: flying over from a flock near by (a rope from one hauler to
    // the next, arched over the ground between), or a new one dropping from
    // the mother swarm (a long bow down); either way into its place in the
    // coil here.
    if v.stops.is_empty() {
        if now >= v.home_at {
            let (o, dir) = ff::orbit(v.slot, v.flock, show_t, up_at(v.home));
            return Some(((v.home.0 + o.0, v.home.1 + o.1), dir, 0));
        }
        let dur = (v.home_at - v.t0).max(0.05);
        // (Each a moment ahead of or behind its booked time, the same all
        // the way: leaving on the simulation's ticks, a group flew as a
        // lattice of rows.)
        let (dx, dy) = (v.home.0 - v.from.0, v.home.1 - v.from.1);
        let len = dx.hypot(dy).max(1.0);
        // (A drop from the mother swarm strung out much further along its
        // way, up to a second: they leave in batches a few tenths of a
        // second apart, and each batch came down the whirlpool as a rung
        // across it, the stream a ladder; taped, 14 Dec.)
        let drop = !(v.from.0.hypot(v.from.1) < v.home.0.hypot(v.home.1) + 200.0 && len / dur < 45.0);
        let own = if drop { 1.0f64.min(0.3 * dur) } else { 0.12 } * (rank(v.slot ^ 0x71C) - 0.5);
        let tau = (((now - v.t0) / dur).clamp(0.0, 1.0) + own / dur * (std::f64::consts::PI * ((now - v.t0) / dur).clamp(0.0, 1.0)).sin()).clamp(0.0, 1.0);
        // (A flight between flocks sets off from a drop-off point's height;
        // a drop comes from the mother swarm's, far over it.)
        if !drop {
            // Over the ground at the points' own height, rising a little
            // between: by angle and radius, so it clears the body's curve.
            let k = 0.6 * tau + 0.4 * smooth(tau);
            let (r0, r1) = (v.from.0.hypot(v.from.1), v.home.0.hypot(v.home.1));
            let a0 = v.from.1.atan2(v.from.0);
            let mut da = v.home.1.atan2(v.home.0) - a0;
            if da > std::f64::consts::PI {
                da -= std::f64::consts::TAU;
            } else if da < -std::f64::consts::PI {
                da += std::f64::consts::TAU;
            }
            // (High enough to clear the ground between by 35 m: at the two
            // points' own height a ridge between them stood up through the
            // flight, and cutters flew through the world; Benjamin, 14 Dec.)
            let top = *t.arch.get_or_insert_with(|| {
                let mut need = (0.08 * len).min(40.0);
                for j in 1..12 {
                    let u = j as f64 / 12.0;
                    let over = ground(a0 + da * u) + 35.0 - (r0 + (r1 - r0) * u);
                    need = need.max(over / (std::f64::consts::PI * u).sin().max(0.2));
                }
                need
            });
            let arch = top * (std::f64::consts::PI * k).sin();
            let at = |k: f64, arch: f64| {
                let (a, r) = (a0 + da * k, r0 + (r1 - r0) * k + arch);
                (a.cos() * r, a.sin() * r)
            };
            let p = at(k, arch);
            let q = at((k + 0.01).min(1.0), top * (std::f64::consts::PI * (k + 0.01).min(1.0)).sin());
            let d = (q.0 - p.0, q.1 - p.1);
            let dl = d.0.hypot(d.1).max(1e-9);
            let dir = (d.0 / dl, d.1 / dl);
            // Its lane in the rope (the bends travel down it with the
            // cutters; each corkscrews round its middle), and its place in
            // the coil it left and the one it is coming to.
            let ends = smooth(k * len / 60.0) * smooth((1.0 - k) * len / 60.0);
            let twist = (std::f64::consts::TAU * (k * len / 34.0 + rank(v.slot ^ 0x7157))).sin();
            let across = (0.6 * ff::lane(&who) + 0.4 * twist) * ff::tube_half(40.0, (v.wave_n / 8).max(1)) * ends;
            let (o1, d1) = ff::orbit(v.slot, v.flock, show_t, up_at(v.home));
            let near = 1.0 - smooth((1.0 - k) * len / 70.0);
            // (Still in the coil it is leaving until its turn comes, then
            // peeling off it: a rope paying out, not a crowd at a point.)
            let (o0, d0, was) = match t.from_flock {
                Some(g) => {
                    let (o, d) = ff::orbit(v.slot, g, show_t, up_at(v.from));
                    (o, d, 1.0 - smooth(k * len / 70.0))
                }
                None => ((0.0, 0.0), dir, 0.0),
            };
            let p = (p.0 - dir.1 * across + o1.0 * near + o0.0 * was, p.1 + dir.0 * across + o1.1 * near + o0.1 * was);
            let mid = (1.0 - near - was).max(0.0);
            let dir = (dir.0 * mid + d1.0 * near + d0.0 * was, dir.1 * mid + d1.1 * near + d0.1 * was);
            let dl = dir.0.hypot(dir.1).max(1e-9);
            return Some((p, (dir.0 / dl, dir.1 / dl), if tau <= 0.0 && was > 0.0 { 0 } else { 2 }));
        }
        // Down from the mother swarm in a whirlpool (Benjamin, 14 Dec: "when
        // cutters descend from the swarm, have them descend in a swirling
        // whirlpool pattern"): a funnel seen from the side, wide at its
        // mouth in the swarm and narrowing to the flock, each cutter going
        // round its middle as it comes down, quicker as the funnel narrows
        // (equal turns for equal shrinking, as water down a drain), the
        // whole of it turning slowly, its middle a little bowed.
        let k = tau;
        // (From its launch point inside the swarm as drawn now, `drop_launch`; the whirlpool's
        // mouth inside the band's thickness there.)
        let (from, mouth) = match (t.drop, band) {
            (Some((a0, mouth)), Some(sh)) => {
                let (mid, _) = sh.at(a0);
                ((a0.cos() * mid, a0.sin() * mid), mouth)
            }
            _ => (v.from, 220.0),
        };
        let (dx, dy) = (v.home.0 - from.0, v.home.1 - from.1);
        let len = dx.hypot(dy).max(1.0);
        let (sx, sy) = (-dy / len, dx / len);
        let hf = dft_sim::noise::hash(v.flock as u64, (v.from.0 / 200.0).floor() as i64, (v.from.1 / 200.0).floor() as i64, 0x57E4);
        let bend = len * 0.06 * (dft_sim::noise::unit(hf) - 0.5) * 2.0;
        let (r_top, r_bot) = ((0.2 * len).clamp(40.0, 220.0).min(mouth).max(10.0), 9.0);
        let turns = (2.0 + len / 350.0).min(6.0);
        let hand = if hf & 1 == 0 { 1.0 } else { -1.0 };
        // (On one of three arms winding down it, a little off the arm's
        // line: spread evenly round the funnel they filled it as a cone of
        // specks with no swirl to see.)
        let arm = (dft_sim::noise::hash(v.slot as u64, 3, 0, 0x3C1D) % 3) as f64;
        let fill = 0.78 + 0.22 * rank(v.slot ^ 0x55AA);
        let th0 = std::f64::consts::TAU * arm / 3.0 + 0.7 * (rank(v.slot ^ 0x3C1E) - 0.5) + hand * 0.9 * show_t;
        let (o, odir) = ff::orbit(v.slot, v.flock, show_t, up_at(v.home));
        let at = |k: f64| {
            let rad = r_bot + (r_top - r_bot) * (1.0 - k).powf(1.3);
            let th = th0 + hand * std::f64::consts::TAU * turns * (r_top / rad).ln() / (r_top / r_bot).ln();
            let near = 1.0 - smooth((1.0 - k) * len / 40.0);
            let off = bend * 4.0 * k * (1.0 - k) + rad * fill * th.cos() * (1.0 - near);
            ((from.0 + dx * k + sx * off + o.0 * near, from.1 + dy * k + sy * off + o.1 * near), near)
        };
        let (p, near) = at(k);
        let (q, _) = at((k + 0.004).min(1.0));
        let d = (q.0 - p.0, q.1 - p.1);
        let dl = d.0.hypot(d.1);
        let fly = if dl > 1e-6 { (d.0 / dl, d.1 / dl) } else { (dx / len, dy / len) };
        let dir = (fly.0 * (1.0 - near) + odir.0 * near, fly.1 * (1.0 - near) + odir.1 * near);
        return Some((p, dir, 3));
    }
    let first = v.stops[0];
    if now < first.1 {
        // Out to its first cell.
        if matches!(t.out, Leg::NotYet) {
            t.out = trace(e, first.0);
        }
        let dur = (first.1 - v.t0).max(0.05);
        let tau = ((now - v.t0) / dur).clamp(0.0, 1.0);
        return Some(match &t.out {
            Leg::Way(w) => {
                let (p, dir) = ff::in_flight(w, &who, ff::out_share(tau, dur, w.len_m()), true, v.from, up_at(v.from), show_t, ff::gather(now - v.t0));
                (p, dir, 1)
            }
            _ => {
                let to = ff::landing(first.0, up_at(first.0));
                let k = ff::out_share(tau, dur, (to.0 - v.from.0).hypot(to.1 - v.from.1));
                let (o, _) = ff::orbit(v.slot, v.flock, show_t, up_at(v.from));
                let near = 1.0 - smooth(k * 4.0);
                let d = (to.0 - v.from.0, to.1 - v.from.1);
                let l = d.0.hypot(d.1).max(1e-9);
                ((v.from.0 + d.0 * k + o.0 * near, v.from.1 + d.1 * k + o.1 * near), (d.0 / l, d.1 / l), 1)
            }
        });
    }
    // Which way is open at each stop reached so far.
    while t.open.len() < t.v.stops.len() {
        let k = t.open.len();
        let o = match (&t.out, k) {
            (Leg::Way(w), 0) => ff::open_side(w),
            _ => open_by_room(e, t.v.stops[k].0),
        };
        t.open.push(o);
    }
    let v = &t.v;
    for (k, st) in v.stops.iter().enumerate() {
        // (A hop to a cell right beside is booked in a twentieth of a
        // second, and its two hovers may be 3 m apart: drawn over a quarter
        // second at least, setting off that much before its cut is done, or
        // it twitched across at 50 m/s.)
        let lift_at = match v.stops.get(k + 1) {
            Some(nx) => st.2 - (HOP_LEAST_S - (nx.1 - st.2)).clamp(0.0, 0.8 * (st.2 - st.1).max(0.0)),
            None => st.2,
        };
        if now <= lift_at {
            let (p, dir) = ff::at_cell(st.0, t.open[k], v.slot, now - st.1, show_t);
            return Some((p, dir, 1));
        }
        if let Some(nx) = v.stops.get(k + 1) {
            if now < nx.1 {
                let tau = ((now - lift_at) / (nx.1 - lift_at).max(0.02)).clamp(0.0, 1.0);
                let (p, dir) = ff::hop(st.0, t.open[k], nx.0, t.open[k + 1], tau);
                return Some((p, dir, 1));
            }
        }
    }
    let k = v.stops.len() - 1;
    let last = v.stops[k];
    if !v.home_at.is_finite() {
        // (Its next stop not yet sent: still at its cell.)
        let (p, dir) = ff::at_cell(last.0, t.open[k], v.slot, now - last.1, show_t);
        return Some((p, dir, 1));
    }
    // Home (and, once there, in its place in the cloud until the cloud's
    // list has it).
    let (home, home_at, slot, flock) = (v.home, v.home_at, v.slot, v.flock);
    if now >= home_at {
        if v.lost {
            return None;
        }
        let (o, dir) = ff::orbit(slot, flock, show_t, up_at(cloud));
        return Some(((cloud.0 + o.0, cloud.1 + o.1), dir, 0));
    }
    if matches!(t.home, Leg::NotYet) {
        // (The way it came, if this is still its first cell.)
        t.home = trace(e, last.0);
    }
    let dur = (home_at - last.2).max(0.05);
    let tau = ((now - last.2) / dur).clamp(0.0, 1.0);
    let lift = 1.0 - smooth((now - last.2) / 0.35);
    let open = t.open[k];
    Some(match &t.home {
        Leg::Way(w) => {
            let (p, dir) = ff::in_flight(w, &who, 1.0 - ff::home_share(tau), false, home, up_at(home), show_t, 1.0);
            // (Off its hover, not from the landing point.)
            ((p.0 + open.0 * 0.5 * lift, p.1 + open.1 * 0.5 * lift), dir, 2)
        }
        _ => {
            let from = ff::landing(last.0, open);
            let kk = ff::home_share(tau);
            let (o, _) = ff::orbit(slot, flock, show_t, up_at(home));
            let near = smooth((kk - 0.75) * 4.0);
            let d = (home.0 - from.0, home.1 - from.1);
            let l = d.0.hypot(d.1).max(1e-9);
            ((from.0 + d.0 * kk + o.0 * near + open.0 * 0.5 * lift, from.1 + d.1 * kk + o.1 * near + open.1 * 0.5 * lift), (d.0 / l, d.1 / l), 2)
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn place_flock(h: u32, f: &mut Flock, fr: &Frame, share: f64, show_t: f64, frame: u64, dt: f64, chips: bool, out: &mut Vec<Drawn>, cut: &mut Vec<(u32, (f64, f64))>, st: &mut Stats, arriving: &mut Vec<(f64, f64, f64)>) {
    let now = fr.now;
    let field = fr.fields.get(h as usize).and_then(|x| x.as_ref());
    let eik = field.and_then(|x| x.flow());
    let cloud = f.at;
    let up = up_at(cloud);
    // Where this flock's hauler is drawn (the nearest to its cloud), for
    // slots coming and going.
    let hauler = fr.haulers.iter().copied().filter(|q| (q.0 - cloud.0).hypot(q.1 - cloud.1) < 90.0).min_by(|a, b| (a.0 - cloud.0).hypot(a.1 - cloud.1).total_cmp(&(b.0 - cloud.0).hypot(b.1 - cloud.1))).unwrap_or(cloud);
    let cloud_blown = (fr.blown_cloud)(h);
    let (wl, wb, wr, wt) = fr.bounds;
    // (Chips only for a flock whose own ground is near the window: one in
    // reach only because slots are flying in to it from far off was gone
    // through whole every frame, 14 ms with 285,000 slots near.)
    let chips = chips && cloud.0 > wl - REACH_M && cloud.0 < wr + REACH_M && cloud.1 > wb - REACH_M && cloud.1 < wt + REACH_M;
    let Flock { idle, trips, tracers, going, idle_set, picked, picked_at, picked_share, inside, .. } = f;
    let mut tr = |id: u32, raw: (f64, f64), dir: (f64, f64), state: u8, cutting: bool, what: usize| -> ((f64, f64), (f32, f32)) {
        let mut gap = false;
        let (turn, dir) = steady(tracers.get(&id).map_or(i8::MIN, |t| t.turn), dir);
        // (A drop from the mother swarm is placed as it falls: it is far
        // faster than a cutter flies, and nothing follows it.)
        if state == 3 {
            tracers.insert(id, Tracer { p: raw, d: (0.0, 0.0), seen: frame, leaving: None, turn });
            return (raw, dir);
        }
        let d = match tracers.get(&id) {
            Some(t) if t.seen + 1 == frame && t.leaving.is_none() => {
                let mut d = t.d;
                let jump = (raw.0 + d.0 - t.p.0, raw.1 + d.1 - t.p.1);
                if jump.0.hypot(jump.1) > GAP_MPS * dt + 0.25 {
                    d = (t.p.0 - raw.0, t.p.1 - raw.1);
                    gap = true;
                }
                let len = d.0.hypot(d.1);
                if len > 1e-6 {
                    // (Closing no faster than leaves it under 44 m/s with
                    // its place's own pace: a gap closed at 24 m/s on a
                    // flight of 31 was drawn at 53.)
                    let pace = (raw.0 - (t.p.0 - t.d.0)).hypot(raw.1 - (t.p.1 - t.d.1)) / dt.max(1e-6);
                    let close = (44.0 - pace).clamp(6.0, CLOSE_MPS);
                    let step = (len * (1.0 - (-dt / 0.5).exp())).min(close * dt);
                    let k = ((len - step) / len).max(0.0);
                    (d.0 * k, d.1 * k)
                } else {
                    (0.0, 0.0)
                }
            }
            // Into the sample or the window: where it is.
            _ => (0.0, 0.0),
        };
        let len = d.0.hypot(d.1);
        if gap {
            st.gaps += 1;
            st.gaps_by[what] += 1;
        }
        st.widest = st.widest.max(len as f32);
        if cutting && len > 2.0 {
            st.cutting_off += 1;
        }
        let p = (raw.0 + d.0, raw.1 + d.1);
        if dbg() && dt > 0.0 {
            if let Some(t) = tracers.get(&id).filter(|t| t.seen + 1 == frame) {
                let v = (p.0 - t.p.0).hypot(p.1 - t.p.1) / dt;
                let g = (raw.0 - (t.p.0 - t.d.0)).hypot(raw.1 - (t.p.1 - t.d.1)) / dt;
                if dt < 0.05 && (v > 45.0 || gap) && DBG_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6000 {
                    eprintln!("flowdbg slot {id} flock {h} what {what} state {state} drawn {v:.0} m/s place {g:.0} m/s gap {gap} d {len:.1} dt {dt:.3} raw ({:.0},{:.0}) was ({:.0},{:.0})", raw.0, raw.1, t.p.0 - t.d.0, t.p.1 - t.d.1);
                }
            }
        }
        tracers.insert(id, Tracer { p, d, seen: frame, leaving: None, turn });
        (p, dir)
    };
    // Its slots out on trips. Which of them are in the sample is worked out
    // a few times a second (every frame while cuts' chips are wanted, close
    // in), with trips long over let go then; each frame only those picked
    // are looked at. (Every trip every frame, a covered body's 150,000 took
    // 4 ms a frame just to be passed over.)
    if chips || frame >= *picked_at + PICK_EVERY || (share - *picked_share).abs() > 0.02 * share.max(0.02) {
        *picked_at = frame;
        *picked_share = share;
        picked.clear();
        let mut over: Vec<u32> = Vec::new();
        for (&i, t) in trips.iter_mut() {
            // Chips for cuts done since last frame.
            if chips {
                let done = t.v.stops.iter().filter(|s| s.2 <= now).count();
                if done > t.chipped {
                    for s in &t.v.stops[t.chipped..done] {
                        cut.push((dft_sim::swarm::slot_id(h, i), s.0));
                    }
                }
                t.chipped = done;
            } else {
                t.chipped = t.v.stops.len();
            }
            if t.v.home_at.is_finite() && now > t.v.home_at && (idle_set.contains(&i) || t.v.lost || *inside || now > t.v.home_at + TRIP_GRACE_S) {
                over.push(i);
                continue;
            }
            if rank(i) < share {
                picked.push(i);
            }
        }
        for i in over {
            trips.remove(&i);
        }
    }
    for k in 0..picked.len() {
        let i = picked[k];
        let Some(t) = trips.get_mut(&i) else { continue };
        if t.v.home_at.is_finite() && now > t.v.home_at && (idle_set.contains(&i) || *inside) {
            // (Home and in the cloud's list: drawn from there; or gone into the mother swarm.)
            continue;
        }
        // (Nowhere near the view: by its flight's box, `trip_box`.)
        if !fr.cull.sees(&t.bb) {
            continue;
        }
        let Some((raw, dir, state)) = trip_place(t, eik, cloud, now, show_t, fr.ground, fr.band.as_ref()) else { continue };
        let cutting = state == 1 && t.v.stops.first().is_some_and(|s| now >= s.1);
        let id = dft_sim::swarm::slot_id(h, i);
        let b = if state == 0 { cloud_blown } else { (fr.blown_slot)(id) };
        let what = if state == 0 { 0 } else if state == 2 { 3 } else if cutting { 2 } else { 1 };
        let (p, dir) = tr(i, raw, dir, state, cutting, what);
        let (dropping, state) = (state == 3, if state == 3 { 2 } else { state });
        if t.v.home_at.is_finite() && now > t.v.home_at - 1.5 && now < t.v.home_at + 0.5 && !t.v.stops.is_empty() {
            arriving.push((p.0, p.1, now - t.v.home_at));
        }
        if rock_count() && !cutting {
            if let Some(e) = eik {
                let k = if dropping { 4 } else if t.v.stops.is_empty() { if state == 0 { 0 } else { 3 } } else if state == 2 { 2 } else { 1 };
                // (Not within 8 m of a cell it cuts: there it is at the
                // face, and the cell it has just cut is still rock on the
                // flock's chart.)
                let at_face = t.v.stops.iter().any(|s| (s.0.0 - p.0).hypot(s.0.1 - p.1) < 8.0);
                if !at_face {
                    st.looked[k] += 1;
                    if e.clear_m(p.0, p.1) < 0.3 {
                        st.in_rock[k] += 1;
                    }
                }
            }
        }
        out.push(Drawn { id, x: p.0 + b.0, y: p.1 + b.1, dir, state, heat: t.v.heat, dropping, cutting });
    }
    // Its cloud (if any of it can be near the window).
    let coil_near = fr.cull.sees(&Aabb::around(cloud, COIL_M));
    for &i in idle.iter() {
        if !coil_near {
            break;
        }
        if rank(i) >= share || trips.get(&i).is_some_and(|t| !(t.v.home_at.is_finite() && now > t.v.home_at)) {
            continue;
        }
        let (o, dir) = ff::orbit(i, h, show_t, up);
        let (p, dir) = tr(i, (cloud.0 + o.0, cloud.1 + o.1), dir, 0, false, 0);
        // (Thrown together by a blast's front, each a little more or less.)
        let k = 0.7 + 0.6 * rank(i ^ 0x9E37);
        if rock_count() {
            if let Some(e) = eik {
                st.looked[0] += 1;
                if e.clear_m(p.0, p.1) < 0.3 {
                    st.in_rock[0] += 1;
                }
            }
        }
        out.push(Drawn { id: dft_sim::swarm::slot_id(h, i), x: p.0 + cloud_blown.0 * k, y: p.1 + cloud_blown.1 * k, dir, state: 0, heat: 0.0, dropping: false, cutting: false });
    }
    // Slots drawn last frame and not this. One the simulation took from
    // this flock is shown going: into the hauler (recycled there), or
    // climbing away to the mother swarm, quickening, until it is out of
    // the window's reach. Any other (out of the sample, lost) is let go.
    let mut gone: Vec<u32> = Vec::new();
    for (&i, t) in tracers.iter_mut() {
        if t.seen == frame {
            continue;
        }
        if t.leaving.is_none() {
            match going.remove(&i) {
                Some(Going::Hauler) => t.leaving = Some((Going::Hauler, hauler, CLOSE_MPS)),
                Some(Going::Up) => {
                    // (Up into the mother swarm as drawn: to a point inside it over here (clear of
                    // its ragged ends, a little up or down in its thickness, each its own), where
                    // it goes in; it used to climb till it crossed the swarm's height and vanish
                    // there, in open sky past the swarm's ends. Benjamin, 21 Dec: "nothing should
                    // come from nowhere and have no destination".)
                    let to = match fr.band.as_ref().and_then(|sh| drop_launch(t.p, Some(sh)).map(|(a0, m)| (sh, a0, m))) {
                        Some((sh, a0, mouth)) => {
                            let (mid, _) = sh.at(a0);
                            let r = mid + (rank(i ^ 0x1235) - 0.5) * mouth;
                            let a = a0 + (rank(i ^ 0x1234) - 0.5) * mouth / mid.max(1.0);
                            (a.cos() * r, a.sin() * r)
                        }
                        // (No swarm drawn: straight up, a little along, each its own way.)
                        None => {
                            let lean = (rank(i ^ 0x1234) - 0.5) * 0.9;
                            let r = t.p.0.hypot(t.p.1) + 2000.0;
                            let dir = (up.0 - up.1 * lean, up.1 + up.0 * lean);
                            let l = dir.0.hypot(dir.1);
                            (t.p.0 + dir.0 / l * r, t.p.1 + dir.1 / l * r)
                        }
                    };
                    t.leaving = Some((Going::Up, to, 8.0));
                }
                None => {
                    gone.push(i);
                    continue;
                }
            }
        }
        let Some((how, to, speed)) = t.leaving.as_mut() else { continue };
        let dir = match how {
            Going::Hauler => {
                let d = (to.0 - t.p.0, to.1 - t.p.1);
                let len = d.0.hypot(d.1);
                if len <= (*speed * dt).max(0.5) {
                    gone.push(i);
                    continue;
                }
                (d.0 / len, d.1 / len)
            }
            Going::Up => {
                *speed = (*speed + 22.0 * dt).min(70.0);
                let d = (to.0 - t.p.0, to.1 - t.p.1);
                let len = d.0.hypot(d.1);
                // (In: gone into the swarm. Or out of the window's reach: let go unseen.)
                if len <= (*speed * dt).max(1.0) || !fr.cull.sees_point(t.p, 60.0) {
                    gone.push(i);
                    continue;
                }
                (d.0 / len, d.1 / len)
            }
        };
        let step = *speed * dt;
        t.p = (t.p.0 + dir.0 * step, t.p.1 + dir.1 * step);
        out.push(Drawn { id: dft_sim::swarm::slot_id(h, i), x: t.p.0, y: t.p.1, dir: (dir.0 as f32, dir.1 as f32), state: 2, heat: 0.0, dropping: true, cutting: false });
    }
    for i in gone {
        tracers.remove(&i);
    }
    if going.len() > 4096 {
        going.clear();
    }
}
