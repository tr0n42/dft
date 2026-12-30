//! Cutters as slots (stage 1 of docs/critiques/2026-12-13-statistical-cutters/
//! design-v2.md; Benjamin, 13 Dec 2026: cutters as "visual representations of
//! statistical systems" that become real only when something can touch
//! them, moving like "ravenous insects ... terrifying elegance with some
//! primal hunger").
//!
//! Behind `units.slot_cutters` (data/economy.toml), the default since 14 Dec 2026: new
//! cutters join a flock as slots instead of being `Drone`s. A flock's slots
//! keep no heat, energy or wear (stage 3) and don't die (stages 3-4); each
//! is idle (in the cloud at its drop-off point) or on a trip:
//! - each second, idle slots set off (spread over the next second): a trip
//!   is planned at once, as a cutter flown cell by cell would go: from the
//!   drop-off point to the best cell the work search finds, then the next
//!   cells within chain_m until the hold is 90% full, then home to the
//!   nearest point with a hauler; every stop's arrival and finish known;
//! - each cell is booked when its cut finishes (whole or part cells, exactly
//!   as a cutter's cut), and the load handed to the hauler when it gets home
//!   (it waits there, still busy, while no hauler is at the flock);
//! - the game is sent each trip once (`SlotTripView`) and draws the slot from
//!   it: the same ways, weave and design as a flown cutter, the chips as each
//!   cut finishes.
//! The cost is one event a cell and one a trip home, and one work search a
//! trip; nothing per slot otherwise.

use super::*;

/// A flock's sorties: a wave of its idle slots lifts every WAVE_S_MIN to
/// WAVE_S_MAX seconds (its own beat), strung out over WAVE_STRING_S.
const WAVE_S_MIN: u64 = 3;
const WAVE_S_MAX: u64 = 7;
const WAVE_STRING_S: f64 = 1.6;
/// The most slots of a flock that lift in one wave: this many, or a third
/// of the flock if that is more (at 64 flat, a flock of 400 could not send
/// its slots out as fast as they came home, and dug 40% less).
const WAVE_MOST: usize = 96;
/// Waves in a row that leave some of a flock's slots with nothing to cut
/// before those move to a flock with work.
const SURPLUS_WAVES: u32 = 3;
/// Points across a flock's cloud a blast or slide is tried at.
const CLOUD_SAMPLES: usize = 24;

/// A slot's number for the screen and for pushes (`Push::id` with kind 4):
/// its own number (kept for life, whatever its flock) hashed into the top
/// half of the id space (drones use the bottom half).
pub fn slot_id(_flock: u32, slot: u32) -> u32 {
    // (The number itself, not a hash of it: two slots never share one.)
    0x8000_0000 | (slot & 0x7FFF_FFFF)
}

/// In `Sim::take_slot_moves`, in place of the flock joined: recycled at its
/// hauler; lost out of its cloud.
pub const SLOT_RETIRED: u32 = u32::MAX;
pub const SLOT_LOST: u32 = u32::MAX - 1;

/// One stop of a trip: the cell, when the slot gets there and when its cut
/// is done (ticks), the kg it takes.
#[derive(Debug, Clone, Copy)]
pub struct SlotStop {
    pub cell: (i64, i64),
    pub arrive: u64,
    pub done: u64,
    pub kg: f64,
    /// Not a cut: a loose body adrift in the air to take whole there (its
    /// number; see `Sim::take_adrift`). Not saved: after a load the stop is
    /// an empty cell, and the slot goes on.
    pub grab: Option<u64>,
}

/// A slot's trip.
#[derive(Debug, Clone)]
pub struct SlotTrip {
    pub dock: u8,
    pub from: (f64, f64),
    pub t0: u64,
    pub stops: Vec<SlotStop>,
    /// Where and when it gets home.
    pub home: (f64, f64),
    pub home_at: u64,
    /// kg in its hold and what it is worth credited, as cut.
    pub kg: f64,
    pub cr: f64,
    /// How hot it has got (stage 3): its hottest cut, 0 at the harvester's
    /// damage_k and 1 at its melt_k (none below 0). Over 1 it melted;
    /// past HOT_HOME it heads home rather than cut on (flown cutters
    /// turn home 200 K short of melting, as here).
    pub heat: f32,
    /// The sortie wave it left in (its flock's count of waves), how late in
    /// the wave it left (0 first to 1 last) and how many left in it: for how
    /// it is drawn only (not saved).
    pub wave: u32,
    pub lag: f32,
    pub wave_n: u16,
}

/// How much faster than its working flights a slot flies to another flock.
const FERRY: f64 = 1.5;
/// The most slots sent to one flock in a round of the director's (as the
/// pool's POOL_SEND_MAX for flown cutters).
const SLOT_SEND_MOST: u32 = 64;
/// A group flying to another flock leaves this many a second, one after
/// another (so it goes as a long rope, not a block: 200 take 8 s and
/// stretch 160 m).
const MIGRATE_PER_S: f64 = 25.0;

/// A slot past this much heat (see `SlotTrip::heat`) heads home.
const HOT_HOME: f32 = 0.75;

/// The box round every cell a flock's slots have as a stop (x0, y0, x1,
/// y1; empty until the first): falling rock looks only at flocks whose box
/// it is in (`crush_slots`). Only ever grown while the flock has trips
/// out, so it never leaves a stop out; begun afresh when none are out.
#[derive(Debug, Clone, Copy)]
pub struct Reach(pub [i64; 4]);

/// Trips for the screen that may wait for it at most (see `slot_view_push`).
const SLOT_VIEWS_MOST: usize = 200_000;

/// A flock's work search made for this second's wave (see
/// `slot_wave_searches`): its cells in the order `choose` takes them (those
/// within its round reach first, each part best first, ties by cell), how
/// far down it they have been handed out, and whether the search covered
/// its whole reach (fewer cells found than it wanted).
pub(crate) struct WaveList {
    order: Vec<(i64, i64)>,
    next: usize,
    whole: bool,
    /// How many times it was made again this second (see `slot_plan`).
    again: u8,
}

impl WaveList {
    fn new(reach: f64, mut cands: Vec<((i64, i64), f64, f64)>, want: usize) -> WaveList {
        let whole = cands.len() < want;
        cands.retain(|c| c.1 != f64::NEG_INFINITY);
        cands.sort_by(|a, b| (a.2 > reach).cmp(&(b.2 > reach)).then(b.1.total_cmp(&a.1)).then(a.0.cmp(&b.0)));
        WaveList { order: cands.into_iter().map(|c| c.0).collect(), next: 0, whole, again: 0 }
    }
}

static WHY: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// DFT_SLOW: where a slot's planning spends its time (ns in all, see `slot_second`).
static PLAN_NS: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

impl Default for Reach {
    fn default() -> Self {
        Reach([i64::MAX, i64::MAX, i64::MIN, i64::MIN])
    }
}

impl Reach {
    fn grow(&mut self, c: (i64, i64)) {
        self.0 = [self.0[0].min(c.0), self.0[1].min(c.1), self.0[2].max(c.0), self.0[3].max(c.1)];
    }

    fn meets(&self, b: [i64; 4]) -> bool {
        self.0[0] <= b[2] && self.0[2] >= b[0] && self.0[1] <= b[3] && self.0[3] >= b[1]
    }
}

/// A flock's slots.
#[derive(Debug, Clone, Default)]
pub struct SlotFlock {
    /// Where its slots' stops are (see `Reach`; not saved, made again on loading).
    pub reach: Reach,
    pub n: u32,
    /// Slots in the cloud, free to set off.
    pub idle: Vec<u32>,
    /// Slots on a trip, by slot.
    // (In slot order: a blast or slide loses slots in the order it finds
    // them, and each spill and scrap cell depends on those before it, so
    // a hashed order differed run to run and broke replays; performance
    // critic, 13 Dec.)
    pub trips: std::collections::BTreeMap<u32, SlotTrip>,
    /// Slots home with a load and no hauler to take it.
    pub waiting: Vec<u32>,
    /// Seconds in a row its search found nothing.
    pub dry_s: u32,
    /// Its slots' wear (stage 3), as cohorts: when each joined (ticks,
    /// oldest first), and the wear of cutting hot (seconds of life, pooled).
    /// The oldest retires at the hauler once its time out working (its age
    /// times the share of the flock out) and its share of hot wear pass a
    /// cutter's life, as a flown cutter worn out there is recycled. (Pooled
    /// with no ages, a young swarm retired its cutters before any was old.)
    pub joined: std::collections::VecDeque<u64>,
    pub wear_s: f64,
    /// (Was the next number a slot coming to it got; numbers are the whole
    /// swarm's now, `Sim::slot_uid`. Kept for the save's layout.)
    pub next: u32,
    /// How many sortie waves it has sent (see `SlotTrip::wave`; not saved).
    pub waves: u32,
}

/// A slot's trip, as the game is sent it (seconds of game time).
#[derive(Debug, Clone)]
pub struct SlotTripView {
    pub flock: u32,
    pub slot: u32,
    pub from: (f64, f64),
    pub t0: f64,
    /// (cell middle, arrive, done) for each stop.
    pub stops: Vec<((f64, f64), f64, f64)>,
    pub home: (f64, f64),
    pub home_at: f64,
    /// Its heat as the trip stands (see `SlotTrip::heat`), for its glow.
    pub heat: f32,
    /// Its wave, its place in it and the wave's count (see `SlotTrip`).
    pub wave: u32,
    pub lag: f32,
    pub wave_n: u16,
    /// Which of its flock's drop-off points it set off from.
    pub dock: u8,
    /// It was lost at `home` at `home_at` (stage 4: melted, crushed, blown
    /// apart), for the screen's beat there.
    pub lost: bool,
}

/// What the game draws of a flock's slots: where its cloud is and which
/// slots are in it (idle or waiting): each keeps its own place in the cloud,
/// so one setting off leaves from where it was drawn.
#[derive(Debug, Clone)]
pub struct SlotCloud {
    pub flock: u32,
    pub at: (f64, f64),
    pub idle: Vec<u32>,
    /// Its cutters wait inside the mother swarm (the small start, `cutters_home`): one home is
    /// gone into it, not milling in a cloud.
    pub inside: bool,
}

impl Sim {
    /// One more slot waiting at flock h (come near from a far sector).
    pub(super) fn slot_join(&mut self, h: usize) {
        if self.slot_flocks.len() < self.hubs.len() {
            self.slot_flocks.resize(self.hubs.len(), SlotFlock::default());
        }
        let j = self.slot_fresh();
        let tick = self.tick;
        let f = &mut self.slot_flocks[h];
        f.n += 1;
        f.idle.push(j);
        f.joined.push_back(tick);
        self.hub_load[h] += 1;
        self.slot_clouds_changed = true;
    }

    /// Flock h's slots are all gone (folded into a far sector): the screen
    /// is told to let the flock go.
    pub(super) fn slot_flock_gone(&mut self, h: usize) {
        self.slot_moves.push((u32::MAX, h as u32, SLOT_LOST));
        self.slot_clouds_changed = true;
    }

    /// Slots with nothing to cut, in flocks no far sector's neighbour (out
    /// of the camera's way), join far sectors with room. Returns how many.
    pub(super) fn slot_spare_to_far(&mut self) -> usize {
        let n = self.hubs.len().min(self.slot_flocks.len());
        let mut went = 0usize;
        for h in 0..n {
            if self.slot_flocks[h].dry_s < SURPLUS_WAVES || self.slot_flocks[h].idle.is_empty() || self.far_near_at(self.site_pos(h)) && self.far.must.get(self.far_sector_at(self.site_pos(h))).copied().unwrap_or(false) {
                continue;
            }
            let want = self.slot_flocks[h].idle.len();
            let put = self.far_rehome(want as u64) as usize;
            for _ in 0..put {
                let Some(i) = self.slot_flocks[h].idle.pop() else { break };
                self.slot_flocks[h].n -= 1;
                self.slot_flocks[h].joined.pop_back();
                self.hub_load[h] = self.hub_load[h].saturating_sub(1);
                self.slot_moved(i, h as u32, SLOT_LOST);
            }
            went += put;
            if put > 0 {
                self.slot_clouds_changed = true;
                self.slot_flocks[h].dry_s = 0;
            }
            if put < want {
                break;
            }
        }
        went
    }

    /// A number for a new slot, its own for life.
    fn slot_fresh(&mut self) -> u32 {
        let j = self.slot_uid;
        self.slot_uid = self.slot_uid.wrapping_add(1);
        j
    }

    /// The searches for the flocks that may send a wave this second (see
    /// `slot_second`), side by side: flock -> (reach, candidates best last).
    fn slot_wave_searches(&self, n: usize, per: u64) -> std::collections::HashMap<usize, WaveList> {
        use rayon::prelude::*;
        let reach_m = self.eco.harvester.search_m;
        let jobs: Vec<(usize, (f64, f64), std::sync::Arc<crate::flow::FlowField>, usize)> = (0..n)
            .filter_map(|h| {
                let f = &self.slot_flocks[h];
                if self.flock[h].dead || self.hub_dry.get(h).copied().unwrap_or(false) {
                    return None;
                }
                let ready = f.idle.len() + f.waiting.len();
                if ready == 0 {
                    return None;
                }
                // (As the wave's own test below, on the slots that may be
                // idle by then: waiting ones join them first.)
                let beat = WAVE_S_MIN + dft_hash(h as u64, 0, 0x5A7E) % (WAVE_S_MAX - WAVE_S_MIN + 1);
                let sec = self.time().floor() as u64 + dft_hash(h as u64, 1, 0x5A7E) % beat;
                if sec % beat != 0 && (ready as u32) * 2 < f.n.max(1) {
                    return None;
                }
                let at = self.site_pos(h);
                let field = self.field_for(h, at)?;
                // (Cells enough for the whole wave it may send.)
                let want = ready.min(WAVE_MOST.max(f.n as usize / 3));
                Some((h, at, field, want))
            })
            .collect();
        let _ = per;
        if jobs.is_empty() {
            return Default::default();
        }
        let me: &Self = self;
        jobs.par_iter()
            .with_min_len(4)
            .map(|(h, at, field, want)| {
                let mut c = Vec::new();
                let r = me.weigh_n(at.0, at.1, reach_m, false, true, true, Some(field), &mut c, *want);
                (*h, WaveList::new(r, c, *want))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    }

    /// The less picky search's cell for a slot of flock `h` (cells that pay
    /// badly too), from a list made the first time this second the flock
    /// needs one (see `slot_wave_pick`); a search of its own if the flock
    /// sends no wave this second (no lists then) or its list ran out short
    /// of its reach.
    fn slot_wave_loose_pick(&mut self, h: usize, at: (f64, f64), reach: f64) -> Option<(i64, i64)> {
        if !self.slot_wave_cands.contains_key(&h) {
            return self.pick_target(at.0, at.1, reach, false, true, false, Some(h));
        }
        if !self.slot_wave_loose.contains_key(&h) {
            let want = WAVE_MOST.max(self.slot_flocks[h].n as usize / 3);
            let field = self.field_for(h, at);
            let mut c = Vec::new();
            let r = self.weigh_n(at.0, at.1, reach, false, true, false, field.as_deref(), &mut c, want);
            self.slot_wave_loose.insert(h, WaveList::new(r, c, want));
        }
        // (The picky list's hand-out, on this list.)
        let picky = self.slot_wave_cands.remove(&h);
        let loose = self.slot_wave_loose.remove(&h);
        if let Some(l) = loose {
            self.slot_wave_cands.insert(h, l);
        }
        let got = self.slot_wave_pick(h);
        let l = self.slot_wave_cands.remove(&h);
        if let Some(l) = l {
            self.slot_wave_loose.insert(h, l);
        }
        if let Some(p) = picky {
            self.slot_wave_cands.insert(h, p);
        }
        match got {
            Ok(c) => c,
            Err(()) => self.pick_target(at.0, at.1, reach, false, true, false, Some(h)),
        }
    }

    /// The best cell still free in flock `h`'s list made this second (see
    /// `slot_wave_searches`), taken (reserved): Ok(Some(cell)); Ok(None)
    /// when its list is used up and its search had covered its whole reach
    /// (a search afresh could only find the same cells, all taken now);
    /// Err(()) when it has no list, or one used up short of its reach.
    fn slot_wave_pick(&mut self, h: usize) -> Result<Option<(i64, i64)>, ()> {
        let Some(list) = self.slot_wave_cands.get_mut(&h) else { return Err(()) };
        let hold = self.eco.harvester.hold_kg * self.up_cached_cargo;
        let (w, progress, reserved) = (&self.world, &self.progress, &self.reserved);
        let mats = &w.planet.mats;
        // (In the order `choose` would take them, so the same cell as
        // `choose` over what is still free: a cell taken by another stays
        // taken this second.)
        while let Some(&c) = list.order.get(list.next) {
            let m = w.material(c.0, c.1);
            let ok = m != VACUUM && {
                let left = mats.get(m).density - progress.get(&c).copied().unwrap_or(0.0);
                let loads = ((left / hold).ceil() as u8).clamp(1, 4);
                reserved.get(&c).copied().unwrap_or(0) < loads
            };
            if ok {
                *self.reserved.entry(c).or_insert(0) += 1;
                self.counts[3] += 1;
                return Ok(Some(c));
            }
            list.next += 1;
        }
        if list.whole { Ok(None) } else { Err(()) }
    }

    /// A stop at `cell` for a slot of flock `h`: its flock's box takes it in
    /// (begun afresh if no slot of the flock is out).
    fn slot_reach(&mut self, h: usize, cell: (i64, i64)) {
        let f = &mut self.slot_flocks[h];
        if f.trips.is_empty() {
            f.reach = Reach::default();
        }
        f.reach.grow(cell);
    }

    /// Whether cutters are slots (`units.slot_cutters`).
    pub(super) fn slots_on(&self) -> bool {
        self.eco.units.slot_cutters
    }

    /// Cutters working as slots, every flock.
    pub fn slot_count(&self) -> u64 {
        self.slot_flocks.iter().map(|f| f.n as u64).sum()
    }

    /// A new cutter as a slot: to the live flock with the fewest cutters
    /// (counting drones and slots).
    pub(super) fn slot_spawn(&mut self) {
        let n = self.hubs.len();
        if self.slot_flocks.len() < n {
            self.slot_flocks.resize(n, SlotFlock::default());
        }
        // (To the flock with the most room on its faces, the fewest cutters
        // among those with as much: to the fewest cutters alone, new ones
        // landed on flocks with nothing left to cut.)
        let best = (0..n)
            .filter(|&h| !self.flock[h].dead && self.hubs[h].kind == HubKind::Seed)
            .min_by_key(|&h| (std::cmp::Reverse(self.capacity.get(h).copied().unwrap_or(0).min(SLOT_SEND_MOST)), self.hub_load[h] as u64 + self.slot_flocks[h].n as u64, h))
            .unwrap_or(self.orbit_hub);
        if let Some(c) = self.capacity.get_mut(best) {
            *c = c.saturating_sub(1);
        }
        let tick = self.tick;
        // Made in the mother swarm, it drops to its flock (stage 5: joins
        // only out of the mother swarm, never appearing in a cloud): a trip
        // with no cuts, from over the flock to its drop-off point, as a new
        // flown cutter drops; home, it joins the cloud.
        let from = self.rendezvous(best);
        let dock = self.pick_dock(best, from);
        // (Flying their own loads home, the small start: it waits in the mother swarm.)
        let to = if self.eco.seed_swarm.cutters_home { from } else { self.dock_pos(best, dock) };
        let home_at = tick + self.ticks(self.drop_s(dist2(from, to).sqrt())).max(1);
        let i = self.slot_fresh();
        let f = &mut self.slot_flocks[best];
        f.n += 1;
        f.joined.push_back(tick);
        let trip = SlotTrip { dock: dock as u8, from, t0: tick, stops: Vec::new(), home: to, home_at, kg: 0.0, cr: 0.0, heat: -1.0, wave: 0, lag: 0.0, wave_n: 1 };
        f.trips.insert(i, trip.clone());
        self.slot_events.push(std::cmp::Reverse((home_at, best as u32, i, u16::MAX)));
        let v = self.slot_view(best, i, &trip);
        self.slot_view_push(v);
        // (Counted with the flock's cutters, so the director sees them.)
        self.hub_load[best] += 1;
        self.slot_clouds_changed = true;
    }

    /// Move up to `count` of flock h's slots that aren't out on a trip
    /// (idle first, then those waiting with a load, which keep it) to flock
    /// g, at once (as moves are; the screen shows stand-ins). Returns how many.
    pub(super) fn slot_move(&mut self, h: usize, g: usize, count: usize) -> usize {
        if h == g || count == 0 || h >= self.slot_flocks.len() {
            return 0;
        }
        if self.slot_flocks.len() < self.hubs.len() {
            self.slot_flocks.resize(self.hubs.len(), SlotFlock::default());
        }
        // Idle ones fly there (Benjamin, 14 Dec: "entire groups of cutters
        // teleporting"; shown going into one hauler and out of another, "a
        // circular formation of cutters shrink to nothing and disappear
        // entirely, then expand back out"): a flight between the two points
        // at flight speed, however far, strung out one after another as a
        // rope over the ground. (Further than 900 m they went up to the
        // mother swarm and came down from it there; Benjamin, the same day:
        // "why are batches of cutters flying upwards toward the mother swarm
        // from their hauler? Seems wrong.") Each is one trip with no cuts,
        // in its new flock: it works there once it lands.
        let from = self.dock_pos(h, self.pick_dock(h, self.site_pos(h)));
        let dock_g = self.pick_dock(g, self.site_pos(g));
        let to = self.dock_pos(g, dock_g);
        // (Along the ground: the arc between them at their height, not the
        // chord through the body.)
        let (ra, rb) = (from.0.hypot(from.1), to.0.hypot(to.1));
        let mut da = (to.1.atan2(to.0) - from.1.atan2(from.0)).abs();
        if da > std::f64::consts::PI {
            da = std::f64::consts::TAU - da;
        }
        let dist = (da * 0.5 * (ra + rb)).hypot(rb - ra).max(dist2(from, to).sqrt());
        // (Empty and in the open sky between flocks, they fly FERRY times
        // their working pace: a hauler's.)
        let speed = (self.cutter_speed() * FERRY).max(1e-6);
        let (start, fly) = (from, self.ticks(1.03 * dist / speed).max(1));
        let string = self.ticks((count as f64 / MIGRATE_PER_S).clamp(0.5, 15.0)).max(1);
        let tick = self.tick;
        let mut moved = 0;
        while moved < count {
            // (Each keeps its number: the screen follows it over.)
            if let Some(j) = self.slot_flocks[h].idle.pop() {
                self.slot_flocks[g].n += 1;
                let t0 = tick + (moved as u64 * string) / (count as u64).max(1);
                let trip = SlotTrip { dock: dock_g as u8, from: start, t0, stops: Vec::new(), home: to, home_at: t0 + fly, kg: 0.0, cr: 0.0, heat: -1.0, wave: 0, lag: moved as f32 / count.max(1) as f32, wave_n: count.min(u16::MAX as usize) as u16 };
                self.slot_events.push(std::cmp::Reverse((trip.home_at, g as u32, j, u16::MAX)));
                let v = self.slot_view(g, j, &trip);
                self.slot_view_push(v);
                self.slot_flocks[g].trips.insert(j, trip);
                self.slot_moved(j, h as u32, g as u32);
            } else if let Some(i) = self.slot_flocks[h].waiting.pop() {
                self.slot_moved(i, h as u32, g as u32);
                let trip = self.slot_flocks[h].trips.remove(&i);
                let j = i;
                self.slot_flocks[g].n += 1;
                if let Some(trip) = trip {
                    self.slot_flocks[g].trips.insert(j, trip);
                    self.slot_flocks[g].waiting.push(j);
                } else {
                    self.slot_flocks[g].idle.push(j);
                }
            } else {
                break;
            }
            self.slot_flocks[h].n -= 1;
            // (Its age goes with it: the youngest moved, kept in order.)
            if let Some(j) = self.slot_flocks[h].joined.pop_back() {
                let q = &mut self.slot_flocks[g].joined;
                let at = q.partition_point(|&x| x <= j);
                q.insert(at, j);
            }
            moved += 1;
        }
        self.hub_load[h] = self.hub_load[h].saturating_sub(moved as u32);
        self.hub_load[g] += moved as u32;
        if moved > 0 {
            self.slot_clouds_changed = true;
        }
        moved
    }

    /// Flock h's slots waiting with a load (no hauler of theirs is there) fly
    /// it to flock g's hauler, and join flock g: each a short trip with no
    /// cuts from h's waiting point to g's hauler, its load kept (what it
    /// flies on burnt on arrival, as on any trip home).
    fn slot_reroute(&mut self, h: usize, g: usize) {
        let Some(k) = self.hauler_at(g) else { return };
        if self.slot_flocks.len() < self.hubs.len() {
            self.slot_flocks.resize(self.hubs.len(), SlotFlock::default());
        }
        let dock = self.haulers[k].dock;
        let to = self.dock_pos(g, dock);
        let waiting = std::mem::take(&mut self.slot_flocks[h].waiting);
        let speed = self.cutter_speed().max(1e-6);
        let mut moved = 0u32;
        for i in waiting {
            let Some(old) = self.slot_flocks[h].trips.remove(&i) else {
                self.slot_flocks[h].idle.push(i);
                continue;
            };
            let from = old.home;
            let home_at = self.tick + self.ticks(dist2(from, to).sqrt() / speed).max(1);
            let trip = SlotTrip { dock: dock as u8, from, t0: self.tick, stops: Vec::new(), home: to, home_at, kg: old.kg, cr: old.cr, heat: old.heat, wave: old.wave, lag: old.lag, wave_n: old.wave_n };
            let j = i;
            self.slot_moved(i, h as u32, g as u32);
            self.slot_flocks[g].n += 1;
            self.slot_flocks[h].n -= 1;
            if let Some(a) = self.slot_flocks[h].joined.pop_back() {
                let q = &mut self.slot_flocks[g].joined;
                let at = q.partition_point(|&x| x <= a);
                q.insert(at, a);
            }
            self.slot_events.push(std::cmp::Reverse((home_at, g as u32, j, u16::MAX)));
            let v = self.slot_view(g, j, &trip);
            self.slot_view_push(v);
            self.slot_flocks[g].trips.insert(j, trip);
            moved += 1;
        }
        self.hub_load[h] = self.hub_load[h].saturating_sub(moved);
        self.hub_load[g] += moved;
        if moved > 0 {
            self.slot_clouds_changed = true;
        }
    }

    /// Each second: idle slots set off, spread over the second; slots
    /// waiting with a load hand it over if a hauler has come.
    pub(super) fn slot_second(&mut self) {
        let n = self.hubs.len().min(self.slot_flocks.len());
        let per = self.ticks(1.0).max(1);
        for f in &self.slot_flocks {
            self.slot_busy.0 += f.n as f64;
            self.slot_busy.1 += (f.trips.len() - f.waiting.len()) as f64;
            self.slot_busy.2 += f.waiting.len() as f64;
        }
        for h in 0..n {
            if self.hub_dry.get(h).copied().unwrap_or(false) {
                self.slot_busy.3 += self.slot_flocks[h].n as f64;
            }
        }
        // The work searches of every flock that may send a wave this second,
        // made side by side before any is sent (each only reads the world),
        // one a flock: its slots all look from the same place with the same
        // reach, so the same search was made for each of up to 96 slots in
        // turn, and a sector come near was a step of 220 to 300 ms (code
        // review, 14 Dec). Handed out best first as the wave is sent, each
        // cell looked at again then (it may have been taken meanwhile);
        // a flock whose list runs out searches afresh, as before.
        let sq0 = crate::swarm::clock();
        self.slot_wave_cands = self.slot_wave_searches(n, per);
        let sq1 = crate::swarm::clock();
        let (mut t_dead, mut t_melt, mut t_wait, mut t_wave, mut n_afresh) = (0.0, 0.0, 0.0, 0.0, 0u64);
        for h in 0..n {
            let ta = crate::swarm::clock();
            if self.flock[h].dead {
                // A flock gone (merged, or run out of work): its slots not out
                // on a trip move to the nearest live flock.
                let k = self.slot_flocks[h].idle.len() + self.slot_flocks[h].waiting.len();
                if k > 0 {
                    let p = self.site_pos(h);
                    let to = (0..n).filter(|&g| g != h && !self.flock[g].dead && self.hubs[g].kind == HubKind::Seed).min_by(|&a, &b| dist2(self.site_pos(a), p).total_cmp(&dist2(self.site_pos(b), p)).then(a.cmp(&b)));
                    if let Some(g) = to {
                        self.slot_move(h, g, k);
                    }
                }
                t_dead += crate::swarm::clock() - ta;
                continue;
            }
            // Lava or glowing ground through its cloud (stage 4; as waiting
            // flown cutters melt there): a few spots in it looked at each
            // second, and the share of them past melting is the share of the
            // cloud lost.
            if !self.slot_flocks[h].idle.is_empty() || !self.slot_flocks[h].waiting.is_empty() {
                let at = self.dock_pos(h, self.pick_dock(h, self.site_pos(h)));
                let w = self.eco.fleet.wait_cloud_m;
                // (Melted only by ground hot enough to take a cool cutter
                // past melting in a second's touch, as `heat_drone` heats a
                // waiting flown cutter: the ground just past melting barely
                // warmed one.)
                let hv = &self.eco.harvester;
                let k1 = (-hv.contact_sink / hv.heat_capacity_kg.max(1.0)).exp();
                let melt_k = (hv.melt_k - 290.0 * k1) / (1.0 - k1).max(1e-6);
                let sec = self.tick / per;
                let mut hot = 0;
                for j in 0..8 {
                    let hh = dft_hash(h as u64, sec as i64, j);
                    let r = w * crate::noise::unit(hh).sqrt();
                    let a = crate::noise::unit(hh ^ 0x9E37) * std::f64::consts::TAU;
                    let c = ((at.0 + a.cos() * r).floor() as i64, (at.1 + a.sin() * r * 0.8).floor() as i64);
                    if self.world.material(c.0, c.1) != VACUUM && self.contact_k(c) > melt_k {
                        hot += 1;
                    }
                }
                if hot > 0 {
                    let n = self.slot_cloud_lose(h, hot as f64 / 8.0, at);
                    self.burned += n;
                }
            }
            let tb = crate::swarm::clock();
            t_melt += tb - ta;
            // Waiting ones first.
            if !self.slot_flocks[h].waiting.is_empty() {
                if let Some(k) = self.hauler_at(h) {
                    let waiting = std::mem::take(&mut self.slot_flocks[h].waiting);
                    for i in waiting {
                        if let Some(trip) = self.slot_flocks[h].trips.remove(&i) {
                            self.slot_deliver(h, k, trip.kg, trip.cr);
                        }
                        self.slot_flocks[h].idle.push(i);
                    }
                    self.slot_clouds_changed = true;
                } else if let Some(g) = self.nearest_working_site(h) {
                    // No hauler here: they take their loads to the nearest
                    // flock that has one, and join it (as flown cutters do;
                    // waiting here, slots spent 17% of their time idle with a
                    // load and dug a fifth less in the first minutes; 13 Dec).
                    self.slot_reroute(h, g);
                }
            }
            // Sorties (stage 2; Benjamin, 13 Dec: "ravenous insects, locusts
            // ... terrifying elegance"): the idle ones lift together, a wave
            // every WAVE_S_MIN to WAVE_S_MAX seconds (each flock its own beat),
            // in order, strung out over WAVE_STRING_S so they leave as one
            // ribbon along the same way and hit the face together; a flock
            // with half its slots idle goes at once (hunger won't wait).
            let tc = crate::swarm::clock();
            t_wait += tc - tb;
            // Called home (units/exit.rs): no more sorties; those idle in the cloud go into its
            // hauler, or straight into the swarm with none there.
            if self.recalling() {
                let idle = std::mem::take(&mut self.slot_flocks[h].idle);
                let k = self.hauler_at(h);
                for i in idle {
                    match k {
                        Some(k) => self.slot_retire(h, k),
                        None => {
                            let kg = self.eco.harvester.mass_cost;
                            self.mass += kg;
                            self.recovered_mass += kg;
                            self.slot_flocks[h].n -= 1;
                            self.hub_load[h] = self.hub_load[h].saturating_sub(1);
                        }
                    }
                    self.slot_flocks[h].joined.pop_front();
                    self.slot_moved(i, h as u32, SLOT_RETIRED);
                }
                self.slot_clouds_changed = true;
                continue;
            }
            let f = &self.slot_flocks[h];
            let beat = WAVE_S_MIN + dft_hash(h as u64, 0, 0x5A7E) % (WAVE_S_MAX - WAVE_S_MIN + 1);
            let sec = self.time().floor() as u64 + dft_hash(h as u64, 1, 0x5A7E) % beat;
            if sec % beat != 0 && (f.idle.len() as u32) * 2 < f.n.max(1) {
                continue;
            }
            if !self.slot_wave_cands.contains_key(&h) {
                n_afresh += 1;
                if crate::flag!("DFT_SLOW") {
                    let why = if self.hub_dry.get(h).copied().unwrap_or(false) { "dry" } else if self.field_for(h, self.site_pos(h)).is_none() { if self.fields.get(h).is_some_and(|f| f.is_some()) { "its field drifted" } else { "no field yet" } } else { "not due by its beat" };
                    WHY.lock().unwrap().push(why);
                }
            }
            let mut idle = std::mem::take(&mut self.slot_flocks[h].idle);
            idle.sort_unstable();
            let string = self.ticks(WAVE_STRING_S).max(1);
            let wave_most = WAVE_MOST.max(self.slot_flocks[h].n as usize / 3);
            let m = idle.len().clamp(1, wave_most) as u64;
            let mut keep = Vec::new();
            let mut found_any = false;
            let mut found_none = false;
            let mut tried = false;
            self.slot_flocks[h].waves = self.slot_flocks[h].waves.wrapping_add(1);
            let wave = (self.slot_flocks[h].waves, m.min(u16::MAX as u64) as u16);
            for (k, i) in idle.into_iter().enumerate() {
                // (No more than WAVE_MOST a wave: a sector come near from the
                // far field set tens of thousands looking for work in one
                // step, 467 ms; the rest lift with the next waves.)
                if k >= wave_most {
                    keep.push(i);
                    continue;
                }
                tried = true;
                // (Strung out in order, a little jitter so it isn't a ruler.)
                // (In pulses: three knots to a wave, four times as dense at
                // their middles as between them, so the stream really runs in
                // knots toward the face: accuracy critic's challenge, 14 Dec.)
                let u = k as f64 / m as f64;
                let pulsed = u + 0.6 * (std::f64::consts::TAU * 3.0 * u).sin() / (std::f64::consts::TAU * 3.0);
                let wait = (pulsed * string as f64) as u64 + dft_hash(i as u64, self.tick as i64, h as i64) % (string / m).max(1);
                if self.slot_plan(h, i, self.tick + wait.min(per * 2), (wave.0, k as f32 / m as f32, wave.1)) {
                    found_any = true;
                } else {
                    found_none = true;
                    keep.push(i);
                }
            }
            let _ = tried;
            self.slot_wave_cands.remove(&h);
            t_wave += crate::swarm::clock() - tc;
            if !keep.is_empty() {
                self.slot_clouds_changed = true;
            }
            self.slot_flocks[h].idle = keep;
            if found_any {
                self.slot_clouds_changed = true;
            }
            // (Waves in a row that left some with nothing to cut: `dry_s`.
            // Those only held back for the next wave don't count.)
            if found_none {
                self.slot_flocks[h].dry_s += 1;
            } else {
                self.slot_flocks[h].dry_s = 0;
            }
        }
        // (Flocks with more slots than work are seen to by the director's
        // round with the pool: `slot_pool_round`.)
        // (Only this second's waves use them.)
        self.slot_wave_cands.clear();
        self.slot_wave_loose.clear();
        // (DFT_SLOW: a slow second's parts said.)
        if crate::flag!("DFT_SLOW") && crate::swarm::clock() - sq0 > 0.05 {
            let v: Vec<String> = PLAN_NS.iter().map(|a| format!("{:.0}", a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6)).collect();
            let mut why = WHY.lock().unwrap();
            let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
            for w in why.drain(..) {
                *counts.entry(w).or_default() += 1;
            }
            eprintln!("   no list because: {counts:?}");
            eprintln!("   a slot's plan, ms in all: its dock {} | loose rock {} | its list {} | a fresh search {} | the way there {}", v[0], v[1], v[2], v[3], v[4]);
            eprintln!("slow slot second at t {:.1}: searches side by side {:.0} ms, gone flocks {:.0}, melting {:.0}, waiting {:.0}, waves {:.0} ({n_afresh} flocks with no list); {n} flocks", self.time(), (sq1 - sq0) * 1e3, t_dead * 1e3, t_melt * 1e3, t_wait * 1e3, t_wave * 1e3);
        }
    }

    /// The director's round for slots with nothing to cut (as its round with
    /// the pool of resting flown cutters, `Sim::allocate`): a flock whose
    /// waves have left some idle SURPLUS_WAVES times running has those to
    /// spare; each flock with room (faces nobody has claimed, as its field
    /// last counted) is sent as many as it has room for, from the flocks
    /// nearest it, as flights. Returns how many were left with nowhere to go
    /// (the director opens new flocks for them) and how many were sent.
    ///
    /// (Until 14 Dec the spare went to any flock whose last wave had all
    /// found work, room or not, and the director never heard of them: at
    /// 50,000 cutters the swarm opened 20 flocks where flown cutters opened
    /// 155, 40,000 flew from flock to flock at any moment, and it dug 6% as
    /// much.)
    pub(super) fn slot_pool_round(&mut self) -> (usize, usize) {
        let n = self.hubs.len().min(self.slot_flocks.len());
        let mut spare: Vec<(usize, usize)> = (0..n).filter(|&h| self.slot_flocks[h].dry_s >= SURPLUS_WAVES && !self.slot_flocks[h].idle.is_empty()).map(|h| (h, self.slot_flocks[h].idle.len())).collect();
        if spare.is_empty() {
            return (0, 0);
        }
        let wait_most = self.eco.hauler.wait_trigger as usize;
        // Room at each flock that may have some: its faces nobody has
        // claimed, counted now (the count from its field's last sweep is up
        // to 15 s old, and slots sent on it arrived to find the faces taken
        // and were sent on again: two in five were in flight at any moment),
        // less the slots already on their way to it and those idle at it.
        let mut cands: Vec<(u32, usize)> = (0..n)
            .filter(|&h| !self.flock[h].dead && self.hubs[h].kind == HubKind::Seed && self.fields.get(h).is_some_and(|f| f.is_some()))
            .filter(|&h| self.slot_flocks[h].dry_s == 0 && self.slot_flocks[h].waiting.len() < wait_most)
            .filter_map(|h| {
                let free = self.capacity.get(h).copied().unwrap_or(0);
                (free > 0).then_some((free, h))
            })
            .collect();
        cands.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        cands.truncate(64);
        let mut room: Vec<(u32, usize)> = cands
            .into_iter()
            .filter_map(|(_, h)| {
                let field = self.fields[h].as_ref()?;
                let faces = self.free_faces(field, self.site_pos(h));
                let f = &self.slot_flocks[h];
                let coming = f.trips.values().filter(|t| t.stops.is_empty()).count() as u32;
                let free = faces.saturating_sub(coming + f.idle.len() as u32).min(SLOT_SEND_MOST);
                self.capacity[h] = faces.saturating_sub(coming);
                (free > 0).then_some((free, h))
            })
            .collect();
        // Each flock with slots to spare (the most first) fills the room
        // nearest it: the flights are as short as they can be.
        spare.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut sent = 0usize;
        for s in spare.iter_mut().take(96) {
            if room.is_empty() {
                break;
            }
            let p = self.site_pos(s.0);
            room.sort_by(|a, b| dist2(self.site_pos(a.1), p).total_cmp(&dist2(self.site_pos(b.1), p)).then(a.1.cmp(&b.1)));
            for r in room.iter_mut() {
                if s.1 == 0 {
                    break;
                }
                let moved = self.slot_move(s.0, r.1, s.1.min(r.0 as usize));
                if moved == 0 {
                    s.1 = 0;
                    break;
                }
                s.1 -= moved;
                r.0 -= moved as u32;
                sent += moved;
                // (Until its field is swept again, that room is taken.)
                self.capacity[r.1] = self.capacity[r.1].saturating_sub(moved as u32);
            }
            if self.slot_flocks[s.0].idle.is_empty() {
                self.slot_flocks[s.0].dry_s = 0;
            }
            room.retain(|r| r.0 > 0);
        }
        (spare.iter().map(|s| s.1).sum(), sent)
    }

    /// Plan slot i of flock h's trip, setting off at tick `start`: false if
    /// its search found no work.
    fn slot_plan(&mut self, h: usize, i: u32, start: u64, wave: (u32, f32, u16)) -> bool {
        // (A flock with no ground left in reach still goes for what floats near it: Benjamin,
        // 29 Dec, "the flock seems to be ignoring floating material even when cutters are idle".)
        let dry = self.hub_dry.get(h).copied().unwrap_or(false);
        if dry && self.adrift.get(h).is_none_or(|v| v.is_empty()) {
            return false;
        }
        let p0 = crate::swarm::clock();
        let (hx, hy) = self.site_pos(h);
        let dock = self.pick_dock(h, (hx, hy));
        // (Flying their own loads home, the small start: every trip from the mother swarm.)
        let from = if self.eco.seed_swarm.cutters_home { self.rendezvous(h) } else { self.dock_pos(h, dock) };
        PLAN_NS[0].fetch_add(((crate::swarm::clock() - p0) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        let reach = self.eco.harvester.search_m;
        // Loose rock adrift near the flock first (as a flown cutter takes it
        // before cutting anything): it flies to where the body will be and
        // takes it whole. (Slots left it all in the air, and with 50,000 of
        // them the simulation spent two thirds more on loose bodies than
        // with flown cutters; 14 Dec.)
        let p1 = crate::swarm::clock();
        let grabbed = if self.grab_adrift { self.take_adrift(h, from) } else { None };
        PLAN_NS[1].fetch_add(((crate::swarm::clock() - p1) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        if self.grab_adrift {
            if let Some(b) = grabbed {
                let speed = self.cutter_speed().max(0.1);
                let mut aim = b.at;
                for _ in 0..2 {
                    let eta = dist2(from, aim).sqrt() / speed;
                    aim = (b.at.0 + b.vel.0 * eta, b.at.1 + b.vel.1 * eta);
                }
                let cell = (aim.0.floor() as i64, aim.1.floor() as i64);
                let arrive = start + self.ticks(dist2(from, (cell.0 as f64 + 0.5, cell.1 as f64 + 0.5)).sqrt() / speed);
                let done = arrive + self.ticks(self.eco.harvester.loose_s).max(1);
                let stops = vec![SlotStop { cell, arrive, done, kg: b.kg.min(self.hold_cap()), grab: Some(b.id) }];
                self.slot_reach(h, cell);
                self.slot_events.push(std::cmp::Reverse((done, h as u32, i, 0)));
                self.slot_stats.0 += 1;
                let trip = SlotTrip { dock: dock as u8, from, t0: start, stops, home: from, home_at: u64::MAX, kg: 0.0, cr: 0.0, heat: -1.0, wave: wave.0, lag: wave.1, wave_n: wave.2 };
                self.slot_view_push(self.slot_view(h, i, &trip));
                self.slot_flocks[h].trips.insert(i, trip);
                return true;
            }
        }
        if dry {
            return false;
        }
        let p2 = crate::swarm::clock();
        let mut ahead = self.slot_wave_pick(h);
        // (Its list taken by neighbouring flocks short of its reach: made
        // again, up to three times a second, not searched for slot by slot.)
        if ahead.is_err() {
            if let Some(again) = self.slot_wave_cands.get(&h).map(|l| l.again).filter(|&a| a < 3) {
                let want = WAVE_MOST.max(self.slot_flocks[h].n as usize / 3);
                if let Some(field) = self.field_for(h, (hx, hy)) {
                    let mut c = Vec::new();
                    let r = self.weigh_n(hx, hy, reach, false, true, true, Some(&field), &mut c, want);
                    let mut l = WaveList::new(r, c, want);
                    l.again = again + 1;
                    self.slot_wave_cands.insert(h, l);
                    ahead = self.slot_wave_pick(h);
                }
            }
        }
        PLAN_NS[2].fetch_add(((crate::swarm::clock() - p2) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        let p3 = crate::swarm::clock();
        if crate::flag!("DFT_WAVEDBG") {
            static N: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
            N[match ahead { Ok(Some(_)) => 0, Ok(None) => 1, Err(()) => 2 }].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let v: Vec<u64> = N.iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed)).collect();
            if v.iter().sum::<u64>() % 5000 == 0 {
                eprintln!("wavedbg: {} cells from a wave's list, {} lists used up over their whole reach, {} searched afresh", v[0], v[1], v[2]);
            }
        }
        // (A list used up over its whole reach: nothing more to find this
        // picky way; the less picky search below, as before.)
        let (ahead, searched) = match ahead {
            Ok(c) => (c, true),
            Err(()) => (None, false),
        };
        let Some(first) = ahead.or_else(|| if searched { None } else { self.pick_target(hx, hy, reach, false, true, true, Some(h)) }).or_else(|| if self.sense_effort > 0.0 { self.slot_wave_loose_pick(h, (hx, hy), reach) } else { None }) else {
            self.hub_dry[h] = true;
            self.hub_gen += 1;
            return false;
        };
        PLAN_NS[3].fetch_add(((crate::swarm::clock() - p3) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        let p4 = crate::swarm::clock();
        // Only the first stop now: the cells behind it aren't open yet, and
        // a flown cutter picks its next cell when its cut is done (planned
        // all at once, trips came home half full; 13 Dec).
        let speed = self.cutter_speed();
        let c = (first.0 as f64 + 0.5, first.1 as f64 + 0.5);
        let straight = dist2(from, c).sqrt();
        let way = self.field_for(h, from).and_then(|f| f.reach_m(first)).map_or(straight, |d| d.max(straight));
        PLAN_NS[4].fetch_add(((crate::swarm::clock() - p4) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        let m = self.world.material(first.0, first.1);
        let kg = self.cut_kg(first, self.hold_cap());
        let arrive = start + self.ticks(way / speed);
        let done = arrive + self.ticks(self.cut_s(first, m, kg));
        let stops = vec![SlotStop { cell: first, arrive, done, kg, grab: None }];
        self.slot_reach(h, first);
        self.slot_events.push(std::cmp::Reverse((done, h as u32, i, 0)));
        self.slot_stats.0 += 1;
        let trip = SlotTrip { dock: dock as u8, from, t0: start, stops, home: from, home_at: u64::MAX, kg: 0.0, cr: 0.0, heat: -1.0, wave: wave.0, lag: wave.1, wave_n: wave.2 };
        self.slot_view_push(self.slot_view(h, i, &trip));
        self.slot_flocks[h].trips.insert(i, trip);
        true
    }

    /// Slot i of flock h has finished a cut at its stop k: the next cell
    /// within chain_m while its hold has room (picked now, from the ground as
    /// it now is), else home to the nearest point with a hauler.
    fn slot_next(&mut self, h: usize, i: u32, k: usize) {
        let Some(trip) = self.slot_flocks.get(h).and_then(|f| f.trips.get(&i)) else { return };
        let cap = self.hold_cap();
        let room = cap - trip.kg;
        let last = trip.stops[k];
        let at = (last.cell.0 as f64 + 0.5, last.cell.1 as f64 + 0.5);
        let n_stops = trip.stops.len();
        let speed = self.cutter_speed();
        let now = self.tick;
        let next = if room >= 0.1 * cap && n_stops < 12 && trip.heat < HOT_HOME && !self.hub_dry.get(h).copied().unwrap_or(false) {
            self.pick_target(at.0, at.1, self.eco.harvester.chain_m, false, true, true, None).or_else(|| if self.sense_effort > 0.0 { self.pick_target(at.0, at.1, self.eco.harvester.chain_m, false, true, false, None) } else { None })
        } else {
            None
        };
        if let Some(cell) = next {
            let c = (cell.0 as f64 + 0.5, cell.1 as f64 + 0.5);
            let m = self.world.material(cell.0, cell.1);
            let kg = self.cut_kg(cell, room);
            let arrive = now + self.ticks(dist2(at, c).sqrt() / speed);
            let done = arrive + self.ticks(self.cut_s(cell, m, kg));
            self.slot_flocks[h].reach.grow(cell);
            let trip = self.slot_flocks[h].trips.get_mut(&i).expect("trip");
            trip.stops.push(SlotStop { cell, arrive, done, kg, grab: None });
            self.slot_events.push(std::cmp::Reverse((done, h as u32, i, n_stops as u16)));
        } else {
            // Home to the nearest point with a hauler (or the flock's); on the small start, up
            // to the mother swarm itself.
            let home_self = self.eco.seed_swarm.cutters_home;
            let hd = if home_self { 0 } else { self.pick_dock(h, at) };
            let home = if home_self { self.rendezvous(h) } else { self.dock_pos(h, hd) };
            let hub = self.site_pos(h);
            let dist = self.field_for(h, hub).and_then(|f| f.dist_m(at.0, at.1)).map_or(dist2(at, home).sqrt(), |d| (d + dist2(hub, home).sqrt()).max(dist2(at, home).sqrt()));
            let home_at = now + self.ticks(dist / speed);
            let trip = self.slot_flocks[h].trips.get_mut(&i).expect("trip");
            trip.dock = hd as u8;
            trip.home = home;
            trip.home_at = home_at;
            self.slot_events.push(std::cmp::Reverse((home_at, h as u32, i, u16::MAX)));
            let tr = self.slot_flocks[h].trips[&i].clone();
            self.slot_stats.1 += tr.kg;
            self.slot_stats.2 += (home_at - tr.t0) as f64 * self.eco.tick_s;
            self.slot_stats.3 += tr.stops.len() as f64;
        }
        let tr = self.slot_flocks[h].trips[&i].clone();
        self.slot_view_push(self.slot_view(h, i, &tr));
    }

    fn slot_view(&self, h: usize, i: u32, trip: &SlotTrip) -> SlotTripView {
        let ts = self.eco.tick_s;
        SlotTripView {
            flock: h as u32,
            slot: i,
            from: trip.from,
            t0: trip.t0 as f64 * ts,
            stops: trip.stops.iter().map(|s| ((s.cell.0 as f64 + 0.5, s.cell.1 as f64 + 0.5), s.arrive as f64 * ts, s.done as f64 * ts)).collect(),
            home: trip.home,
            // (Not yet known: still cutting.)
            home_at: if trip.home_at == u64::MAX { f64::INFINITY } else { trip.home_at as f64 * ts },
            heat: trip.heat.max(0.0),
            wave: trip.wave,
            lag: trip.lag,
            wave_n: trip.wave_n,
            dock: trip.dock,
            lost: false,
        }
    }

    /// This tick's slot events: cuts done, slots home.
    pub(super) fn slot_tick(&mut self) {
        while let Some(&std::cmp::Reverse((t, h, i, k))) = self.slot_events.peek() {
            if t > self.tick {
                break;
            }
            self.slot_events.pop();
            let (h, k) = (h as usize, k as usize);
            let Some(trip) = self.slot_flocks.get(h).and_then(|f| f.trips.get(&i)) else { continue };
            if k < trip.stops.len() {
                let s = trip.stops[k];
                // A loose body to take (see `SlotStop::grab`): whole, if it
                // is still in the air and a load, else a load carved off it;
                // booked as a flown cutter's grab is.
                if let Some(b) = s.grab {
                    self.claimed.remove(&b);
                    let cap = self.hold_cap();
                    let mats = self.bodies.grab_part(&mut self.world, b, cap);
                    let (mut kg_all, mut cr_all) = (0.0, 0.0);
                    for &m in &mats {
                        let mat = self.world.planet.mats.get(m);
                        let (kg, mult) = (mat.density, mat.multiplier);
                        self.transit.add_composition(&self.world.planet.mats.elements, &self.world.planet.mats.get(m).composition, kg);
                        self.mats_add(m, kg);
                        if self.flock_mix.len() <= h {
                            self.flock_mix.resize(h + 1, Default::default());
                        }
                        mix_add(&mut self.flock_mix[h], m, kg as f32);
                        self.window_mined += kg;
                        self.flock[h].kg += kg;
                        kg_all += kg;
                        cr_all += kg * mult;
                    }
                    if !mats.is_empty() {
                        self.grabbed += 1;
                    }
                    if let Some(trip) = self.slot_flocks[h].trips.get_mut(&i) {
                        trip.kg += kg_all;
                        trip.cr += cr_all;
                    }
                    self.slot_next(h, i, k);
                    continue;
                }
                // Its heat from what it cuts (stage 3): the rock's own
                // temperature where it bites, against the harvester's
                // damage and melting points; hot cutting wears it (as
                // `heat_drone`), and past melting it is lost there.
                // Its own temperature (from its trip's heat so far, cool at
                // the start) moves toward the rock's for the cut's seconds
                // through its contact sink, as `heat_drone` has a flown
                // cutter's: touching rock past melting only melts it if it
                // stays long enough.
                let hv = &self.eco.harvester;
                let (damage_k, melt_k, heat_wear) = (hv.damage_k, hv.melt_k, hv.heat_wear);
                let (sink, cap) = (hv.contact_sink, hv.heat_capacity_kg.max(1.0));
                let dig = (s.done.saturating_sub(s.arrive)) as f64 * self.eco.tick_s;
                let heat0 = self.slot_flocks[h].trips.get(&i).map_or(-1.0, |tr| tr.heat);
                let t0 = if heat0 > 0.0 { damage_k + heat0 as f64 * (melt_k - damage_k) } else { 290.0 };
                // (Cooled toward space on the hop from its last cut.)
                let fly = if k > 0 { (s.arrive.saturating_sub(self.slot_flocks[h].trips[&i].stops[k - 1].done)) as f64 * self.eco.tick_s } else { 0.0 };
                let space_k = self.world.planet.space_k;
                let t0 = space_k + (t0 - space_k) * (-fly * hv.heat_sink / cap).exp();
                let env = self.contact_k(s.cell);
                let t1 = env + (t0 - env) * (-dig * sink / cap).exp();
                let t = t1;
                let heat = ((t1 - damage_k) / (melt_k - damage_k).max(1.0)) as f32;
                let over = (0.5 * (t0 + t1) - damage_k).max(0.0);
                if over > 0.0 {
                    self.slot_flocks[h].wear_s += heat_wear * over / 100.0 * dig;
                }
                // (Cold ground wears it quicker, as a flown cutter.)
                let m = self.world.material(s.cell.0, s.cell.1);
                if m != VACUUM {
                    let cold = self.cold_factor(s.cell, m);
                    self.slot_flocks[h].wear_s += dig * (cold - 1.0).max(0.0);
                }
                if let Some(trip) = self.slot_flocks[h].trips.get_mut(&i) {
                    trip.heat = heat;
                }
                if t > melt_k {
                    let at = (s.cell.0 as f64 + 0.5, s.cell.1 as f64 + 0.5);
                    self.burned += 1;
                    self.slot_lose(h, i, at);
                    continue;
                }
                let (kg, cr) = self.slot_cut(h, s.cell, s.kg);
                if let Some(trip) = self.slot_flocks[h].trips.get_mut(&i) {
                    trip.kg += kg;
                    trip.cr += cr;
                }
                self.counts[0] += 1;
                self.slot_next(h, i, k);
            } else {
                // Home. What it flew on comes out of its load (stage 3; as a
                // flown cutter tops up its tank from its hold): the
                // harvester's upkeep for the trip's seconds, burnt.
                let dock = trip.dock as usize;
                let secs = (trip.home_at.saturating_sub(trip.t0)) as f64 * self.eco.tick_s;
                let per_kg = self.eco.seed_swarm.processing_energy_per_tonne / 1000.0;
                let burn = if per_kg > 0.0 { (self.eco.harvester.upkeep * secs / per_kg).min(trip.kg) } else { 0.0 };
                let worth = if trip.kg > 0.0 { trip.cr / trip.kg } else { 1.0 };
                let (kg, cr) = (trip.kg - burn, (trip.cr - burn * worth).max(0.0));
                if burn > 0.0 {
                    self.burn_fuel(burn);
                    if let Some(trip) = self.slot_flocks[h].trips.get_mut(&i) {
                        trip.kg = kg;
                        trip.cr = cr;
                    }
                }
                // Its load to a hauler of the flock, or it waits. (Empty, as
                // one just dropped in from the mother swarm: straight into
                // the cloud.)
                if kg <= 0.0 {
                    self.slot_flocks[h].trips.remove(&i);
                    self.slot_flocks[h].idle.push(i);
                    self.slot_clouds_changed = true;
                    continue;
                }
                // (Flying their own loads home, the small start: into the mother swarm.)
                if self.eco.seed_swarm.cutters_home {
                    self.mother_unload(kg, cr);
                    self.slot_flocks[h].trips.remove(&i);
                    let life = self.eco.harvester.life_s * self.up("drone lifespan");
                    let f = &self.slot_flocks[h];
                    let share = f.trips.len() as f64 / f.n.max(1) as f64;
                    let hot = f.wear_s / f.n.max(1) as f64;
                    let worked = f.joined.front().map_or(0.0, |&j| (self.tick.saturating_sub(j)) as f64 * self.eco.tick_s * share.min(1.0));
                    if worked + hot >= life || self.recalling() {
                        let f = &mut self.slot_flocks[h];
                        f.joined.pop_front();
                        f.wear_s = (f.wear_s - hot).max(0.0);
                        self.slot_retire_home(h);
                        self.slot_moved(i, h as u32, SLOT_RETIRED);
                    } else {
                        self.slot_flocks[h].idle.push(i);
                    }
                    self.slot_clouds_changed = true;
                    continue;
                }
                let k = self.hauler_at_dock(h, dock).or_else(|| self.hauler_at(h));
                match k {
                    Some(k) => {
                        self.slot_deliver(h, k, kg, cr);
                        self.slot_flocks[h].trips.remove(&i);
                        let life = self.eco.harvester.life_s * self.up("drone lifespan");
                        let f = &self.slot_flocks[h];
                        let share = f.trips.len() as f64 / f.n.max(1) as f64;
                        let hot = f.wear_s / f.n.max(1) as f64;
                        let worked = f.joined.front().map_or(0.0, |&j| (self.tick.saturating_sub(j)) as f64 * self.eco.tick_s * share.min(1.0));
                        // (Called home, units/exit.rs: every one recycled into its hauler, as a
                        // worn-out one is.)
                        if worked + hot >= life || self.recalling() {
                            // Worn out at the hauler: recycled into it.
                            let f = &mut self.slot_flocks[h];
                            f.joined.pop_front();
                            f.wear_s = (f.wear_s - hot).max(0.0);
                            self.slot_retire(h, k);
                            self.slot_moved(i, h as u32, SLOT_RETIRED);
                        } else {
                            self.slot_flocks[h].idle.push(i);
                        }
                    }
                    None => self.slot_flocks[h].waiting.push(i),
                }
                self.slot_clouds_changed = true;
            }
        }
    }

    /// A slot of flock h cuts `want` kg of cell c (reserved for it): booked as
    /// a cutter's cut is (whole or part cells, the world, the books, the
    /// flock's numbers). Returns the kg taken and what they are worth.
    fn slot_cut(&mut self, h: usize, cell: (i64, i64), want: f64) -> (f64, f64) {
        if let Some(n) = self.reserved.get_mut(&cell) {
            *n -= 1;
            if *n == 0 {
                self.reserved.remove(&cell);
            }
        }
        let m = self.world.material(cell.0, cell.1);
        if m == VACUUM {
            self.progress.remove(&cell);
            return (0.0, 0.0);
        }
        self.work_near(cell);
        let kg = self.cut_kg(cell, want).min(want);
        if kg <= 0.0 {
            return (0.0, 0.0);
        }
        let mult = self.world.planet.mats.get(m).multiplier;
        let done = self.progress.get(&cell).copied().unwrap_or(0.0);
        let density = self.world.planet.mats.get(m).density;
        let mut emptied = false;
        if done + kg >= density - 1e-9 {
            self.progress.remove(&cell);
            self.world.mine_cell(cell.0, cell.1);
            self.undope(cell, true);
            self.open_cell(cell);
            emptied = true;
        } else {
            self.progress.insert(cell, done + kg);
        }
        let (cx, cy) = (cell.0 as f64 + 0.5, cell.1 as f64 + 0.5);
        if mult >= 2.0 && self.happenings.len() < 200 {
            self.happenings.push((Happening::RichOre, cx, cy));
        }
        self.transit.add_composition(&self.world.planet.mats.elements, &self.world.planet.mats.get(m).composition, kg);
        self.mats_add(m, kg);
        if self.flock_mix.len() <= h {
            self.flock_mix.resize(h + 1, Default::default());
        }
        let fm = &mut self.flock_mix[h];
        let keep = (1.0 - kg as f32 / 200_000.0).max(0.0);
        for e in fm.iter_mut() {
            e.1 *= keep;
        }
        mix_add(fm, m, kg as f32);
        self.window_mined += kg;
        let dig = self.cut_s(cell, m, kg);
        let f = &mut self.flock[h];
        f.sx += cx * kg;
        f.sy += cy * kg;
        f.w += kg;
        f.kg += kg;
        f.dig_s += dig;
        if emptied {
            self.cell_mined(cell);
        }
        (kg, kg * mult)
    }

    /// The slots, saved (save version 19): every flock's count, numbers,
    /// cloud, trips and wear.
    pub(super) fn write_slots(&self, o: &mut crate::save::W) {
        o.u64(self.slot_flocks.len() as u64);
        for f in &self.slot_flocks {
            o.u32(f.n);
            o.u32(f.next);
            o.u32(f.dry_s);
            o.f64(f.wear_s);
            for list in [&f.idle, &f.waiting] {
                o.u64(list.len() as u64);
                for &i in list.iter() {
                    o.u32(i);
                }
            }
            o.u64(f.joined.len() as u64);
            for &j in &f.joined {
                o.u64(j);
            }
            let mut keys: Vec<u32> = f.trips.keys().copied().collect();
            keys.sort_unstable();
            o.u64(keys.len() as u64);
            for i in keys {
                let t = &f.trips[&i];
                o.u32(i);
                o.u8(t.dock);
                o.f64(t.from.0);
                o.f64(t.from.1);
                o.u64(t.t0);
                o.u64(t.stops.len() as u64);
                for s in &t.stops {
                    o.i64(s.cell.0);
                    o.i64(s.cell.1);
                    o.u64(s.arrive);
                    o.u64(s.done);
                    o.f64(s.kg);
                }
                o.f64(t.home.0);
                o.f64(t.home.1);
                o.u64(t.home_at);
                o.f64(t.kg);
                o.f64(t.cr);
                o.f64(t.heat as f64);
            }
        }
    }

    /// The slots, loaded: and each trip's next event scheduled again (a trip
    /// has one at a time: its last cut's end while it cuts, else home).
    pub(super) fn read_slots(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let nf = r.u64()? as usize;
        let mut flocks = Vec::with_capacity(nf.min(1 << 16));
        for _ in 0..nf {
            let mut f = SlotFlock { n: r.u32()?, next: r.u32()?, dry_s: r.u32()?, wear_s: r.f64()?, ..Default::default() };
            for k in 0..2 {
                let n = r.u64()? as usize;
                let mut v = Vec::with_capacity(n.min(1 << 20));
                for _ in 0..n {
                    v.push(r.u32()?);
                }
                if k == 0 {
                    f.idle = v;
                } else {
                    f.waiting = v;
                }
            }
            let nj = r.u64()? as usize;
            for _ in 0..nj {
                f.joined.push_back(r.u64()?);
            }
            let nt = r.u64()? as usize;
            for _ in 0..nt {
                let i = r.u32()?;
                let dock = r.u8()?;
                let from = (r.f64()?, r.f64()?);
                let t0 = r.u64()?;
                let ns = r.u64()? as usize;
                let mut stops = Vec::with_capacity(ns.min(64));
                for _ in 0..ns {
                    stops.push(SlotStop { cell: (r.i64()?, r.i64()?), arrive: r.u64()?, done: r.u64()?, kg: r.f64()?, grab: None });
                }
                for st in &stops {
                    f.reach.grow(st.cell);
                }
                let home = (r.f64()?, r.f64()?);
                let home_at = r.u64()?;
                let (kg, cr, heat) = (r.f64()?, r.f64()?, r.f64()? as f32);
                let lag = crate::noise::unit(dft_hash(i as u64, t0 as i64, 7)) as f32;
                f.trips.insert(i, SlotTrip { dock, from, t0, stops, home, home_at, kg, cr, heat, wave: (t0 / 64) as u32, lag, wave_n: 8 });
            }
            flocks.push(f);
        }
        // Numbers are the whole swarm's (a save from before, 13 Dec, numbered
        // each flock from 0: those are given fresh ones, in order).
        let mut used = std::collections::HashSet::new();
        let clash = flocks.iter().any(|f| f.idle.iter().chain(f.waiting.iter()).chain(f.trips.keys()).any(|&i| !used.insert(i)));
        if clash {
            let mut next = 0u32;
            for f in &mut flocks {
                let mut map = std::collections::HashMap::new();
                let mut renum = |i: u32| *map.entry(i).or_insert_with(|| { next += 1; next - 1 });
                // (Waiting ones are in `trips` too: the same number.)
                for i in f.idle.iter_mut() {
                    *i = renum(*i);
                }
                for i in f.waiting.iter_mut() {
                    *i = renum(*i);
                }
                f.trips = std::mem::take(&mut f.trips).into_iter().map(|(i, t)| (renum(i), t)).collect();
            }
            self.slot_uid = next;
        } else {
            self.slot_uid = used.iter().copied().max().map_or(0, |m| m.wrapping_add(1));
        }
        self.slot_flocks = flocks;
        self.slot_events.clear();
        for (h, f) in self.slot_flocks.iter().enumerate() {
            for (&i, t) in &f.trips {
                if f.waiting.contains(&i) {
                    continue;
                }
                let (at, k) = if t.home_at != u64::MAX { (t.home_at, u16::MAX) } else { (t.stops.last().map_or(self.tick, |s| s.done), (t.stops.len().saturating_sub(1)) as u16) };
                self.slot_events.push(std::cmp::Reverse((at.max(self.tick), h as u32, i, k)));
            }
        }
        self.slot_clouds_changed = true;
        Ok(())
    }

    /// Where a slot on `trip` is at tick `t` (stage 4: what blasts, slides
    /// and lava find): flying out to its first cell, at a cell cutting, on
    /// a hop between cells, or flying home (straight lines; the screen draws
    /// the same legs along its flock's ways).
    pub(super) fn slot_pos(&self, trip: &SlotTrip, t: u64) -> (f64, f64) {
        let mid = |c: (i64, i64)| (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
        let lerp = |a: (f64, f64), b: (f64, f64), t0: u64, t1: u64| {
            let k = if t1 > t0 { ((t.saturating_sub(t0)) as f64 / (t1 - t0) as f64).clamp(0.0, 1.0) } else { 1.0 };
            (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
        };
        let mut prev = (trip.from, trip.t0);
        for s in &trip.stops {
            if t < s.arrive {
                return lerp(prev.0, mid(s.cell), prev.1, s.arrive);
            }
            if t < s.done {
                return mid(s.cell);
            }
            prev = (mid(s.cell), s.done);
        }
        if trip.home_at == u64::MAX {
            return prev.0;
        }
        lerp(prev.0, trip.home, prev.1, trip.home_at)
    }

    /// The slots where `hit` says (their place now, or the cell they are
    /// cutting), lost: on trips, and in their flocks' clouds (all of a cloud
    /// whose middle is hit). Returns how many. (Stage 4: as `wreck_cutters`
    /// does for flown cutters.)
    pub(super) fn wreck_slots(&mut self, hit: &(dyn Fn((f64, f64)) -> bool + Sync)) -> u64 {
        use rayon::prelude::*;
        if !self.slots_on() {
            return 0;
        }
        let now = self.tick;
        // (Flock by flock side by side, each in its slot order, joined in
        // flock order: the same list as one after another. Those waiting
        // looked up in a set, not the list searched per trip: the code
        // review of 14 Dec 2026.)
        let me = &*self;
        let dead: Vec<(usize, u32, (f64, f64))> = me
            .slot_flocks
            .par_iter()
            .enumerate()
            .flat_map_iter(|(h, f)| {
                let waiting: std::collections::HashSet<u32> = if f.waiting.len() > 8 { f.waiting.iter().copied().collect() } else { Default::default() };
                let is_waiting = move |i: &u32| if f.waiting.len() > 8 { waiting.contains(i) } else { f.waiting.contains(i) };
                f.trips.iter().filter(move |(i, _)| !is_waiting(i)).filter_map(move |(&i, trip)| {
                    let p = me.slot_pos(trip, now);
                    hit(p).then_some((h, i, p))
                })
            })
            .collect();
        let mut n = dead.len() as u64;
        for (h, i, p) in dead {
            self.slot_lose(h, i, p);
        }
        for h in 0..self.slot_flocks.len().min(self.hubs.len()) {
            if self.slot_flocks[h].idle.is_empty() && self.slot_flocks[h].waiting.is_empty() {
                continue;
            }
            let dock = self.pick_dock(h, self.site_pos(h));
            let at = self.dock_pos(h, dock);
            // The share of the cloud the hit reaches: points across it
            // (judged by its middle alone, a crater 10 m across there took
            // cutters drawn 30 m off; accuracy critic, 13 Dec).
            let w = self.eco.fleet.wait_cloud_m;
            let mut got = 0;
            for j in 0..CLOUD_SAMPLES {
                let hh = dft_hash(h as u64, j as i64, 0xC1D);
                let r = w * crate::noise::unit(hh).sqrt();
                let a = crate::noise::unit(hh ^ 0x9E37) * std::f64::consts::TAU;
                if hit((at.0 + a.cos() * r, at.1 + a.sin() * r * 0.8)) {
                    got += 1;
                }
            }
            if got > 0 {
                n += self.slot_cloud_lose(h, got as f64 / CLOUD_SAMPLES as f64, at);
            }
        }
        n
    }

    /// Falling rock passing cells `crushing`: slots cutting right beside one
    /// are crushed (stage 4; as flown cutters hovering at their cells are).
    pub(super) fn crush_slots(&mut self, crushing: &[(i64, i64)]) {
        let near: crate::swarm::CellSet = crushing.iter().flat_map(|c| [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|d| (c.0 + d.0, c.1 + d.1))).collect();
        // (Only flocks with a stop anywhere near the falling rock are gone
        // through: every trip of every flock on the body was, on each tick
        // that rock fell fast; the code review of 14 Dec.)
        let mut bx = [i64::MAX, i64::MAX, i64::MIN, i64::MIN];
        for c in crushing {
            bx = [bx[0].min(c.0 - 1), bx[1].min(c.1 - 1), bx[2].max(c.0 + 1), bx[3].max(c.1 + 1)];
        }
        let now = self.tick;
        let mut dead: Vec<(usize, u32, (i64, i64))> = Vec::new();
        for (h, f) in self.slot_flocks.iter().enumerate() {
            if !f.reach.meets(bx) {
                continue;
            }
            for (&i, trip) in &f.trips {
                if let Some(s) = trip.stops.iter().find(|s| s.arrive <= now && now < s.done) {
                    if near.contains(&s.cell) {
                        dead.push((h, i, s.cell));
                    }
                }
            }
        }
        // (A tougher cutter may live through it: the `health` lever, 1 - 1/health of them.)
        let health = self.cutter_applied.health;
        if health > 1.0 {
            let tick = self.tick;
            dead.retain(|&(_, i, cell)| crate::noise::unit(crate::noise::hash(tick, cell.0, cell.1, 0x4EA1 ^ i as u64)) >= 1.0 - 1.0 / health);
        }
        for (h, i, cell) in dead {
            self.work_near(cell);
            self.crushed += 1;
            self.slot_lose(h, i, (cell.0 as f64 + 0.5, cell.1 as f64 + 0.5));
        }
    }

    /// A share `f` of flock h's cloud (idle slots, then those waiting with a
    /// load) lost at `at`. Returns how many.
    pub(super) fn slot_cloud_lose(&mut self, h: usize, f: f64, at: (f64, f64)) -> u64 {
        let fl = &self.slot_flocks[h];
        let want = ((fl.idle.len() + fl.waiting.len()) as f64 * f).round() as usize;
        let mut lost = 0u64;
        for k in 0..want {
            let salt = dft_hash(h as u64, self.tick as i64, k as i64);
            let p = (at.0 + (crate::noise::unit(salt) - 0.5) * 12.0, at.1 + (crate::noise::unit(salt ^ 0x55) - 0.5) * 10.0);
            if let Some(i) = self.slot_flocks[h].idle.pop() {
                self.slot_moved(i, h as u32, SLOT_LOST);
            } else if let Some(i) = self.slot_flocks[h].waiting.pop() {
                self.slot_moved(i, h as u32, SLOT_LOST);
                if let Some(trip) = self.slot_flocks[h].trips.remove(&i) {
                    self.spill_cargo(p, trip.kg, (0.0, 0.0), salt);
                }
            } else {
                break;
            }
            self.slot_flocks[h].n -= 1;
            self.slot_flocks[h].joined.pop_back();
            self.hub_load[h] = self.hub_load[h].saturating_sub(1);
            self.deaths += 1;
            if let Some(c) = self.bodies.wreck(&mut self.world, p.0, p.1) {
                self.scrap_landed(c);
            }
            lost += 1;
        }
        if lost > 0 {
            self.slot_clouds_changed = true;
            self.happen(Happening::Losses, at);
        }
        lost
    }

    /// A slot of flock h worn out at hauler k: recycled into it as scrap for
    /// the mother swarm (as a flown cutter worn out at its hauler is).
    /// A worn-out slot of flock h, home in the mother swarm: recycled into it (as into a
    /// hauler, `slot_retire`), its body booked as scrap delivered.
    fn slot_retire_home(&mut self, h: usize) {
        let kg = self.eco.harvester.mass_cost;
        if let Ok(scrap) = self.world.planet.mats.id("drone-scrap") {
            self.transit.add_composition(&self.world.planet.mats.elements, &self.world.planet.mats.get(scrap).composition, kg);
            self.mats_add(scrap, kg);
            self.mother_unload(kg, kg);
        }
        self.recycled += 1;
        self.slot_flocks[h].n -= 1;
        self.hub_load[h] = self.hub_load[h].saturating_sub(1);
    }

    fn slot_retire(&mut self, h: usize, k: usize) {
        let kg = self.eco.harvester.mass_cost;
        if let Ok(scrap) = self.world.planet.mats.id("drone-scrap") {
            self.transit.add_composition(&self.world.planet.mats.elements, &self.world.planet.mats.get(scrap).composition, kg);
            self.mats_add(scrap, kg);
        }
        self.haulers[k].load += kg;
        self.haulers[k].credited += kg;
        self.recycled += 1;
        self.slot_flocks[h].n -= 1;
        self.hub_load[h] = self.hub_load[h].saturating_sub(1);
    }

    /// The slots on trips within `r` of `at` now, nearest first, at most
    /// `most`: (flock, slot, where).
    pub(super) fn slots_near(&self, at: (f64, f64), r: f64, most: usize) -> Vec<(usize, u32, (f64, f64))> {
        if !self.slots_on() || most == 0 {
            return Vec::new();
        }
        let now = self.tick;
        let bx = [(at.0 - r).floor() as i64, (at.1 - r).floor() as i64, (at.0 + r).ceil() as i64, (at.1 + r).ceil() as i64];
        let mut near: Vec<(f64, usize, u32, (f64, f64))> = Vec::new();
        for (h, f) in self.slot_flocks.iter().enumerate() {
            if !f.reach.meets(bx) {
                continue;
            }
            // (Those waiting looked up in a set: as `wreck_slots`.)
            let waiting: std::collections::HashSet<u32> = f.waiting.iter().copied().collect();
            for (&i, trip) in &f.trips {
                if waiting.contains(&i) {
                    continue;
                }
                let p = self.slot_pos(trip, now);
                let d2 = (p.0 - at.0).powi(2) + (p.1 - at.1).powi(2);
                if d2 <= r * r {
                    near.push((d2, h, i, p));
                }
            }
        }
        // (Nearest first; ties in flock and slot order, the same every run.)
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        near.into_iter().take(most).map(|(_, h, i, p)| (h, i, p)).collect()
    }

    /// Slot i of flock h taken at `at` by an accumulator's device: no wreck
    /// falls; its load spills there if `spill` (a zap), or goes with it (a
    /// swallow). Returns its own mass and its load's (kg). The game is sent
    /// its trip ending there.
    pub(super) fn slot_take(&mut self, h: usize, i: u32, at: (f64, f64), spill: bool) -> (f64, f64) {
        let Some(mut trip) = self.slot_flocks[h].trips.remove(&i) else { return (0.0, 0.0) };
        self.slot_flocks[h].n -= 1;
        self.slot_flocks[h].joined.pop_back();
        self.hub_load[h] = self.hub_load[h].saturating_sub(1);
        self.deaths += 1;
        self.happen(Happening::Losses, at);
        let body = self.eco.harvester.mass_cost;
        let load = if spill {
            self.spill_cargo(at, trip.kg, (0.0, 0.0), dft_hash(i as u64, self.tick as i64, h as i64));
            0.0
        } else {
            trip.kg
        };
        trip.home = at;
        trip.home_at = self.tick;
        let mut v = self.slot_view(h, i, &trip);
        v.lost = true;
        self.slot_view_push(v);
        (body, load)
    }

    /// Slot i of flock h lost on its trip at `at` (melted): its scrap falls
    /// there and its load spills (as `wreck_drone`); the game is sent its
    /// trip ending there.
    pub(super) fn slot_lose(&mut self, h: usize, i: u32, at: (f64, f64)) {
        let Some(mut trip) = self.slot_flocks[h].trips.remove(&i) else { return };
        // The cell it was headed for or cutting is given back: a working trip's last stop is
        // booked until it is cut (slot_cut). Every loss frees it here, the blasts', rigs' and
        // fire's too: freed only where it burned or was crushed, two cells of a metal-rich
        // pebble's core floated booked for ever after three sapper blasts and the core was never
        // taken (the sapper agent, 30 Dec).
        if trip.home_at == u64::MAX {
            if let Some(c) = trip.stops.last().filter(|s| s.grab.is_none()).map(|s| s.cell) {
                if let Some(r) = self.reserved.get_mut(&c) {
                    *r = r.saturating_sub(1);
                    if *r == 0 {
                        self.reserved.remove(&c);
                    }
                }
            }
        }
        self.slot_flocks[h].n -= 1;
        self.slot_flocks[h].joined.pop_back();
        self.hub_load[h] = self.hub_load[h].saturating_sub(1);
        self.deaths += 1;
        self.happen(Happening::Losses, at);
        self.spill_cargo(at, trip.kg, (0.0, 0.0), dft_hash(i as u64, self.tick as i64, h as i64));
        if let Some(c) = self.bodies.wreck(&mut self.world, at.0, at.1) {
            self.scrap_landed(c);
        }
        trip.home = at;
        trip.home_at = self.tick;
        let mut v = self.slot_view(h, i, &trip);
        v.lost = true;
        self.slot_view_push(v);
    }

    /// A slot's load into hauler k (as `unload_into`).
    fn slot_deliver(&mut self, h: usize, k: usize, kg: f64, cr: f64) {
        if kg <= 0.0 {
            return;
        }
        let cap = self.haulers[k].cap;
        let was = self.haulers[k].load;
        self.haulers[k].load += kg;
        if was < cap && self.haulers[k].load >= cap {
            self.hauler_filled(k);
        }
        self.haulers[k].credited += cr;
        self.window_delivered += kg;
        if let Some(fm) = self.flock_mix.get(h).copied() {
            let total: f32 = fm.iter().map(|e| e.1).sum();
            if total > 0.0 {
                for (m, w) in fm {
                    if w > 0.0 {
                        mix_add(&mut self.haulers[k].mix, m, kg as f32 * w / total);
                    }
                }
            }
        }
        let site = self.haulers[k].site;
        if let Some(f) = self.flock.get_mut(site) {
            f.filled += kg;
        }
    }

    fn slot_moved(&mut self, slot: u32, from: u32, to: u32) {
        // (Nobody taking them, in a test or a bench: they aren't kept.)
        if self.slot_moves.len() < 100_000 {
            self.slot_moves.push((slot, from, to));
        }
    }

    /// Slots that left a flock other than by a trip since the last call
    /// (see `Sim::slot_moves`).
    pub fn take_slot_moves(&mut self) -> Vec<(u32, u32, u32)> {
        std::mem::take(&mut self.slot_moves)
    }

    /// The slots' trips set off since the last call (for the game).
    /// A trip as the screen is to be shown it: kept for `take_slot_trips`,
    /// no more than SLOT_VIEWS_MOST waiting (the oldest dropped past it).
    /// (With no screen taking them (tests, benches), they piled up for good:
    /// some 5,000 a game second at 50,000 cutters; code review, 14 Dec.)
    fn slot_view_push(&mut self, v: SlotTripView) {
        if self.slot_views.len() >= SLOT_VIEWS_MOST {
            let cut = self.slot_views.len() / 2;
            self.slot_views.drain(..cut);
        }
        self.slot_views.push(v);
    }

    pub fn take_slot_trips(&mut self) -> Vec<SlotTripView> {
        std::mem::take(&mut self.slot_views)
    }

    /// Each flock's cloud of slots (where, how many idle or waiting), when it
    /// changed since the last call (else None).
    pub fn take_slot_clouds(&mut self) -> Option<Vec<SlotCloud>> {
        if !self.slot_clouds_changed {
            return None;
        }
        self.slot_clouds_changed = false;
        Some(
            self.slot_flocks
                .iter()
                .enumerate()
                .filter(|(h, f)| f.n > 0 && !self.flock.get(*h).is_some_and(|fl| fl.dead))
                .map(|(h, f)| {
                    // (Flying their own loads home, the small start: the idle ones are inside the
                    // mother swarm, not milling in a cloud over the ground: Benjamin, 29 Dec,
                    // "integrate them with the swarm so they look like they're coming to and from it".)
                    if self.eco.seed_swarm.cutters_home {
                        return SlotCloud { flock: h as u32, at: self.rendezvous(h), idle: Vec::new(), inside: true };
                    }
                    let dock = self.pick_dock(h, self.site_pos(h));
                    SlotCloud { flock: h as u32, at: self.dock_pos(h, dock), idle: f.idle.iter().chain(f.waiting.iter()).copied().collect(), inside: false }
                })
                .collect(),
        )
    }
}

fn dft_hash(a: u64, b: i64, c: i64) -> u64 {
    crate::noise::hash(a, b, c, 0x5107)
}

impl Sim {
    /// What the slots are doing now: all, idle in a cloud, out to cut (a
    /// trip with stops), flying with no cuts (between flocks, or dropping in),
    /// waiting with a load for a hauler, in flocks found dry; and how many
    /// flocks hold any.
    pub fn slot_summary(&self) -> [u64; 7] {
        let mut o = [0u64; 7];
        for (h, f) in self.slot_flocks.iter().enumerate() {
            if f.n == 0 {
                continue;
            }
            o[0] += f.n as u64;
            o[1] += f.idle.len() as u64;
            let moving = f.trips.iter().filter(|(i, t)| t.stops.is_empty() && !f.waiting.contains(i)).count() as u64;
            o[2] += f.trips.len() as u64 - moving - f.waiting.len() as u64;
            o[3] += moving;
            o[4] += f.waiting.len() as u64;
            if self.hub_dry.get(h).copied().unwrap_or(false) {
                o[5] += f.n as u64;
            }
            o[6] += 1;
        }
        o
    }

    /// Slots standing at their drop-off points with a load, waiting for a hauler.
    pub fn slots_waiting(&self) -> u64 {
        self.slot_flocks.iter().map(|f| f.waiting.len() as u64).sum()
    }

    /// Slot-seconds over the run so far: all, out on a trip, waiting at a hauler, in dry flocks.
    pub fn slot_busy(&self) -> (f64, f64, f64, f64) {
        self.slot_busy
    }

    /// (Tests) each flock's slots: n, idle, on a trip, waiting, dry seconds,
    /// and whether its hub is marked dry.
    pub fn slot_debug(&self) -> String {
        let (n, kg, secs, stops) = self.slot_stats;
        let b = self.slot_busy;
        let head = format!("trips {n}: {:.0} kg, {:.1} s, {:.1} stops each; over the run: out {:.0}%, waiting {:.0}%, in dry flocks {:.0}%
", kg / n.max(1) as f64, secs / n.max(1) as f64, stops / n.max(1) as f64, 100.0 * b.1 / b.0.max(1.0), 100.0 * b.2 / b.0.max(1.0), 100.0 * b.3 / b.0.max(1.0));
        head + &self.slot_flocks
            .iter()
            .enumerate()
            .filter(|(_, f)| f.n > 0)
            .map(|(h, f)| format!("flock {h}: n {} idle {} trips {} waiting {} dry {} hub_dry {} hauler {}", f.n, f.idle.len(), f.trips.len(), f.waiting.len(), f.dry_s, self.hub_dry.get(h).copied().unwrap_or(false), self.hauler_at(h).is_some()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Sim {
    /// For tools: each flock's state (dry, dead, slots idle, on trips, waiting, things adrift for it).
    pub fn flock_states(&self) -> Vec<(bool, bool, usize, usize, usize, usize)> {
        (0..self.hubs.len().min(self.slot_flocks.len()))
            .map(|h| (self.hub_dry.get(h).copied().unwrap_or(false), self.flock.get(h).is_some_and(|f| f.dead), self.slot_flocks[h].idle.len(), self.slot_flocks[h].trips.len(), self.slot_flocks[h].waiting.len(), self.adrift.get(h).map_or(0, |v| v.len())))
            .collect()
    }
}
