//! Cutters as slots (stage 1 of docs/critiques/2026-12-13-statistical-cutters/
//! design-v2.md; Benjamin, 13 Dec 2026: cutters as "visual representations of
//! statistical systems" that become real only when something can touch
//! them, moving like "ravenous insects ... terrifying elegance with some
//! primal hunger").
//!
//! Behind `units.slot_cutters` (data/economy.toml), off by default: new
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

/// One stop of a trip: the cell, when the slot gets there and when its cut
/// is done (ticks), the kg it takes.
#[derive(Debug, Clone, Copy)]
pub struct SlotStop {
    pub cell: (i64, i64),
    pub arrive: u64,
    pub done: u64,
    pub kg: f64,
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
}

/// A flock's slots.
#[derive(Debug, Clone, Default)]
pub struct SlotFlock {
    pub n: u32,
    /// Slots in the cloud, free to set off.
    pub idle: Vec<u32>,
    /// Slots on a trip, by slot.
    pub trips: HashMap<u32, SlotTrip>,
    /// Slots home with a load and no hauler to take it.
    pub waiting: Vec<u32>,
    /// Seconds in a row its search found nothing.
    pub dry_s: u32,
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
}

/// What the game draws of a flock's slots: where its cloud is and which
/// slots are in it (idle or waiting): each keeps its own place in the cloud,
/// so one setting off leaves from where it was drawn.
#[derive(Debug, Clone)]
pub struct SlotCloud {
    pub flock: u32,
    pub at: (f64, f64),
    pub idle: Vec<u32>,
}

impl Sim {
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
        let best = (0..n)
            .filter(|&h| !self.flock[h].dead && self.hubs[h].kind == HubKind::Seed)
            .min_by_key(|&h| (self.hub_load[h] as u64 + self.slot_flocks[h].n as u64, h))
            .unwrap_or(self.orbit_hub);
        let f = &mut self.slot_flocks[best];
        let i = f.n;
        f.n += 1;
        f.idle.push(i);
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
        let mut moved = 0;
        while moved < count {
            if let Some(_) = self.slot_flocks[h].idle.pop() {
                let j = self.slot_flocks[g].n;
                self.slot_flocks[g].n += 1;
                self.slot_flocks[g].idle.push(j);
            } else if let Some(i) = self.slot_flocks[h].waiting.pop() {
                let trip = self.slot_flocks[h].trips.remove(&i);
                let j = self.slot_flocks[g].n;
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
            moved += 1;
        }
        self.hub_load[h] = self.hub_load[h].saturating_sub(moved as u32);
        self.hub_load[g] += moved as u32;
        if moved > 0 {
            self.slot_clouds_changed = true;
        }
        moved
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
        for h in 0..n {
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
                continue;
            }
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
                }
            }
            let idle = std::mem::take(&mut self.slot_flocks[h].idle);
            let mut keep = Vec::new();
            let mut found_any = false;
            for (k, i) in idle.into_iter().enumerate() {
                let wait = (dft_hash(i as u64, self.tick as i64, h as i64) % per as u64) + (k as u64 % per);
                if self.slot_plan(h, i, self.tick + wait % per) {
                    found_any = true;
                } else {
                    keep.push(i);
                }
            }
            if !keep.is_empty() {
                self.slot_clouds_changed = true;
            }
            self.slot_flocks[h].idle = keep;
            if found_any {
                self.slot_flocks[h].dry_s = 0;
                self.slot_clouds_changed = true;
            } else if !self.slot_flocks[h].idle.is_empty() {
                self.slot_flocks[h].dry_s += 1;
            }
        }
        // Flocks dry a while: their idle slots move to the live flock with
        // the most work near (the fewest cutters), at once (as moves are).
        for h in 0..n {
            if self.slot_flocks[h].dry_s >= 30 && !self.slot_flocks[h].idle.is_empty() {
                let to = (0..n).filter(|&g| g != h && !self.flock[g].dead && self.hubs[g].kind == HubKind::Seed && self.slot_flocks[g].dry_s == 0).min_by_key(|&g| (self.hub_load[g] as u64 + self.slot_flocks[g].n as u64, g));
                if let Some(g) = to {
                    let k = self.slot_flocks[h].idle.len();
                    self.slot_move(h, g, k);
                    self.slot_flocks[h].dry_s = 0;
                }
            }
        }
    }

    /// Plan slot i of flock h's trip, setting off at tick `start`: false if
    /// its search found no work.
    fn slot_plan(&mut self, h: usize, i: u32, start: u64) -> bool {
        if self.hub_dry.get(h).copied().unwrap_or(false) {
            return false;
        }
        let (hx, hy) = self.site_pos(h);
        let dock = self.pick_dock(h, (hx, hy));
        let from = self.dock_pos(h, dock);
        let reach = self.eco.harvester.search_m;
        let Some(first) = self.pick_target(hx, hy, reach, false, true, true, Some(h)).or_else(|| if self.sense_effort > 0.0 { self.pick_target(hx, hy, reach, false, true, false, Some(h)) } else { None }) else {
            self.hub_dry[h] = true;
            self.hub_gen += 1;
            return false;
        };
        // Only the first stop now: the cells behind it aren't open yet, and
        // a flown cutter picks its next cell when its cut is done (planned
        // all at once, trips came home half full; 13 Dec).
        let speed = self.cutter_speed();
        let c = (first.0 as f64 + 0.5, first.1 as f64 + 0.5);
        let straight = dist2(from, c).sqrt();
        let way = self.field_for(h, from).and_then(|f| f.reach_m(first)).map_or(straight, |d| d.max(straight));
        let m = self.world.material(first.0, first.1);
        let kg = self.cut_kg(first, self.hold_cap());
        let arrive = start + self.ticks(way / speed);
        let done = arrive + self.ticks(self.cut_s(first, m, kg));
        let stops = vec![SlotStop { cell: first, arrive, done, kg }];
        self.slot_events.push(std::cmp::Reverse((done, h as u32, i, 0)));
        self.slot_stats.0 += 1;
        let trip = SlotTrip { dock: dock as u8, from, t0: start, stops, home: from, home_at: u64::MAX, kg: 0.0, cr: 0.0 };
        self.slot_views.push(self.slot_view(h, i, &trip));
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
        let next = if room >= 0.1 * cap && n_stops < 12 && !self.hub_dry.get(h).copied().unwrap_or(false) {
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
            let trip = self.slot_flocks[h].trips.get_mut(&i).expect("trip");
            trip.stops.push(SlotStop { cell, arrive, done, kg });
            self.slot_events.push(std::cmp::Reverse((done, h as u32, i, n_stops as u16)));
        } else {
            // Home to the nearest point with a hauler (or the flock's).
            let hd = self.pick_dock(h, at);
            let home = self.dock_pos(h, hd);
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
        self.slot_views.push(self.slot_view(h, i, &tr));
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
                let (kg, cr) = self.slot_cut(h, s.cell, s.kg);
                if let Some(trip) = self.slot_flocks[h].trips.get_mut(&i) {
                    trip.kg += kg;
                    trip.cr += cr;
                }
                self.counts[0] += 1;
                self.slot_next(h, i, k);
            } else {
                // Home: its load to a hauler of the flock, or it waits.
                let dock = trip.dock as usize;
                let (kg, cr) = (trip.kg, trip.cr);
                let k = self.hauler_at_dock(h, dock).or_else(|| self.hauler_at(h));
                match k {
                    Some(k) => {
                        self.slot_deliver(h, k, kg, cr);
                        self.slot_flocks[h].trips.remove(&i);
                        self.slot_flocks[h].idle.push(i);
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

    /// A slot's load into hauler k (as `unload_into`).
    fn slot_deliver(&mut self, h: usize, k: usize, kg: f64, cr: f64) {
        if kg <= 0.0 {
            return;
        }
        let cap = self.eco.hauler.capacity_kg * self.up_cached_cargo;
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

    /// The slots' trips set off since the last call (for the game).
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
                    let dock = self.pick_dock(h, self.site_pos(h));
                    SlotCloud { flock: h as u32, at: self.dock_pos(h, dock), idle: f.idle.iter().chain(f.waiting.iter()).copied().collect() }
                })
                .collect(),
        )
    }
}

fn dft_hash(a: u64, b: i64, c: i64) -> u64 {
    crate::noise::hash(a, b, c, 0x5107)
}

impl Sim {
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
